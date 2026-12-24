// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! Connection admission limits of a server.
//!
//! [`Admission`] enforces total live connections, a fixed-window accept rate, and a per-address
//! limit. IPv6 addresses share counts by /64 prefix. Rejection categories are counted without
//! logging an error for every rejected socket.
//!
//! A server takes it with the limits of its builder ( [`Builder::max_connections`],
//! [`Builder::accept_rate`], [`Builder::max_per_address`], [`Builder::admission`] ), defined here:
//! the core keeps only a slot of it ( `TCP::Admits` ), a server with no limits admits every socket
//! and has none of this.
//!
//! [`Builder::max_connections`]: super::TCP::server::Builder::max_connections
//! [`Builder::accept_rate`]: super::TCP::server::Builder::accept_rate
//! [`Builder::max_per_address`]: super::TCP::server::Builder::max_per_address
//! [`Builder::admission`]: super::TCP::server::Builder::admission

use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::sync::atomic::{AtomicUsize, Ordering};
use crate::lib::adhoc::sys::{AtomicI64, AtomicU64};
use std::sync::Arc;
use std::time::Duration;

use parking_lot::Mutex;

use super::TCP::server::{Builder, Server};
use super::TCP::Admits;

/// The fate of one accepted connection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admit {
    /// Take the connection.
    Allowed,
    /// The host is at `max_connections`.
    Refused,
    /// This address knocked more than `accept_rate` times in this `accept_window`.
    Throttled,
    /// This address already holds `max_per_address` connections.
    Crowded,
}

/// The key an address is counted under: an IPv4 address whole, an IPv6 address by its /64 prefix.
fn address_key(ip: IpAddr) -> u128 {
    match ip {
        IpAddr::V4(v4) => u32::from(v4) as u128 | 1 << 32,
        // an IPv4 client of a dual-stack listener is `::ffff:a.b.c.d`: it counts as the IPv4 it is
        IpAddr::V6(v6) => match v6.to_ipv4_mapped() {
            Some(v4) => u32::from(v4) as u128 | 1 << 32,
            None => (u128::from(v6) >> 64) << 64 | 1,
        },
    }
}

/// Who knocked in this window and how often, and how many connections each address holds.
#[derive(Default)]
struct Gate {
    window_from: i64,
    knocks: HashMap<u128, usize>,
    held: HashMap<u128, usize>,
}

/// Admission policy + counters of one host.
pub struct Admission {
    // the limits, 0 - off: they change while the server runs
    max_connections: AtomicUsize,
    accept_rate: AtomicUsize,
    accept_window_ms: AtomicI64,
    max_per_address: AtomicUsize,

    /// Turned away at `max_connections`.
    pub refused: AtomicU64,
    /// Turned away at `accept_rate` - one address knocking too often.
    pub throttled: AtomicU64,
    /// Turned away at `max_per_address` - one address holding too many at once.
    pub crowded: AtomicU64,

    gate: Mutex<Gate>,
}

impl Admission {
    pub fn new(
        max_connections: Option<usize>,
        accept_rate: Option<usize>,
        accept_window: Duration,
        max_per_address: Option<usize>,
    ) -> Self {
        Self {
            max_connections: AtomicUsize::new(max_connections.unwrap_or(0)),
            accept_rate: AtomicUsize::new(accept_rate.unwrap_or(0)),
            accept_window_ms: AtomicI64::new(accept_window.as_millis() as i64),
            max_per_address: AtomicUsize::new(max_per_address.unwrap_or(0)),
            refused: AtomicU64::new(0),
            throttled: AtomicU64::new(0),
            crowded: AtomicU64::new(0),
            gate: Mutex::new(Gate::default()),
        }
    }

    /// No limits: every connection is admitted (the default).
    pub fn unlimited() -> Self {
        Self::new(None, None, Duration::from_secs(1), None)
    }

    /// Decide the fate of one accepted connection. `live` is the host's current connection count.
    pub fn admit(&self, peer: SocketAddr, live: usize) -> Admit {
        self.admit_counted(peer, live).0
    }

    /// As [`admit`](Self::admit), and whether the peer was counted under `max_per_address`: a
    /// counted one is given back with [`connection_closed`](Self::connection_closed) at its
    /// teardown.
    pub fn admit_counted(&self, peer: SocketAddr, live: usize) -> (Admit, bool) {
        let max = self.max_connections.load(Ordering::Relaxed);
        if 0 < max && max <= live {
            self.refused.fetch_add(1, Ordering::Relaxed);
            return (Admit::Refused, false);
        }
        let (rate, per_address) = (self.accept_rate.load(Ordering::Relaxed), self.max_per_address.load(Ordering::Relaxed));
        if rate == 0 && per_address == 0 {
            return (Admit::Allowed, false); // both limits off: no address looked up, no map touched
        }
        let who = address_key(peer.ip());
        let mut g = self.gate.lock();
        if 0 < rate {
            let now = super::TCP::external_connection::now_ms();
            if g.window_from + self.accept_window_ms.load(Ordering::Relaxed).max(1) <= now {
                g.knocks.clear(); // the window turned: every address starts again
                g.window_from = now;
            }
            let knocked = g.knocks.entry(who).or_insert(0);
            *knocked += 1;
            if rate < *knocked {
                self.throttled.fetch_add(1, Ordering::Relaxed);
                return (Admit::Throttled, false);
            }
        }
        if 0 < per_address {
            let max = per_address;
            let holds = g.held.entry(who).or_insert(0);
            if max <= *holds {
                self.crowded.fetch_add(1, Ordering::Relaxed);
                return (Admit::Crowded, false);
            }
            *holds += 1;
        }
        (Admit::Allowed, 0 < per_address)
    }

    /// The admitted connection of `peer` is over.
    pub fn connection_closed(&self, peer: SocketAddr) {
        {
            let who = address_key(peer.ip());
            let mut g = self.gate.lock();
            if let Some(holds) = g.held.get_mut(&who) {
                *holds -= 1;
                if *holds == 0 {
                    g.held.remove(&who); // holds nothing: out of the map, so that it does not grow for ever
                }
            }
        }
    }

    /// At most this many connections at once; 0 - no limit. From now on.
    pub fn set_max_connections(&self, max: usize) {
        self.max_connections.store(max, Ordering::Relaxed);
    }

    pub fn max_connections(&self) -> usize {
        self.max_connections.load(Ordering::Relaxed)
    }

    /// At most `rate` connects of one address in `window`; 0 - no limit.
    pub fn set_accept_rate(&self, rate: usize, window: Duration) {
        self.accept_window_ms.store(window.as_millis() as i64, Ordering::Relaxed);
        self.accept_rate.store(rate, Ordering::Relaxed);
    }

    pub fn accept_rate(&self) -> (usize, Duration) {
        (self.accept_rate.load(Ordering::Relaxed), Duration::from_millis(self.accept_window_ms.load(Ordering::Relaxed) as u64))
    }

    /// At most this many connections of one address at once; 0 - no limit. The connections admitted
    /// while it was off are not counted.
    pub fn set_max_per_address(&self, max: usize) {
        self.max_per_address.store(max, Ordering::Relaxed);
    }

    pub fn max_per_address(&self) -> usize {
        self.max_per_address.load(Ordering::Relaxed)
    }

    pub fn crowded(&self) -> u64 {
        self.crowded.load(Ordering::Relaxed)
    }
    pub fn throttled(&self) -> u64 {
        self.throttled.load(Ordering::Relaxed)
    }
    pub fn refused(&self) -> u64 {
        self.refused.load(Ordering::Relaxed)
    }
}

/// What a server asks of its admission: the slot the core keeps ( `TCP::Admits` ).
impl Admits for Admission {
    #[inline]
    fn admit(&self, peer: SocketAddr, live: usize) -> Option<bool> {
        let (a, counted) = self.admit_counted(peer, live);
        (a == Admit::Allowed).then_some(counted)
    }

    #[inline]
    fn closed(&self, peer: SocketAddr) {
        self.connection_closed(peer);
    }

    fn turned_away(&self) -> (u64, u64, u64) {
        (self.refused(), self.throttled(), self.crowded())
    }

    fn any(&self) -> &dyn std::any::Any {
        self
    }
}

// The limits of a server

impl Builder {
    /// The admission of the server: its limits change while the server runs
    /// ([`Server::admission`]). The limits below set it too.
    pub fn admission(mut self, admission: Arc<Admission>) -> Self {
        self.admission = Some(admission as Arc<dyn Admits>);
        self
    }

    /// The admission of the server, made unlimited by the first limit set.
    fn limits(&mut self) -> &Admission {
        self.admission.get_or_insert_with(|| Arc::new(Admission::unlimited()) as Arc<dyn Admits>).any().downcast_ref::<Admission>().expect("the admission of a server is an Admission")
    }

    pub fn max_connections(mut self, max: usize) -> Self {
        self.limits().set_max_connections(max);
        self
    }

    pub fn accept_rate(mut self, rate: usize, window: Duration) -> Self {
        self.limits().set_accept_rate(rate, window);
        self
    }

    pub fn max_per_address(mut self, max: usize) -> Self {
        self.limits().set_max_per_address(max);
        self
    }
}

impl Server {
    /// The admission of the server, its limits and counters, when it has one: a limit or an
    /// admission was set on its builder. `None` - every socket is admitted.
    pub fn admission(&self) -> Option<&Admission> {
        self.host.admission.as_deref().and_then(|a| a.any().downcast_ref())
    }
}

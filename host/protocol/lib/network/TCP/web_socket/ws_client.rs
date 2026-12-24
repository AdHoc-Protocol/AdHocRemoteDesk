// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! WebSocket clients with asynchronous TCP connection and HTTP upgrade.
//!
//! [`Client`] reuses a single connection slot. Standalone [`connect`] helpers use the engine's
//! client slots. The result is delivered once a successful upgrade response arrives.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use super::super::super::socket_options::SocketOptions;
use super::super::super::engine::Engine;
use crate::lib::adhoc::{BytesDst, BytesSrc};
use super::super::external_connection::ExternalConnection;
use super::{Codec, WebSocket};
use super::super::client::{Core, Hear, Met, Upgrade};
use super::super::ConnectionFactory;

/// What a WebSocket client hears of its connect: the connection once the server's 101 came and
/// checked out, or what went wrong.
pub type OnConnected = Box<dyn FnOnce(std::io::Result<WebSocket>) + Send>;

/// Parses a `ws://[user@]host[:port][/path][?query][#fragment]` URL into a dial address, HTTP Host
/// header, and request target. User information and fragments are excluded. An omitted or empty
/// port defaults to 80, of `wss://` to 443. IPv6 hosts retain brackets in the Host header.
fn parse(url: &str) -> std::io::Result<(String, u16, String, String)> {
    let bad = || std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("not a ws:// URL: {url}"));
    let (rest, standard) = if url.len() >= 5 && url[..5].eq_ignore_ascii_case("ws://") {
        (&url[5..], 80u16)
    } else if is_wss(url) {
        (&url[6..], 443u16)
    } else {
        return Err(bad());
    };
    let rest = rest.split_once('#').map_or(rest, |(r, _)| r);
    let (authority, target) = match rest.find(['/', '?']) {
        Some(i) if rest.as_bytes()[i] == b'/' => (&rest[..i], rest[i..].to_string()),
        Some(i) => (&rest[..i], format!("/{}", &rest[i..])),
        None => (rest, "/".to_string()),
    };
    let authority = authority.rsplit_once('@').map_or(authority, |(_, a)| a);
    let port_of = |p: &str| if p.is_empty() { Ok(standard) } else { p.parse::<u16>().map_err(|_| bad()) };
    let v6 = authority.starts_with('[');
    let (host, port) = if let Some(h) = authority.strip_prefix('[') {
        let end = h.find(']').ok_or_else(bad)?;
        let port = h[end + 1..].strip_prefix(':').map(port_of).transpose()?.unwrap_or(standard);
        (h[..end].to_string(), port)
    } else {
        match authority.rsplit_once(':') {
            Some((h, p)) => (h.to_string(), port_of(p)?),
            None => (authority.to_string(), standard),
        }
    };
    if host.is_empty() {
        return Err(bad());
    }
    // Include a nondefault port and retain IPv6 brackets in the Host header.
    let name = if v6 { format!("[{host}]") } else { host.clone() };
    let header = if port == standard { name } else { format!("{name}:{port}") };
    Ok((host, port, header, target))
}

#[inline]
fn is_wss(url: &str) -> bool {
    url.len() >= 6 && url[..6].eq_ignore_ascii_case("wss://")
}

/// The chain of a connection to `url` that has no other: TLS for a `wss://` one.
fn wss_chain(url: &str) -> std::io::Result<Option<Arc<dyn crate::lib::network::TCP::external_connection::Layers>>> {
    if !is_wss(url) {
        return Ok(None);
    }
    let (host, ..) = parse(url)?;
    Ok(Some(Arc::new(crate::lib::chain::link::https(crate::lib::chain::Chain::default(), &host))))
}

/// The next connects of the client `core`: of TLS for this name ( `chain::link::https` ), with what was chosen so far inside.
fn add_tls(core: &Core, name: &str) {
    let mut chain = core.chain.lock();
    let inside = chain.as_deref().map(|c| crate::lib::chain::Chain::of(c).clone()).unwrap_or_default();
    *chain = Some(Arc::new(crate::lib::chain::link::https(inside, name)));
}

/// The next connects of the client `core`: with no TLS, what was chosen so far inside.
pub(crate) fn drop_tls(core: &Core) {
    let mut chain = core.chain.lock();
    let inside = chain.as_deref().map(crate::lib::chain::Chain::of).filter(|c| c.has_tls_for(false)).map(|c| c.clone().without_tls());
    if let Some(c) = inside {
        *chain = Some(Arc::new(c));
    }
}

/// Connects to `url` on the engine of the process, with the protocol layer `seat` gives seated on
/// the connection's state first, in a slot of the clients of the engine, and upgrades.
/// `on_connected` hears on the thread of the connection's loop once the server's 101 came and
/// checked out - `WEBSOCKET_THIS_CONNECT` has been heard by then -, or what went wrong: `TimedOut`
/// when `timeout` ran out first. A bad URL, or a host with no address, it hears at once, on this
/// thread.
pub fn connect(
    url: &str,
    timeout: Option<Duration>,
    seat: impl FnOnce(&Arc<ExternalConnection>) -> (Box<dyn BytesDst>, Box<dyn BytesSrc>) + Send + 'static,
    on_connected: impl FnOnce(std::io::Result<WebSocket>) + Send + 'static,
) {
    connect_with(url, timeout, &Engine::shared(), true, seat, on_connected)
}

/// As [`connect`](connect), on `engine`; `masking` off sends the payload unmasked (a zero key) -
/// for a server reached without intermediaries.
pub fn connect_with(
    url: &str,
    timeout: Option<Duration>,
    engine: &Arc<Engine>,
    masking: bool,
    seat: impl FnOnce(&Arc<ExternalConnection>) -> (Box<dyn BytesDst>, Box<dyn BytesSrc>) + Send + 'static,
    on_connected: impl FnOnce(std::io::Result<WebSocket>) + Send + 'static,
) {
    connect_with_options(url, timeout, engine, masking, SocketOptions::default(), seat, on_connected)
}

/// As [`connect_with`](connect_with), with `opts` for the socket.
pub fn connect_with_options(
    url: &str,
    timeout: Option<Duration>,
    engine: &Arc<Engine>,
    masking: bool,
    opts: SocketOptions,
    seat: impl FnOnce(&Arc<ExternalConnection>) -> (Box<dyn BytesDst>, Box<dyn BytesSrc>) + Send + 'static,
    on_connected: impl FnOnce(std::io::Result<WebSocket>) + Send + 'static,
) {
    if let Err(e) = super::fits(engine, url) {
        return on_connected(Err(e));
    }
    let (addr, header, target, _) = match resolve(url) {
        Ok(a) => a,
        Err(e) => return on_connected(Err(e)),
    };
    let ws = Some(Codec::client(&header, &target, masking));
    let chain = match wss_chain(url) {
        Ok(c) => c,
        Err(e) => return on_connected(Err(e)),
    };
    crate::lib::network::sockets::on(); // the socket of the dial: on the base provider of Windows
    super::super::dial(engine, addr, timeout, ws, opts, super::super::SlotOf::Clients, false, super::super::SeatBy::Fn(Box::new(move |s| {
        s.set_chain(chain); // the slot may have had another connection
        Some(seat(s))
    })), super::super::Report::of(Box::new(move |r: std::io::Result<Arc<ExternalConnection>>| {
        on_connected(r.map(|state| WebSocket { state }))
    })), None, None);
}

/// Continues the parked session of the WebSocket client connection `state` on a new socket to
/// `url`, upgraded anew: its protocol layer, in the Noise it declares, its journal and its receive
/// position go on on the new connection, which takes the identity of the session; once the 101 came
/// the peer is asked to go on from where the receiver of the session is. A failed attempt parks the
/// session again.
pub fn reconnect(
    state: &Arc<ExternalConnection>,
    url: &str,
    timeout: Option<Duration>,
    engine: &Arc<Engine>,
    masking: bool,
    on_connected: impl FnOnce(std::io::Result<WebSocket>) + Send + 'static,
) {
    let (addr, header, target, _) = match resolve(url) {
        Ok(a) => a,
        Err(e) => return on_connected(Err(e)),
    };
    let ws = Some(Codec::client(&header, &target, masking));
    crate::lib::network::sockets::on();
    super::super::redial(state, engine, addr, timeout, ws, SocketOptions::default(), super::super::Report::of(Box::new(move |r: std::io::Result<Arc<ExternalConnection>>| {
        on_connected(r.map(|state| WebSocket { state }))
    })), None);
}

/// A WebSocket client of one connection: as [`super::super::Client`], every socket upgraded first.
pub struct Client {
    pub(crate) core: Arc<Core>,
    pub(crate) masking: std::sync::atomic::AtomicBool,
}

impl Client {
    /// A client on an engine of its own, of one loop. `seat` gives the protocol layer, seated on
    /// the connection before every connect.
    pub fn new(name: &str, buffer_size: usize, seat: ConnectionFactory) -> Self {
        Self::with_engine(name, &Engine::new(name, 1, buffer_size), seat)
    }

    /// As [`new`](Self::new), on `engine`: the threads the connection runs on, possibly shared with
    /// other hosts. Panics when the buffers of `engine` are less than [`super::MIN_BUFFER`].
    pub fn with_engine(name: &str, engine: &Arc<Engine>, seat: ConnectionFactory) -> Self {
        super::fits(engine, name).unwrap();
        Self { core: Core::new(name, engine, seat), masking: std::sync::atomic::AtomicBool::new(true) }
    }

    /// How long a read after our own FIN waits for the peer's, in milliseconds.
    pub fn linger_timeout(&self) -> i64 {
        self.core.pool.linger_timeout()
    }

    /// Sets it for the sessions that start from now on.
    pub fn set_linger_timeout(&self, ms: i64) {
        self.core.pool.set_linger_timeout(ms);
    }

    /// Connects to `server` and upgrades, naming no target: the root of whoever answers there, its
    /// address the `Host`. As [`connect`](Self::connect) otherwise.
    pub fn connect_addr(
        &self,
        server: SocketAddr,
        timeout: Option<Duration>,
        on_connected: impl FnOnce(std::io::Result<WebSocket>) + Send + 'static,
    ) -> std::io::Result<()> {
        self.addr(server, timeout, false, once(on_connected))
    }

    /// As [`connect_addr`](Self::connect_addr), `on_connect` hearing every connect - see [`connect_every`](Self::connect_every).
    pub fn connect_addr_every(
        &self,
        server: SocketAddr,
        timeout: Option<Duration>,
        on_connect: impl Fn(std::io::Result<WebSocket>, Met) -> bool + Send + Sync + 'static,
    ) -> std::io::Result<()> {
        self.addr(server, timeout, false, every(on_connect))
    }

    /// `bare` - `server` is the port of meeting at a relay of a server that waits there with no token.
    pub(crate) fn addr(&self, server: SocketAddr, timeout: Option<Duration>, bare: bool, hear: Hear) -> std::io::Result<()> {
        let header = match server.ip() {
            std::net::IpAddr::V6(a) => format!("[{a}]"),
            a => a.to_string(),
        };
        drop_tls(&self.core);
        self.core.set_way(None, bare);
        let upgrade = Arc::new(Upgrade { header, target: "/".to_string(), masking: self.masking.load(std::sync::atomic::Ordering::Relaxed), name: None, frames: super::client_frames, addresses });
        self.core.connect(server, timeout, Some(upgrade), hear)
    }

    /// Stops at once: the connection is torn down where it stands, and the engine's threads end -
    /// unless it is the engine of the process.
    pub fn shutdown(&self) {
        self.core.give_up();
        super::super::stop(&self.core.pool, &self.core.engine, Duration::ZERO);
    }

    /// Stops, giving the session `grace` to finish what it was saying: asked to close the polite
    /// way, torn down when `grace` runs out, then the engine's threads end. `true` - the session
    /// ended on its own.
    pub fn shutdown_graceful(&self, grace: Duration) -> bool {
        self.core.give_up();
        super::super::stop(&self.core.pool, &self.core.engine, grace)
    }

    /// The dials of the client's own since a socket last served - its peer said something: the step
    /// of the backoff ([`Redial`](super::super::client::Redial)).
    pub fn redials(&self) -> u32 {
        self.core.redials()
    }

    /// Drops the socket and dials the server again at once, on the way of the last connect - directly first: the doors of a server
    /// at relays are all tried directly again ( [`relay::forget`](super::super::relay::forget) ). A session that parks on a loss goes
    /// on on the new socket, nothing lost; any other ends, and a new one starts. Its connect is heard by the handler that hears every
    /// connect ( [`connect_every`](Self::connect_every) and its kin ). From any thread, at any time - or by that handler returning
    /// `true`. `false` - not connected, or the connect is still under way: nothing to dial again.
    pub fn dial_again(&self) -> bool {
        self.core.dial_again()
    }

    /// Its failures - of its connection, of the connects - go to `on_failure`; the engine's handler
    /// when none. Before the first connect.
    pub fn on_failure(self, on_failure: crate::lib::network::failure::OnFailure) -> Self {
        Self { core: self.core.with_failure(on_failure), ..self }
    }

    /// The engine its connection runs on.
    pub fn engine(&self) -> &Arc<Engine> {
        &self.core.engine
    }

    /// The options of the socket of the next connect.
    pub fn set_options(&self, opts: SocketOptions) {
        *self.core.opts.lock() = opts;
    }

    /// Off: the payload of the next connects goes unmasked (a zero key) - for a server reached
    /// without intermediaries.
    pub fn set_masking(&self, on: bool) {
        self.masking.store(on, std::sync::atomic::Ordering::Relaxed);
    }

    /// Connects to `url` and upgrades, `timeout` - 5 s when none. `on_connected` hears on the
    /// thread of the connection's loop once the server's 101 came and checked out, or what went
    /// wrong. A parked session goes on on the new socket. `Err`: a bad URL, a host with no address,
    /// or connected already.
    pub fn connect(
        &self,
        url: &str,
        timeout: Option<Duration>,
        on_connected: impl FnOnce(std::io::Result<WebSocket>) + Send + 'static,
    ) -> std::io::Result<()> {
        self.url(url, timeout, once(on_connected))
    }

    /// As [`connect`](Self::connect), and `on_connect` hears every connect of the client, not the first alone: each dial of its own
    /// after a loss, each [`dial_again`](Self::dial_again). With the connection it hears how the connect met ( [`Met`] ) and returns
    /// whether to drop this socket and dial again at once, directly first ( [`dial_again`](Self::dial_again) ). A failure it hears
    /// only of this connect; the client's own dials that fail go to the failure handler, and it dials on. Returned `true` while met
    /// through the relay again and again, the dials go on: the handler decides when it has enough - by a count of its own, or by the
    /// time.
    pub fn connect_every(
        &self,
        url: &str,
        timeout: Option<Duration>,
        on_connect: impl Fn(std::io::Result<WebSocket>, Met) -> bool + Send + Sync + 'static,
    ) -> std::io::Result<()> {
        self.url(url, timeout, every(on_connect))
    }

    pub(crate) fn url(&self, url: &str, timeout: Option<Duration>, hear: Hear) -> std::io::Result<()> {
        let (addr, header, target, name) = resolve(url)?;
        if is_wss(url) {
            let (host, ..) = parse(url)?;
            add_tls(&self.core, &host); // TLS under what was chosen for inside it
        } else {
            drop_tls(&self.core);
        }
        self.core.set_way(None, false);
        let upgrade = Arc::new(Upgrade { header, target, masking: self.masking.load(std::sync::atomic::Ordering::Relaxed), name, frames: super::client_frames, addresses });
        self.core.connect(addr, timeout, Some(upgrade), hear)
    }

    /// As [`connect`](Self::connect), with a chain chosen - TLS: `wss://` puts it under the
    /// WebSocket. It holds for the connects after it, a parked session going on included, until
    /// another is given. The Noise inside the frames is of the protocol layer (`[Noise]` of its
    /// description).
    pub fn connect_chain(
        &self,
        chain: crate::lib::chain::Chain,
        url: &str,
        timeout: Option<Duration>,
        on_connected: impl FnOnce(std::io::Result<WebSocket>) + Send + 'static,
    ) -> std::io::Result<()> {
        self.core.set_chain(super::super::external_connection::Through::layered(chain));
        self.connect(url, timeout, on_connected)
    }

    /// A connect is under way.
    #[inline]
    pub fn is_connecting(&self) -> bool {
        self.core.is_connecting()
    }

    /// A session runs on the connection.
    #[inline]
    pub fn is_connected(&self) -> bool {
        self.core.is_connected()
    }

    /// The connection of the client: there once a connect has taken its slot.
    pub fn connection(&self) -> Option<Arc<ExternalConnection>> {
        self.core.connection()
    }

    /// Closes the connection abruptly.
    pub fn disconnect(&self) {
        self.core.disconnect(false)
    }

    /// Closes the connection gracefully: the CLOSE frame after what is queued.
    pub fn disconnect_gracefully(&self) {
        self.core.disconnect(true)
    }
}

/// The handler of the first connect alone, as the core hears it.
pub(crate) fn once(on_connected: impl FnOnce(std::io::Result<WebSocket>) + Send + 'static) -> Hear {
    Hear::Once(Box::new(move |r: std::io::Result<Arc<ExternalConnection>>| on_connected(r.map(|state| WebSocket { state }))))
}

/// The handler of every connect, as the core hears it.
pub(crate) fn every(on_connect: impl Fn(std::io::Result<WebSocket>, Met) -> bool + Send + Sync + 'static) -> Hear {
    Hear::Every(Arc::new(move |r: std::io::Result<Arc<ExternalConnection>>, met| on_connect(r.map(|state| WebSocket { state }), met)))
}

impl std::fmt::Display for Client {
    /// Formats the client name and URL from the latest connection attempt.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.core, f)
    }
}

/// The address `url` names, its `Host` header, its request target, and the host and port a client
/// resolves anew before every dial of its own - `None`: the URL names an address.
fn resolve(url: &str) -> std::io::Result<(SocketAddr, String, String, Option<(String, u16)>)> {
    let (host, port, header, target) = parse(url)?;
    let addr = addresses(&host, port)?[0];
    let name = host.parse::<std::net::IpAddr>().is_err().then_some((host, port));
    Ok((addr, header, target, name))
}


pub(crate) use super::super::super::names::addresses;

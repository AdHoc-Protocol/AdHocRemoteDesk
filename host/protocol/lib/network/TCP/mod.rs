// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! TCP clients and servers driven by [`Engine`] I/O loops.
//!
//! A server accepts on one loop and distributes sockets among its engine's loops. Each connection
//! retains its assigned loop. The connection factory attaches a [`BytesDst`] / [`BytesSrc`] pair to
//! an [`ExternalConnection`] before I/O starts.
//!
//! Construction starts accepting connections. Client connection results are delivered on the
//! assigned loop thread; no separate async runtime is required.

pub mod client;
pub mod external_connection;
#[path = "tcp_pool.rs"]
pub mod pool;
#[cfg(feature = "relay")]
pub mod relay;
pub mod server;
#[cfg(feature = "web_socket")]
pub mod web_socket;

pub use client::{Client, Met, OnEveryConnect, Redial};
pub use external_connection::ExternalConnection;
pub use pool::Pool;
pub use server::Server;

use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use self::external_connection::ConnId;
use super::socket_options::SocketOptions;
use super::engine::{self, Accept, Engine, Listening, Loop};
use self::external_connection::{Bans, Event, Layers, Owner, Through};
use crate::lib::adhoc::{BytesDst, BytesSrc};
use super::engine::Frames;

/// Seats the protocol layer on a new connection: its sink, its source. The connection wakes its
/// transmit through [`ExternalConnection::wake_transmit`].
pub type ConnectionFactory = Arc<dyn Fn(&Arc<ExternalConnection>) -> (Box<dyn BytesDst>, Box<dyn BytesSrc>) + Send + Sync>;

/// Chooses the chain of an incoming connection by where it comes from: TLS is decided on every
/// connection ( `chain`: `server::Builder::choose_chain` ).
pub(crate) type Choose = Arc<dyn Fn(SocketAddr) -> Option<Arc<dyn Layers>> + Send + Sync>;

/// What a server asks of its admission ( `admission::Admission`, set by the limits of its builder ):
/// the core keeps only this slot, a server with none admits every socket.
pub(crate) trait Admits: Send + Sync {
    /// The fate of a socket accepted while the host has `live` connections: `None` - turned away;
    /// `Some(counted)` - taken in, `counted` - its address is given back with [`closed`](Self::closed).
    fn admit(&self, peer: SocketAddr, live: usize) -> Option<bool>;
    /// The counted connection of `peer` is over.
    fn closed(&self, peer: SocketAddr);
    /// The sockets turned away, lifetime: at `max_connections`, at `accept_rate`, at
    /// `max_per_address`.
    fn turned_away(&self) -> (u64, u64, u64);
    /// The admission itself.
    fn any(&self) -> &dyn std::any::Any;
}

/// What a client hears of its connect, on the thread of the connection's loop: the state once the
/// session started, or what went wrong.
pub type OnConnected = Box<dyn FnOnce(std::io::Result<Arc<ExternalConnection>>) + Send>;

/// The lifecycle events of the connections of a host.
pub type EventCallback = Arc<dyn Fn(ConnId, Event) + Send + Sync>;

// The listening host, shared by the TCP and the WebSocket server

/// The frames the connections of a server go in ( `web_socket`: `server::Builder::web_socket` ).
pub(crate) struct Framing {
    /// The engine has what the frames need: its buffers.
    pub(crate) fits: fn(&Engine, &str) -> std::io::Result<()>,
    /// The frames of a connection the host accepted.
    pub(crate) make: fn(&Host) -> Frames,
}

/// The files a WebSocket port answers a request that is no upgrade with ( `web_socket::Pages` ): one setting of the host,
/// shared with its connections - a request reads it as it arrives, so it may be set while the port listens.
#[cfg(feature = "web_socket")]
pub(crate) type PagesSetting = Arc<crate::lib::adhoc::sys::arc_swap::ArcSwapOption<web_socket::Pages>>;
/// No WebSocket in the build: no pages.
#[cfg(not(feature = "web_socket"))]
pub(crate) type PagesSetting = ();

/// What a listening server gives every socket accepted for it.
pub(crate) struct Host {
    pub name: String,
    pub ws: Option<&'static Framing>,
    /// Where the failures of the host and of its connections go.
    pub on_failure: crate::lib::network::failure::OnFailure,
    pub on_connect: ConnectionFactory,
    pub on_event: Option<EventCallback>,
    /// What its connections go through: TLS ( `chain::Chain` ); the Noise inside it is of the protocol layer seated.
    pub chain: Option<Arc<dyn Layers>>,
    /// Chooses the chain of every incoming connection by where it comes from, in place of `chain`.
    /// `None` it gives: the socket is used as it is.
    pub choose_chain: Option<Choose>,
    /// The slots of its connections: the free ones, the live ones, the parked sessions.
    pub pool: Arc<Pool>,
    /// Who is taken in ( `admission` ); `None` - every socket.
    pub admission: Option<Arc<dyn Admits>>,
    pub socket_opts: SocketOptions,
    /// How long the listener stays deaf after accept failed.
    pub accept_retry: Duration,
    /// How long an accepted connection may take over its handshakes, in milliseconds; non-positive:
    /// no limit.
    pub handshake_timeout_ms: i64,
    /// The router is asked to ban the peer of a connection the listeners of the host accepted: by
    /// the program, and by the runtime for a peer that does not speak the protocol of the port;
    /// `None` - no ban ( `ban` ).
    pub ban: Option<Arc<dyn Bans>>,
    /// The page of a browser application, answered at a WebSocket port to a request that is no upgrade
    /// ( `web_socket::Pages` ); empty - such a request is a peer that does not speak the protocol of the port.
    pub pages: PagesSetting,
}

impl Accept for Host {
    #[inline]
    fn admit(&self, peer: SocketAddr) -> Option<bool> {
        match &self.admission {
            None => Some(false),
            Some(a) => a.admit(peer, self.pool.connections_live()),
        }
    }

    /// On the loop the connection will live on: a state, the protocol layer seated on it, and both
    /// directions start. A WebSocket's session starts with the upgrade, not with the socket: its
    /// connect event comes then.
    fn failure(&self, e: &(dyn std::error::Error + 'static)) {
        (self.on_failure)(&self.name, e);
    }

    fn accept_retry(&self) -> Duration {
        self.accept_retry
    }

    fn accepted(self: Arc<Self>, lp: &Loop, stream: mio::net::TcpStream, peer: SocketAddr, counted: bool) {
        self.take_in(lp, stream, peer, counted, true)
    }
}

impl Host {
    /// The counted connection of `peer` is over: its address goes back to the admission.
    #[inline]
    fn give_back(&self, peer: SocketAddr) {
        if let Some(a) = &self.admission {
            a.closed(peer);
        }
    }

    /// A socket of the host on its loop, admitted: `listened` - a listener of the host accepted it;
    /// false - it was handed over ([`Server::adopt`]), dialed by someone: no ban is asked of its
    /// peer.
    pub(crate) fn take_in(self: Arc<Self>, lp: &Loop, stream: mio::net::TcpStream, peer: SocketAddr, counted: bool, listened: bool) {
        let state = self.pool.allocate(lp.number); // the slot lives on the loop the socket was handed to
        self.socket_opts.apply_mio(&stream, |e| state.failure(e));
        if let Some(ev) = &self.on_event {
            state.set_event_sink(ev.clone());
        }
        state.set_addresses(stream.local_addr().ok(), Some(peer)); // the region of the keys sees where the connection is
        if let Some(ban) = &self.ban {
            state.set_ban(if listened { state.local().map(|own| (ban.clone(), own, peer)) } else { None }); // what `ban` of the connection names it by
        }
        let seated = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (sink, source) = (self.on_connect)(&state);
            noised(&state, false, sink, source) // the Noise the protocol layer declares: this end answers
        }));
        let (sink, source) = match seated {
            Ok(Some(s)) => s,
            Ok(None) => {
                state.failure(&refused()); // the protocol layer has no keys for it
                if counted {
                    self.give_back(peer);
                }
                state.abandon();
                return;
            }
            Err(why) => {
                state.failure(&crate::lib::network::failure::panicked(&*why)); // the connection is refused: no protocol layer for it
                if counted {
                    self.give_back(peer);
                }
                state.abandon();
                return; // the socket closes with the stream dropped here
            }
        };
        let chain = match &self.choose_chain {
            Some(choose) => match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| choose(peer))) {
                Ok(c) => c,
                Err(why) => {
                    state.failure(&crate::lib::network::failure::panicked(&*why));
                    if counted {
                        self.give_back(peer);
                    }
                    state.abandon();
                    return;
                }
            },
            None => self.chain.clone(),
        };
        state.set_chain(chain);
        unsafe {
            match engine::adopt(lp, stream, state.clone(), sink, source, self.ws.map(|f| (f.make)(&self))) {
                Ok(p) => {
                    if counted {
                        // its address is given back when the slot goes back to the pool
                        let me = self.clone();
                        (*p).on_gone = Some(Box::new(move || me.give_back(peer)));
                    }
                    engine::limit_handshake(p, self.handshake_timeout_ms);
                    // the session can be used: its addresses are known, and a handler that aborts
                    // it here closes the slot the way any close does
                    engine::guarded(p, || {
                        state.fire(Event::REMOTE_CONNECT); // a WebSocket too: the socket is there, its actors start; the 101 says WEBSOCKET_REMOTE_CONNECT
                        if engine::active(p) {
                            engine::start(p);
                        }
                    });
                }
                Err(_) => {
                    state.disconnect(Event::THIS_CLOSE_ABRUPTLY);
                    if counted {
                        self.give_back(peer);
                    }
                }
            }
        }
    }
}

/// What a dial seats on the slot it connects, on the slot's loop: the sink and the source of the
/// protocol layer the transport drives - `None`, there is none to seat.
pub(crate) type Seat = Box<dyn FnOnce(&Arc<ExternalConnection>) -> Option<(Box<dyn BytesDst>, Box<dyn BytesSrc>)> + Send>;

/// Who seats the protocol layer on the slot of a connect: a client of its own, the layer a parked
/// session had (its seat hook), or a closure of the caller. No closure of ours per connect.
pub(crate) enum SeatBy {
    Fn(Seat),
    /// A client of its own ( `client::Core` ).
    Owner(Arc<dyn Owner>),
    Hook,
}

impl SeatBy {
    fn seat(self, s: &Arc<ExternalConnection>) -> Option<(Box<dyn BytesDst>, Box<dyn BytesSrc>)> {
        match self {
            SeatBy::Fn(f) => f(s),
            SeatBy::Owner(c) => c.seat_on(s),
            SeatBy::Hook => s.seat_on(s),
        }
    }
}

/// What the protocol layer just seated on `state` declared of Noise ([`ExternalConnection::secure`]), applied around its sink and
/// source: nothing declared - they stay as they are; a refusal - `None`; a chain - its Noise stream, `initiator` writing the first
/// message, the connection's own ([`ExternalConnection::noise`]).
pub(crate) fn noised(state: &Arc<ExternalConnection>, initiator: bool, sink: Box<dyn BytesDst>, source: Box<dyn BytesSrc>) -> Option<(Box<dyn BytesDst>, Box<dyn BytesSrc>)> {
    match state.take_secured() {
        None => Some((sink, source)),
        Some(None) => None,
        Some(Some(c)) if !c.noised() => Some((sink, source)),
        Some(Some(c)) => Some(noise(state, &*c, initiator, sink, source)),
    }
}

/// The Noise stream of `chain` around the sink and the source of the protocol layer on `state`.
pub(crate) fn noise(state: &Arc<ExternalConnection>, chain: &dyn Layers, initiator: bool, sink: Box<dyn BytesDst>, source: Box<dyn BytesSrc>) -> (Box<dyn BytesDst>, Box<dyn BytesSrc>) {
    let st = Arc::downgrade(state); // weak: the connection holds its Noise stream, the stream this hook
    let (sink, source, h) = chain.wrap(initiator, sink, source, Box::new(move || if let Some(st) = st.upgrade() { st.wake_transmit_deferred() }), Arc::downgrade(state)); // torn down, the records opened after go nowhere
    state.set_noise(h);
    (sink, source)
}

/// The protocol layer seated has no keys for the connection ([`ExternalConnection::secure`] with `None`).
pub(crate) fn refused() -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::PermissionDenied, "The protocol layer refused the connection: [Noise] of its description has no keys for it.")
}

/// Who hears how a connect went - a client of its own, or a closure of the caller -, and, for a
/// reconnect, whether its session goes on and under which identity it parked.
pub(crate) struct Report {
    to: ReportTo,
    redial: Option<(bool, u64)>,
}

enum ReportTo {
    Fn(OnConnected),
    /// A client of its own ( `client::Core` ).
    Owner(Arc<dyn Owner>),
}

impl Report {
    pub(crate) fn of(f: OnConnected) -> Self {
        Self { to: ReportTo::Fn(f), redial: None }
    }

    pub(crate) fn owner(c: Arc<dyn Owner>) -> Self {
        Self { to: ReportTo::Owner(c), redial: None }
    }

    /// An identity kept across sockets: the session goes on before the connect event is heard, as on every host - what
    /// the connect handlers send ( a login ) goes out on this socket, and the actors of a session that goes on keep their
    /// states. Once: [`Report::call`] does not resume again.
    pub(crate) fn resume_before_connect(&mut self, s: &Arc<ExternalConnection>) {
        if let Some((resume, before)) = self.redial.as_mut() {
            if *resume && s.session() == *before {
                s.resume();
            }
            *resume = false;
        }
    }

    /// Once: the connection whose session started, or what went wrong.
    pub(crate) fn call(self, r: std::io::Result<Arc<ExternalConnection>>) {
        if let (Ok(s), Some((resume, before))) = (&r, self.redial) {
            s.redialed();
            if resume && s.session() == before {
                s.resume(); // a connect that heard no connect event first
            }
        }
        match self.to {
            ReportTo::Fn(f) => f(r),
            ReportTo::Owner(c) => c.connected(r),
        }
    }
}

/// A connect the connection carries to its loop ([`ExternalConnection::dial`], served at
/// `engine::CONNECT`): no closure for it.
pub(crate) enum Pending {
    /// A client's connect, after the teardown it came behind ( `client::Core` ).
    Start(Arc<dyn Owner>),
    Dial(Dial),
    /// A reconnect of a parked session, after the teardown it came behind.
    Again { engine: Arc<Engine>, addr: SocketAddr, timeout: Option<Duration>, ws: Option<Frames>, opts: SocketOptions, report: Report, pre: Option<std::net::TcpStream> },
}

/// What a connect does on its loop ([`dial`]).
pub(crate) struct Dial {
    engine: Arc<Engine>,
    addr: SocketAddr,
    until: Option<i64>,
    ws: Option<Frames>,
    opts: SocketOptions,
    from: SlotOf,
    resume: bool,
    seat: SeatBy,
    report: Report,
    /// Connected already - the client of a server at a relay met it ( [`super::relay::dial`] ): no connect of its own.
    pre: Option<std::net::TcpStream>,
}

/// On the loop: what the connection carried.
pub(crate) fn pending(lp: &Loop, ext: &Arc<ExternalConnection>, p: Pending) {
    match p {
        Pending::Start(c) => c.start(),
        Pending::Dial(d) => dial_on(lp, d),
        Pending::Again { engine, addr, timeout, ws, opts, report, pre } => redial(ext, &engine, addr, timeout, ws, opts, report, pre),
    }
}

/// Where the slot of a dial comes from.
pub(crate) enum SlotOf {
    /// A slot of the clients of the engine, on the loop the engine picks.
    Clients,
    /// The slot of a client of its own, on its loop `home`: the one slot its pool has, taken off
    /// its free list again for every connect.
    Pool(Arc<Pool>, u8),
    /// The slot a session is parked on, on its own loop: a reconnect.
    Parked(Arc<ExternalConnection>),
}

/// Dials `addr` on a loop of `engine`, in the slot of the connection itself - the slot `from` names
/// -, the protocol layer `seat` gives seated on it first, then the socket connects there.
/// `on_connected` hears on that loop's thread: the state once the session has started - at once for
/// raw TCP, with the server's 101 for a WebSocket (`ws`) -, or what went wrong; `TimedOut` when
/// `timeout` ran out first (the loop times it as a wait of the slot). A reconnect that fails leaves
/// the session parked, for what is left of its wait - when `resume`: the session goes on; otherwise
/// the slot starts a session anew with the protocol layer it has. A connection that exists already
/// (`carrier`) carries the connect to its loop itself - no allocation for it -; otherwise it is a
/// task of the loop.
#[allow(clippy::too_many_arguments)]
pub(crate) fn dial(
    engine: &Arc<Engine>,
    addr: SocketAddr,
    timeout: Option<Duration>,
    ws: Option<Frames>,
    opts: SocketOptions,
    from: SlotOf,
    resume: bool,
    seat: SeatBy,
    report: Report,
    carrier: Option<&Arc<ExternalConnection>>,
    pre: Option<std::net::TcpStream>,
) {
    let until = timeout.map(Loop::deadline_of);
    let lp = match &from {
        SlotOf::Parked(s) => engine.loops[s.home as usize - 1].clone(),
        SlotOf::Pool(_, home) => engine.loops[*home as usize - 1].clone(),
        SlotOf::Clients => engine.pick().clone(),
    };
    let d = Dial { engine: engine.clone(), addr, until, ws, opts, from, resume, seat, report, pre };
    match carrier {
        Some(c) => {
            *c.dial.lock() = Some(Pending::Dial(d));
            c.request(&lp, engine::CONNECT);
        }
        None => lp.submit_fn(Box::new(move |lp: &Loop| dial_on(lp, d))),
    }
}

/// The connect, on its loop: the slot, the protocol layer seated on it, the socket connecting
/// there.
fn dial_on(lp: &Loop, d: Dial) {
    let Dial { engine: eng, addr, until, ws, opts, from, resume, seat, report, pre } = d;
    {
        let st = match from {
            SlotOf::Parked(s) => {
                s.redialing.store(resume, std::sync::atomic::Ordering::Release); // a close before the session starts parks it again
                let _ = s.activate();
                s
            }
            SlotOf::Pool(pool, _) => {
                let s = pool.allocate(lp.number);
                s.set_on_failure(eng.on_failure()); // once: the slot keeps the one it was first given
                s
            }
            SlotOf::Clients => eng.client_state(lp),
        };
        st.dialing.store(true, std::sync::atomic::Ordering::Release); // a slot that dials: its side names itself first
        st.forget_noise(); // the Noise of this socket is what the protocol layer seated now declares
        st.set_addresses(None, Some(addr)); // the region of the keys sees where it calls: the socket is not there yet
        // the factory is code of the application: its panic fails this connect - whoever waits for it hears it
        let seated = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| seat.seat(&st).map(|(sink, source)| noised(&st, true, sink, source)))) {
            Ok(seated) => seated,
            Err(why) => {
                let e = super::failure::panicked(&*why);
                st.failure(&e);
                st.disconnect(Event::THIS_CLOSE_ABRUPTLY);
                return report.call(Err(e));
            }
        };
        let Some(seated) = seated else {
            let e = std::io::Error::other("the session has no protocol layer to go on with");
            st.failure(&e);
            st.disconnect(Event::THIS_CLOSE_ABRUPTLY);
            return report.call(Err(e));
        };
        let Some((sink, source)) = seated else {
            let e = refused();
            st.failure(&e);
            st.disconnect(Event::THIS_CLOSE_ABRUPTLY);
            return report.call(Err(e));
        };
        let connected = |s: std::net::TcpStream| {
            s.set_nonblocking(true)?;
            let s = mio::net::TcpStream::from_std(s);
            opts.apply_mio(&s, |e| st.failure(e)); // the options of the client, as on a socket it connects itself
            Ok(s)
        };
        let stream = match pre.map_or_else(|| opts.connect_mio(addr, |e| st.failure(e)), connected) {
            Ok(s) => s,
            Err(e) => {
                st.failure(&e);
                st.disconnect(Event::THIS_CLOSE_ABRUPTLY);
                return report.call(Err(e));
            }
        };
        // the slot hears the connect and reports it: no closure of ours (`engine::connected`)
        unsafe { engine::connect(lp, stream, st, sink, source, ws, until, report) };
    }
}

/// Requests graceful shutdown of every live connection and waits up to `grace`. Aborts remaining
/// connections afterward and stops a host-owned engine. A shared process engine remains available
/// to other hosts. Returns `true` when all sessions ended within the grace period. A nonzero grace
/// period must not be used from an engine loop thread.
pub(crate) fn stop(pool: &Pool, engine: &Arc<Engine>, grace: Duration) -> bool {
    assert!(grace.is_zero() || !engine::on_a_loop(), "A graceful shutdown waits for the loops: not from a thread of one ( the handler of a connection ).");
    let each = |politely: bool| {
        pool.each(|c| {
            if c.is_open() {
                if politely {
                    c.close_gracefully();
                } else {
                    c.abort();
                }
            }
        })
    };
    let mut quiet = true;
    if !grace.is_zero() {
        each(true);
        quiet = false;
        let until = std::time::Instant::now() + grace;
        while std::time::Instant::now() < until {
            if pool.connections_live() == 0 {
                quiet = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(5)); // the caller waits for the sessions
        }
    }
    each(false);
    if !engine.is_shared() {
        engine.close();
    }
    quiet
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn redial(state: &Arc<ExternalConnection>, engine: &Arc<Engine>, addr: SocketAddr, timeout: Option<Duration>, ws: Option<Frames>, opts: SocketOptions, report: Report, pre: Option<std::net::TcpStream>) {
    use std::sync::atomic::Ordering::Acquire;
    // the teardown this reconnect came behind (called from a close handler), or the reaper that
    // took the session as it came: the reconnect waits for it on the slot's loop, as a connect
    // during any teardown - carried by the connection itself, served on a later pass
    let behind = |state: &Arc<ExternalConnection>, engine: &Arc<Engine>, ws: Option<Frames>, opts: SocketOptions, report: Report, pre: Option<std::net::TcpStream>| {
        *state.dial.lock() = Some(Pending::Again { engine: engine.clone(), addr, timeout, ws, opts, report, pre });
        state.request(&engine.loops[state.home as usize - 1], engine::CONNECT);
    };
    match state.conn_state.load(Acquire) {
        pool::CLEANING => return behind(state, engine, ws, opts, report, pre),
        pool::PARKED => {}
        // NotFound: the session is gone (the reaper took it) - a client starts anew on the free
        // slot
        _ => return report.call(Err(std::io::Error::new(std::io::ErrorKind::NotFound, "the connection holds no parked session"))),
    }
    let Some(host) = state.host() else {
        return report.call(Err(std::io::Error::other("the host of the connection is gone")));
    };
    let Some(parked) = host.parked(state.session()) else {
        return behind(state, engine, ws, opts, report, pre);
    };
    // the wait ran out while the peer was away: the stale session ends - its close is heard - and
    // the slot connects anew with the protocol layer it has
    let resume = now() < parked.resumable.load(Acquire);
    if !resume {
        parked.end_stale();
    }
    let before = parked.session(); // the identity the session parked with
    let report = Report { redial: Some((resume, before)), ..report };
    let carrier = parked.clone();
    dial(engine, addr, timeout, ws, opts, SlotOf::Parked(parked), resume, SeatBy::Hook, report, Some(&carrier), pre);
}

/// The clock of the deadlines of the sessions, in seconds ([`ExternalConnection::resumable`]).
#[inline]
fn now() -> i64 {
    external_connection::now_sec()
}

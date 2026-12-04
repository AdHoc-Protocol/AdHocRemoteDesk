// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! TCP connection builders and a reusable single-connection client host.
//!
//! [`Client`] retains one slot across sessions. Standalone [`connect`] helpers allocate a client
//! slot from the engine. Connection results arrive on the connection's I/O loop.

use super::*;

/// Connects to `addr` on the engine of the process, with the protocol layer `seat` gives seated on
/// the connection's state first, in a slot of the clients of the engine. `on_connected` hears on
/// the thread of the connection's loop: the state once the session started, or what went wrong -
/// `TimedOut` when `timeout` ran out first.
pub fn connect(
    addr: SocketAddr,
    timeout: Option<Duration>,
    seat: impl FnOnce(&Arc<ExternalConnection>) -> (Box<dyn BytesDst>, Box<dyn BytesSrc>) + Send + 'static,
    on_connected: impl FnOnce(std::io::Result<Arc<ExternalConnection>>) + Send + 'static,
) {
    connect_with(addr, timeout, &Engine::shared(), seat, on_connected)
}

/// As [`connect`](connect), on `engine`: its threads, the size of its buffers.
pub fn connect_with(
    addr: SocketAddr,
    timeout: Option<Duration>,
    engine: &Arc<Engine>,
    seat: impl FnOnce(&Arc<ExternalConnection>) -> (Box<dyn BytesDst>, Box<dyn BytesSrc>) + Send + 'static,
    on_connected: impl FnOnce(std::io::Result<Arc<ExternalConnection>>) + Send + 'static,
) {
    connect_with_options(addr, timeout, engine, SocketOptions::default(), seat, on_connected)
}

/// As [`connect_with`](connect_with), with `opts` for the socket.
pub fn connect_with_options(
    addr: SocketAddr,
    timeout: Option<Duration>,
    engine: &Arc<Engine>,
    opts: SocketOptions,
    seat: impl FnOnce(&Arc<ExternalConnection>) -> (Box<dyn BytesDst>, Box<dyn BytesSrc>) + Send + 'static,
    on_connected: impl FnOnce(std::io::Result<Arc<ExternalConnection>>) + Send + 'static,
) {
    crate::lib::network::sockets::on(); // the socket of the dial: on the base provider of Windows
    dial(
        engine,
        addr,
        timeout,
        None,
        opts,
        SlotOf::Clients,
        false,
        SeatBy::Fn(Box::new(move |s| Some(seat(s)))),
        Report::of(Box::new(on_connected)),
        None,
        None,
    );
}

/// Continues the parked session of the client connection `state` on a new socket to `addr`: its
/// protocol layer, its journal and its receive position go on on the new connection, which takes
/// the identity of the session; once connected the peer is asked to go on from where the receiver
/// of the session is. A failed attempt parks the session again, for what is left of its wait.
/// `on_connected` hears as for [`connect`](connect): the state of the new connection.
pub fn reconnect(
    state: &Arc<ExternalConnection>,
    addr: SocketAddr,
    timeout: Option<Duration>,
    engine: &Arc<Engine>,
    on_connected: impl FnOnce(std::io::Result<Arc<ExternalConnection>>) + Send + 'static,
) {
    crate::lib::network::sockets::on();
    redial(state, engine, addr, timeout, None, SocketOptions::default(), Report::of(Box::new(on_connected)), None);
}

impl Engine {
    /// Opens a socket to `addr` and connects it on a loop of this engine, in a slot of its clients,
    /// with the protocol layer `seat` gives seated first. `on_connected` hears on that loop's
    /// thread: the connection once its session started, or what went wrong - `TimedOut` when
    /// `timeout` ran out first. As [`connect_with`].
    pub fn connect(
        self: &Arc<Self>,
        addr: SocketAddr,
        timeout: Option<Duration>,
        seat: impl FnOnce(&Arc<ExternalConnection>) -> (Box<dyn BytesDst>, Box<dyn BytesSrc>) + Send + 'static,
        on_connected: impl FnOnce(std::io::Result<Arc<ExternalConnection>>) + Send + 'static,
    ) {
        connect_with(addr, timeout, self, seat, on_connected)
    }
}

/// A client dials again on its own while its session is parked and holds what the peer has not
/// confirmed (the journal of guaranteed packs): only the side that made the connection can make it
/// again, and the peer would wait for those bytes in vain. The waits are the connection backoff of
/// gRPC (github.com/grpc/grpc/blob/master/doc/connection-backoff.md): 1 s first, each next 1.6
/// times longer, at most 120 s, each spread by ±20 % - clients that lost one server together do not
/// come back to it together; a connect may take 20 s at least. It ends with the wait of the parked
/// session, or once a connect takes it on.
///
/// The waits start anew only after a socket that served: its peer said something once the session
/// started. A door that takes the socket and shuts it - a balancer with no server behind, a server
/// that drops what it cannot take - proves nothing, and the waits go on growing instead of a dial a
/// second for as long as the session waits. A WebSocket client resolves the host of its URL anew
/// before every dial of its own - the server may have moved - and goes on to the next address of
/// the name after a dial that did not serve.
pub struct Redial;

impl Redial {
    pub const FIRST_MS: i64 = 1_000;
    pub const MAX_MS: i64 = 120_000;
    pub const CONNECT_MS: i64 = 20_000;
    pub const MULTIPLIER: f64 = 1.6;
    pub const JITTER: f64 = 0.2;

    /// How long the link may stay almost still while the session needs it
    /// ([`stalled`](Self::stalled)).
    pub const STALL_MS: i64 = 10_000;

    /// Almost still: fewer bytes than this, both ways together, in [`STALL_MS`](Self::STALL_MS).
    pub const STALL_BYTES: u64 = 1 << 10;

    /// The wait before the dial `attempt` (0 - the first after a socket that served), in
    /// milliseconds.
    pub fn wait(attempt: u32) -> i64 {
        let mut ms = Self::FIRST_MS as f64;
        let mut i = 0;
        while i < attempt && ms < Self::MAX_MS as f64 {
            ms *= Self::MULTIPLIER;
            i += 1;
        }
        // the spread needs no generator of its own: the low bits of the clock, mixed
        let x = (crate::lib::network::engine::clock() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let r = (x >> 11) as f64 / (1u64 << 53) as f64;
        (ms.min(Self::MAX_MS as f64) * (1.0 + Self::JITTER * (2.0 * r - 1.0))) as i64
    }

    /// The time a dial may take: what the application gave its connect, 20 s at least.
    pub fn connect(timeout: Option<Duration>) -> Option<Duration> {
        timeout.map(|t| t.max(Duration::from_millis(Self::CONNECT_MS as u64)))
    }

    /// The speed of the link fell almost to nothing: a new socket is likely to do better. A path
    /// that degraded, a congestion window that collapsed, a NAT or a tunnel that stalls without
    /// closing - none of them is cured on the socket that has it, a fresh connection often is. So a
    /// client watches the speed of its session's socket on the tick of its loop, and once the link carried
    /// fewer than [`STALL_BYTES`](Self::STALL_BYTES) both ways in [`STALL_MS`](Self::STALL_MS)
    /// WHILE THE SESSION NEEDED IT, takes the socket as lost: the session parks and the client dials
    /// again ([`Redial`]).
    ///
    /// The speed is judged only while there is something the link must carry - a session that has
    /// little to say is not a slow link:
    /// * the socket does not take what this side writes (a write is parked: `writing`);
    /// * the peer owes a confirmation: a step's worth of the journal
    ///   ([`Control::step`](crate::lib::adhoc::connection::control::Control::step)) has been sent
    ///   since the last one. Fewer unconfirmed bytes say nothing - the peer confirms once a step, so
    ///   bytes it has long received stay unconfirmed until the step fills;
    /// * a guaranteed pack is half received: the peer is sending its rest.
    ///
    /// Otherwise, or as soon as the link moved [`STALL_BYTES`](Self::STALL_BYTES), the watch starts
    /// again. What moves counts both ways: the bytes the socket `carried`, and what the peer
    /// confirmed - a write hands the system megabytes at once, they leave its buffer at the speed of
    /// the link with no write completing meanwhile, and only the confirmations of what got through
    /// come back. A slow link that moves lives, however slow. `watch` is the client's: the moved
    /// position and the start of the watch (ms). `true` - the link is almost still while the session
    /// needs it: take the socket as lost.
    pub fn stalled(progress: super::external_connection::Progress, carried: u64, writing: bool, now_ms: i64, watch: &mut (u64, i64)) -> bool {
        let needed = writing // the socket does not take what this side writes
            || progress.unconfirmed.owed // the peer owes a confirmation
            || progress.guarding; // the rest of a guaranteed pack is on its way
        let moved = carried.wrapping_add(progress.confirmed as u64); // a position: only its change counts, and it wraps as it may
        if !needed || Self::STALL_BYTES <= moved.wrapping_sub(watch.0) {
            *watch = (moved, now_ms); // the session does not need the link, or the link moves: the watch starts again
            return false;
        }
        Self::STALL_MS <= now_ms - watch.1
    }
}

/// How a connect of a client met its server ( the connects that hear every connect: [`Client::connect_every`] and its kin ).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Met {
    /// Not at a relay: dialed as any server ( [`Client::connect`], a `noise://` entry of a line ).
    None = 0,
    /// The server waits at a relay, and the two met directly.
    Direct = 1,
    /// Every byte crosses the relay: a direct meeting failed, or the server waits with no token - its port of meeting dialed as any
    /// ( an empty token of [`Client::connect_relay`], a line with no token ).
    Relayed = 2,
}

/// What hears every connect of a client, on the thread of the connection's loop: the connection once the session started, or what
/// went wrong - of the connect the application started only -, and how it met. `true` - drop this socket and dial again at once,
/// directly first ( [`Client::dial_again`] ).
pub type OnEveryConnect = Arc<dyn Fn(std::io::Result<Arc<ExternalConnection>>, Met) -> bool + Send + Sync>;

/// How a client meets a server that waits at relays of AdHoc Relay ( `relay` ): the way of the connect the application asked for,
/// kept for the dials of the client's own.
pub(crate) trait Meet: Send + Sync {
    /// The socket to the server, met directly or through a relay, and how it met. Seconds of blocking: on a thread of its own.
    fn meet(&self) -> std::io::Result<(std::net::TcpStream, Met)>;
    /// Every door directly again.
    fn forget(&self);
}

/// Who hears the connect asked of the client.
pub(crate) enum Hear {
    /// The first connect alone: it never asks to dial again.
    Once(OnConnected),
    /// Every connect of the client, from this one on ( [`OnEveryConnect`] ).
    Every(OnEveryConnect),
    /// A dial of the client's own: whoever hears every connect hears its socket, not its failure - the client dials on.
    Own,
}

/// A client of one connection: a host of its own, its one slot on one loop for every session - a
/// connect after a loss takes the same slot again, and a parked session goes on in it. One connect
/// at a time: a connect while one is under way hears with it.
pub struct Client {
    pub(crate) core: Arc<Core>,
}

impl Client {
    /// A client on an engine of its own, of one loop: one socket is all it serves. `seat` gives the
    /// protocol layer, seated on the connection before every connect.
    pub fn new(name: &str, buffer_size: usize, seat: ConnectionFactory) -> Self {
        Self::with_engine(name, &Engine::new(name, 1, buffer_size), seat)
    }

    /// As [`new`](Self::new), on `engine`: the threads the connection runs on, possibly shared with
    /// other hosts.
    pub fn with_engine(name: &str, engine: &Arc<Engine>, seat: ConnectionFactory) -> Self {
        Self { core: Core::new(name, engine, seat) }
    }

    /// How long a read after our own FIN waits for the peer's, in milliseconds.
    pub fn linger_timeout(&self) -> i64 {
        self.core.pool.linger_timeout()
    }

    /// Sets it for the sessions that start from now on.
    pub fn set_linger_timeout(&self, ms: i64) {
        self.core.pool.set_linger_timeout(ms);
    }

    /// Stops at once: the connection is torn down where it stands, and the engine's threads end -
    /// unless it is the engine of the process.
    pub fn shutdown(&self) {
        self.core.give_up();
        super::stop(&self.core.pool, &self.core.engine, Duration::ZERO);
    }

    /// The dials of the client's own since a socket last served - its peer said something: the step
    /// of the backoff ([`Redial`]).
    pub fn redials(&self) -> u32 {
        self.core.redials()
    }

    /// Drops the socket and dials the server again at once, on the way of the last connect - directly first: the doors of a server
    /// at relays are all tried directly again ( [`relay::forget`](super::relay::forget) ). A session that parks on a loss goes on on
    /// the new socket, nothing lost; any other ends, and a new one starts. Its connect is heard by the handler that hears every connect
    /// ( [`connect_every`](Self::connect_every) and its kin ). From any thread, at any time - or by that handler returning `true`.
    /// `false` - not connected, or the connect is still under way: nothing to dial again.
    pub fn dial_again(&self) -> bool {
        self.core.dial_again()
    }

    /// Stops, giving the session `grace` to finish what it was saying: asked to close the polite
    /// way, torn down when `grace` runs out, then the engine's threads end. `true` - the session
    /// ended on its own.
    pub fn shutdown_graceful(&self, grace: Duration) -> bool {
        self.core.give_up();
        super::stop(&self.core.pool, &self.core.engine, grace)
    }

    /// Its failures - of its connection, of the connects - go to `on_failure`; the engine's handler
    /// when none. Before the first connect.
    pub fn on_failure(self, on_failure: crate::lib::network::failure::OnFailure) -> Self {
        Self {
            core: self.core.with_failure(on_failure),
            ..self
        }
    }

    /// The engine its connection runs on.
    pub fn engine(&self) -> &Arc<Engine> {
        &self.core.engine
    }

    /// The options of the socket of the next connect.
    pub fn set_options(&self, opts: SocketOptions) {
        *self.core.opts.lock() = opts;
    }

    /// Connects to `server`, `timeout` - 5 s when none. `on_connected` hears on the thread of the
    /// connection's loop: the connection once the session started, or what went wrong - `TimedOut`
    /// when the time ran out first. A parked session goes on on the new socket; one whose wait ran
    /// out ends and a new one starts. A connect while one is under way hears with that one. Called
    /// from a close handler, it waits for the teardown under way. `Err`: connected already -
    /// disconnect first.
    pub fn connect(&self, server: SocketAddr, timeout: Option<Duration>, on_connected: impl FnOnce(std::io::Result<Arc<ExternalConnection>>) + Send + 'static) -> std::io::Result<()> {
        self.dial_to(server, timeout, false, Hear::Once(Box::new(on_connected)))
    }

    /// As [`connect`](Self::connect), and `on_connect` hears every connect of the client, not the first alone: each dial of its
    /// own after a loss, each [`dial_again`](Self::dial_again). With the connection it hears how the connect met ( [`Met`] ) and
    /// returns whether to drop this socket and dial again at once, directly first ( [`dial_again`](Self::dial_again) ). A failure it
    /// hears only of this connect; the client's own dials that fail go to the failure handler, and it dials on. Returned `true` while
    /// met through the relay again and again, the dials go on: the handler decides when it has enough - by a count of its own, or by
    /// the time.
    pub fn connect_every(
        &self,
        server: SocketAddr,
        timeout: Option<Duration>,
        on_connect: impl Fn(std::io::Result<Arc<ExternalConnection>>, Met) -> bool + Send + Sync + 'static,
    ) -> std::io::Result<()> {
        self.dial_to(server, timeout, false, Hear::Every(Arc::new(on_connect)))
    }

    /// As [`connect`](Self::connect), through the chain chosen - TLS ( `chain::Chain` ): `on_connected` hears when its TLS is
    /// through. The chain holds for the connects after it, a parked session going on included, until another is given. The Noise
    /// inside it is of the protocol layer (`[Noise]` of its description).
    pub fn connect_chain(
        &self,
        chain: impl Through,
        server: SocketAddr,
        timeout: Option<Duration>,
        on_connected: impl FnOnce(std::io::Result<Arc<ExternalConnection>>) + Send + 'static,
    ) -> std::io::Result<()> {
        self.core.set_chain(chain.layered());
        self.connect(server, timeout, on_connected)
    }

    /// `bare` - `server` is the port of meeting at a relay of a server that waits there with no token.
    pub(crate) fn dial_to(&self, server: SocketAddr, timeout: Option<Duration>, bare: bool, hear: Hear) -> std::io::Result<()> {
        self.core.set_way(None, bare);
        self.core.connect(server, timeout, None, hear)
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

    /// Closes the connection abruptly: what is queued is dropped, the socket closed.
    pub fn disconnect(&self) {
        self.core.disconnect(false)
    }

    /// Closes the connection gracefully: what is queued goes out, then the FIN; the connection ends
    /// with the peer's.
    pub fn disconnect_gracefully(&self) {
        self.core.disconnect(true)
    }
}

impl std::fmt::Display for Client {
    /// Formats the client name and the server from the most recent connection attempt.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.core, f)
    }
}

/// What a WebSocket connect sends: the `Host` header, the request target, the masking; the host
/// and port the client resolves anew before every dial of its own - `None`: the URL names an
/// address.
pub(crate) struct Upgrade {
    pub(crate) header: String,
    pub(crate) target: String,
    pub(crate) masking: bool,
    pub(crate) name: Option<(String, u16)>,
    /// The frames of the connect: the codec of a WebSocket client ( `web_socket` ).
    pub(crate) frames: fn(&Upgrade) -> crate::lib::network::engine::Frames,
    /// The addresses of `name`, IPv4 first: the names of the network ( `names` ) - a client that dials an address never takes them.
    pub(crate) addresses: fn(&str, u16) -> std::io::Result<Vec<SocketAddr>>,
}

/// The client of one connection, its TCP and its WebSocket form alike.
pub(crate) struct Core {
    name: String,
    pub(crate) engine: Arc<Engine>,
    /// The client's own host: the one slot of the connection, the session parked there.
    pub(crate) pool: Arc<Pool>,
    /// The loop of the connection: every session of the client runs there.
    home: u8,
    seat: ConnectionFactory,
    /// The chain of the next connect, when one was chosen ( `chain`: `Client::connect_chain` ).
    pub(crate) chain: parking_lot::Mutex<Option<Arc<dyn super::external_connection::Layers>>>,
    pub(crate) opts: parking_lot::Mutex<SocketOptions>,
    /// The slot, once a connect took it.
    slot: parking_lot::Mutex<Option<Arc<ExternalConnection>>>,
    /// A connect is under way, and who waits for it: the list keeps its room from connect to
    /// connect.
    waiting: parking_lot::Mutex<(bool, Vec<OnConnected>)>,
    /// Where the connect goes: the server, the time it may take, the upgrade of a WebSocket.
    target: parking_lot::Mutex<Option<(SocketAddr, Option<Duration>, Option<Arc<Upgrade>>)>>,
    /// The dials of the client's own since a socket last served ([`Redial`]): the step of the
    /// backoff.
    redials: std::sync::atomic::AtomicU32,
    /// Which address of the name of a WebSocket's URL the next dial of the client's own goes to: one
    /// on after each dial that did not serve.
    turn: std::sync::atomic::AtomicU32,
    /// The watch of the speed of the link while the session needs it ([`Redial::stalled`]): what the
    /// socket had carried plus what the peer had confirmed, and when (ms) the watch started.
    watch: parking_lot::Mutex<(u64, i64)>,
    /// The application closed the connection, or the client stopped: no dial of the client's own.
    given_up: AtomicBool,
    /// The server of the connect waits at relays with a token ( [`Client::connect_relay`], [`Client::connect_doors`], of a WebSocket
    /// too ): its doors, each a relay, the port of meeting there and the token - the door that meets directly taken
    /// ( [`relay::dial_doors`](super::relay::dial_doors) ), at every dial of the client's own as well. None - dialed as any.
    pub(crate) relayed: parking_lot::Mutex<Option<Arc<dyn Meet>>>,
    /// Who hears every connect of the client and may ask to dial again; None - only the first is heard ( [`Hear::Once`] ).
    every: parking_lot::Mutex<Option<OnEveryConnect>>,
    /// The connect under way is the application's: `every` hears its failure too.
    asked: AtomicBool,
    /// The server of the connect waits at a relay with no token: its port of meeting is dialed as any, and every byte crosses the
    /// relay ( [`Met::Relayed`] ). Set by the application's connect, kept by the dials of the client's own.
    bare: AtomicBool,
    /// How the connect under way met its server.
    met: parking_lot::Mutex<Met>,
    /// The application dialed again ( [`Client::dial_again`] ): the socket is dropped, the next dial goes at once.
    again: AtomicBool,
}

impl Core {
    pub(crate) fn new(name: &str, engine: &Arc<Engine>, seat: ConnectionFactory) -> Arc<Self> {
        Self::make(name, engine, seat, engine.on_failure())
    }

    /// The same client with its failures going to `on_failure`: before its first connect.
    pub(crate) fn with_failure(&self, on_failure: crate::lib::network::failure::OnFailure) -> Arc<Self> {
        let c = Self::make(&self.name, &self.engine, self.seat.clone(), on_failure);
        *c.opts.lock() = self.opts.lock().clone();
        c
    }

    fn make(name: &str, engine: &Arc<Engine>, seat: ConnectionFactory, on_failure: crate::lib::network::failure::OnFailure) -> Arc<Self> {
        let pool = Pool::new(name, Some(engine.loops.clone()), Some(on_failure));
        engine.watch_parked(&pool); // its parked session ends on the tick of its loop when its wait runs out
        Arc::new(Self {
            name: name.to_string(),
            engine: engine.clone(),
            pool,
            home: engine.pick().number,
            seat,
            chain: parking_lot::Mutex::new(None),
            opts: parking_lot::Mutex::new(SocketOptions::default()),
            slot: parking_lot::Mutex::new(None),
            waiting: parking_lot::Mutex::new((false, Vec::new())),
            target: parking_lot::Mutex::new(None),
            redials: std::sync::atomic::AtomicU32::new(0),
            turn: std::sync::atomic::AtomicU32::new(0),
            watch: parking_lot::Mutex::new((u64::MAX, 0)),
            given_up: AtomicBool::new(false),
            relayed: parking_lot::Mutex::new(None),
            every: parking_lot::Mutex::new(None),
            asked: AtomicBool::new(false),
            bare: AtomicBool::new(false),
            met: parking_lot::Mutex::new(Met::None),
            again: AtomicBool::new(false),
        })
    }

    /// The client whose slot `s` is; None - the slot of no client.
    pub(crate) fn of(s: &ExternalConnection) -> Option<Arc<Self>> {
        s.owner().and_then(|o| o.any().downcast::<Core>().ok())
    }

    /// The way of the connect the application asks for: the doors of its server at relays ( [`relayed`](Self::relayed) ), None - its
    /// address dialed as any; `bare` - that address is the port of meeting of a server that waits at a relay with no token.
    pub(crate) fn set_way(&self, doors: Option<Arc<dyn Meet>>, bare: bool) {
        *self.relayed.lock() = doors;
        self.bare.store(bare, Ordering::Release);
    }

    /// The dials of the client's own since a socket last served.
    pub(crate) fn redials(&self) -> u32 {
        self.redials.load(Ordering::Relaxed)
    }

    /// No dial of the client's own any more: the client stops, and its slot lets it go. The slot
    /// keeps the client alive while it is the client's ( `owner` ) - a client whose handle is
    /// dropped goes on - and the client holds its slot: stopped, the two would keep each other,
    /// its engine and its pool for good.
    pub(crate) fn give_up(&self) {
        self.given_up.store(true, Ordering::Release);
        let s = self.slot.lock().take(); // out of the lock first: the owner may be the last hold of this core
        if let Some(s) = s {
            let owner = s.owner.lock().take();
            drop(owner);
        }
    }

    /// The watch of the speed of the link of the client's session on the socket `s`, on the tick of
    /// its loop ( [`Redial::stalled`] ): what the session has on its way is the loop's, as its
    /// receive is - read there, with no lock. `true` - the link is almost still while the session
    /// needs it: the socket is taken as lost, the session parks and the client dials again.
    fn tick_on(core: Arc<Self>, s: &ExternalConnection) -> bool {
        let stalled = {
            let mut w = core.watch.lock();
            Redial::stalled(
                s.progress(),
                s.carried.load(Ordering::Relaxed),
                s.writing.load(Ordering::Relaxed),
                super::external_connection::now_ms(),
                &mut w,
            )
        };
        if stalled {
            let e = std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                format!(
                    "The link carried almost nothing for {} s while the session needed it: the socket is taken as lost, the client dials again.",
                    Redial::STALL_MS / 1000
                ),
            );
            s.failure(&e);
            s.lost(); // the session parks, and the client dials again
        }
        stalled
    }

    /// On the loop, as the slot `s` parks its session - the loss, or a dial of it that failed: a
    /// client's session that holds what the peer has not confirmed dials again by the backoff
    /// ([`Redial`]), a wait of the slot's loop ( [`redial`](Self::redial) ); one the application dialed again
    /// ( [`Client::dial_again`] ) dials at once, whatever it holds. No thread waits for it.
    fn parked_on(core: Arc<Self>, s: &ExternalConnection) {
        if core.given_up.load(Ordering::Acquire) {
            return;
        }
        if core.again.load(Ordering::Acquire) {
            core.redials.store(0, Ordering::Release); // at once, whatever the backoff says
            core.engine.loops[s.home as usize - 1].redial_in(0, Arc::<Core>::downgrade(&core));
            return;
        }
        if !s.progress().unconfirmed.held {
            return;
        }
        if s.heard.swap(false, Ordering::AcqRel) {
            core.redials.store(0, Ordering::Release); // the socket lost had served: the waits start anew, at its address
        } else {
            core.turn.fetch_add(1, Ordering::AcqRel); // the dial did not serve: the next address of the name
        }
        let wait = Redial::wait(core.redials.fetch_add(1, Ordering::AcqRel));
        core.engine.loops[s.home as usize - 1].redial_in(wait, Arc::<Core>::downgrade(&core));
    }

    /// On the loop: the wait of the parked session for its next dial is over - it dials, unless a
    /// connect is under way, the application closed, or the session is gone meanwhile. The name of a
    /// WebSocket's URL is resolved anew on a thread for this one dial: the resolver may block, the
    /// loop does not; a resolver that fails leaves the address of the last dial.
    pub(crate) fn redial(self: &Arc<Self>) {
        let Some(s) = self.slot.lock().clone() else { return };
        let again = self.again.swap(false, Ordering::AcqRel); // the application dialed again: whatever the session holds
        if self.given_up.load(Ordering::Acquire) || self.is_connecting() || s.conn_state.load(Ordering::Acquire) != pool::PARKED || !(again || s.progress().unconfirmed.held) {
            return;
        }
        let Some((server, timeout, ws)) = self.target.lock().clone() else { return };
        let Some((host, port, addresses)) = ws.as_ref().and_then(|u| u.name.clone().map(|(host, port)| (host, port, u.addresses))) else {
            let _ = self.connect(server, Redial::connect(timeout), ws, Hear::Own); // whoever waits hears it through the events of the connection
            return;
        };
        let core = self.clone();
        let _ = crate::lib::network::engine::spawn(
            format!("{} resolver", self.name),
            0,
            Box::new(move || {
                let server = addresses(&host, port).map_or(server, |all| all[core.turn.load(Ordering::Acquire) as usize % all.len()]);
                if !core.given_up.load(Ordering::Acquire) && !core.is_connected() {
                    let _ = core.connect(server, Redial::connect(timeout), ws, Hear::Own);
                }
            }),
        );
    }

    /// On the loop, as the session of the slot ended - not parked: a session the application dialed again ( [`Client::dial_again`] )
    /// could not park, and a new one starts at once, on the same way.
    pub(crate) fn ended(self: &Arc<Self>) {
        if !self.again.swap(false, Ordering::AcqRel) || self.given_up.load(Ordering::Acquire) {
            return;
        }
        let Some((server, timeout, ws)) = self.target.lock().clone() else { return };
        let _ = self.connect(server, Redial::connect(timeout), ws, Hear::Own);
    }

    /// [`Client::dial_again`]: the socket goes as a loss - the session parks, or ends -, and the dial after it goes at once
    /// ( [`parked`](Self::parked), [`ended`](Self::ended) ).
    pub(crate) fn dial_again(&self) -> bool {
        let Some(s) = self.slot.lock().clone() else { return false };
        if !s.is_active() || self.is_connecting() || self.given_up.load(Ordering::Acquire) || self.target.lock().is_none() {
            return false;
        }
        let way = self.relayed.lock().clone();
        if let Some(way) = way {
            way.forget(); // every door directly again
        }
        self.again.store(true, Ordering::Release);
        s.lost();
        true
    }

    pub(crate) fn is_connecting(&self) -> bool {
        self.waiting.lock().0
    }

    /// The chain of the next connects: TLS ( [`Through`] ).
    pub(crate) fn set_chain(&self, chain: super::external_connection::Layered) {
        *self.chain.lock() = Some(chain.0);
    }

    pub(crate) fn is_connected(&self) -> bool {
        self.slot.lock().as_ref().is_some_and(|s| s.is_active())
    }

    pub(crate) fn connection(&self) -> Option<Arc<ExternalConnection>> {
        self.slot.lock().clone()
    }

    pub(crate) fn disconnect(&self, gracefully: bool) {
        self.given_up.store(true, Ordering::Release); // the application's close: no dial of the client's own
        self.redials.store(0, Ordering::Release); // the dials of the client's own after its next connect count anew
        let Some(s) = self.slot.lock().clone() else { return };
        if s.is_active() {
            if gracefully {
                s.close()
            } else {
                s.abort()
            }
        }
    }

    /// A connect of the client, `hear` hearing it: the application's connect decides who hears every connect from now on, a dial of
    /// the client's own leaves it.
    pub(crate) fn connect(self: &Arc<Self>, server: SocketAddr, timeout: Option<Duration>, ws: Option<Arc<Upgrade>>, hear: Hear) -> std::io::Result<()> {
        if self.is_connected() {
            return Err(std::io::Error::new(
                std::io::ErrorKind::AlreadyExists,
                "Client is already connected. Close the existing connection before attempting a new one.",
            ));
        }
        {
            let mut w = self.waiting.lock();
            let hears = |every: Option<OnEveryConnect>| {
                self.asked.store(every.is_some(), Ordering::Release);
                self.again.store(false, Ordering::Release);
                *self.every.lock() = every;
            };
            match hear {
                Hear::Once(on_connected) => {
                    w.1.push(on_connected);
                    hears(None)
                }
                Hear::Every(on_connect) => hears(Some(on_connect)),
                Hear::Own => {}
            }
            if w.0 {
                return Ok(()); // the connect under way answers this one too
            }
            w.0 = true;
        }
        *self.target.lock() = Some((server, Some(timeout.unwrap_or(Duration::from_secs(5))), ws));
        self.given_up.store(false, Ordering::Release);
        self.clone().start();
        Ok(())
    }

    /// Opens the socket, in the slot of the client: a teardown under way is waited for on the
    /// slot's loop, a parked session goes on, a free slot takes a session anew. The slot carries
    /// the connect to its loop (no allocation for it); the first connect, before the client has its
    /// slot, is a task of the loop.
    pub(crate) fn start(self: Arc<Self>) {
        // a server at relays: met first - directly, or through a relay; the door chosen by what the dials before learned -, on a thread
        // of its own: seconds of blocking, not on a loop
        let relayed = self.relayed.lock().clone();
        *self.met.lock() = if self.bare.load(Ordering::Acquire) { Met::Relayed } else { Met::None }; // a meeting at relays says how it met
        if let Some(way) = relayed {
            let core = self;
            let _ = crate::lib::network::engine::spawn(
                "relay dial".into(),
                0,
                Box::new(move || match way.meet() {
                    Ok((socket, met)) => {
                        *core.met.lock() = met;
                        core.start_with(Some(socket))
                    }
                    Err(e) => core.connected(Err(e)),
                }),
            );
            return;
        }
        self.start_with(None)
    }

    /// As [`start`](Self::start), on a socket connected already when `pre`.
    fn start_with(self: Arc<Self>, pre: Option<std::net::TcpStream>) {
        let Some((server, timeout, ws)) = self.target.lock().clone() else { return };
        crate::lib::network::sockets::on(); // the socket of the dial: on the base provider of Windows
        let codec = |ws: &Option<Arc<Upgrade>>| ws.as_ref().map(|u| (u.frames)(u));
        let slot = self.slot.lock().clone();
        if let Some(s) = &slot {
            match s.conn_state.load(Ordering::Acquire) {
                pool::CLEANING => {
                    // a connect from a close handler: after the pass that tears the slot down
                    let lp = self.engine.loops[s.home as usize - 1].clone();
                    *s.dial.lock() = Some(Pending::Start(self.clone()));
                    s.request(&lp, crate::lib::network::engine::CONNECT);
                    return;
                }
                pool::PARKED => {
                    s.set_chain(self.chain.lock().clone());
                    let opts = self.opts.lock().clone(); // the client's own, as for a fresh connect
                    return redial(s, &self.engine, server, timeout, codec(&ws), opts, Report::owner(self.clone()), pre);
                }
                _ => {}
            }
        }
        let opts = self.opts.lock().clone();
        dial(
            &self.engine,
            server,
            timeout,
            codec(&ws),
            opts,
            SlotOf::Pool(self.pool.clone(), self.home),
            false,
            SeatBy::Owner(self.clone()),
            Report::owner(self.clone()),
            slot.as_ref(),
            pre,
        );
    }

    /// The protocol layer of the client on the slot `s` of its connect: the client lives with its
    /// slot, as long as its engine; the slot is the client's from the first connect on - its API
    /// sees the connection while the session starts.
    pub(crate) fn seat_on(self: &Arc<Self>, s: &Arc<ExternalConnection>) -> Option<(Box<dyn BytesDst>, Box<dyn BytesSrc>)> {
        s.owner.lock().get_or_insert_with(|| self.clone() as Arc<dyn Owner>);
        *self.slot.lock() = Some(s.clone());
        let seated = (self.seat)(s);
        s.set_chain(self.chain.lock().clone());
        Some(seated)
    }

    /// The connect is over: the slot is the client's from now on, and every connect that waited
    /// hears it, then whoever hears every connect - a failure of the application's connect alone -,
    /// and may ask to dial again. The reaper took the parked session as the reconnect came
    /// (`NotFound`): the connect starts anew on the free slot.
    pub(crate) fn connected(self: &Arc<Self>, r: std::io::Result<Arc<ExternalConnection>>) {
        if let Err(e) = &r {
            if e.kind() == std::io::ErrorKind::NotFound {
                return self.clone().start();
            }
        }
        if let Ok(s) = &r {
            *self.slot.lock() = Some(s.clone());
            *self.watch.lock() = (u64::MAX, super::external_connection::now_ms());
            // the speed is watched anew from now
        }
        let copy = |r: &std::io::Result<Arc<ExternalConnection>>| match r {
            Ok(s) => Ok(s.clone()),
            Err(e) => Err(std::io::Error::new(e.kind(), e.to_string())),
        };
        let (mut list, every) = {
            let mut w = self.waiting.lock();
            w.0 = false;
            let asked = self.asked.swap(false, Ordering::AcqRel); // a dial of the client's own that fails is not heard there
            (std::mem::take(&mut w.1), self.every.lock().clone().filter(|_| asked || r.is_ok()))
        };
        let last = list.pop();
        for w in list.drain(..) {
            w(copy(&r));
        }
        {
            let mut w = self.waiting.lock();
            if w.1.is_empty() {
                w.1 = list; // the room stays for the next connect
            }
        }
        let every = every.map(|f| (f, copy(&r)));
        if let Some(w) = last {
            w(r)
        }
        if let Some((f, r)) = every {
            let ok = r.is_ok();
            let met = *self.met.lock();
            if f(r, met) && ok {
                self.dial_again(); // the handler wants another way: this socket goes, the next dial is directly first
            }
        }
    }
}

/// What the core asks of the client of a slot: it keeps it in the slot and in a connect, and does not name it.
impl Owner for Core {
    fn seat_on(self: Arc<Self>, s: &Arc<ExternalConnection>) -> Option<(Box<dyn BytesDst>, Box<dyn BytesSrc>)> {
        Core::seat_on(&self, s)
    }

    fn connected(self: Arc<Self>, r: std::io::Result<Arc<ExternalConnection>>) {
        Core::connected(&self, r)
    }

    fn start(self: Arc<Self>) {
        Core::start(self)
    }

    fn redial(self: Arc<Self>) {
        Core::redial(&self)
    }

    fn tick(self: Arc<Self>, s: &ExternalConnection) -> bool {
        Core::tick_on(self, s)
    }

    fn parked(self: Arc<Self>, s: &ExternalConnection) {
        Core::parked_on(self, s)
    }

    fn ended(self: Arc<Self>) {
        Core::ended(&self)
    }

    fn any(self: Arc<Self>) -> Arc<dyn std::any::Any + Send + Sync> {
        self
    }
}

impl std::fmt::Display for Core {
    /// `Client name -> server` of the last connect: made when asked, not per connect.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &*self.target.lock() {
            Some((_, _, Some(u))) => write!(f, "Client {} -> ws://{}{}", self.name, u.header, u.target),
            Some((a, _, None)) => write!(f, "Client {} -> {a}", self.name),
            None => write!(f, "Client {}", self.name),
        }
    }
}

/// An entry as a `ws:// wss:// noise://host[:port]` URL ( [`url`] ): the scheme, the host, and the port the entry gave - None when it
/// gave none. No URI class here - the three read off the string by hand.
#[derive(Clone, PartialEq, Eq, Debug)]
pub(crate) struct Url {
    pub scheme: String,
    pub host: String,
    pub port: Option<u16>,
}

/// The entry as a `ws:// wss:// noise://host[:port]` URL; None - not such ( a line of a relay, or anything else ). The scheme only: a
/// `noise://` server's Noise pattern and keys are the protocol's ( `[Noise]` / `ExternalConnection::secure` ), not the string's. No URI
/// class here - the scheme, the host and the port read off by hand; the port the entry gave, or None.
pub(crate) fn url(entry: &str) -> Option<Url> {
    let s = entry.trim();
    let sep = s.find("://")?;
    if sep == 0 {
        return None; // no scheme before `://`
    }
    let scheme = s[..sep].to_ascii_lowercase();
    if scheme != "ws" && scheme != "wss" && scheme != "noise" {
        return None;
    }
    // the authority after `://`, up to the path, query or fragment; the user information before `@` left out
    let rest = &s[sep + 3..];
    let authority = &rest[..rest.find(['/', '?', '#']).unwrap_or(rest.len())];
    let authority = authority.rsplit('@').next().unwrap_or(authority);
    // host[:port], an IPv6 host in `[ ]`
    let (host, port) = if let Some(after) = authority.strip_prefix('[') {
        let end = after.find(']')?;
        let port = match after[end + 1..].strip_prefix(':') {
            Some(p) if !p.is_empty() => Some(p.parse::<u16>().ok()?),
            Some(_) => return None, // a `:` with no port
            None => None,
        };
        (after[..end].to_string(), port)
    } else {
        match authority.rsplit_once(':') {
            Some((h, p)) if !p.is_empty() => (h.to_string(), Some(p.parse::<u16>().ok()?)),
            Some((h, _)) => (h.to_string(), None), // a `:` with no port
            None => (authority.to_string(), None),
        }
    };
    (!host.is_empty()).then_some(Url { scheme, host, port })
}

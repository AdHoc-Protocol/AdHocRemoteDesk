// Way 4, direct: the page and the machine meet with no one between them - a data channel of WebRTC - and the two lines of the
// exchange go by hand, through any messenger.
//
// First the program asks its router to open a port to it ( src/portmap.rs ): when it does, and its address is public, one line
// `address:port/token` is all, as on way ②, and the two lines below stay for where it does not connect.
//
// The page makes the offer: its line `rd1o.…` - the ICE name and password of the page, the fingerprint of its DTLS
// certificate, the addresses it can be reached at, the one a public STUN server saw among them. The user of the machine pastes it
// here; the machine answers with its own line `rd1a.…` - the same of the machine, and the token - and from then on keeps trying
// the page every second: the minutes the answer takes to come back by hand cost nothing, the machine keeps its NAT open
// meanwhile. When the page has the answer, the two meet: ICE, DTLS, SCTP - all of it `str0m`, no I/O of its own - and the data
// channel opens.
//
// The data channel carries the session as a socket would: the machine hands its bytes to a server of its own on 127.0.0.1 - the
// session there is the one of any other way, its Noise, its token, its viewers.
//
// The page is the controlling side of ICE and writes the first message of Noise, as it dials on the other ways; the machine is
// the client of DTLS and SCTP. No TURN: two NATs that are both symmetric meet no other way than ② or ③.
//
// A computer with a public IPv6 address takes IPv4 and IPv6 on one socket of UDP and puts its IPv6 address into the answer first:
// where the page has one too, the two meet with no NAT between them. A page whose network changes ( Wi-Fi to mobile ) keeps its
// meeting: ICE says `Disconnected` a few seconds, and the machine waits for it `GRACE` before it ends the session.

use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, SocketAddrV6, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex, OnceLock};

use crate::gen::__::*;
use crate::gen::session::{actor0, Actor0, Connection};
use std::thread;
use std::time::{Duration, Instant};

// every socket and every name through the runtime: one socket past it puts an LSP of Winsock into the process ( sockets, names )
use crate::lib::network::sockets;
use crate::lib::network::names;

use str0m::channel::{ChannelConfig, ChannelId, Reliability};
use crate::lossy;
use str0m::config::Fingerprint;
use str0m::net::{Protocol, Receive};
use str0m::{Candidate, Event, IceConnectionState, IceCreds, Input, Output, Rtc};

/// The public STUN servers that tell the machine the address the internet sees it at. Not each is reached from everywhere: Google
/// is closed in mainland China, a server in China may be slow abroad or gone - so the machine asks them all at its start and keeps
/// the ones that answer, the nearest first ( `probe` ).
const STUN: [&str; 11] = [
    // known all over the world
    "stun.l.google.com:19302",
    "stun.cloudflare.com:3478",
    "global.stun.twilio.com:3478",
    "stun.nextcloud.com:3478",
    "stun.sipgate.net:3478",
    // mainland China
    "stun.miwifi.com:3478",        // Xiaomi
    "stun.chat.bilibili.com:3478", // Bilibili
    "stun.hitv.com:3478",          // Mango TV
    "stun.douyucdn.cn:18000",      // Douyu
    "stun.qq.com:3478",            // Tencent
    // Hong Kong
    "stun.kinesisvideo.ap-east-1.amazonaws.com:443", // Amazon, its region ap-east-1
];
/// How long the names of `STUN` are looked up at most: a lookup that hangs is left behind.
const RESOLVING: Duration = Duration::from_secs(2);
/// How long the servers have to answer at the start.
const PROBING: Duration = Duration::from_secs(2);
/// How long the servers that answered at the start have to answer again, at a meeting.
const ASKING: Duration = Duration::from_millis(1500);
/// A request of STUN not answered goes again after this.
const RESEND: Duration = Duration::from_millis(400);
/// The most addresses the internet sees the machine at that go into its answer: a computer whose traffic goes out by several
/// ways ( a VPN for some addresses ) is seen at several.
const SEEN: usize = 3;
/// The data channel of the session: negotiated, the same id on both sides - no DCEP.
const CHANNEL: u16 = 0;
/// How long the machine keeps trying a page that does not come.
const PATIENCE: Duration = Duration::from_secs(15 * 60);
/// How long the meeting still runs once the data channel closes: the reset of the channel goes to the page only after the data
/// sent before it, lost pieces sent again. The page holds the channel as closing till then.
const CLOSING: Duration = Duration::from_secs(5);
/// The most the data channel holds before the session waits: past it the bytes of the session stay in its socket. The same number
/// is given to `str0m` ( `Rtc::builder` ): it counts a byte as held until the page acknowledges it, so it is also what may be in
/// flight - the speed of the channel is at most this much for each round trip. The default of `str0m`, 128 KiB, is 10 Mbit/s at
/// 100 ms. The memory of a viewer is bounded by it: this, `pieces` ( 64 pieces ) and one piece waiting.
const HIGH: usize = 1 << 20;
/// What the socket of UDP may queue each way, in bytes: a burst of messages of the channel ( 16 KiB, a dozen datagrams each ) must
/// not be dropped by the system between two turns of the loop - the default of Windows is 64 KiB. The system may give less.
const BUFFER: usize = 2 << 20;
/// How long the page may be silent - ICE says `Disconnected` - before the meeting ends: a network of the page that changes ( Wi-Fi
/// to mobile ) is silent a few seconds, and ICE meets again from the new address of the page. The page waits 15 s on its side.
const GRACE: Duration = Duration::from_secs(20);
/// A piece of the session, as one message of the data channel.
const PIECE: usize = 1 << 14;

/// The second data channel, of the datagrams ( src/lossy.rs ): unordered, no retransmission - the pointer and the sound, which a
/// newer one replaces, go on it while it is up. Negotiated, as the first: the same id on both sides, no DCEP.
fn datagrams() -> ChannelConfig {
    ChannelConfig { label: "rdp-lossy".into(), ordered: false, reliability: Reliability::MaxRetransmits { retransmits: 0 }, negotiated: Some(lossy::CHANNEL), protocol: String::new() }
}

// ── the lines of the exchange ──

/// What one side tells the other: its ICE name and password, the SHA-256 of its DTLS certificate, the addresses it is reached at,
/// and - in the answer of the machine - the token and whether its router is picky.
#[derive(Debug, Clone, PartialEq)]
pub struct Card {
    pub ufrag:      String,
    pub pwd:        String,
    pub print:      [u8; 32],
    pub candidates: Vec<SocketAddr>,
    pub token:      String,
    /// The answer: the router of the machine lets in only what it asked for ( `Router::Picky` ) - a page whose network gives it a
    /// new port for each address does not meet it. In the line: a byte of flags after the token, this one its bit 0.
    pub picky:      bool,
}

/// The kind of a line, its first byte: the offer of the page, the answer of the machine.
const OFFER: u8 = 0x10;
const ANSWER: u8 = 0x11;

impl Card {
    /// The line of the card: `rd1o.` or `rd1a.`, then its bytes in base64url.
    pub fn line(&self, answer: bool) -> String {
        let mut b = Vec::with_capacity(96);
        b.push(if answer { ANSWER } else { OFFER });
        short(&mut b, self.ufrag.as_bytes());
        short(&mut b, self.pwd.as_bytes());
        b.extend_from_slice(&self.print);
        b.push(self.candidates.len().min(255) as u8);
        for a in self.candidates.iter().take(255) {
            match a.ip() {
                IpAddr::V4(ip) => {
                    b.push(4);
                    b.extend_from_slice(&ip.octets());
                }
                IpAddr::V6(ip) => {
                    b.push(6);
                    b.extend_from_slice(&ip.octets());
                }
            }
            b.extend_from_slice(&a.port().to_be_bytes());
        }
        if answer {
            short(&mut b, self.token.as_bytes());
            b.push(self.picky as u8);
        }
        format!("{}.{}", if answer { "rd1a" } else { "rd1o" }, base64url(&b))
    }

    /// The card of a line; None - not one, or not of this kind.
    pub fn of(line: &str, answer: bool) -> Option<Card> {
        let line = line.trim();
        let rest = line.strip_prefix(if answer { "rd1a." } else { "rd1o." })?;
        let b = unbase64url(rest)?;
        let mut r = Reader { b: &b, at: 0 };
        if r.byte()? != if answer { ANSWER } else { OFFER } {
            return None;
        }
        let ufrag = r.text()?;
        let pwd = r.text()?;
        let print: [u8; 32] = r.take(32)?.try_into().ok()?;
        let n = r.byte()?;
        let mut candidates = Vec::with_capacity(n as usize);
        for _ in 0..n {
            let ip = match r.byte()? {
                4 => IpAddr::V4(Ipv4Addr::from(<[u8; 4]>::try_from(r.take(4)?).ok()?)),
                6 => IpAddr::V6(Ipv6Addr::from(<[u8; 16]>::try_from(r.take(16)?).ok()?)),
                _ => return None,
            };
            let port = u16::from_be_bytes(r.take(2)?.try_into().ok()?);
            candidates.push(SocketAddr::new(ip, port));
        }
        let token = if answer { r.text()? } else { String::new() };
        let picky = answer && r.byte().is_some_and(|flags| flags & 1 != 0);
        Some(Card { ufrag, pwd, print, candidates, token, picky })
    }
}

fn short(b: &mut Vec<u8>, s: &[u8]) {
    let s = &s[..s.len().min(255)];
    b.push(s.len() as u8);
    b.extend_from_slice(s);
}

struct Reader<'a> {
    b:  &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn byte(&mut self) -> Option<u8> {
        let v = *self.b.get(self.at)?;
        self.at += 1;
        Some(v)
    }
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let v = self.b.get(self.at..self.at + n)?;
        self.at += n;
        Some(v)
    }
    fn text(&mut self) -> Option<String> {
        let n = self.byte()? as usize;
        String::from_utf8(self.take(n)?.to_vec()).ok()
    }
}

const ABC: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

fn base64url(b: &[u8]) -> String {
    let mut s = String::with_capacity(b.len().div_ceil(3) * 4);
    for c in b.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..=c.len() {
            s.push(ABC[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
    }
    s
}

fn unbase64url(s: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(s.len() * 3 / 4);
    let (mut acc, mut bits) = (0u32, 0);
    for c in s.bytes() {
        let v = ABC.iter().position(|&x| x == c)? as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    Some(out)
}

// ── the machine ──

/// Waits for the lines of the pages on the console: each one gets its answer and its own meeting; `bridge` - the server of the
/// sessions on 127.0.0.1, `token` - in the answer; `pass` - the token and the check of the key, after # in the line of one way.
pub fn start(bridge: SocketAddr, token: String, pass: String, listen: SocketAddr) {
    thread::Builder::new()
        .name("direct".into())
        .spawn(move || {
            // one line, if the router opens a port to the program; meanwhile the STUN servers, for the two lines
            // RDP_NO_PORTMAP=1: the router is not asked at all - for tests on a network that is not to be touched
            let no_router = std::env::var_os("RDP_NO_PORTMAP").is_some_and(|v| !v.is_empty() && v != "0");
            let opening = (listen.is_ipv4() && !listen.ip().is_loopback() && !no_router).then(|| thread::spawn(move || crate::portmap::open(listen.port())));
            let (stun, router) = probed(true); // asked once: the pages of the other ways that go direct take them too
            let opened = match opening.map(thread::JoinHandle::join) {
                Some(Ok(Ok(opened))) => {
                    one_line(opened, &pass);
                    true
                }
                // no port: its address is not public ( a NAT of the provider before it ), or it opens none - two lines then
                Some(_) => false,
                None => false, // the program listens on this computer alone: no port of the router leads to it
            };
            if opened {
                tsay!("🔁", Quiet, DirectPasteAgain);
            } else {
                tsay!("📥", Wait, DirectPaste);
                tsay!("💡", Quiet, DirectHint);
            }
            while let Some(line) = crate::console::read_line() {
                if line.trim().is_empty() {
                    continue;
                }
                let Some(page) = Card::of(&line, false) else {
                    tsay!("❓", Warn, NotPageLine);
                    continue;
                };
                let token = token.clone();
                let stun = stun.clone();
                crate::relay::spawn("direct meeting", move || {
                    if let Err(e) = meet(page, bridge, &token, &stun, router) {
                        say!("❌", Bad, "{e}");
                    }
                });
            }
        })
        .expect("a thread of the direct way");
}

/// The router opened a port to the program: the line of way ②, with the address the router has, kept while the program runs.
fn one_line(opened: crate::portmap::Opened, pass: &str) {
    let line = format!("{}/{pass}", opened.external);
    crate::console::line_to_send(&line);
    crate::console::stay_awake();
    let pass = pass.to_owned();
    opened.keep(move |now| {
        tsay!("🔄", Warn, RouterNewPort);
        crate::console::line_to_send(&format!("{now}/{pass}"));
    });
}

/// One meeting: the answer printed, the page tried till it comes, the data channel bridged to the session.
fn meet(page: Card, bridge: SocketAddr, token: &str, stun: &[SocketAddr], router: Router) -> io::Result<()> {
    let ready = prepare(&page, token, stun, router)?;
    tsay!("✅", Good, AnswerReady);
    crate::console::line_to_send(&ready.line);
    if ready.seen == 0 {
        tsay!("⚠️", Warn, NoStunAnswered);
    }
    // one IP, a port of its own for each STUN server: the network of the page is strict, as the one of a mobile operator
    if page.candidates.iter().any(|a| page.candidates.iter().any(|b| a.is_ipv4() && a.ip() == b.ip() && a.port() != b.port())) {
        match router {
            Router::Picky => tsay!("⛔", Bad, PagePicky),
            Router::Unknown => tsay!("⚠️", Warn, PageStrict),
            Router::Open => {}
        }
    }
    run(ready, &page.candidates, bridge, stun)
}

// ── past the relay: a page in a session of another way asks for the direct way, its line and the answer go in the session ──

/// The server of the sessions on 127.0.0.1 the data channels are bridged to, and the token of the answers: set by the session.
static UPGRADE: OnceLock<(SocketAddr, String)> = OnceLock::new();
/// The STUN servers that answer this computer, the nearest first, and what its router lets in: asked once.
static PROBED: OnceLock<(Arc<[SocketAddr]>, Router)> = OnceLock::new();

/// The STUN servers and the router, asked the first time - a few seconds - and kept; `tell` - what was found is printed, for way 4.
fn probed(tell: bool) -> (Arc<[SocketAddr]>, Router) {
    PROBED.get_or_init(|| {
        let (stun, router) = probe(tell);
        (stun.into(), router)
    })
    .clone()
}

/// The pages of the session may go direct: their data channels come to `bridge`, the answers carry `token`. `warm` - the STUN servers
/// are asked now, on a thread of their own: the first page that asks waits less.
pub fn allow_upgrade(bridge: SocketAddr, token: String, warm: bool) {
    let _ = UPGRADE.set((bridge, token));
    actor0::working::on_receive_d::Viewer_DirectOffer.add(on_offer);
    if warm {
        crate::relay::spawn("stun", || drop(probed(false)));
    }
}

/// The meetings of the pages that are on their way now - each a thread, a socket of UDP with its buffers, for up to `PATIENCE` -, by the
/// address of the connection that asked: at most `MEETINGS_EACH` of a viewer and `MEETINGS` of all.
static MEETING_OF: Mutex<Vec<usize>> = Mutex::new(Vec::new());
const MEETINGS_EACH: usize = 2;
const MEETINGS: usize = 8;

/// A meeting on its way: given back when it is dropped.
struct Meeting(usize);

impl Meeting {
    /// None - the viewer, or the machine, has as many as it lets.
    fn take(viewer: usize) -> Option<Meeting> {
        let mut all = MEETING_OF.lock().unwrap();
        if all.len() >= MEETINGS || all.iter().filter(|v| **v == viewer).count() >= MEETINGS_EACH {
            return None;
        }
        all.push(viewer);
        Some(Meeting(viewer))
    }
}

impl Drop for Meeting {
    fn drop(&mut self) {
        let mut all = MEETING_OF.lock().unwrap();
        if let Some(at) = all.iter().position(|v| *v == self.0) {
            all.swap_remove(at);
        }
    }
}

/// A page asks for the direct way: the answer goes back in its session, the meeting on a thread of its own; met, the page logs in
/// again over the data channel - a session of the bridge - and leaves the one it asked in.
fn on_offer(offer: &mut Viewer_DirectOffer, conn: &Connection, _actor: &Actor0) {
    let refuse = |conn: &Connection| {
        let mut answer = Machine_DirectAnswer::default();
        answer.line = None;
        actor0::working::transmitter::send_machine_direct_answer(answer, conn);
    };
    let (Some((bridge, token)), Some(page)) = (UPGRADE.get().cloned(), offer.line.as_deref().and_then(|l| Card::of(l, false))) else { return refuse(conn) };
    let Some(meeting) = Meeting::take(conn as *const Connection as usize) else { return refuse(conn) };
    let Some(conn) = crate::session::viewer(conn) else { return };
    crate::relay::spawn("direct meeting", move || {
        let _meeting = meeting;
        let (stun, router) = probed(false);
        let ready = match prepare(&page, &token, &stun, router) {
            Ok(ready) => ready,
            Err(e) => {
                tsay!("🔀", Quiet, NoDirectWay, e);
                return refuse(&conn);
            }
        };
        let mut answer = Machine_DirectAnswer::default();
        answer.line = Some(ready.line.clone());
        actor0::working::transmitter::send_machine_direct_answer(answer, &conn);
        tsay!("🔀", Quiet, PageTriesDirect);
        if let Err(e) = run(ready, &page.candidates, bridge, &stun) {
            tsay!("🔀", Quiet, DirectWayError, e);
        }
    });
}

/// What a meeting needs before the page answers: the socket, the address of this computer in its network ( `local` ) and, when it
/// has a public IPv6 address, that one ( `local6` ), `rtc` with the data channel, the answer, and how many addresses the STUN
/// servers saw.
struct Ready {
    rtc:     Rtc,
    wire:    Wire,
    local:   SocketAddr,
    local6:  Option<SocketAddr>,
    channel: ChannelId,
    /// The channel of the datagrams; None - this machine sends none ( `RDP_LOSSY=0` ).
    lossy:   Option<ChannelId>,
    line:    String,
    seen:    usize,
}

/// The meeting of `str0m`, as this program wants it.
fn new_rtc(now: Instant) -> Rtc {
    // `str0m` counts what is held over all the channels: the room for the datagrams is on top of what the session may hold
    Rtc::builder().set_sctp_max_buffered_amount(HIGH + lossy::ROOM).build(now)
}

/// The answer to the line of `page`: where this computer is reached, its credentials of ICE and the fingerprint of DTLS, `token`.
fn prepare(page: &Card, token: &str, stun: &[SocketAddr], router: Router) -> io::Result<Ready> {
    prepare_at(page, token, stun, router, here_ip6())
}

/// `prepare` for a computer whose public IPv6 address is `here6`.
fn prepare_at(page: &Card, token: &str, stun: &[SocketAddr], router: Router, here6: Option<Ipv6Addr>) -> io::Result<Ready> {
    // one socket for both families when this computer has a public IPv6 address - the page may be reached at it with no NAT in
    // between; else, or if the system gives no such socket, as before: IPv4 alone
    let (wire, here6) = match here6.map(|ip| Wire::bind(true).map(|w| (w, ip))) {
        Some(Ok((wire, ip))) => (wire, Some(ip)),
        _ => (Wire::bind(false)?, None),
    };
    let port = wire.udp.local_addr()?.port();
    // where it is reached: its address in its network, and the ones the internet sees
    let here = crate::session::here_ip().map(|ip| SocketAddr::new(ip, port));
    let seen = reflexive(&wire, stun);
    let local = here.unwrap_or(SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port));
    let local6 = here6.map(|ip| SocketAddr::new(IpAddr::V6(ip), port));

    let mut rtc = new_rtc(Instant::now());
    rtc.add_local_candidate(Candidate::host(local, "udp").map_err(io::Error::other)?);
    if let Some(a) = local6 {
        rtc.add_local_candidate(Candidate::host(a, "udp").map_err(io::Error::other)?);
    }
    for s in seen.iter().filter(|s| Some(**s) != here) {
        rtc.add_local_candidate(Candidate::server_reflexive(*s, local, "udp").map_err(io::Error::other)?);
    }
    for a in &page.candidates {
        if let Ok(c) = Candidate::host(*a, "udp") {
            rtc.add_remote_candidate(c);
        }
    }
    let mut api = rtc.direct_api();
    api.set_ice_controlling(false);
    api.set_remote_ice_credentials(IceCreds { ufrag: page.ufrag.clone(), pass: page.pwd.clone() });
    api.set_remote_fingerprint(Fingerprint { hash_func: "sha-256".into(), bytes: page.print.to_vec() });
    // DTLS and SCTP start when ICE meets ( `run` ): the handshake of DTLS has 40 seconds from its start, the answer may take minutes
    let channel = api.create_data_channel(ChannelConfig { label: "rdp".into(), ordered: true, reliability: Reliability::Reliable, negotiated: Some(CHANNEL), protocol: String::new() });
    let lossy = lossy::enabled().then(|| api.create_data_channel(datagrams()));
    let creds = api.local_ice_credentials();
    let print: [u8; 32] = api.local_dtls_fingerprint().bytes.as_slice().try_into().map_err(|_| io::Error::other("the fingerprint of DTLS is not SHA-256"))?;

    // the public IPv6 address first: with no NAT, it is the best way where the page has one too ( an old page takes it as any other )
    let mut candidates: Vec<SocketAddr> = local6.into_iter().collect();
    candidates.extend_from_slice(&seen);
    if let Some(here) = here.filter(|h| !seen.contains(h)) {
        candidates.push(here);
    }
    let picky = router == Router::Picky;
    let answer = Card { ufrag: creds.ufrag, pwd: creds.pass, print, candidates, token: token.into(), picky };
    let line = answer.line(true);
    Ok(Ready { rtc, wire, local, local6, channel, lossy, line, seen: seen.len() })
}

/// The public IPv6 address of this computer - the one its packets go out from toward the internet; None - it has none: no route
/// of IPv6, or only an address of its network alone. Only the route is looked up, nothing is sent.
fn here_ip6() -> Option<Ipv6Addr> {
    let udp = sockets::udp((Ipv6Addr::UNSPECIFIED, 0).into()).ok()?;
    udp.connect(("2001:db8::1", 9)).ok()?; // the documentation prefix: any route toward the internet takes it
    match udp.local_addr().ok()?.ip() {
        IpAddr::V6(ip) if public6(ip) => Some(ip),
        _ => None,
    }
}

/// Whether `ip` is a global unicast address ( 2000::/3 ): not link-local, not of a network alone ( fc00::/7 ), not a mapped one.
fn public6(ip: Ipv6Addr) -> bool {
    ip.segments()[0] & 0xE000 == 0x2000
}

/// The socket of UDP of a meeting, and whether it is of both families: an IPv6 socket that takes IPv4 too, whose peers of IPv4 are
/// written as `::ffff:a.b.c.d`. The rest of the program sees IPv4 as IPv4: what is sent and received goes through `send_to` and
/// `recv_from`.
struct Wire {
    udp:  UdpSocket,
    dual: bool,
}

impl Wire {
    /// A socket the program made itself, of IPv4 alone.
    fn of(udp: UdpSocket) -> Wire {
        Wire { udp, dual: false }
    }

    /// The socket of a meeting: `dual` - IPv6 and IPv4 both; its queues sized for a burst; on Windows an ICMP of a closed port of the
    /// page does not come back as an error of the next read.
    fn bind(dual: bool) -> io::Result<Wire> {
        let at: SocketAddr = if dual { (Ipv6Addr::UNSPECIFIED, 0).into() } else { (Ipv4Addr::UNSPECIFIED, 0).into() };
        let s = sockets::socket(socket2::Domain::for_address(at), socket2::Type::DGRAM)?;
        if dual {
            s.set_only_v6(false)?; // before the bind: it is the system that makes the socket take IPv4 too
        }
        let _ = s.set_recv_buffer_size(BUFFER);
        let _ = s.set_send_buffer_size(BUFFER);
        #[cfg(windows)]
        no_connreset(&s);
        s.bind(&at.into())?;
        Ok(Wire { udp: s.into(), dual })
    }

    fn send_to(&self, b: &[u8], to: SocketAddr) -> io::Result<usize> {
        self.udp.send_to(b, if self.dual { mapped6(to) } else { to })
    }

    fn recv_from(&self, b: &mut [u8]) -> io::Result<(usize, SocketAddr)> {
        let (n, from) = self.udp.recv_from(b)?;
        Ok((n, if self.dual { plain(from) } else { from }))
    }
}

/// `a` as a socket of both families writes it: IPv4 as `::ffff:a.b.c.d`.
fn mapped6(a: SocketAddr) -> SocketAddr {
    match a {
        SocketAddr::V4(v) => SocketAddr::V6(SocketAddrV6::new(v.ip().to_ipv6_mapped(), v.port(), 0, 0)),
        v6 => v6,
    }
}

/// `a` as it is: `::ffff:a.b.c.d` is the IPv4 address `a.b.c.d`.
fn plain(a: SocketAddr) -> SocketAddr {
    match a {
        SocketAddr::V6(v) => v.ip().to_ipv4_mapped().map_or(a, |ip| SocketAddr::new(IpAddr::V4(ip), v.port())),
        v4 => v4,
    }
}

/// Windows tells a socket of UDP, by an error of its next read, that an earlier datagram of it reached a closed port: its read
/// ends with `ConnectionReset`, and the datagram that was to be read is lost with it. The loop of the meeting sends to addresses
/// of the page that are not all open ( the knocks ), so it is switched off: SIO_UDP_CONNRESET. Best effort.
#[cfg(windows)]
fn no_connreset(s: &socket2::Socket) {
    use std::os::windows::io::AsRawSocket;
    use windows::Win32::Networking::WinSock::{WSAIoctl, SIO_UDP_CONNRESET, SOCKET};
    let off: u32 = 0;
    let mut returned = 0u32;
    // SAFETY: the socket is open and ours; `off` and `returned` live through the call, which is not overlapped
    unsafe {
        WSAIoctl(SOCKET(s.as_raw_socket() as usize), SIO_UDP_CONNRESET, Some(&off as *const u32 as *const _), 4, None, 0, &mut returned, None, None);
    }
}

/// What the loop of a meeting is told, by the threads that wait for it: a datagram of the socket, or bytes of the session.
enum Msg {
    /// A datagram: its bytes and where from ( IPv4 as IPv4 ).
    Net(Vec<u8>, SocketAddr),
    /// The session has bytes for the page: they are in `pieces`.
    Wake,
    /// The socket failed: the meeting ends.
    Failed(io::Error),
}

/// Ends the thread that reads the socket once the meeting is over.
struct Stop(Arc<AtomicBool>);

impl Drop for Stop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Release);
    }
}

/// How the meeting goes when the page goes silent: ICE says `Disconnected` when its checks are not answered - a network of the
/// page that changes does it for some seconds - and says `Connected` again once the page is heard from its new address. The
/// meeting ends only when it stays silent past `GRACE`.
#[derive(Default)]
struct Silence(Option<Instant>);

impl Silence {
    /// ICE lost the page at `now`: true - the first time, the person is told.
    fn begins(&mut self, now: Instant) -> bool {
        self.0.replace(self.0.unwrap_or(now)).is_none()
    }

    /// ICE has the page again: true - it was lost.
    fn ends(&mut self) -> bool {
        self.0.take().is_some()
    }

    /// When the meeting ends if the page does not come back.
    fn until(&self) -> Option<Instant> {
        self.0.map(|t| t + GRACE)
    }

    fn over(&self, now: Instant) -> bool {
        self.until().is_some_and(|t| now >= t)
    }
}

/// The meeting and then the session: the socket of UDP, the timers of `rtc`, the bytes of the session both ways.
fn run(ready: Ready, page: &[SocketAddr], bridge: SocketAddr, stun: &[SocketAddr]) -> io::Result<()> {
    let Ready { mut rtc, wire, local, local6, channel, lossy: datagram_channel, .. } = ready;
    // the loop waits on one queue: the datagrams are read by a thread of their own, once and for all with its timeout - no call to
    // the system to set it at each datagram -, and the reader of the session's socket wakes the loop through the same queue
    let (ring, inbox) = mpsc::sync_channel::<Msg>(1024);
    let (to_page, pieces) = mpsc::sync_channel::<Vec<u8>>(64);
    let over = Arc::new(AtomicBool::new(false));
    let _stop = Stop(over.clone());
    // the datagrams of the pointer and the sound ( src/lossy.rs ): the sources of the machine wake the loop through the same queue
    let mut datagrams = lossy::Endpoint::new({
        let ring = ring.clone();
        Arc::new(move || {
            let _ = ring.try_send(Msg::Wake);
        })
    });
    {
        let (udp, dual) = (wire.udp.try_clone()?, wire.dual);
        udp.set_read_timeout(Some(Duration::from_millis(200)))?; // how soon the thread sees the end of the meeting
        let ring = ring.clone();
        thread::Builder::new().name("direct udp".into()).spawn(move || {
            let reader = Wire { udp, dual };
            let mut b = vec![0u8; 1 << 16];
            while !over.load(Ordering::Acquire) {
                match reader.recv_from(&mut b) {
                    Ok((n, from)) => {
                        if ring.send(Msg::Net(b[..n].to_vec(), from)).is_err() {
                            break;
                        }
                    }
                    Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::ConnectionReset) => {}
                    Err(e) => {
                        let _ = ring.send(Msg::Failed(e));
                        break;
                    }
                }
            }
        })?;
    }

    let started = Instant::now();
    let mut nudged = Instant::now() - Duration::from_secs(10);
    let mut met = false;
    let mut silence = Silence::default();
    let mut session: Option<TcpStream> = None;
    let mut pending: Option<Vec<u8>> = None;
    // the channel is closed: till then the meeting runs on, so the reset of the channel reaches the page ( CLOSING )
    let mut ending: Option<Instant> = None;

    loop {
        // what the meeting says: datagrams to send, events, the time it next wants to be asked
        let timeout = loop {
            match rtc.poll_output().map_err(io::Error::other)? {
                Output::Timeout(t) => break t,
                Output::Transmit(t) => {
                    let _ = wire.send_to(&t.contents, t.destination);
                }
                Output::Event(e) => match e {
                    Event::IceConnectionStateChange(IceConnectionState::Connected | IceConnectionState::Completed) => {
                        if !met {
                            let mut api = rtc.direct_api();
                            api.start_dtls(true).map_err(io::Error::other)?;
                            api.start_sctp(true);
                        }
                        met = true;
                        if silence.ends() {
                            tsay!("📶", Quiet, PageBack);
                        }
                    }
                    Event::IceConnectionStateChange(IceConnectionState::Disconnected) if met => {
                        if silence.begins(Instant::now()) {
                            tsay!("📵", Quiet, PageSilent, GRACE.as_secs());
                        }
                    }
                    Event::ChannelOpen(id, _) if id == channel && session.is_none() => {
                        let s = sockets::dial(bridge, Duration::from_secs(5))?;
                        s.set_nodelay(true)?;
                        let mut reader = s.try_clone()?;
                        let (to_page, ring) = (to_page.clone(), ring.clone());
                        thread::Builder::new().name("direct session".into()).spawn(move || {
                            loop {
                                let mut piece = vec![0u8; PIECE];
                                match reader.read(&mut piece) {
                                    Ok(0) | Err(_) => break,
                                    Ok(n) => {
                                        piece.truncate(n);
                                        if to_page.send(piece).is_err() {
                                            break;
                                        }
                                        // a full queue has the loop busy: it takes the pieces when it gets to them
                                        let _ = ring.try_send(Msg::Wake);
                                    }
                                }
                            }
                            let _ = to_page.send(Vec::new()); // the session ended: an empty piece says so
                            let _ = ring.try_send(Msg::Wake);
                        })?;
                        if let Some(mut c) = rtc.channel(channel) {
                            c.set_buffered_amount_low_threshold(HIGH / 4);
                        }
                        if let Ok(at) = s.local_addr() {
                            datagrams.bind(at); // how the viewer of this session is found, once it is in
                        }
                        session = Some(s);
                        tsay!("🤝", Good, MetPage);
                    }
                    Event::ChannelData(d) if d.id == channel => {
                        if let Some(s) = session.as_mut() {
                            if s.write_all(&d.data).is_err() {
                                return Ok(());
                            }
                        }
                    }
                    Event::ChannelOpen(id, _) if Some(id) == datagram_channel => datagrams.opened(),
                    Event::ChannelData(d) if Some(d.id) == datagram_channel => datagrams.receive(&d.data, Instant::now()),
                    Event::ChannelClose(id) if Some(id) == datagram_channel => datagrams.closed(),
                    Event::ChannelClose(id) if id == channel => {
                        datagrams.closed(); // the session ended: the datagrams of its viewer are of no use
                        tsay!("👋", Quiet, PageLeft);
                        if let Some(s) = session.take() {
                            let _ = s.shutdown(std::net::Shutdown::Both); // the session ends now, its reader too
                        }
                        ending.get_or_insert_with(|| Instant::now() + CLOSING);
                    }
                    _ => {}
                },
            }
        };

        // the session to the page: what fits in the data channel now; the rest waits in the socket of the session
        let mut wrote = false;
        if session.is_some() {
            loop {
                let piece = match pending.take() {
                    Some(p) => p,
                    None => match pieces.try_recv() {
                        Ok(p) => p,
                        Err(_) => break,
                    },
                };
                if piece.is_empty() {
                    // the session ended: the channel is closed, so the page learns it at once, not when the meeting goes silent
                    datagrams.closed();
                    rtc.direct_api().close_data_channel(channel);
                    session = None;
                    ending = Some(Instant::now() + CLOSING);
                    break;
                }
                let Some(mut c) = rtc.channel(channel) else { break };
                if c.buffered_amount() > HIGH || !c.write(true, &piece).map_err(io::Error::other)? {
                    pending = Some(piece);
                    break;
                }
                wrote = true;
            }
        }

        // the datagrams waiting for the page, and when the loop must come back for the next copy of a position
        let mut copy_due = None;
        if let Some(id) = datagram_channel {
            copy_due = datagrams.drain(Instant::now(), |bytes| {
                let Some(mut c) = rtc.channel(id) else { return false };
                // a channel that holds more than it should is not keeping up: the datagram would be late - dropped
                if c.buffered_amount() > lossy::MAX_BUFFERED {
                    return false;
                }
                let taken = c.write(true, bytes).unwrap_or(false);
                wrote |= taken;
                taken
            });
        }

        if ending.is_some_and(|t| Instant::now() >= t) {
            return Ok(());
        }
        if silence.over(Instant::now()) {
            tsay!("👋", Quiet, PageGone);
            return Ok(());
        }
        // what was written is sent by the next turn of `poll_output`, not after the next datagram or the next timer
        if wrote {
            continue;
        }

        // till the page comes, its NAT is knocked at every second: a byte to each of its addresses keeps this machine's NAT open
        // to them - the first check of the page then gets in
        if !met {
            if started.elapsed() > PATIENCE {
                tsay!("⌛", Warn, PageDidNotCome, PATIENCE.as_secs() / 60);
                return Ok(());
            }
            if nudged.elapsed() >= Duration::from_secs(1) {
                for a in page {
                    let _ = wire.send_to(&[0xFF], *a);
                }
                nudged = Instant::now();
            }
        }

        let now = Instant::now();
        let timeout = [ending, silence.until(), copy_due].into_iter().flatten().fold(timeout, Instant::min);
        let wait = timeout.saturating_duration_since(now).clamp(Duration::from_millis(1), Duration::from_millis(if met { 1000 } else { 500 }));
        match inbox.recv_timeout(wait) {
            Ok(Msg::Wake) => {} // the session has bytes for the page
            Ok(Msg::Net(_, from)) if stun.contains(&from) => {} // a late answer of a STUN server: none of the meeting's
            Ok(Msg::Net(data, source)) => {
                // the address of this computer the datagram came to: the one of its family - the socket knows no more
                let to = if source.is_ipv6() { local6.unwrap_or(local) } else { local };
                // not WebRTC - a knock of our own coming back, a stray datagram - is left
                if let Ok(r) = Receive::new(Protocol::Udp, source, to, &data) {
                    rtc.handle_input(Input::Receive(Instant::now(), r)).map_err(io::Error::other)?;
                }
            }
            Ok(Msg::Failed(e)) => return Err(e),
            Err(mpsc::RecvTimeoutError::Timeout) => rtc.handle_input(Input::Timeout(Instant::now())).map_err(io::Error::other)?,
            Err(mpsc::RecvTimeoutError::Disconnected) => return Err(io::Error::other("the reader of the socket is gone")),
        }
    }
}

// ── the STUN servers ──

/// Looks up the names of `STUN` all at once: the address of each found within `RESOLVING`, in the order of `STUN`.
fn resolve() -> Vec<(&'static str, SocketAddr)> {
    let (found, of) = mpsc::channel();
    for (i, name) in STUN.into_iter().enumerate() {
        let found = found.clone();
        crate::relay::spawn("stun lookup", move || {
            let addresses = name.rsplit_once(':').and_then(|(host, port)| names::resolve(host, port.parse().ok()?).ok());
            if let Some(a) = addresses.and_then(|all| all.into_iter().find(SocketAddr::is_ipv4)) {
                let _ = found.send((i, a));
            }
        });
    }
    drop(found);
    let until = Instant::now() + RESOLVING;
    let mut named = Vec::with_capacity(STUN.len());
    while let Some(left) = until.checked_duration_since(Instant::now()) {
        match of.recv_timeout(left) {
            Ok((i, a)) => named.push((i, a)),
            Err(_) => break, // all looked up, or the time is out
        }
    }
    named.sort_unstable_by_key(|(i, _)| *i);
    named.into_iter().map(|(i, a)| (STUN[i], a)).collect()
}

/// The address the internet sees this computer at, as the nearest STUN server that answers tells it; None - none answered.
pub fn public_ip() -> Option<IpAddr> {
    let servers: Vec<SocketAddr> = resolve().into_iter().map(|(_, a)| a).collect();
    let udp = Wire::of(sockets::udp((Ipv4Addr::UNSPECIFIED, 0).into()).ok()?);
    ask(&udp, &servers, PROBING).first().map(|(_, seen, _)| seen.ip())
}

/// What the router of this computer lets in from the internet, as found at its start ( `filtering` ).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Router {
    /// What comes from an address this computer wrote to, from any port of it, or anything at all: a page in any network meets it -
    /// the machine knocks at the address of the page.
    Open,
    /// Only what comes from the very address and port it wrote to, or a new port of its own for each address ( a symmetric NAT ): a
    /// page whose network gives it a new port for each address too - a phone in a mobile network - does not meet it.
    Picky,
    /// Not found: fewer than two servers that answer from another address of theirs answered.
    Unknown,
}

/// Asks every server of `STUN` at the start of the machine: the ones that answered, the nearest first, and what the router lets
/// in. None answered - all that have an address, to be asked again at each meeting: the network may come back. `tell` - what was
/// found is printed: it is said of way 4, not of the direct way past the relay.
fn probe(tell: bool) -> (Vec<SocketAddr>, Router) {
    let named = resolve();
    let servers: Vec<SocketAddr> = named.iter().map(|(_, a)| *a).collect();
    let all = servers.clone();
    let testing = thread::spawn(move || sockets::udp((Ipv4Addr::UNSPECIFIED, 0).into()).map_or(Router::Unknown, |udp| filtering(&udp, &all)));
    let answers = sockets::udp((Ipv4Addr::UNSPECIFIED, 0).into()).map(|udp| ask(&Wire::of(udp), &servers, PROBING)).unwrap_or_default();
    let mut router = testing.join().unwrap_or(Router::Unknown);
    if answers.is_empty() {
        if tell {
            tsay!("⚠️", Warn, StunNone, STUN.len());
        }
        return (servers, Router::Unknown);
    }
    // one IP, a port of its own for each server: the NAT is symmetric - only a page behind a NAT that is not meets it
    if answers.iter().any(|(_, a, _)| a.ip() == answers[0].1.ip() && a.port() != answers[0].1.port()) {
        router = Router::Picky;
        if tell {
            tsay!("⚠️", Warn, RouterSymmetric);
        }
    } else if tell && router == Router::Picky {
        tsay!("⚠️", Warn, RouterPicky);
    } else if tell && router == Router::Open {
        tsay!("🌐", Quiet, RouterOpen);
    }
    (answers.into_iter().map(|(i, ..)| servers[i]).collect(), router)
}

/// How long the router is tested at the start.
const FILTERING: Duration = Duration::from_millis(1500);

/// What the router lets in, by the servers of STUN that answer from another address of theirs ( RFC 5780 ): each is asked as is,
/// to answer from another port, and from another address and port. An answer from elsewhere that comes in: the router lets in
/// what it did not ask for - `Open`. Two servers that tell another address of theirs answered as is, none from elsewhere: it lets
/// in only what it asked for - `Picky`. A server that does not do what is asked answers from where it was asked: no evidence.
/// The transaction id: byte 18 - how it was asked, byte 19 - the index of the server.
fn filtering(udp: &UdpSocket, servers: &[SocketAddr]) -> Router {
    let n = servers.len().min(256);
    let mut request = [0u8; 28];
    request[..2].copy_from_slice(&1u16.to_be_bytes()); // Binding Request
    request[4..8].copy_from_slice(&MAGIC.to_be_bytes());
    request[20..24].copy_from_slice(&[0x00, 0x03, 0x00, 0x04]); // CHANGE-REQUEST, its flags in byte 27
    if n == 0 || getrandom::fill(&mut request[8..18]).is_err() || udp.set_read_timeout(Some(Duration::from_millis(50))).is_err() {
        return Router::Unknown;
    }
    let mut able = [false; 256]; // answered as is, and told another address of its own
    let started = Instant::now();
    let mut sent = started - RESEND;
    let mut b = [0u8; 512];
    while started.elapsed() < FILTERING {
        if sent.elapsed() >= RESEND {
            for (i, s) in servers[..n].iter().enumerate() {
                request[19] = i as u8;
                // as is; from another port; from another address and port
                for (how, flags) in [(0u8, 0u8), (1, 0x02), (2, 0x06)] {
                    request[18] = how;
                    request[3] = if how == 0 { 0 } else { 8 };
                    request[27] = flags;
                    let _ = udp.send_to(&request[..if how == 0 { 20 } else { 28 }], s);
                }
            }
            sent = Instant::now();
        }
        let Ok((len, from)) = udp.recv_from(&mut b) else { continue }; // the time out, or an ICMP of a closed port ( Windows )
        let i = b[19] as usize;
        if len < 20 || b[..2] != [0x01, 0x01] || b[8..18] != request[8..18] || i >= n {
            continue;
        }
        if b[18] != 0 && from != servers[i] {
            return Router::Open;
        }
        if b[18] == 0 && from == servers[i] && elsewhere(&b[..len]) {
            able[i] = true;
        }
    }
    if able.iter().filter(|a| **a).count() >= 2 { Router::Picky } else { Router::Unknown }
}

/// Whether a Binding Success Response tells another address of its server: OTHER-ADDRESS ( 0x802C ), or CHANGED-ADDRESS ( 0x0005 )
/// of an old server.
fn elsewhere(b: &[u8]) -> bool {
    let mut at = 20;
    while at + 4 <= b.len() {
        let kind = u16::from_be_bytes([b[at], b[at + 1]]);
        if kind == 0x802C || kind == 0x0005 {
            return true;
        }
        at += 4 + (u16::from_be_bytes([b[at + 2], b[at + 3]]) as usize).div_ceil(4) * 4;
    }
    false
}

/// The addresses the internet sees `udp` at, by the servers that answered at the start: in the order they answer now, each once,
/// `SEEN` at most; none - none answered.
fn reflexive(udp: &Wire, stun: &[SocketAddr]) -> Vec<SocketAddr> {
    let mut seen = Vec::with_capacity(SEEN);
    for (_, a, _) in ask(udp, stun, ASKING) {
        if seen.len() < SEEN && !seen.contains(&a) {
            seen.push(a);
        }
    }
    seen
}

/// Binding requests of STUN from `udp` to `servers` - again every `RESEND` to the ones still silent - until each answered or
/// `window` passed. Each answer in the order they came: the index of its server, the address it saw `udp` at, how long it took.
/// The last byte of the transaction id is the index of the server: 256 servers at most.
fn ask(udp: &Wire, servers: &[SocketAddr], window: Duration) -> Vec<(usize, SocketAddr, Duration)> {
    let n = servers.len().min(256);
    let mut answers = Vec::with_capacity(n);
    let mut request = [0u8; 20];
    request[..2].copy_from_slice(&1u16.to_be_bytes()); // Binding Request, no attributes
    request[4..8].copy_from_slice(&MAGIC.to_be_bytes());
    if n == 0 || getrandom::fill(&mut request[8..19]).is_err() || udp.udp.set_read_timeout(Some(Duration::from_millis(50))).is_err() {
        return answers;
    }
    let mut answered = [false; 256];
    let started = Instant::now();
    let mut sent = started - RESEND;
    let mut b = [0u8; 512];
    while answers.len() < n && started.elapsed() < window {
        if sent.elapsed() >= RESEND {
            for (i, s) in servers[..n].iter().enumerate().filter(|(i, _)| !answered[*i]) {
                request[19] = i as u8;
                let _ = udp.send_to(&request, *s);
            }
            sent = Instant::now();
        }
        let Ok((len, from)) = udp.recv_from(&mut b) else { continue }; // the time out, or an ICMP of a closed port ( Windows )
        let i = b[19] as usize;
        if len < 20 || b[..2] != [0x01, 0x01] || b[8..19] != request[8..19] || i >= n || answered[i] || servers[i] != from {
            continue;
        }
        if let Some(a) = mapped(&b[..len]) {
            answered[i] = true;
            answers.push((i, a, started.elapsed()));
        }
    }
    answers
}

/// The magic cookie of STUN: in each message, and the mask of XOR-MAPPED-ADDRESS.
const MAGIC: u32 = 0x2112_A442;

/// The IPv4 address a Binding Success Response says it saw: its XOR-MAPPED-ADDRESS ( 0x0020 ), else the MAPPED-ADDRESS ( 0x0001 )
/// of an old server.
fn mapped(b: &[u8]) -> Option<SocketAddr> {
    let mut plain = None;
    let mut at = 20;
    while at + 4 <= b.len() {
        let kind = u16::from_be_bytes([b[at], b[at + 1]]);
        let len = u16::from_be_bytes([b[at + 2], b[at + 3]]) as usize;
        let v = &b[at + 4..(at + 4 + len).min(b.len())];
        if (kind == 0x0020 || kind == 0x0001) && v.len() >= 8 && v[1] == 0x01 {
            let port = u16::from_be_bytes([v[2], v[3]]);
            let ip = u32::from_be_bytes([v[4], v[5], v[6], v[7]]);
            if kind == 0x0020 {
                return Some(SocketAddr::new(IpAddr::V4(Ipv4Addr::from(ip ^ MAGIC)), port ^ (MAGIC >> 16) as u16));
            }
            plain = Some(SocketAddr::new(IpAddr::V4(Ipv4Addr::from(ip)), port));
        }
        at += 4 + len.div_ceil(4) * 4;
    }
    plain
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A viewer has two meetings at once, all of them eight; a place is given back when the meeting ends.
    #[test]
    fn the_meetings_are_counted() {
        let (a, b) = (0xD1D1_0001usize, 0xD1D1_0002usize);
        let first = Meeting::take(a).expect("the first");
        let second = Meeting::take(a).expect("the second");
        assert!(Meeting::take(a).is_none());
        assert!(Meeting::take(b).is_some()); // another viewer
        drop(first);
        let again = Meeting::take(a);
        assert!(again.is_some());
        drop((second, again));
        assert!(!MEETING_OF.lock().unwrap().contains(&a));
        // all the viewers together: no more than `MEETINGS`
        let crowd: Vec<Option<Meeting>> = (0..MEETINGS * 2).map(|i| Meeting::take(0xD1D1_1000 + i / MEETINGS_EACH)).collect();
        assert!(crowd.iter().filter(|m| m.is_some()).count() <= MEETINGS);
        assert!(crowd.last().unwrap().is_none());
    }

    #[test]
    fn the_lines_go_and_come_back() {
        let card = Card {
            ufrag:      "aB3x".into(),
            pwd:        "Qw4rT9yU1iO0pLkJhGfDsA".into(),
            print:      [7; 32],
            candidates: vec!["203.0.113.7:51234".parse().unwrap(), "[2001:db8::1]:40000".parse().unwrap()],
            token:      "K7QM2XHP9RTA4WZD8CNE".into(),
            picky:      true,
        };
        let answer = card.line(true);
        assert!(answer.starts_with("rd1a."));
        assert_eq!(Card::of(&answer, true), Some(card.clone()));
        assert_eq!(Card::of(&answer, false), None);
        let offer = card.line(false);
        assert_eq!(Card::of(&offer, false).map(|c| (c.token, c.picky)), Some((String::new(), false)));
        // an answer of a machine before the flags: not picky
        let bytes = unbase64url(&answer["rd1a.".len()..]).unwrap();
        let old = format!("rd1a.{}", base64url(&bytes[..bytes.len() - 1]));
        assert_eq!(Card::of(&old, true).map(|c| c.picky), Some(false));
        assert_eq!(Card::of("rd1a.!!!", true), None);
        assert!(answer.len() < 160, "{}", answer.len());
    }

    #[test]
    fn the_address_a_stun_server_saw() {
        // 203.0.113.7:51234 under the cookie, after an attribute of another kind; the plain one of an old server
        let mut b = vec![0x01, 0x01, 0, 24, 0x21, 0x12, 0xA4, 0x42];
        b.extend_from_slice(&[9; 12]);
        b.extend_from_slice(&[0x80, 0x22, 0, 3, b'a', b'b', b'c', 0]); // SOFTWARE, padded
        let port = 51234u16 ^ 0x2112;
        let ip = u32::from(Ipv4Addr::new(203, 0, 113, 7)) ^ MAGIC;
        b.extend_from_slice(&[0, 0x20, 0, 8, 0, 0x01]);
        b.extend_from_slice(&port.to_be_bytes());
        b.extend_from_slice(&ip.to_be_bytes());
        assert_eq!(mapped(&b), Some("203.0.113.7:51234".parse().unwrap()));
        let mut old = b[..20].to_vec();
        old.extend_from_slice(&[0, 0x01, 0, 8, 0, 0x01, 0xC8, 0x22, 198, 51, 100, 9]);
        assert_eq!(mapped(&old), Some("198.51.100.9:51234".parse().unwrap()));
        assert_eq!(mapped(&b[..20]), None);
        assert!(!elsewhere(&b));
        let mut told = b.clone();
        told.extend_from_slice(&[0x80, 0x2C, 0, 8, 0, 0x01, 0x0D, 0x97, 198, 51, 100, 10]); // OTHER-ADDRESS 198.51.100.10:3479
        assert!(elsewhere(&told));
    }

    // ── the meeting of two `str0m` over a link of simulated delay and speed, in time of its own ──

    use std::cmp::Reverse;
    use std::collections::{BinaryHeap, HashSet};

    /// One side of the simulated meeting: its `Rtc`, the addresses it has, what it heard.
    struct Side {
        rtc:     Rtc,
        at:      Vec<SocketAddr>,
        channel: ChannelId,
        /// The time `rtc` asked to be woken at.
        wake:    Instant,
        states:  Vec<(Duration, IceConnectionState)>,
        got:     usize,
        /// When its data channel opened, and when the last byte came.
        opened:  Option<Duration>,
        last:    Duration,
    }

    /// The machine ( side 0, as `prepare` and `run` make it ) and the page ( side 1: controlling, the server of DTLS ) joined by a
    /// link of `delay` each way and `rate` bits a second each way. Time is a counter: a test of seconds takes milliseconds.
    struct Sim {
        start: Instant,
        now:   Instant,
        side:  [Side; 2],
        /// On its way: the time it arrives, a number for the order, the side it goes to, the datagram, from, to.
        wire:  BinaryHeap<Reverse<(Instant, u64, usize, Vec<u8>, SocketAddr, SocketAddr)>>,
        sent:  u64,
        delay: Duration,
        rate:  u64,
        /// A side's link is busy sending until.
        busy:  [Instant; 2],
        /// An address that nothing reaches and nothing leaves ( a network that is gone ).
        dead:  HashSet<SocketAddr>,
        /// What side 0 has to send to side 1: bytes left.
        left:  usize,
        /// The most a side's data channel holds: str0m's cap of the data in flight.
        cap:   usize,
    }

    impl Sim {
        fn new(cap: usize, delay: Duration, rate: u64) -> Sim {
            let now = Instant::now();
            let (a, b): (SocketAddr, SocketAddr) = ("192.0.2.1:5000".parse().unwrap(), "198.51.100.2:6000".parse().unwrap());
            let build = || Rtc::builder().set_sctp_max_buffered_amount(cap).build(now);
            let (mut machine, mut page) = (build(), build());
            machine.add_local_candidate(Candidate::host(a, "udp").unwrap());
            machine.add_remote_candidate(Candidate::host(b, "udp").unwrap());
            page.add_local_candidate(Candidate::host(b, "udp").unwrap());
            page.add_remote_candidate(Candidate::host(a, "udp").unwrap());
            let config = |_| ChannelConfig { label: "rdp".into(), ordered: true, reliability: Reliability::Reliable, negotiated: Some(CHANNEL), protocol: String::new() };
            let (mut m, mut p) = (machine.direct_api(), page.direct_api());
            let (cm, cp) = (m.local_ice_credentials(), p.local_ice_credentials());
            let (fm, fp) = (m.local_dtls_fingerprint().clone(), p.local_dtls_fingerprint().clone());
            m.set_ice_controlling(false);
            p.set_ice_controlling(true);
            m.set_remote_ice_credentials(cp);
            p.set_remote_ice_credentials(cm);
            m.set_remote_fingerprint(fp);
            p.set_remote_fingerprint(fm);
            let (chm, chp) = (m.create_data_channel(config(0)), p.create_data_channel(config(0)));
            // the page is a browser: DTLS and SCTP wait for the machine from the start
            p.start_dtls(false).unwrap();
            p.start_sctp(false);
            let side = |rtc, at, channel| Side { rtc, at: vec![at], channel, wake: now, states: Vec::new(), got: 0, opened: None, last: Duration::ZERO };
            Sim {
                start: now,
                now,
                side: [side(machine, a, chm), side(page, b, chp)],
                wire: BinaryHeap::new(),
                sent: 0,
                delay,
                rate,
                busy: [now; 2],
                dead: HashSet::new(),
                left: 0,
                cap,
            }
        }

        fn elapsed(&self) -> Duration {
            self.now - self.start
        }

        /// Everything both sides have to say now is said; their next wake-ups are noted.
        fn drain(&mut self) {
            for i in 0..2 {
                loop {
                    match self.side[i].rtc.poll_output().unwrap() {
                        Output::Timeout(t) => {
                            self.side[i].wake = t;
                            break;
                        }
                        Output::Transmit(t) => {
                            let (to, from) = (t.destination, t.source);
                            let bytes = t.contents.to_vec();
                            // the link: one after another at its speed, then the delay
                            let begins = self.busy[i].max(self.now);
                            let done = begins + Duration::from_nanos(bytes.len() as u64 * 8 * 1_000_000_000 / self.rate);
                            self.busy[i] = done;
                            let target = 1 - i;
                            if !self.dead.contains(&to) && !self.dead.contains(&from) && self.side[target].at.contains(&to) {
                                self.sent += 1;
                                self.wire.push(Reverse((done + self.delay, self.sent, target, bytes, from, to)));
                            }
                        }
                        Output::Event(e) => {
                            let at = self.now - self.start;
                            let s = &mut self.side[i];
                            match e {
                                Event::IceConnectionStateChange(st) => {
                                    s.states.push((at, st));
                                    // as `run` does: the machine starts DTLS and SCTP when ICE meets
                                    if i == 0 && matches!(st, IceConnectionState::Connected | IceConnectionState::Completed) && s.states.iter().filter(|(_, x)| matches!(x, IceConnectionState::Connected | IceConnectionState::Completed)).count() == 1 {
                                        let mut api = s.rtc.direct_api();
                                        api.start_dtls(true).unwrap();
                                        api.start_sctp(true);
                                    }
                                }
                                Event::ChannelOpen(id, _) if id == s.channel => s.opened = Some(at),
                                Event::ChannelData(d) => {
                                    s.got += d.data.len();
                                    s.last = at;
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
        }

        /// Side 0 writes what it has left as the loop of `run` does: pieces of `PIECE`, while the channel takes them.
        fn pump(&mut self) {
            let s = &mut self.side[0];
            while self.left > 0 && s.opened.is_some() {
                let piece = vec![7u8; PIECE.min(self.left)];
                let Some(mut c) = s.rtc.channel(s.channel) else { break };
                if c.buffered_amount() > self.cap || !c.write(true, &piece).unwrap() {
                    break;
                }
                self.left -= piece.len();
            }
        }

        /// The meeting goes on until `done` says so, or `limit` of its time passes: true - `done`.
        fn go(&mut self, limit: Duration, done: impl Fn(&Sim) -> bool) -> bool {
            for _ in 0..5_000_000 {
                self.pump();
                self.drain();
                if done(self) {
                    return true;
                }
                if self.elapsed() > limit {
                    return false;
                }
                // the next thing: a datagram arrives, or a side wants to be woken
                let next = self.wire.peek().map(|Reverse((t, ..))| *t).into_iter().chain([self.side[0].wake, self.side[1].wake]).min().unwrap();
                self.now = self.now.max(next);
                while self.wire.peek().is_some_and(|Reverse((t, ..))| *t <= self.now) {
                    let Reverse((_, _, to, bytes, from, at)) = self.wire.pop().unwrap();
                    if self.dead.contains(&at) || self.dead.contains(&from) {
                        continue;
                    }
                    if let Ok(r) = Receive::new(Protocol::Udp, from, at, &bytes) {
                        self.side[to].rtc.handle_input(Input::Receive(self.now, r)).unwrap();
                    }
                }
                for i in 0..2 {
                    if self.side[i].wake <= self.now {
                        self.side[i].rtc.handle_input(Input::Timeout(self.now)).unwrap();
                    }
                }
            }
            panic!("the meeting does not stop");
        }

        fn open(&self) -> bool {
            self.side.iter().all(|s| s.opened.is_some())
        }
    }

    /// Mbit/s of `bytes` sent by the machine to the page over a link of `rtt`, `mbit` Mbit/s each way, the channel holding `cap`.
    fn speed(cap: usize, rtt: u64, mbit: u64, bytes: usize) -> f64 {
        let mut sim = Sim::new(cap, Duration::from_millis(rtt / 2), mbit * 1_000_000);
        assert!(sim.go(Duration::from_secs(60), Sim::open), "the channel did not open");
        sim.left = bytes;
        let from = sim.elapsed();
        assert!(sim.go(Duration::from_secs(600), |s| s.side[1].got >= bytes), "stopped at {} of {bytes}", sim.side[1].got);
        bytes as f64 * 8.0 / (sim.side[1].last - from).as_secs_f64() / 1e6
    }

    /// What the data channel carries over a link, with the cap of `str0m` as it was ( 128 KiB ) and as it is now: `HIGH`.
    /// `cargo test --lib speed_of_the_channel -- --nocapture`
    #[test]
    fn speed_of_the_channel() {
        let (before, after) = (128 * 1024, HIGH);
        let mut table = String::new();
        for rtt in [10, 50, 100, 200] {
            let (a, b) = (speed(before, rtt, 200, 6 << 20), speed(after, rtt, 200, 6 << 20));
            table += &format!("  RTT {rtt:>3} ms, link 200 Mbit/s: {a:>6.1} Mbit/s with 128 KiB, {b:>6.1} Mbit/s with {} KiB\n", HIGH >> 10);
            assert!(b > a * 1.5 || rtt <= 10, "{table}");
        }
        println!("{table}");
    }

    /// The page goes from one network to another: the old address is silent, a new one speaks - the same meeting goes on from it,
    /// its channel and what it carries untouched. The machine is the controlled side: it moves to a pair only when the page
    /// nominates it and its own check of the pair was answered - the code of `is`, `evaluate_nomination` - so a datagram from a
    /// new address alone moves nothing.
    #[test]
    fn the_page_changes_its_address() {
        let mut sim = Sim::new(HIGH, Duration::from_millis(25), 50_000_000);
        assert!(sim.go(Duration::from_secs(60), Sim::open));
        let (old, new): (SocketAddr, SocketAddr) = (sim.side[1].at[0], "203.0.113.9:7000".parse().unwrap());
        // some data first
        sim.left = 1 << 20;
        assert!(sim.go(Duration::from_secs(60), |s| s.side[1].got >= 1 << 20));
        // the old network is gone; the new address of the page is a candidate of it, and its checks go out from there
        sim.dead.insert(old);
        sim.side[1].at.push(new);
        sim.side[1].rtc.add_local_candidate(Candidate::host(new, "udp").unwrap());
        let gone = sim.elapsed();
        sim.left = 4 << 20;
        let got = sim.side[1].got;
        let back = sim.go(Duration::from_secs(120), |s| s.side[1].got >= got + (4 << 20));
        let states: Vec<_> = sim.side[0].states.iter().map(|(t, s)| format!("{:.1}s {s:?}", t.as_secs_f64())).collect();
        println!("the machine saw: {states:?}; the address changed at {:.1}s, all came at {:.1}s", gone.as_secs_f64(), sim.elapsed().as_secs_f64());
        assert!(back, "the data did not go on from the new address: {states:?}");
        // str0m as the page keeps its old pair until ICE gives it up, some 20 s; a browser moves much sooner. What counts is that
        // the machine follows whenever the page does, and is not left `Disconnected`
        assert!(matches!(sim.side[0].states.last(), Some((_, IceConnectionState::Connected | IceConnectionState::Completed))), "{states:?}");
    }

    #[test]
    fn the_silence_ends_the_meeting_in_its_time() {
        let t = Instant::now();
        let mut s = Silence::default();
        assert!(!s.over(t) && s.until().is_none());
        assert!(!s.ends());
        assert!(s.begins(t)); // the first time: told
        assert!(!s.begins(t + Duration::from_secs(3))); // again: not, and the start stays
        assert!(!s.over(t + GRACE - Duration::from_millis(1)));
        assert!(s.over(t + GRACE));
        assert_eq!(s.until(), Some(t + GRACE));
        assert!(s.ends()); // the page came back
        assert!(!s.over(t + GRACE * 2) && s.begins(t + GRACE * 2));
    }

    #[test]
    fn both_families_on_one_socket() {
        let v4: SocketAddr = "203.0.113.7:51234".parse().unwrap();
        let v6: SocketAddr = "[2001:db8::1]:40000".parse().unwrap();
        assert_eq!(mapped6(v4), "[::ffff:203.0.113.7]:51234".parse::<SocketAddr>().unwrap());
        assert_eq!(plain(mapped6(v4)), v4);
        assert_eq!((mapped6(v6), plain(v6)), (v6, v6));
        assert!(public6("2001:db8::1".parse().unwrap()) && public6("2a00:1450::1".parse().unwrap()));
        for not in ["fe80::1", "fd00::1", "fc00::1", "::1", "::", "::ffff:10.0.0.1", "ff02::1"] {
            assert!(!public6(not.parse().unwrap()), "{not}");
        }
    }

    /// A socket of both families takes a datagram of each, and its sender is told as IPv4 for IPv4; where the system has no IPv6
    /// the test ends there.
    #[test]
    fn a_dual_socket_hears_both() {
        let Ok(wire) = Wire::bind(true) else { return };
        let port = wire.udp.local_addr().unwrap().port();
        wire.udp.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let v4 = sockets::udp((Ipv4Addr::LOCALHOST, 0).into()).unwrap();
        v4.send_to(b"four", (Ipv4Addr::LOCALHOST, port)).unwrap();
        let mut b = [0u8; 16];
        let (n, from) = wire.recv_from(&mut b).unwrap();
        assert_eq!((&b[..n], from), (&b"four"[..], v4.local_addr().unwrap()));
        if let Ok(v6) = sockets::udp((Ipv6Addr::LOCALHOST, 0).into()) {
            v6.send_to(b"six", (Ipv6Addr::LOCALHOST, port)).unwrap();
            let (n, from) = wire.recv_from(&mut b).unwrap();
            assert_eq!((&b[..n], from), (&b"six"[..], v6.local_addr().unwrap()));
        }
        // and what it sends to an IPv4 address arrives as from it
        v4.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        wire.send_to(b"back", v4.local_addr().unwrap()).unwrap();
        let (n, from) = v4.recv_from(&mut b).unwrap();
        assert_eq!((&b[..n], from.port()), (&b"back"[..], port));
    }

    #[test]
    fn the_buffers_of_the_socket_are_asked_for() {
        let wire = Wire::bind(false).unwrap();
        let s = socket2::SockRef::from(&wire.udp);
        // the system may give less than asked ( Linux: its limit ), never the 64 KiB of an old default of Windows
        assert!(s.recv_buffer_size().unwrap() >= 200 * 1024, "{}", s.recv_buffer_size().unwrap());
    }

    /// The machine as `run` is, over real sockets of this computer, with a page of `str0m` of its own: ICE, DTLS, SCTP, the data
    /// channel bridged to a server that echoes - what the page sends comes back whole.
    #[test]
    fn a_meeting_over_real_sockets() {
        meeting_over_real_sockets(false);
    }

    /// The same where the page is reached at an address of IPv6 - `::1` stands for the public one: the one socket of both families.
    #[test]
    fn a_meeting_over_real_sockets_by_ipv6() {
        meeting_over_real_sockets(true);
    }

    fn meeting_over_real_sockets(v6: bool) {
        const TOTAL: usize = 3 << 20;
        // the server of the sessions: echoes
        let bridge = std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let bridge_at = bridge.local_addr().unwrap();
        thread::spawn(move || {
            while let Ok((mut s, _)) = bridge.accept() {
                // reads at once what comes, writes it back as it can: the server of the sessions does not wait for the machine
                let (back, queue) = mpsc::channel::<Vec<u8>>();
                let mut w = s.try_clone().unwrap();
                thread::spawn(move || queue.iter().for_each(|b| drop(w.write_all(&b))));
                thread::spawn(move || {
                    let mut b = vec![0u8; 1 << 16];
                    while let Ok(n @ 1..) = s.read(&mut b) {
                        let _ = back.send(b[..n].to_vec());
                    }
                });
            }
        });
        // the page: a socket on the address of this computer, its credentials
        let ip = if v6 { IpAddr::V6(Ipv6Addr::LOCALHOST) } else { crate::session::here_ip().unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST)) };
        let Ok(sock) = sockets::udp((ip, 0).into()) else { return }; // no IPv6 on this computer: nothing to test
        let me = sock.local_addr().unwrap();
        let mut page = new_rtc(Instant::now());
        page.add_local_candidate(Candidate::host(me, "udp").unwrap());
        let mut api = page.direct_api();
        let creds = api.local_ice_credentials();
        let print: [u8; 32] = api.local_dtls_fingerprint().bytes.as_slice().try_into().unwrap();
        let offer = Card { ufrag: creds.ufrag.clone(), pwd: creds.pass.clone(), print, candidates: vec![me], token: String::new(), picky: false };
        let ready = prepare_at(&Card::of(&offer.line(false), false).unwrap(), "TOKEN", &[], Router::Open, v6.then_some(Ipv6Addr::LOCALHOST)).unwrap();
        if v6 && !ready.wire.dual {
            return; // the system gives no socket of both families
        }
        let answer = Card::of(&ready.line, true).unwrap();
        assert_eq!(answer.token, "TOKEN");
        assert_eq!(ready.local6.is_some(), v6);
        assert_eq!(answer.candidates.iter().any(SocketAddr::is_ipv6), v6);
        let ch = {
            api.set_ice_controlling(true);
            api.set_remote_ice_credentials(IceCreds { ufrag: answer.ufrag.clone(), pass: answer.pwd.clone() });
            api.set_remote_fingerprint(Fingerprint { hash_func: "sha-256".into(), bytes: answer.print.to_vec() });
            api.start_dtls(false).unwrap();
            api.start_sctp(false);
            api.create_data_channel(ChannelConfig { label: "rdp".into(), ordered: true, reliability: Reliability::Reliable, negotiated: Some(CHANNEL), protocol: String::new() })
        };
        for a in &answer.candidates {
            page.add_remote_candidate(Candidate::host(*a, "udp").unwrap());
        }
        let machine = thread::spawn(move || run(ready, &[me], bridge_at, &[]));

        let data: Vec<u8> = (0..TOTAL).map(|i| (i * 31 + i / 251) as u8).collect();
        let (mut sent, mut got, mut open, mut closed) = (0, Vec::with_capacity(TOTAL), false, false);
        let deadline = Instant::now() + Duration::from_secs(60);
        let mut b = vec![0u8; 1 << 16];
        let mut closing = None;
        while Instant::now() < deadline && closing.is_none_or(|t: Instant| t.elapsed() < Duration::from_millis(1500)) {
            if open && sent < TOTAL {
                while sent < TOTAL {
                    let piece = &data[sent..(sent + PIECE).min(TOTAL)];
                    let Some(mut c) = page.channel(ch) else { break };
                    if !c.write(true, piece).unwrap() {
                        break;
                    }
                    sent += piece.len();
                }
            }
            let wake = loop {
                match page.poll_output().unwrap() {
                    Output::Timeout(t) => break t,
                    Output::Transmit(t) => drop(sock.send_to(&t.contents, t.destination)),
                    Output::Event(Event::ChannelOpen(id, _)) if id == ch => open = true,
                    Output::Event(Event::ChannelData(d)) => got.extend_from_slice(&d.data),
                    Output::Event(Event::ChannelClose(_)) => closed = true,
                    Output::Event(_) => {}
                }
            };
            if got.len() >= TOTAL && closing.is_none() {
                page.direct_api().close_data_channel(ch);
                closing = Some(Instant::now());
            }
            sock.set_read_timeout(Some(wake.saturating_duration_since(Instant::now()).clamp(Duration::from_millis(1), Duration::from_millis(20)))).unwrap();
            match sock.recv_from(&mut b) {
                Ok((n, from)) => {
                    if let Ok(r) = Receive::new(Protocol::Udp, from, me, &b[..n]) {
                        page.handle_input(Input::Receive(Instant::now(), r)).unwrap();
                    }
                }
                Err(_) => page.handle_input(Input::Timeout(Instant::now())).unwrap(),
            }
        }
        assert!(open, "the channel did not open");
        assert_eq!(got.len(), TOTAL, "the echo came back in part");
        assert!(got == data, "the echo differs");
        let _ = closed;
        // the machine ends by itself once the channel is closed
        let started = Instant::now();
        assert!(machine.join().unwrap().is_ok());
        assert!(started.elapsed() < Duration::from_secs(CLOSING.as_secs() + 3), "{:?}", started.elapsed());
    }

    /// Windows: a datagram sent to a closed port comes back as an ICMP, and a plain socket reads it as an error of its next read
    /// ( `ConnectionReset` ); the socket of a meeting does not.
    #[cfg(windows)]
    #[test]
    fn a_closed_port_is_no_error_of_the_next_read() {
        let closed = sockets::udp((Ipv4Addr::LOCALHOST, 0).into()).unwrap().local_addr().unwrap(); // bound, then dropped
        let (plain, tuned) = (Wire::of(sockets::udp((Ipv4Addr::UNSPECIFIED, 0).into()).unwrap()), Wire::bind(false).unwrap());
        let mut b = [0u8; 16];
        let mut kinds = Vec::new();
        for w in [&plain, &tuned] {
            w.udp.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
            w.send_to(b"x", closed).unwrap();
            kinds.push(w.recv_from(&mut b).unwrap_err().kind());
        }
        assert_eq!(kinds[0], io::ErrorKind::ConnectionReset, "a plain socket: the reason of the ioctl");
        assert_ne!(kinds[1], io::ErrorKind::ConnectionReset, "{kinds:?}");
    }
}

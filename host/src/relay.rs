// The meeting through a relay of AdHoc Relay: the machine behind its NAT, the viewer behind another. The protocol is the one of the
// AdHoc runtime ( lib/network/TCP/relay.rs, README of AdHoc Relay, "In your own program" ): the machine binds a port of meeting
// with its key - no key travels, a packet names it by its id and carries what the key says -, knocks at it and dials it from one
// source port; the viewer dials the same port, the relay sends its SYN on to the machine, and the two meet. Here: the line as the
// owner of the relay gives it, taken apart for the menu, and what the machine does with a connection that met - the server of the
// session takes it as if accepted ( `start` ), or it is joined to another server of this computer, Windows Remote Desktop
// say ( `forward` ). The line is a key, 👉, the relay and its port of requests, 👉; or, of a relay whose address changes, 🌐 and
// each read key, 👉 and the relay that keeps its record, then 🌐 and the port of the relay. The signs may be typed as > and @.
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

// every socket and every name through the runtime: one socket past it puts an LSP of Winsock into the process ( sockets, names )
use crate::lib::network::sockets;
use crate::lib::network::names;
use crate::lib::network::TCP::Server;
use crate::lib::network::TCP::relay;

/// The port of requests of a relay when none is given: the first port of the range AdHoc Relay installs.
pub const ASKS: u16 = 40000;

/// The length of a key: the password of a relay, the key of a fixed port or of a user, a read key.
pub const KEY: usize = 16;

/// Where the relay is.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Where {
    /// Itself: a name or an address, and its port of requests.
    Point(String, u16),
    /// Read where its record is kept, in this order: the read key, the relay of fixed address - a name or an address -, its
    /// port of requests; and the port of requests of the relay itself: the record has its address alone.
    Read(Vec<([u8; KEY], String, u16)>, u16),
}

impl Where {
    /// The rest of the line, without its key, as it is kept and passed on: in the signs of the keyboard, the ports put in, 👉 last.
    pub fn line(&self) -> String {
        match self {
            Where::Point(point, port) => format!(">{point}:{port}>"),
            Where::Read(reads, port) => Self::reads(reads, *port),
        }
    }

    /// The line of the viewer before its `/`, in the signs of the keyboard: of a relay whose address is read, the same reads and,
    /// after the last 🌐, the port of meeting - it stays when the address changes ( `docs/client-lines.tsv` of AdHoc Relay ); of a
    /// relay itself, none: the line is its address and the port of meeting.
    pub fn client(&self, meeting: u16) -> Option<String> {
        match self {
            Where::Point(..) => None,
            Where::Read(reads, _) => Some(Self::reads(reads, meeting)),
        }
    }

    fn reads(reads: &[([u8; KEY], String, u16)], port: u16) -> String {
        format!("{}@{port}>", reads.iter().map(|(k, point, asks)| format!("@{}>{point}:{asks}", String::from_utf8_lossy(k))).collect::<String>())
    }
}

/// Does a page read the address of the relay at a keeper of `reads`: one read over HTTP, in turn, as the page reads it ( README of
/// AdHoc Relay, "A read from a browser" ) - a page sends no UDP, and the keeper answers over HTTP only when its owner turned it on.
fn page_reads(reads: &[([u8; KEY], String, u16)]) -> bool {
    reads.iter().any(|(key, keeper, port)| read_over_http(key, keeper, *port).is_some())
}

/// The address a keeper answers over HTTP, and the minutes since the relay wrote it; None - no answer, or not signed by the read key.
fn read_over_http(key: &[u8], keeper: &str, port: u16) -> Option<(std::net::Ipv4Addr, u8)> {
    use std::io::{Read, Write};
    const WAIT: Duration = Duration::from_secs(2);
    let to = names::resolve(keeper, port).ok()?.into_iter().find(SocketAddr::is_ipv4)?;
    let mut s = sockets::dial(to, WAIT).ok()?;
    s.set_read_timeout(Some(WAIT)).ok()?;
    let mut nonce = [0u8; 8];
    getrandom::fill(&mut nonce).ok()?;
    let ask: String = relay::read_packet(key, &nonce).iter().map(|b| format!("{b:02x}")).collect();
    s.write_all(format!("GET /{ask} HTTP/1.1\r\nHost: {keeper}\r\n\r\n").as_bytes()).ok()?;
    // the keeper closes once it answered: the header, then 13 bytes
    let mut got = Vec::with_capacity(256);
    s.take(1024).read_to_end(&mut got).ok()?;
    let body = got.windows(4).position(|w| w == b"\r\n\r\n")? + 4;
    relay::read_answer(key, &nonce, &got[body..])
}

/// What the machine meets its viewer with.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Relay {
    /// The password of the relay, or the key of a fixed port, or of a user: the relay answers the port of each.
    pub key: [u8; KEY],
    pub at:  Where,
}

impl Relay {
    /// A line as its owner gives it - the page of AdHoc Relay copies it so: `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉`,
    /// `Fx2pL8wNq7Rk3mZa🌐Rk8mP2qLx3Vb7NtY👉203.0.113.7:40000🌐...🌐40000👉` - apart, in the signs of the keyboard: the key, when it is
    /// there, and the rest, from the first `>` or `@` on. A key has no 👉 or 🌐, nor a name or an address.
    /// Between its 🌐 the line that a relay of a fixed address gave for this one may stand as it is, `✏️<write key>👀<read key>👉<relay>:<port>`:
    /// the read key and where stay, the write key goes - it is of the relay that writes, not of who reads.
    pub fn given(text: &str) -> (Option<String>, String) {
        let text = plain(text);
        let text = text.split('@').enumerate().map(|(i, part)| {
            if i == 0 {
                return part;
            }
            let read = part.trim_start();
            let read = match read.strip_prefix('!').and_then(|w| Some((w.get(..KEY)?, w.get(KEY..)?))) {
                Some((write, rest)) if Self::key(write).is_some() && rest.starts_with('?') => rest,
                _ => read,
            };
            read.strip_prefix('?').unwrap_or(part)
        }).collect::<Vec<_>>().join("@");
        match text.find(['>', '@']) {
            Some(i) if i > 0 => (Some(text[..i].to_string()), text[i..].to_string()),
            _ => (None, text),
        }
    }

    /// The rest of a line, as `given` makes it: where the relay is; Err - what is wrong with it. `>` first: the relay and its port
    /// of requests; `@` first: the address read, `@` before each `read key>keeper:port` and before the port of the relay; `>` last,
    /// or not; no sign: the relay alone. As every program takes it: docs/lines.tsv of AdHoc Relay.
    pub fn place(rest: &str) -> Result<Where, String> {
        let rest = plain(rest);
        let r = rest.strip_suffix('>').unwrap_or(&rest);
        let (read, r) = if rest.contains(['>', '@']) {
            match (r.strip_prefix('>'), r.strip_prefix('@')) {
                (Some(r), _) => (false, r),
                (_, Some(r)) => (true, r),
                _ => return Err(tr!(RelayErrShape, pretty(&rest))),
            }
        } else {
            (false, r)
        };
        // a port: 1…65535, as a number is written - no zeros in front
        let port = |text: &str| -> Option<u16> {
            (!text.is_empty() && text.len() <= 5 && !text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse().ok()).flatten()
        };
        // a name or an address, and the port after : - `none` when there is none
        let point = |text: &str, none: Option<u16>| -> Option<(String, u16)> {
            let (point, port) = match text.split_once(':') {
                Some((point, p)) => (point, port(p)?),
                None => (text, none?),
            };
            (!point.is_empty() && !point.contains(|c: char| c.is_whitespace() || ":@=,!?>".contains(c))).then(|| (point.to_string(), port))
        };
        // 🌐 between the parts: each where the address is read - a read key 👉 a relay and its port -, and after the last 🌐 the port
        // of the relay
        if read {
            let mut parts: Vec<&str> = r.split('@').collect();
            let at = parts.pop().and_then(port).filter(|_| !parts.is_empty());
            let at = at.ok_or_else(|| tr!(RelayErrReadPort, pretty(r)))?;
            let mut reads = Vec::new();
            for part in parts {
                let part = part.trim();
                let (key, keeper) = part.split_once('>').ok_or_else(|| tr!(RelayErrReadPart, pretty(part)))?;
                let key = Self::key(key).ok_or_else(|| tr!(RelayErrReadKey, key, KEY))?;
                let (keeper, asks) = point(keeper, None).ok_or_else(|| tr!(RelayErrKeeper, keeper))?;
                reads.push((key, keeper, asks));
            }
            return Ok(Where::Read(reads, at));
        }
        match point(r, Some(ASKS)) {
            Some((point, port)) => Ok(Where::Point(point, port)),
            None => Err(tr!(RelayErrPoint, pretty(r))),
        }
    }

    /// The relay of `key` - the password, the key of a fixed port or of a user - and the rest of its line, as `given` makes it.
    pub fn of(key: &str, rest: &str) -> Result<Relay, String> {
        let at = Self::place(rest)?;
        let key = Self::key(key).ok_or_else(|| tr!(RelayErrKey, KEY))?;
        Ok(Relay { key, at })
    }

    /// 16 letters and digits; None - other than that, a space too.
    fn key(text: &str) -> Option<[u8; KEY]> { <[u8; KEY]>::try_from(text.as_bytes()).ok().filter(|k| k.iter().all(u8::is_ascii_alphanumeric)) }
}

impl Relay {
    /// The line whole, as the runtime takes it: the key and the rest of the line.
    pub fn text(&self) -> String { format!("{}{}", String::from_utf8_lossy(&self.key), self.at.line()) }
}

/// A line in the signs of the keyboard: 👉 >, 🌐 @, 👀 ?, ✏️ ! - what makes an emoji coloured, and the colour of skin, left out; the
/// spaces around it too.
pub fn plain(text: &str) -> String {
    let text: String = text.chars().filter(|c| !matches!(c, '\u{FE0F}' | '\u{1F3FB}'..='\u{1F3FF}')).map(|c| match c { '👉' => '>', '🌐' => '@', '👀' => '?', '\u{270F}' => '!', c => c }).collect();
    text.trim().to_string()
}

/// A line as people see it - and as it is kept: the signs of the keyboard as emoji.
pub fn pretty(text: &str) -> String {
    text.chars().map(|c| match c { '>' => "👉".to_string(), '@' => "🌐".to_string(), '?' => "👀".to_string(), '!' => "\u{270F}\u{FE0F}".to_string(), c => c.to_string() }).collect()
}

/// The id of the machine: the machine started again as administrator binds with it - `--relay-id` -, and the relay gives it the
/// port it holds already: the viewer meets it at the same line.
static ID: Mutex<Option<[u8; 8]>> = Mutex::new(None);

/// `--relay-id` of the machine started again: the id in 16 hex digits.
pub fn id() -> Option<String> { ID.lock().unwrap().map(|id| id.iter().map(|b| format!("{b:02x}")).collect()) }

/// `--relay-id` back: the id.
pub fn parse_id(text: &str) -> Option<[u8; 8]> {
    (text.len() == 16 && text.bytes().all(|b| b.is_ascii_hexdigit())).then(|| u64::from_str_radix(text, 16).ok()).flatten().map(u64::to_be_bytes)
}

/// Shows the line for the viewer and meets the viewers from then on: with the id of the start before this one, when there is one.
/// Of a relay whose address is read, the line reads it too, when a page can: it stays the same as the address changes.
pub fn start(relay: Relay, server: Server, id: Option<[u8; 8]>, pass: String) {
    let at = relay.at.clone();
    let mut shown = String::new();
    match server.bind_relay(&relay.text(), move |r| {
        let Some((point, port)) = r.at() else { return };
        // one line for the viewer: where to meet and, after /, the token and the check of the key - the page takes it whole
        let now = format!("{point}:{port}/{pass}");
        let reads = match &at {
            Where::Read(reads, _) => Some(reads),
            Where::Point(..) => None,
        };
        let readable = reads.is_some_and(|reads| page_reads(reads));
        let line = match at.client(port) {
            Some(client) if readable => format!("{}/{pass}", pretty(&client)),
            _ => now.clone(),
        };
        if line == shown {
            if line != now {
                tsay!("🔀", News, RelayNewAddress, now);
            }
            return;
        }
        if !shown.is_empty() {
            tsay!("🔀", News, LineIsNew);
        }
        crate::console::line_to_send(&line);
        if readable {
            tsay!("💡", Quiet, RelayHttps, now);
        } else if reads.is_some() {
            tsay!("💡", Warn, RelayChanges);
        } else if let (Where::Point(_, asks), true) = (&at, shown.is_empty()) {
            // a relay given by its address may be one whose address changes and is kept by a relay of a fixed address: its owner gave
            // the address alone. Read there, the line of the viewer stays the same - the form to give in place of it, said once
            tsay!("💡", Quiet, RelayMayChange, asks);
            tsay!("💡", Quiet, RelayBetween, asks);
        }
        tsay!("👀", Wait, Waiting);
        if shown.is_empty() {
            crate::console::stay_awake();
        }
        shown = line;
    }, id, None) {
        Ok(r) => *ID.lock().unwrap() = Some(r.id),
        Err(e) => tsay!("❌", Bad, RelayError, e),
    }
}

/// The port of Windows Remote Desktop: what the line of a relay to it is for.
pub const MSTSC: u16 = 3389;

/// AdHoc Relay as the way to another server of this computer, or of its network - `to`, such as `127.0.0.1:3389`, Remote Desktop of
/// Windows. Whoever dials the port of meeting, with its own program - Remote Desktop Connection, ssh, a VNC viewer -, is joined to
/// `to`: the bytes go as they are, both ways, the server there checks who comes. Runs as long as the program.
pub fn forward(relay: Relay, to: String) {
    let to_ = to.clone();
    let rdp = to.rsplit_once(':').is_some_and(|(_, p)| p == MSTSC.to_string());
    // nothing there to reach: said at once, the meetings wait for it anyway
    match address(&to) {
        Ok(at) if sockets::dial(at, Duration::from_secs(2)).is_ok() => tsay!("🔌", Good, PortAnswers, to),
        _ if rdp => tsay!("⚠️", Warn, PortNothingRdp, to),
        _ => tsay!("⚠️", Warn, PortNothingYet, to),
    }
    if rdp {
        tsay!("🔑", Warn, RdpGuess);
        tsay!("🔑", Warn, RdpPassword);
    }
    let mut first = true;
    let shown = move |r: &relay::Relay| {
        let Some((point, port)) = r.at() else { return };
        if !first {
            tsay!("🔀", News, LineIsNew);
        }
        if rdp {
            tsay!("🖥️", News, ReachRdp);
        } else {
            tsay!("🔗", News, ReachProgram, to_);
        }
        crate::console::line_to_send(&format!("{point}:{port}"));
        tsay!("👀", Wait, Waiting);
        if first {
            crate::console::stay_awake();
        }
        first = false;
    };
    let took = move |stream: TcpStream| {
        let to = to.clone();
        // whoever dials the port of meeting is joined at once: only so many at a time - each takes two threads and a socket of the server
        let Some(place) = Joined::take() else {
            return say!("⚠️", Warn, "No more than {MAX_JOINED} meetings at a time: one more is let go");
        };
        spawn("forward", move || {
            let _place = place;
            join(stream, &to)
        });
    };
    let told = Arc::new(|_: &dyn std::fmt::Display, e: &(dyn std::error::Error + 'static)| say!("⚠️", Warn, "{e}"));
    match relay::Relay::wait(&relay.text(), shown, took, None, None, "relay", told) {
        // runs as long as the program: the waiting is on a thread of its own
        Ok(_) => loop {
            thread::park();
        },
        Err(e) => tsay!("❌", Bad, RelayError, e),
    }
}

/// The first address of `to` - `host:port`, an IPv6 host in brackets.
fn address(to: &str) -> io::Result<SocketAddr> {
    let (host, port) = to.rsplit_once(':').ok_or_else(|| io::Error::other(format!("no port in {to}")))?;
    let port = port.parse::<u16>().map_err(|_| io::Error::other(format!("not a port: {port}")))?;
    let host = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')).unwrap_or(host);
    names::resolve(host, port)?.into_iter().next().ok_or_else(|| io::Error::other("no such address"))
}

/// The most meetings joined to the server of `forward` at once.
const MAX_JOINED: usize = 64;
/// The time a meeting may be silent both ways, from its beginning, before it is let go: a socket that only holds a place.
const SILENT: Duration = Duration::from_secs(60);

static JOINED: AtomicUsize = AtomicUsize::new(0);

/// A place among the meetings joined: given back when it is dropped.
struct Joined;

impl Joined {
    fn take() -> Option<Joined> {
        if JOINED.fetch_add(1, Ordering::AcqRel) >= MAX_JOINED {
            JOINED.fetch_sub(1, Ordering::AcqRel);
            return None;
        }
        Some(Joined)
    }
}

impl Drop for Joined {
    fn drop(&mut self) { JOINED.fetch_sub(1, Ordering::AcqRel); }
}

/// `came` - a connection that met through the relay - joined to `to` till either side ends.
fn join(came: TcpStream, to: &str) {
    let at = came.peer_addr().map_or_else(|_| "the relay".to_string(), |a| a.to_string());
    let there = match address(to).and_then(|a| sockets::dial(a, Duration::from_secs(5))) {
        Ok(there) => there,
        Err(e) => return tsay!("❌", Bad, CameFailed, at, to, e),
    };
    tsay!("✅", Good, CameJoined, at, to);
    // the relay hands it over non-blocking, as the sockets of its dialing are; `pipe` reads and writes it as blocking
    let _ = came.set_nonblocking(false);
    for (stream, what) in [(&came, "the one who came"), (&there, "the server")] {
        if let Err(e) = stream.set_nodelay(true) {
            say!("⚠️", Quiet, "Through {at}: no TCP_NODELAY on {what}: {}", why(&e));
        }
    }
    let (came_in, there_out) = match (came.try_clone(), there.try_clone()) {
        (Ok(a), Ok(b)) => (a, b),
        (a, b) => return say!("❌", Bad, "Through {at}: no second handle of a connection: {}", why(&a.err().or(b.err()).unwrap())),
    };
    let (came_out, there_in) = (came, there);
    // a meeting that no byte has gone through either way for `SILENT` is let go: it only holds a place
    let spoke = Arc::new(AtomicBool::new(false));
    // each way on a thread of its own: its end is told the other side, which ends in its turn
    let back = thread::Builder::new().name("forward back".into()).spawn({
        let (at, spoke) = (at.clone(), spoke.clone());
        move || pipe(there_in, came_out, &at, "server to the one who came", &spoke)
    });
    let sent = pipe(came_in, there_out, &at, "the one who came to server", &spoke);
    let got = match back {
        Ok(back) => back.join().unwrap_or_else(|_| {
            say!("❌", Bad, "Through {at}: the way back ended in a panic");
            0
        }),
        Err(e) => {
            say!("❌", Bad, "Through {at}: no thread for the way back: {}", why(&e));
            0
        }
    };
    tsay!("👋", Quiet, CameGone, at, bytes(sent), bytes(got));
}

/// A thread of its own for `work`; one the system refuses is said, with its name, and not let pass in silence.
pub(crate) fn spawn(name: &str, work: impl FnOnce() + Send + 'static) {
    if let Err(e) = thread::Builder::new().name(name.into()).spawn(work) {
        say!("❌", Bad, "No thread for {name}: {}", why(&e));
    }
}

/// An error as the diagnostics say it: what Rust calls it, and the code of the system.
fn why(e: &io::Error) -> String {
    match e.raw_os_error() {
        Some(code) => format!("{e} ( {:?}, os error {code} )", e.kind()),
        None => format!("{e} ( {:?} )", e.kind()),
    }
}

/// What `from` gives goes to `to` till `from` ends or either fails, then `to` is told the end: the bytes that went. A failure is said, with
/// the bytes before it and the time, so that a connection that stopped is no silent one. Both streams are of one connection each: a
/// way is the only one that reads `from` and writes `to`.
/// `spoke` - a byte went through either way of the meeting: till then a way that hears nothing for `SILENT` ends; after that, as long as it lives.
fn pipe(mut from: TcpStream, mut to: TcpStream, at: &str, way: &str, spoke: &AtomicBool) -> u64 {
    let began = std::time::Instant::now();
    let (mut buffer, mut n) = (vec![0u8; 64 * 1024], 0u64);
    let _ = from.set_read_timeout(Some(SILENT));
    let ended = loop {
        match from.read(&mut buffer) {
            Ok(0) => break None,
            Ok(read) => {
                if !spoke.swap(true, Ordering::AcqRel) {
                    let _ = from.set_read_timeout(None);
                }
                match to.write_all(&buffer[..read]) {
                    Ok(()) => n += read as u64,
                    Err(e) => break Some(("write", e)),
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            // the other way spoke, and this one has nothing to say yet: it waits as long as the meeting lives
            Err(e) if matches!(e.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut) && spoke.load(Ordering::Acquire) => {
                let _ = from.set_read_timeout(None);
            }
            Err(e) => break Some(("read", e)),
        }
    };
    let took = began.elapsed().as_millis();
    match &ended {
        None => say!("↔️", Quiet, "Through {at}: {way}: ended by its peer after {} in {took} ms", bytes(n)),
        Some((step, e)) => say!("⚠️", Bad, "Through {at}: {way}: the {step} failed after {} in {took} ms: {}", bytes(n), why(e)),
    }
    // the end goes on to the other side; a connection already gone has nothing to be told
    if let Err(e) = to.shutdown(std::net::Shutdown::Write) {
        if e.kind() != io::ErrorKind::NotConnected {
            say!("⚠️", Quiet, "Through {at}: {way}: no end told to the other side: {}", why(&e));
        }
    }
    n
}

fn bytes(n: u64) -> String {
    match n {
        n if n >= 1 << 30 => format!("{:.1} GB", n as f64 / (1u64 << 30) as f64),
        n if n >= 1 << 20 => format!("{:.1} MB", n as f64 / (1u64 << 20) as f64),
        n if n >= 1 << 10 => format!("{:.1} KB", n as f64 / 1024.0),
        n => format!("{n} B"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib_extra::network::net::{TcpListener, TcpStream};
    use std::io::{Read, Write};

    /// A page reads the address at a keeper over HTTP: the answer the read key signed is taken; a keeper with no reads over HTTP - none.
    #[test]
    fn a_page_reads_over_http() {
        let key = *b"Rk8mP2qLx3Vb7NtY";
        // the keeper as AdHoc Relay answers: GET /<the id of the read key, 8 random bytes, in hex>, then the header and 13 bytes
        let keeper = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = keeper.local_addr().unwrap().port();
        let serving = thread::spawn(move || {
            let (mut s, _) = keeper.accept().unwrap();
            let mut got = Vec::new();
            let mut part = [0u8; 512];
            while !got.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = s.read(&mut part).unwrap();
                got.extend_from_slice(&part[..n]);
            }
            let asked: Vec<u8> = (0..16).map(|i| u8::from_str_radix(std::str::from_utf8(&got[5 + i * 2..7 + i * 2]).unwrap(), 16).unwrap()).collect();
            assert_eq!(asked[..8], relay::kid(&key));
            let first = [203, 0, 113, 7, 1];
            let signed = relay::says::<8>(&key, &[b"read", &asked[8..], &first]);
            s.write_all(b"HTTP/1.1 200 OK\r\nAccess-Control-Allow-Origin: *\r\nContent-Type: application/octet-stream\r\nContent-Length: 13\r\nConnection: close\r\n\r\n").unwrap();
            s.write_all(&first).unwrap();
            s.write_all(&signed).unwrap();
        });
        assert_eq!(read_over_http(&key, "127.0.0.1", port), Some((std::net::Ipv4Addr::new(203, 0, 113, 7), 1)));
        serving.join().unwrap();
        // the keeper gone: nothing listens there, as on a relay whose reads over HTTP are off
        assert!(!page_reads(&[(key, "127.0.0.1".into(), port)]));
    }

    /// A connection that met, joined to a server: what goes in comes back, both ways, and the end of one side ends the other.
    #[test]
    fn relay_joins_both_ways() {
        // what each side did and when: told when the test fails, so that a stop is not a silent one
        let trace = Arc::new(Mutex::new(Vec::<String>::new()));
        let began = std::time::Instant::now();
        let note = {
            let trace = trace.clone();
            move |who: &str, what: String| trace.lock().unwrap().push(format!("{:>7} ms  {who}: {what}", began.elapsed().as_millis()))
        };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            // the server of this computer: an echo, upper case
            let server = TcpListener::bind("127.0.0.1:0").unwrap();
            let to = server.local_addr().unwrap().to_string();
            let served = {
                let note = note.clone();
                thread::spawn(move || {
                    let (mut s, from) = server.accept().unwrap();
                    s.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
                    note("server", format!("accepted {from}"));
                    let mut all = Vec::new();
                    let got = s.read_to_end(&mut all);
                    note("server", format!("read {} bytes to the end: {got:?}", all.len()));
                    let put = s.write_all(&all.to_ascii_uppercase());
                    note("server", format!("wrote them back: {put:?}"));
                    got.unwrap();
                    put.unwrap();
                })
            };
            // the connection of the meeting: its far end is the one who came
            let meeting = TcpListener::bind("127.0.0.1:0").unwrap();
            let mut came = TcpStream::connect(meeting.local_addr().unwrap()).unwrap();
            let (met, _) = meeting.accept().unwrap();
            came.set_read_timeout(Some(Duration::from_secs(20))).unwrap();
            came.set_write_timeout(Some(Duration::from_secs(20))).unwrap();
            note("test", "meeting made".into());
            // as the relay hands it over: non-blocking
            met.set_nonblocking(true).unwrap();
            let joined = thread::spawn(move || join(met, &to));
            let sent = vec![b'x'; 300_000];
            let put = came.write_all(&sent);
            note("test", format!("wrote {} bytes: {put:?}", sent.len()));
            put.unwrap();
            let end = came.shutdown(std::net::Shutdown::Write);
            note("test", format!("told the end: {end:?}"));
            end.unwrap();
            let mut back = Vec::new();
            let got = came.read_to_end(&mut back);
            note("test", format!("read {} bytes to the end: {got:?}", back.len()));
            got.unwrap();
            assert_eq!(back, vec![b'X'; 300_000]);
            joined.join().unwrap();
            served.join().unwrap();
        }));
        if let Err(e) = result {
            for line in trace.lock().unwrap().iter() {
                eprintln!("{line}");
            }
            std::panic::resume_unwind(e);
        }
    }

    /// A connection made by `sockets::dial` keeps its end. On Windows `connect_timeout` made connections that lost their FIN now and
    /// then: the peer got every byte and waited for the end until the system gave up ( 10060 ). It showed with the processor busy,
    /// so this runs 8 threads at once; the shape is that of `join`: the end told on a clone while another thread reads the connection.
    #[test]
    fn a_dialed_connection_keeps_its_end() {
        let workers: Vec<_> = (0..8)
            .map(|worker| {
                thread::spawn(move || {
                    for round in 0..40 {
                        let at = format!("worker {worker} round {round}");
                        let server = TcpListener::bind("127.0.0.1:0").unwrap();
                        let to = server.local_addr().unwrap();
                        let served = thread::spawn(move || {
                            let (mut s, _) = server.accept().unwrap();
                            s.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
                            let mut all = Vec::new();
                            s.read_to_end(&mut all).map(|_| all.len()).map_err(|e| format!("the server read {} bytes, then {}", all.len(), why(&e)))
                        });
                        let there = sockets::dial(to, Duration::from_secs(5)).unwrap();
                        there.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
                        let mut told = there.try_clone().unwrap();
                        let mut reading = there;
                        let read = thread::spawn(move || {
                            let mut all = Vec::new();
                            reading.read_to_end(&mut all).map(|_| ()).map_err(|e| format!("the dialer read, then {}", why(&e)))
                        });
                        told.write_all(&vec![b'x'; 300_000]).unwrap();
                        told.shutdown(std::net::Shutdown::Write).unwrap();
                        let got = served.join().unwrap();
                        drop(told);
                        // the server ended with its read: its socket is closed, and so the dialer's read ends
                        assert_eq!(got, Ok(300_000), "{at}");
                        assert_eq!(read.join().unwrap(), Ok(()), "{at}");
                    }
                })
            })
            .collect();
        for w in workers {
            w.join().unwrap();
        }
    }

    #[test]
    fn the_id_goes_back() {
        let id = [0x01, 0x23, 0x45, 0x67, 0x89, 0xab, 0xcd, 0xef];
        *ID.lock().unwrap() = Some(id);
        let text = super::id().unwrap();
        assert_eq!(text, "0123456789abcdef");
        assert_eq!(parse_id(&text), Some(id));
        assert_eq!(parse_id("0123"), None);
        assert_eq!(parse_id("+123456789abcdef"), None);
        assert_eq!(parse_id("41933.0123456789abcdef"), None);
    }

    /// Every line of `lines.tsv` - a copy of `docs/lines.tsv` of AdHoc Relay: this makes of it what the file says, as the scripts of the
    /// server of AdHoc Relay do. The line whole, in the signs of the keyboard, the ports put in where the line has none, or `error`.
    #[test]
    fn the_lines_of_adhoc_relay() {
        let mut cases = 0;
        for case in include_str!("lines.tsv").lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let (line, want) = case.split_once('\t').expect("a line, a tab, what it is");
            let got = match Relay::given(line) {
                (Some(key), rest) => Relay::of(&key, &rest).map(|r| format!("{}{}", String::from_utf8_lossy(&r.key), r.at.line())).unwrap_or_else(|_| "error".into()),
                (None, _) => "error".into(),
            };
            assert_eq!(got, want, "the line '{line}'");
            cases += 1;
        }
        assert!(cases > 30);
    }

    /// Every form of the line: apart, and the relay of it.
    #[test]
    fn the_lines() {
        let key = |k: &str| <[u8; KEY]>::try_from(k.as_bytes()).unwrap();
        // the relay and its port of requests, or none - 40000; 👉 at the end or not: the same
        assert_eq!(Relay::given("Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉"), (Some("Tr7kQ2xZp4Lm9sWd".into()), ">router.example.org:40000>".into()));
        assert_eq!(Relay::given(" router.example.org "), (None, "router.example.org".into()));
        assert_eq!(Relay::of("Tr7kQ2xZp4Lm9sWd", "router.example.org"), Ok(Relay { key: key("Tr7kQ2xZp4Lm9sWd"), at: Where::Point("router.example.org".into(), 40000) }));
        assert_eq!(Relay::of("Tr7kQ2xZp4Lm9sWd", ">router.example.org>"), Relay::of("Tr7kQ2xZp4Lm9sWd", "router.example.org"));
        assert_eq!(Relay::of("Fx2pL8wNq7Rk3mZa", ">router.example.org:40000"), Relay::of("Fx2pL8wNq7Rk3mZa", ">router.example.org:40000>"));
        assert_eq!(Relay::of("Tr7kQ2xZp4Lm9sWd", "203.0.113.7:20000").unwrap().at, Where::Point("203.0.113.7".into(), 20000));
        // the address read: the relays in their order, each with its port; the port of the relay last
        let (with, rest) = Relay::given("Tr7kQ2xZp4Lm9sWd🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐 Hx4nT7wAe2Kq9VsM👉s2.example.org:40001🌐41000👉");
        assert_eq!((with.as_deref(), rest.as_str()), (Some("Tr7kQ2xZp4Lm9sWd"), "@Rk8mP2qLx3Vb7NtY>198.51.100.9:40000@ Hx4nT7wAe2Kq9VsM>s2.example.org:40001@41000>"));
        let relay = Relay::of("Tr7kQ2xZp4Lm9sWd", &rest).unwrap();
        assert_eq!(relay, Relay {
            key: key("Tr7kQ2xZp4Lm9sWd"),
            at:  Where::Read(vec![(key("Rk8mP2qLx3Vb7NtY"), "198.51.100.9".into(), 40000), (key("Hx4nT7wAe2Kq9VsM"), "s2.example.org".into(), 40001)], 41000),
        });
        // as it is kept: the spaces gone; given again, it stays as it is
        assert_eq!(relay.at.line(), "@Rk8mP2qLx3Vb7NtY>198.51.100.9:40000@Hx4nT7wAe2Kq9VsM>s2.example.org:40001@41000>");
        assert_eq!(Relay::given(&relay.at.line()), (None, relay.at.line()));
        assert_eq!(Relay::place(&relay.at.line()), Ok(relay.at.clone()));
        // between the 🌐, the line a relay of a fixed address gave for this one, as it is: its read key and where stay, the write key goes
        let read = "@Rk8mP2qLx3Vb7NtY>198.51.100.9:40000@40000>".to_string();
        assert_eq!(Relay::given("Tr7kQ2xZp4Lm9sWd🌐✏️Wk3vB9xQm5Tz2Lpe👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉"), (Some("Tr7kQ2xZp4Lm9sWd".into()), read.clone()));
        assert_eq!(Relay::given("🌐 👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉"), (None, read.clone()));
        assert_eq!(Relay::place(&Relay::given("🌐✏️Wk3vB9xQm5Tz2Lpe👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉").1).unwrap().line(), read);
        // a write key of 8, or with no read key after it: not taken apart, the line is wrong as it was
        assert!(Relay::place(&Relay::given("🌐✏️Wk3vB9xQ👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐40000👉").1).is_err());
        assert!(Relay::place(&Relay::given("🌐✏️Wk3vB9xQm5Tz2Lpe👉198.51.100.9:40000🌐40000👉").1).is_err());
        // the line of the viewer: the same reads, the port of meeting last ( docs/client-lines.tsv of AdHoc Relay ); a relay itself - none
        assert_eq!(relay.at.client(41933).as_deref(), Some("@Rk8mP2qLx3Vb7NtY>198.51.100.9:40000@Hx4nT7wAe2Kq9VsM>s2.example.org:40001@41933>"));
        assert_eq!(Relay::of("Tr7kQ2xZp4Lm9sWd", "router.example.org").unwrap().at.client(41933), None);
        // as people see it, and back
        assert_eq!(pretty("@Rk8mP2qLx3Vb7NtY>198.51.100.9:40000@41000>"), "🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐41000👉");
        assert_eq!(plain("🌐Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000🌐41000👉"), "@Rk8mP2qLx3Vb7NtY>198.51.100.9:40000@41000>");
        assert_eq!(plain(" 👉️👉🏽router.example.org "), ">>router.example.org");
        // the line a relay of fixed address gives a changing one: ✏️ the write key, 👀 the read key - as people see it, and back
        assert_eq!(pretty("!Wk3vB9xQm5Tz2Lpe?Rk8mP2qLx3Vb7NtY>198.51.100.9:40000"), "✏️Wk3vB9xQm5Tz2Lpe👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000");
        assert_eq!(plain("✏️Wk3vB9xQm5Tz2Lpe👀Rk8mP2qLx3Vb7NtY👉198.51.100.9:40000"), "!Wk3vB9xQm5Tz2Lpe?Rk8mP2qLx3Vb7NtY>198.51.100.9:40000");
        // wrong: a key of 8, a read key of 8, a port of letters, of a sign, of a zero in front, a key with a sign, the old lines, a
        // read with no port of the relay
        assert!(Relay::of("Tr7kQ2xZ", "router.example.org:40000").is_err());
        assert!(Relay::of("Tr7kQ2xZp4Lm9sWd", "@Rk8mP2qL>198.51.100.9:40000@40000>").is_err());
        assert!(Relay::of("Tr7kQ2xZp4Lm9sWd", "router:abc").is_err());
        assert!(Relay::of("Tr7kQ2xZp4Lm9sWd", "router:+80").is_err());
        assert!(Relay::of("Tr7kQ2xZp4Lm9sWd", "router:080").is_err());
        assert!(Relay::of("Tr7kQ2xZp4Lm9sW!", "router.example.org").is_err());
        assert!(Relay::of("Tr7kQ2xZp4Lm9sWd ", "router.example.org").is_err());
        assert!(Relay::place("@router.example.org:40000").is_err());
        assert!(Relay::place("=router.example.org:41000").is_err());
        assert!(Relay::place("@Rk8mP2qLx3Vb7NtY>198.51.100.9:40000").is_err());
        assert!(Relay::place("@Rk8mP2qLx3Vb7NtY>198.51.100.9:40000@").is_err());
        assert!(Relay::place(">?Rk8mP2qLx3Vb7NtY>198.51.100.9:40000:41000").is_err());
        assert!(Relay::place("@Rk8mP2qLx3Vb7NtY>198.51.100.9:40000,Hx4nT7wAe2Kq9VsM>s2.example.org:40000@41000").is_err());
    }
}

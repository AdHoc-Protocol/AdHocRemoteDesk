// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! The side of a server that waits at a relay of AdHoc Relay ( README of AdHoc Relay, "In your own program" ): the server, behind
//! its NAT, is reached with no port forwarded on the routers; the client connects to the address and the port of meeting as to
//! any server.
//!
//! No key travels: a packet names its key by its id, the first 8 bytes of SHA-256 of `AdHoc Relay id` and the key, and carries
//! what the key says of some words, the first bytes of HMAC-SHA256. The server binds a port of meeting at the port of requests of
//! the relay - the id of its key, its own id, 8 random bytes, and what the key says of them and of the address the relay sees it
//! at -; the relay answers the port, that address and its times, signed by the key. From then on the server knocks at the port -
//! 16 bytes the key makes of the id, the port and the address - and dials it, a try after another, from one local port, the knocks
//! from it too: the relay drops those SYNs until a client dials the same port, and sends the SYN of the client on to the server as
//! if from itself. The two meet ( TCP simultaneous open ), and the socket goes to the server as if accepted: [`Server::adopt`].
//!
//! It knocks as often as the relay said, within a try too, and at once after a meeting, a bind, or a refusal of the port; it binds
//! anew as often as the relay said, at once when a knock is refused ( the computer is behind another public address now ), and when
//! the port refused 3 times in a row. Every 30 s, at the end of a try, it looks where the relay is: its name looked up again, or its
//! address read again where its record is kept - an answer the read key did not sign with the random bytes of that very read is
//! not taken. One thread of its own, asleep but for the packets of the protocol.

use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};
use socket2::{Domain, SockRef, Socket, TcpKeepalive, Type};

use super::super::sockets;
use super::Server;

/// The length of a key: the password of a relay, the key of a fixed port or of a user, a read key.
pub const KEY: usize = 16;

/// The first port of a relay when the line names none: the first port AdHoc Relay installs.
pub const FIRST: u16 = 40000;

/// How long one request waits for its answer.
const ANSWER: Duration = Duration::from_secs(1);

/// How often where the relay is is looked at again: a name looked up, a record read. A try of dialing is not cut for it.
const LOOK: Duration = Duration::from_secs(30);

/// A try refused, or the network down: the next one no sooner than this after the last began - a pause, not a storm of tries.
const PAUSE: Duration = Duration::from_secs(2);

/// The port refused this many times in a row, knocked at each time: the relay may know it no more - bound again.
const REFUSALS: u32 = 3;

/// A record written within this many minutes is taken at once; an older one only when no keeper has a fresher.
const FRESH: u8 = 2;

/// The times of the relay, as its answer to a bind says them: how often to knock - the relay keeps the port open `wait` seconds
/// after a knock, 60 by default: two may be lost -; how long a try of dialing is - the system sends its SYN again within it, the
/// next try comes at once -; how often to bind again - the relay keeps the key of the knocks two times that. As by default till
/// the first answer, and for a time of 0.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Times {
    pub knock:  Duration,
    pub dial:   Duration,
    pub rebind: Duration,
}

impl Times {
    pub const DEFAULT: Times = Times { knock: Duration::from_secs(20), dial: Duration::from_secs(31), rebind: Duration::from_secs(30 * 60) };

    /// Of the 3 bytes of an answer: seconds, seconds, minutes.
    pub fn of(b: [u8; 3]) -> Times {
        let or = |b: u8, by: Duration, unit: u64| if b == 0 { by } else { Duration::from_secs(b as u64 * unit) };
        Times { knock: or(b[0], Self::DEFAULT.knock, 1), dial: or(b[1], Self::DEFAULT.dial, 1), rebind: or(b[2], Self::DEFAULT.rebind, 60) }
    }
}

/// Where the relay is.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Where {
    /// Itself: a name or an address, and its first port.
    Point(String, u16),
    /// Read where its record is kept, in this order: the read key, the keeper - a name or an address -, its port; and the first
    /// port of the relay itself: the record has its address alone. Of the line of a client: the port of meeting there.
    Read(Vec<([u8; KEY], String, u16)>, u16),
}

/// A line of a relay, as its owner gives it; or the line of a client, where the address of the relay is read.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Line {
    /// The password of the relay, or the key of a fixed port, or of a user: the relay answers the port of each. Never sent. None -
    /// the line of a client, or a name in DNS.
    pub key: Option<[u8; KEY]>,
    pub at:  Where,
    /// A name in DNS whose TXT record holds the line - `👉<name>` ( `>`<name> ) -; None - the line itself. `at` is a placeholder
    /// then.
    pub txt: Option<String>,
}

impl Line {
    /// A line as its owner gives it, as every program takes it ( docs/lines.tsv of AdHoc Relay ): the key, and where it binds its
    /// port - `<key>👉<relay>[:<its first port>]👉` -, or where the address of the relay is read -
    /// `<key>🌐<read key>👉<keeper>:<its port>[🌐...]🌐<its first port>👉`. The 👉 at the end may be left out; 👉 🌐 may be typed as
    /// `>` `@`.
    ///
    /// The same form with no key in front is the line of a client ( docs/client-lines.tsv of AdHoc Relay ):
    /// `🌐<read key>👉<keeper>:<its port>[🌐...]🌐<port of meeting>👉` - where the address of the relay is read, and the port of
    /// meeting there. It stays the same when the address of the relay changes. `key` is None then, and the port of `Where::Read`
    /// is the port of meeting. None - not a line of a relay.
    pub fn parse(line: &str) -> Option<Line> {
        let t = plain(line);
        if !t.contains(['>', '@']) {
            return None; // no key
        }
        let t = t.strip_suffix('>').unwrap_or(&t);
        let i = t.find(['>', '@'])?;
        // a name in DNS: `>`<name> ( no key ) - the line is read from the TXT record of the name. A ':' or any other sign in it: not a name
        if i == 0 && t.as_bytes()[0] == b'>' {
            let name = &t[1..];
            return (!name.contains(':') && place(name, Some(FIRST)).is_some()).then(|| Line { key: None, at: Where::Point(String::new(), 0), txt: Some(name.to_string()) });
        }
        // 🌐 first, no key: the line of a client - where the address of the relay is read, and the port of meeting there
        let key = if i == 0 { None } else { Some(key_of(&t[..i])?) };
        let rest = &t[i + 1..];
        if t.as_bytes()[i] == b'>' {
            let (host, port) = place(rest, Some(FIRST))?;
            return Some(Line { key, at: Where::Point(host, port), txt: None });
        }
        // 🌐 between the parts: each where the address is read - a read key 👉 a keeper and its port -; after the last 🌐 the port of the relay
        let mut parts: Vec<&str> = rest.split('@').collect();
        let first = port_of(parts.pop()?)?;
        if parts.is_empty() {
            return None;
        }
        let mut reads = Vec::with_capacity(parts.len());
        for part in parts {
            let part = part.trim();
            let (k, keeper) = part.split_at_checked(KEY)?;
            let keeper = keeper.strip_prefix('>')?;
            let (keeper, asks) = place(keeper, None)?;
            reads.push((key_of(k)?, keeper, asks));
        }
        Some(Line { key, at: Where::Read(reads, first), txt: None })
    }

    /// The line whole, in the signs of the keyboard, the ports put in where the line has none - what docs/lines.tsv of AdHoc Relay
    /// says of it; of the line of a client, docs/client-lines.tsv.
    pub fn canonical(&self) -> String {
        if let Some(name) = &self.txt {
            return format!(">{name}");
        }
        let key = self.key.as_ref().map(|k| String::from_utf8_lossy(k)).unwrap_or_default();
        match &self.at {
            Where::Point(host, port) => format!("{key}>{host}:{port}>"),
            Where::Read(reads, first) => format!("{key}{}@{first}>", reads.iter().map(|(k, keeper, asks)| format!("@{}>{keeper}:{asks}", String::from_utf8_lossy(k))).collect::<String>()),
        }
    }

    /// The relay and the port of meeting a client dials, from the line the server gave its clients: `relay:port` as it is, the line
    /// of a client with 🌐 ( [`relay`](Self::relay) ), or - `👉<name>` ( `>`<name> ) - read from the name's TXT records, the first
    /// entry there that is such ( a record holds one or more entries, comma-separated; the name may hold several records ), so a
    /// change of them moves the clients too. A `relay:port` is left unresolved - the dial resolves it. None - not a target, or the
    /// name holds no such entry.
    pub fn target(line: &str) -> Option<(String, u16)> {
        // the records a pool: the first entry that is a relay:port wins
        entries(line)?.iter().find_map(|one| Line::relay(one))
    }

    /// A single entry as the relay and the port of meeting a client dials: `relay:port`, unresolved - the dial resolves it -; or the
    /// line of a client with 🌐 - `🌐<read key>👉<keeper>:<its port>[🌐...]🌐<port of meeting>👉` -, the address of the relay read at
    /// its keepers now ( [`read`](Self::read) ). None - not such an entry ( a URL, the line of a server, or anything else ), or no
    /// keeper told where the relay is.
    pub fn relay(entry: &str) -> Option<(String, u16)> {
        let t = plain(entry);
        if !t.starts_with('@') {
            return hostport(&t); // relay:port as it is: a 👉 after it is no line of a client ( docs/client-lines.tsv )
        }
        let line = Line::parse(&t)?; // 🌐 first: no key in front
        let Where::Read(_, port) = line.at else { return None };
        line.read().map(|ip| (ip.to_string(), port))
    }

    /// Where the relay of this line is now, read at its keepers: each in turn, 3 tries of a second each, 8 random bytes new each -
    /// the answer taken only when the read key signed it with them: the address of the relay from anyone else would send the client
    /// to another computer. One written within 2 minutes is taken at once, else the freshest of all. A UDP packet of 16 bytes a try,
    /// an answer of 13. None - none answered, or the relay is not read: `at` is not `Where::Read`.
    pub fn read(&self) -> Option<Ipv4Addr> {
        let Where::Read(reads, _) = &self.at else { return None };
        let udp = sockets::udp((Ipv4Addr::UNSPECIFIED, 0).into()).ok()?;
        read_at(reads, |to, key, nonce| reply(&udp, to, &read_packet(key, nonce), |got| read_answer(key, nonce, got)))
    }
}

/// Where the relay is now, read at `reads`: each keeper in turn - its name looked up, none of IPv4: the next -, 3 tries each, 8
/// random bytes new each, by `ask`: the address and the minutes since it was written, or None. One written within `FRESH` minutes
/// is taken at once, else the freshest of all. None - none answered.
fn read_at(reads: &[([u8; KEY], String, u16)], mut ask: impl FnMut(SocketAddr, &[u8; KEY], &[u8; 8]) -> Option<(Ipv4Addr, u8)>) -> Option<Ipv4Addr> {
    let mut best: Option<(u8, Ipv4Addr)> = None;
    for (key, point, asks) in reads {
        let Ok(ip) = ipv4(point) else { continue };
        let to = SocketAddr::V4(SocketAddrV4::new(ip, *asks));
        let Some((ip, age)) = (0..3).find_map(|_| ask(to, key, &random8())) else { continue };
        if best.is_none_or(|(a, _)| age < a) {
            best = Some((age, ip));
        }
        if age <= FRESH {
            break;
        }
    }
    best.map(|(_, ip)| ip)
}

/// The answer from `to` to `request` that `take` takes, within `ANSWER` of the send; None - none. What it does not take - from
/// another address or port, of another length, not signed by the key - is passed over, and the wait goes on: a packet sent in the
/// name of the relay by someone else, there before the answer, does not take its place. The send failed, or refused at once: None
/// at once.
fn reply<T>(udp: &UdpSocket, to: SocketAddr, request: &[u8], mut take: impl FnMut(&[u8]) -> Option<T>) -> Option<T> {
    let started = Instant::now();
    udp.send_to(request, to).ok()?;
    let mut got = [0u8; 64];
    while let Some(left) = ANSWER.checked_sub(started.elapsed()).filter(|left| !left.is_zero()) {
        let _ = udp.set_read_timeout(Some(left));
        match udp.recv_from(&mut got) {
            Ok((n, from)) if from == to => {
                if let Some(t) = take(&got[..n]) {
                    return Some(t);
                }
            }
            Ok(_) => {}
            // longer than any answer ( Windows tells it so, WSAEMSGSIZE ): not one, the wait goes on
            #[cfg(windows)]
            Err(e) if e.raw_os_error() == Some(10040) => {}
            // no answer in time, or refused at once
            Err(_) => break,
        }
    }
    None
}

/// A name or an address of IPv4 - none of `: @ = , ! ? >` or a space in it -, and after `:` its port; no port - `none`.
pub(crate) fn place(text: &str, none: Option<u16>) -> Option<(String, u16)> {
    let (name, port) = match text.split_once(':') {
        Some((name, p)) => (name, port_of(p)?),
        None => (text, none?),
    };
    (!name.is_empty() && !name.contains(|c: char| c.is_whitespace() || ":@=,!?>".contains(c))).then(|| (name.to_string(), port))
}

/// `relay:port` as a host left unresolved and its port; None - not a `relay:port`. The host is not looked up here - the dial does it.
fn hostport(s: &str) -> Option<(String, u16)> { place(s, None) }

/// A port: 1…65535, as a number is written - the digits of ASCII, no zeros in front.
fn port_of(text: &str) -> Option<u16> {
    (!text.is_empty() && text.len() <= 5 && !text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit())).then(|| text.parse().ok()).flatten()
}

/// 16 letters and digits of ASCII.
fn key_of(text: &str) -> Option<[u8; KEY]> { <[u8; KEY]>::try_from(text.as_bytes()).ok().filter(|k| k.iter().all(u8::is_ascii_alphanumeric)) }

/// A line in the signs of the keyboard: 👉 >, 🌐 @, 👀 ?, ✏️ ! - what makes an emoji coloured, and the colour of skin, left out; the
/// spaces around it too.
pub fn plain(text: &str) -> String {
    let text: String = text.chars().filter(|c| !matches!(c, '\u{FE0F}' | '\u{1F3FB}'..='\u{1F3FF}')).map(|c| match c { '👉' => '>', '🌐' => '@', '👀' => '?', '\u{270F}' => '!', c => c }).collect();
    text.trim().to_string()
}

// the bytes

/// The id of a key, 8 bytes: what a packet names its key by - the key itself never travels.
pub fn kid(key: &[u8]) -> [u8; 8] {
    let h = Sha256::new().chain_update(b"AdHoc Relay id").chain_update(key).finalize();
    h[..8].try_into().expect("8 of 32")
}

/// What `key` says of `words`, its parts one after another: the first `N` bytes of HMAC-SHA256.
pub fn says<const N: usize>(key: &[u8], words: &[&[u8]]) -> [u8; N] {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("HMAC takes a key of any length");
    for w in words {
        mac.update(w);
    }
    mac.finalize().into_bytes()[..N].try_into().expect("N of 32")
}

/// A bind, 24 bytes: the id of the key, the id of the server, and what the key says of them and of the address the relay sees it at.
pub fn bind_packet(key: &[u8], id: &[u8; 8], seen: &[u8; 4]) -> [u8; 24] {
    let mut p = [0u8; 24];
    p[..8].copy_from_slice(&kid(key));
    p[8..16].copy_from_slice(id);
    p[16..].copy_from_slice(&says::<8>(key, &[b"bind", id, seen]));
    p
}

/// What the relay answered a bind. `Seen`: made for another address, the address it sees - bound again for it; `Bound`: the port,
/// the address, the times.
#[derive(PartialEq, Eq, Debug)]
pub enum Bound {
    Seen([u8; 4]),
    Bound(u16, [u8; 4], [u8; 3]),
}

/// The answer to a bind, of 12 or 17 bytes; None - nothing the key signed.
pub fn bound(key: &[u8], id: &[u8; 8], got: &[u8]) -> Option<Bound> {
    match got.len() {
        12 => {
            let seen: [u8; 4] = got[..4].try_into().ok()?;
            (got[4..] == says::<8>(key, &[b"seen", id, &seen])).then_some(Bound::Seen(seen))
        }
        17 => {
            let port = u16::from_be_bytes([got[0], got[1]]);
            (port != 0 && got[9..] == says::<8>(key, &[b"bound", id, &got[..9]])).then(|| Bound::Bound(port, got[2..6].try_into().unwrap(), got[6..9].try_into().unwrap()))
        }
        _ => None,
    }
}

/// The key of the knocks of `port`, 16 bytes: what the key says of the id, the port - its 2 bytes - and the address it was bound for.
pub fn knock_key(key: &[u8], id: &[u8; 8], port: u16, seen: &[u8; 4]) -> [u8; 16] { says::<16>(key, &[b"knock", id, &port.to_be_bytes(), seen]) }

/// A read of a record: the id of the read key and 8 random bytes.
pub fn read_packet(key: &[u8], nonce: &[u8; 8]) -> [u8; 16] {
    let mut p = [0u8; 16];
    p[..8].copy_from_slice(&kid(key));
    p[8..].copy_from_slice(nonce);
    p
}

/// The answer to a read, 13 bytes - the address, the minutes since it was written, what the read key says of them and of the random
/// bytes of that read -: the address and the minutes. None - not signed so.
pub fn read_answer(key: &[u8], nonce: &[u8; 8], got: &[u8]) -> Option<(Ipv4Addr, u8)> {
    (got.len() == 13 && got[5..] == says::<8>(key, &[b"read", nonce, &got[..5]])).then(|| (Ipv4Addr::new(got[0], got[1], got[2], got[3]), got[4]))
}

/// 8 bytes of the random of the system: the id of the server, the random bytes of a read - nothing that can be guessed.
fn random8() -> [u8; 8] {
    let mut b = [0u8; 8];
    getrandom::fill(&mut b).expect("the random numbers of the system");
    b
}

// the waiting

/// What the clients connect to, and what the waiting says of itself.
struct Shared {
    /// The relay as the clients name it, and the port of meeting; None - not given yet.
    at:     parking_lot::Mutex<Option<(String, u16)>>,
    /// The line in use: the line itself, or - when it names a DNS name - the one read from its TXT record, read anew at each
    /// [`locate`](Waiter::locate); None - a name not read yet.
    eff:    parking_lot::Mutex<Option<Line>>,
    closed: AtomicBool,
    /// The port is held: given to the server, closed ( [`Relay::hold`] ).
    held:   AtomicBool,
    /// Wakes a pause when the relay is closed.
    wake:   parking_lot::Condvar,
    sleep:  parking_lot::Mutex<()>,
}

/// A relay of AdHoc Relay a server waits at: [`Server::bind_relay`]. A handle: [`close`](Self::close) ends the waiting, the
/// connections that met go on.
#[derive(Clone)]
pub struct Relay {
    /// The 8 bytes the relay knows this server by: the same id gets the port it holds again, from another address too. Keep it for
    /// the next start to come back at the same port.
    pub id: [u8; 8],
    shared: Arc<Shared>,
}

impl Relay {
    /// The relay as the clients name it - as the line names it, or the address read -, and the port of meeting; None - not given yet.
    pub fn at(&self) -> Option<(String, u16)> { self.shared.at.lock().clone() }

    /// The line for the clients: `point:port` of [`at`](Self::at); of a relay whose address is read, where it is read and the port
    /// of meeting - `🌐<read key>👉<keeper>:<its port>[🌐...]🌐<port of meeting>👉` -, the same when the address of the relay
    /// changes. The key of this server is never in it: with it, a client would take the port in place of the server. None - no
    /// port yet.
    pub fn line(&self) -> Option<String> {
        use std::fmt::Write;
        let (point, port) = self.at()?;
        let eff = self.shared.eff.lock();
        let Some(Where::Read(reads, _)) = eff.as_ref().map(|l| &l.at) else { return Some(format!("{point}:{port}")) };
        let mut line = String::new();
        for (key, keeper, asks) in reads {
            let _ = write!(line, "🌐{}👉{keeper}:{asks}", String::from_utf8_lossy(key));
        }
        let _ = write!(line, "🌐{port}👉");
        Some(line)
    }

    /// The line of a server whole, as [`Line::canonical`]; None - not a line of a server at a relay: the line of a client too.
    pub fn canonical(line: &str) -> Option<String> { Line::parse(line).filter(|l| l.key.is_some() || l.txt.is_some()).map(|l| l.canonical()) }

    /// Waits there no more: the port is left to the relay to give away. The connections that met go on.
    pub fn close(&self) {
        self.shared.closed.store(true, Ordering::Release);
        let _g = self.shared.sleep.lock();
        self.shared.wake.notify_all();
    }

    pub fn is_closed(&self) -> bool { self.shared.closed.load(Ordering::Acquire) }

    /// Holds the port: it stays given to this server, and closed - nobody meets it, the server dials nothing - until `hold(false)`.
    /// For a server that shows its port to a person and waits for a yes: the key of the knocks and one byte more each second
    /// ( README of AdHoc Relay, "Hold" ). Given before the relay answered, it holds the port it gets.
    pub fn hold(&self, on: bool) { self.shared.held.store(on, Ordering::Release) }

    /// The port is held, not open.
    pub fn holding(&self) -> bool { self.shared.held.load(Ordering::Acquire) }

    /// Starts the waiting of `server` at the relay of `line`: each connection that meets goes to [`Server::adopt`].
    pub(crate) fn start(server: Server, line: &str, where_: Box<dyn FnMut(&Relay) + Send>, id: Option<[u8; 8]>, token: Option<&[u8]>) -> io::Result<Relay> {
        let (name, fail, buffer) = (server.name.clone(), server.host.on_failure.clone(), server.host.socket_opts.socket_receive_buffer);
        let failed = fail.clone();
        let took = Box::new(move |stream: TcpStream| {
            if let Err(e) = server.adopt(stream) {
                (failed)(&server.name, &e);
            }
        });
        Self::spawn(line, where_, took, id, token, name, fail, buffer)
    }

    /// Waits at the relay of `line` for whatever takes the connections - not a server of this lib: a program that joins each one
    /// to a service of its computer, say. Each connection that meets goes to `took`, the next awaited at once; `where_` is told the
    /// line for the clients as [`Server::bind_relay`] tells it, `on_failure` what goes wrong, under `name`; `token` as there - read
    /// off before `took`: with it, a client that dials by [`dial`] meets directly when the two can, any connection that does not
    /// begin with it is cut off, a client that dials the port of meeting as an address too; the relay sends nobody directly by
    /// itself. None - every byte crosses the relay. Prefer [`Server::bind_relay`] for a server of this lib.
    #[allow(clippy::too_many_arguments)]
    pub fn wait(line: &str, where_: impl FnMut(&Relay) + Send + 'static, took: impl FnMut(TcpStream) + Send + 'static, id: Option<[u8; 8]>, token: Option<&[u8]>, name: &str, on_failure: crate::lib::network::failure::OnFailure) -> io::Result<Relay> {
        Self::spawn(line, Box::new(where_), Box::new(took), id, token, name.to_string(), on_failure, None)
    }

    #[allow(clippy::too_many_arguments)]
    fn spawn(line: &str, where_: Box<dyn FnMut(&Relay) + Send>, took: Box<dyn FnMut(TcpStream) + Send>, id: Option<[u8; 8]>, token: Option<&[u8]>, name: String, fail: crate::lib::network::failure::OnFailure, buffer: Option<usize>) -> io::Result<Relay> {
        if token.is_some_and(<[u8]>::is_empty) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "a token of one byte at least"));
        }
        // a line with no key in front is of a client: it binds nothing
        let line = Line::parse(line).filter(|l| l.key.is_some() || l.txt.is_some()).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidInput, "not a line of a server at a relay of AdHoc Relay: <key>👉<relay>[:<its first port>]👉, or <key>🌐<read key>👉<keeper>:<its port>[🌐...]🌐<its first port>👉, or 👉<name> whose TXT record in DNS holds such a line")
        })?;
        let eff = if line.txt.is_none() { Some(line.clone()) } else { None };
        let relay = Relay {
            id:     id.unwrap_or_else(random8),
            shared: Arc::new(Shared { at: parking_lot::Mutex::new(None), eff: parking_lot::Mutex::new(eff), closed: AtomicBool::new(false), held: AtomicBool::new(false), wake: parking_lot::Condvar::new(), sleep: parking_lot::Mutex::new(()) }),
        };
        let udp = sockets::udp((Ipv4Addr::UNSPECIFIED, 0).into())?;
        let mut w = Waiter {
            relay: relay.clone(),
            name,
            fail,
            buffer,
            took,
            line,
            where_,
            udp: Some(udp),
            seen: [0; 4],
            knock: [0; 24],
            knock_len: if token.is_some() { 24 } else { 16 },
            direct: token.map(|t| Box::new(Direct::new(t))),
            times: Times::DEFAULT,
            knocker: None,
            knocked: None,
            refusals: 0,
            lost: false,
            told: None,
        };
        if let Some(t) = token {
            w.knock[16..].copy_from_slice(&call_key(t)); // the key of a call after the key of the knocks: the relay sends the calls on
        }
        crate::lib::network::engine::spawn(format!("{} relay", w.name), 0, Box::new(move || w.run()))?;
        Ok(relay)
    }
}

impl std::fmt::Display for Relay {
    /// What the clients connect to: `point:port`.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.at() {
            Some((point, port)) => write!(f, "{point}:{port}"),
            None => write!(f, "-"),
        }
    }
}

/// Where the relay is now: its address, its first port, and how the clients name it.
#[derive(Clone, PartialEq, Eq, Debug)]
struct Place {
    ip:   Ipv4Addr,
    port: u16,
    name: String,
}

/// The side that waits at the relay: what it binds with, what the relay answered, the socket of its knocks.
struct Waiter {
    relay:    Relay,
    /// whose waiting it is, as the failures are told
    name:     String,
    fail:     crate::lib::network::failure::OnFailure,
    /// the receive buffer of the sockets that meet, set before the SYN; None - as the system has it
    buffer:   Option<usize>,
    /// takes each connection that met
    took:     Box<dyn FnMut(TcpStream) + Send>,
    /// the line given; the line in use is [`Shared::eff`]
    line:     Line,
    where_:  Box<dyn FnMut(&Relay) + Send>,
    /// the requests and the reads, from one local port: the NAT of this computer keeps one mapping for them; None - a new one at the
    /// next waiting
    udp:      Option<UdpSocket>,
    /// the address the relay sees this computer at - a bind is made for it; not known yet: 0.0.0.0
    seen:     [u8; 4],
    /// the key of the knocks of the port bound, made anew at each bind; with a token, the key of a call after it
    knock:    [u8; 24],
    /// how much of `knock` goes: 16, with a token 24
    knock_len: usize,
    /// the direct way, with a token: None - only through the relay
    direct:   Option<Box<Direct>>,
    times:    Times,
    /// the socket of the knocks and the local port of the dialing, the same number: kept till someone comes - a relay that moves
    /// knows the server by it. None - a new one at the next try
    knocker:  Option<(UdpSocket, SocketAddr)>,
    /// when the knock went last: None - it goes at once
    knocked:  Option<Instant>,
    /// the refusals of the port in a row
    refusals: u32,
    /// the knock refused - the relay knows the key of the knocks from another address than this computer has now -, or the port
    /// refused `REFUSALS` times: bound again at once
    lost:     bool,
    /// what went wrong last, told once: the same again is not told till something went right meanwhile
    told:     Option<String>,
}

/// A failure of the waiting, as the server is told it.
#[derive(Debug)]
struct Trouble(String);

impl std::fmt::Display for Trouble {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "AdHoc Relay: {}", self.0) }
}

impl std::error::Error for Trouble {}

impl Waiter {
    fn closed(&self) -> bool { self.relay.is_closed() }

    /// Asleep for `wait`; true - closed meanwhile.
    fn pause(&self, wait: Duration) -> bool {
        let s = &self.relay.shared;
        let mut g = s.sleep.lock();
        if !self.closed() && !wait.is_zero() {
            s.wake.wait_for(&mut g, wait);
        }
        self.closed()
    }

    fn tell(&mut self, what: String) {
        if self.told.as_deref() == Some(what.as_str()) {
            return;
        }
        (self.fail)(&self.name, &Trouble(what.clone()));
        self.told = Some(what);
    }

    /// Tells `where_` the line for the clients: what it panics with is told the server, the waiting goes on.
    fn show(&mut self, place: &Place, port: u16) {
        *self.relay.shared.at.lock() = Some((place.name.clone(), port));
        let (where_, relay) = (&mut self.where_, &self.relay);
        if let Err(why) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| where_(relay))) {
            (self.fail)(&self.name, &crate::lib::network::failure::panicked(&*why));
        }
    }

    /// The waiting, on its own thread till closed: what it panics with is told, and the waiting starts anew after `PAUSE`, at the port
    /// the relay keeps for the id. Given up, the server would be reached through this relay no more till its program starts again.
    fn run(&mut self) {
        while !self.closed() {
            if let Err(why) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.wait())) {
                if !self.closed() {
                    (self.fail)(&self.name, &crate::lib::network::failure::panicked(&*why));
                }
            }
            self.release();
            if self.pause(PAUSE) {
                return;
            }
        }
    }

    /// The sockets of a waiting let go, its state as at the start: the next waiting begins clean.
    fn release(&mut self) {
        self.udp = None;
        self.knocker = None;
        self.knocked = None;
        (self.refusals, self.lost) = (0, false);
        if let Some(d) = self.direct.as_mut() {
            let token = std::mem::take(&mut d.token);
            **d = Direct::new(&token); // its sockets closed as the one before goes
        }
    }

    /// One waiting: the socket of the requests opened, the port of meeting bound, then the clients met there, till closed.
    fn wait(&mut self) {
        if self.udp.is_none() {
            match sockets::udp((Ipv4Addr::UNSPECIFIED, 0).into()) {
                Ok(udp) => self.udp = Some(udp),
                Err(e) => {
                    (self.fail)(&self.name, &e);
                    return;
                }
            }
        }
        let mut place = loop {
            match self.locate() {
                Some(place) => break place,
                None if self.pause(Duration::from_secs(5)) => return,
                None => {}
            }
        };
        let mut port = loop {
            if let Some(port) = self.ask(&place, 10) {
                break port;
            }
            if self.closed() {
                return;
            }
            self.tell(format!("no port of meeting from {}:{}: a wrong key, a wrong first port, or this address is blocked for wrong keys", place.name, place.port));
            if self.pause(LOOK) {
                return;
            }
            place = self.locate().unwrap_or(place);
        };
        self.told = None;
        self.show(&place, port);
        // the port is not sure at the address of now: bound again at the next look. And as often as the relay said anyway: a relay
        // that drops the SYN to a closed port, not refuses it, never says it forgot the port
        let mut unsure = false;
        let mut look = Instant::now() + LOOK;
        let mut renew = Instant::now() + self.times.rebind;
        while !self.closed() {
            let at = SocketAddrV4::new(place.ip, port);
            let met = if self.direct.is_some() { self.once_direct(at, SocketAddrV4::new(place.ip, place.port), look) } else { self.once(at, look) };
            if let Some(stream) = met {
                let took = &mut self.took;
                if let Err(why) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| took(stream))) {
                    (self.fail)(&self.name, &crate::lib::network::failure::panicked(&*why));
                }
                continue;
            }
            if self.closed() {
                return;
            }
            // every 30 s, at the end of a try then: where the relay is now - a name looked up again, a record read again
            look = Instant::now() + LOOK;
            // not found: at the address of before - a port the relay there forgot is bound again all the same
            let now = self.locate().unwrap_or_else(|| place.clone());
            let moved = now.ip != place.ip || now.port != place.port;
            if !moved && !unsure && !self.lost && Instant::now() < renew {
                continue;
            }
            (self.lost, self.refusals) = (false, 0); // bound anew: the refusals before were of the port as it was
            let was = (place.name.clone(), port);
            place = now;
            self.knocked = None; // at a new address, or another port: knocked at once
            match self.ask(&place, 3) {
                Some(got) => {
                    port = got;
                    unsure = false;
                    self.told = None;
                }
                None => {
                    if self.closed() {
                        return;
                    }
                    unsure = true;
                    self.tell(format!("no port of meeting from {}:{} now: knocking at {port} there, binding again in 30 s", place.name, place.port));
                }
            }
            renew = Instant::now() + self.times.rebind;
            if (place.name.clone(), port) != was {
                self.show(&place, port); // the line for the clients is new
            }
        }
    }

    /// A port of meeting bound at the relay, up to `tries` requests and one more - the first may only learn the address: 10 at the
    /// start; 3 while it waits, nothing dials meanwhile. A bind made for another address is answered with the address the relay
    /// sees, and made again for it; else with the port, the address and the times of the relay - the key of the knocks made anew
    /// of them. An answer the key did not sign is no answer: it would send the server, and the line it gives its clients, to a port
    /// of someone else. The same id gets the port it holds again. None - no answer.
    fn ask(&mut self, place: &Place, tries: u32) -> Option<u16> {
        let to = SocketAddr::V4(SocketAddrV4::new(place.ip, place.port));
        let (key, id) = (self.relay.shared.eff.lock().as_ref().and_then(|l| l.key).expect("the line in use, of a server, set at locate before any bind"), self.relay.id);
        for _ in 0..=tries {
            if self.closed() {
                return None;
            }
            let request = bind_packet(&key, &id, &self.seen);
            match self.answer(to, &request, |got| bound(&key, &id, got)) {
                Some(Bound::Seen(seen)) => self.seen = seen,
                Some(Bound::Bound(port, seen, times)) => {
                    self.seen = seen;
                    self.times = Times::of(times);
                    self.knock[..16].copy_from_slice(&knock_key(&key, &id, port, &seen));
                    return Some(port);
                }
                None => {}
            }
        }
        None
    }

    /// Where the relay is now, in [`eff`](Shared::eff) and at its address. A line of its own is located straight; a name in DNS -
    /// `👉<name>` - is read from its TXT records first, each a comma-separated list of entries and the records a pool: the first entry
    /// that is itself a line of a server at a relay becomes [`eff`](Shared::eff), read anew each time, so a change of the records
    /// moves this server to the relay they now name. None - not found, told the server.
    fn locate(&mut self) -> Option<Place> {
        if self.line.txt.is_none() {
            let line = self.line.clone();
            return self.locate_of(&line);
        }
        let name = self.line.txt.as_deref().expect("a name").to_string();
        // DNS proves nothing: a value is public, a forged one must send the server nowhere it would harm - a line names only the relay.
        // The entries of the name's TXT records, the records a pool, in order; the server takes only a line of a relay - a URL is
        // where a client dials, not where a server waits; a line with no key is of a client -, the first that answers becomes `eff`,
        // read anew each time
        if let Some(es) = entries(&format!(">{name}")) {
            for one in &es {
                let Some(inner) = Line::parse(one).filter(|l| l.key.is_some()) else { continue };
                let at = self.locate_of(&inner);
                *self.relay.shared.eff.lock() = Some(inner);
                if at.is_some() {
                    return at;
                }
            }
        }
        self.tell(format!("no line of a relay in the TXT records of {name}, or none answered"));
        None
    }

    /// Where the relay of `line` is now. Itself: its name looked up. Read: each keeper in turn, 3 tries of a second each, 8 random
    /// bytes new each - the answer the address and the minutes since it was written, taken only when the read key signed it with
    /// them: the address of the relay from anyone else would send the server, and its binds, to another computer. One written within
    /// 2 minutes is taken at once, else the freshest of all; the port is of the line. None - not found, told the server.
    fn locate_of(&mut self, line: &Line) -> Option<Place> {
        let (reads, port) = match &line.at {
            Where::Point(point, port) => {
                return match ipv4(point) {
                    Ok(ip) => Some(Place { ip, port: *port, name: point.clone() }),
                    Err(e) => {
                        let point = point.clone();
                        self.tell(format!("the relay {point}: {e}"));
                        None
                    }
                };
            }
            Where::Read(reads, port) => (reads, *port),
        };
        let best = read_at(reads, |to, key, nonce| self.answer(to, &read_packet(key, nonce), |got| read_answer(key, nonce, got)));
        if best.is_none() {
            self.tell("no address of the relay from its keepers: a wrong read key, the relay has not written its address there yet, or this address is blocked for wrong keys".into());
        }
        best.map(|ip| Place { ip, port, name: ip.to_string() })
    }

    /// The answer from `to` to `request` that `take` takes, within `ANSWER`, as [`reply`]; None - none. No way out now, or refused
    /// at once: the request again after the rest of the second - not a storm of requests.
    fn answer<T>(&self, to: SocketAddr, request: &[u8], take: impl FnMut(&[u8]) -> Option<T>) -> Option<T> {
        let started = Instant::now();
        let got = reply(self.udp.as_ref()?, to, request, take);
        if got.is_none() {
            self.pause(ANSWER.saturating_sub(started.elapsed()));
        }
        got
    }

    /// The knock is due: `knock` of the times since the last, or none yet.
    fn due(&self) -> bool { self.knocked.is_none_or(|k| k.elapsed() >= self.times.knock) }

    /// Knocks at `at` and dials it until a client comes or `until` - from one local port, so the NAT of this computer keeps one
    /// mapping; the knocks from the socket bound to its number. A try is whole, past `until` too: one cut short is one more try, and
    /// its SYNs. None - nobody came by `until`, or bound again at once: `lost`.
    fn once(&mut self, at: SocketAddrV4, until: Instant) -> Option<TcpStream> {
        let to = SocketAddr::V4(at);
        while Instant::now() < until && !self.closed() {
            if self.relay.holding() {
                if !self.hold_once(to, None) {
                    return None;
                }
                continue;
            }
            if self.knocker.is_none() {
                match pick() {
                    Ok(k) => self.knocker = Some(k),
                    Err(e) => {
                        self.tell(format!("no free local port: {e}"));
                        if self.pause(Duration::from_secs(1)) {
                            return None;
                        }
                        continue;
                    }
                }
                self.knocked = None;
            }
            let (udp, from) = self.knocker.as_ref().expect("picked just now");
            let from = *from;
            // connected to the port of meeting: a refusal of the relay comes back to this socket, and is read at each try and at
            // each knock
            let _ = udp.connect(to);
            if refused(udp) {
                (self.lost, self.knocked) = (true, None);
                return None;
            }
            if self.due() {
                // no way out now - Wi-Fi joining again, the cable out, the computer waking -: nothing dialed after it; again in a moment
                if let Err(e) = udp.send(&self.knock[..self.knock_len]) {
                    // the refusal came with the send: the knock is right, the address another
                    if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::ConnectionReset) {
                        (self.lost, self.knocked) = (true, None);
                        return None;
                    }
                    if self.pause(PAUSE) {
                        return None;
                    }
                    continue;
                }
                self.knocked = Some(Instant::now());
            }
            let started = Instant::now();
            let tcp = match dial_from(from, to, self.buffer) {
                Ok(tcp) => tcp,
                Err(e) => {
                    // a connection of a meeting before still lives at this local port, or it cannot be bound: a new one, with its knock
                    if !matches!(e.kind(), io::ErrorKind::AddrInUse | io::ErrorKind::AddrNotAvailable) {
                        self.tell(format!("TCP: {e}"));
                    }
                    (self.knocker, self.knocked) = (None, None);
                    if self.pause(Duration::from_secs(1)) {
                        return None;
                    }
                    continue;
                }
            };
            let mut ready = self.waiting(&tcp, self.times.dial);
            if self.lost || self.closed() {
                return None;
            }
            // a meeting that came at the end of the try is under way - the SYN of the client here, its answer not yet back -: closed
            // now, it would end the connection the client already has. It is given the time to come
            let began = !ready && meeting(&tcp);
            if began {
                ready = writable(&tcp, Duration::from_secs(2));
            }
            if ready {
                match tcp.take_error() {
                    Ok(None) if tcp.peer_addr().is_ok() => {
                        // the meeting closed the port: the next try knocks at once, from a new local port - this one is the connection's now
                        (self.knocker, self.knocked, self.refusals, self.told) = (None, None, 0, None);
                        // after a minute of silence a probe each 10 s, 6 of them: a client gone without a word is found, and a silent session
                        // stays known to the NATs on the way, which forget a silent connection in minutes
                        let probes = TcpKeepalive::new().with_time(Duration::from_secs(60));
                        #[cfg(not(target_os = "espidf"))] // socket2 sets no interval on lwIP: its own stays
                        let probes = probes.with_interval(Duration::from_secs(10));
                        #[cfg(any(target_os = "linux", target_os = "android", target_os = "macos", target_os = "ios", target_os = "freebsd", windows))]
                        let probes = probes.with_retries(6);
                        let _ = SockRef::from(&tcp).set_tcp_keepalive(&probes);
                        return Some(tcp.into());
                    }
                    // refused: the port is not open - the knock was lost, or came too late -: knocked again at once; `REFUSALS` times
                    // in a row - the relay may know the port no more. The network down is no refusal: no knock with the key each 2 s for it
                    Ok(Some(e)) if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::ConnectionReset) => {
                        self.knocked = None;
                        if e.kind() == io::ErrorKind::ConnectionRefused {
                            self.refusals += 1;
                            if self.refusals >= REFUSALS {
                                (self.refusals, self.lost) = (0, true);
                                return None;
                            }
                        }
                    }
                    _ => {}
                }
            } else {
                self.refusals = 0; // the port is open, the server waits at it: the row of refusals is over
                // a meeting began and did not come - a SYN of someone who went no further. For the relay it is a meeting all the
                // same: the port is closed, and what it keeps of it is of this local port. A new one, and its knock, as after a meeting
                if began {
                    (self.knocker, self.knocked) = (None, None);
                }
            }
            drop(tcp);
            // refused at once, or the network is down: a pause, not a storm of tries
            if let Some(rest) = PAUSE.checked_sub(started.elapsed()) {
                if self.pause(rest) {
                    return None;
                }
            }
        }
        None
    }

    /// A second of a hold: no try dials the relay, the hold goes from the local port of the knocks - the port stays given to this
    /// server, closed. A refusal of it: bound again ( `lost` ). `asks` - with a token: where this one can be reached is learnt for the
    /// local port of the knocks, as it is made. False - closed, or bound again.
    fn hold_once(&mut self, to: SocketAddr, asks: Option<SocketAddr>) -> bool {
        if let Some(d) = self.direct.as_mut() {
            (d.trying, d.next_try) = (None, Instant::now());
            d.punches.clear();
        }
        if self.knocker.is_none() {
            match pick() {
                Ok(k) => self.knocker = Some(k),
                Err(e) => {
                    self.tell(format!("no free local port: {e}"));
                    return !self.pause(Duration::from_secs(1));
                }
            }
            if let (Some(asks), Some((udp, from)), Some(d)) = (asks, self.knocker.as_ref(), self.direct.as_mut()) {
                d.me = here(udp, asks, from.port());
            }
        }
        let (udp, _) = self.knocker.as_ref().expect("picked");
        let _ = udp.connect(to);
        if let Some(d) = self.direct.as_mut() {
            d.knocks_to = Some(to);
        }
        if refused(udp) {
            (self.lost, self.knocked) = (true, None);
            return false;
        }
        let mut hold = [0u8; 17]; // the key of the knocks and one byte more
        hold[..16].copy_from_slice(&self.knock[..16]);
        if let Err(e) = udp.send(&hold) {
            if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::ConnectionReset) {
                (self.lost, self.knocked) = (true, None);
                return false;
            }
        }
        self.knocked = None; // held no more: knocked at once
        !self.pause(Duration::from_secs(1))
    }

    /// Waits up to `dial` for a try to end - met, or refused -, knocking meanwhile as each knock is due: a try may be longer than
    /// the time between two knocks, and the NAT of this computer must keep the mapping of the knocks. A knock refused meanwhile ends
    /// the wait, with `lost`. True: the try ended. Closed meanwhile: within a second.
    fn waiting(&mut self, tcp: &Socket, dial: Duration) -> bool {
        let end = Instant::now() + dial;
        loop {
            let now = Instant::now();
            let Some(left) = end.checked_duration_since(now).filter(|left| !left.is_zero()) else { return false };
            if self.closed() {
                return false;
            }
            let due = self.knocked.map_or(Duration::ZERO, |k| (k + self.times.knock).saturating_duration_since(now));
            if writable(tcp, due.min(left).min(Duration::from_secs(1))) {
                return true;
            }
            if !self.due() {
                continue;
            }
            let (udp, _) = self.knocker.as_ref().expect("the knocker of the try");
            if refused(udp) {
                (self.lost, self.knocked) = (true, None);
                return false;
            }
            if let Err(e) = udp.send(&self.knock[..self.knock_len]) {
                if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::ConnectionReset) {
                    (self.lost, self.knocked) = (true, None);
                    return false;
                }
            }
            self.knocked = Some(Instant::now());
        }
    }
}

/// The state of a TCP socket in the system: Linux and Android - `TCP_INFO`, its first byte; macOS and iOS - `TCP_CONNECTION_INFO`,
/// its first byte; Windows - `SIO_TCP_INFO`, the state first. SYN_SENT is 2 in all of them. None - the system says nothing.
#[cfg(any(target_os = "linux", target_os = "android", target_os = "macos", target_os = "ios"))]
fn tcp_state(s: &Socket) -> Option<u8> {
    use std::os::fd::AsRawFd;
    #[cfg(any(target_os = "linux", target_os = "android"))]
    let option = libc::TCP_INFO;
    #[cfg(any(target_os = "macos", target_os = "ios"))]
    let option = 0x106; // TCP_CONNECTION_INFO
    let mut info = [0u8; 256];
    let mut len = info.len() as libc::socklen_t;
    let r = unsafe { libc::getsockopt(s.as_raw_fd(), libc::IPPROTO_TCP, option, info.as_mut_ptr().cast(), &mut len) };
    (r == 0 && 0 < len).then_some(info[0])
}

#[cfg(windows)]
fn tcp_state(s: &Socket) -> Option<u8> {
    use std::os::windows::io::AsRawSocket;
    let version = 0u32;
    let mut info = [0u32; 64];
    let mut got = 0u32;
    let r = unsafe {
        ws2::WSAIoctl(s.as_raw_socket() as usize, ws2::SIO_TCP_INFO, (&version as *const u32).cast(), 4, info.as_mut_ptr().cast(), 256, &mut got, std::ptr::null_mut(), std::ptr::null_mut())
    };
    (r == 0 && 4 <= got).then_some(info[0] as u8)
}

#[cfg(not(any(target_os = "linux", target_os = "android", target_os = "macos", target_os = "ios", windows)))]
fn tcp_state(_: &Socket) -> Option<u8> { None }

/// The dialing has met someone and is finishing it: the state of the socket in the system is SYN received or established ( Linux:
/// 3 and 1; the others: 3 and 4 ). The system says nothing - false.
fn meeting(s: &Socket) -> bool {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    return matches!(tcp_state(s), Some(1 | 3));
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    return matches!(tcp_state(s), Some(3 | 4));
}

/// A dialing socket still in SYN_SENT: nothing came back yet. The system says nothing - as if so.
fn syn_sent(s: &Socket) -> bool { tcp_state(s).is_none_or(|state| state == 2) }

#[cfg(windows)]
mod ws2 {
    use std::ffi::c_void;
    #[repr(C)]
    pub struct WSAPOLLFD {
        pub fd:      usize,
        pub events:  i16,
        pub revents: i16,
    }
    pub const POLLWRNORM: i16 = 0x0010;
    pub const POLLRDNORM: i16 = 0x0100;
    pub const SIO_TCP_INFO: u32 = 0xD800_0027;
    #[link(name = "ws2_32")]
    extern "system" {
        pub fn WSAPoll(fds: *mut WSAPOLLFD, n: u32, timeout: i32) -> i32;
        pub fn WSAIoctl(s: usize, code: u32, inb: *const c_void, inlen: u32, outb: *mut c_void, outlen: u32, returned: *mut u32, overlapped: *mut c_void, routine: *mut c_void) -> i32;
    }
}

/// One socket a poll waits on, as the system takes it ( `pollfd`, `WSAPOLLFD` ): what it waits for, what came.
#[repr(C)]
struct Pfd {
    #[cfg(unix)]
    fd:      libc::c_int,
    #[cfg(windows)]
    fd:      usize,
    events:  i16,
    revents: i16,
}

#[cfg(unix)]
const READ: i16 = libc::POLLIN;
#[cfg(unix)]
const WRITE: i16 = libc::POLLOUT;
#[cfg(windows)]
const READ: i16 = ws2::POLLRDNORM;
#[cfg(windows)]
const WRITE: i16 = ws2::POLLWRNORM;

impl Pfd {
    #[cfg(unix)]
    fn of(s: &impl std::os::fd::AsRawFd, events: i16) -> Pfd { Pfd { fd: s.as_raw_fd(), events, revents: 0 } }
    #[cfg(windows)]
    fn of(s: &impl std::os::windows::io::AsRawSocket, events: i16) -> Pfd { Pfd { fd: s.as_raw_socket() as usize, events, revents: 0 } }
}

/// Waits up to `wait` for any of `fds`: what came is in their `revents` - an error or an end too.
fn poll(fds: &mut [Pfd], wait: Duration) -> bool {
    let ms = wait.as_millis().min(i32::MAX as u128) as i32;
    #[cfg(unix)]
    let n = unsafe { libc::poll(fds.as_mut_ptr().cast(), fds.len() as libc::nfds_t, ms) };
    #[cfg(windows)]
    let n = unsafe { ws2::WSAPoll(fds.as_mut_ptr().cast(), fds.len() as u32, ms) };
    0 < n
}

/// A local port for the knocks and the dialing both: free for UDP - the socket of the knocks bound to it - and for TCP. The system
/// picks the first; then one at random of the dynamic ports: Windows gives the ports of UDP one after another, and a block of 100 of
/// them may be excluded for TCP ( Hyper-V ). The relay sees one port in both when the NAT keeps it, and knows the side that waits by
/// it: a client behind the same NAT is never taken for it. The socket of the knocks does not wait: `refused` reads it.
fn pick() -> io::Result<(UdpSocket, SocketAddr)> {
    for i in 0..64 {
        let port = if i == 0 {
            0
        } else {
            let mut b = [0u8; 2];
            getrandom::fill(&mut b).map_err(|e| io::Error::other(e.to_string()))?;
            49152 + u16::from_ne_bytes(b) % 16384
        };
        let Ok(udp) = sockets::udp((Ipv4Addr::UNSPECIFIED, port).into()) else { continue };
        let from = udp.local_addr()?;
        let tcp = sockets::socket(Domain::IPV4, Type::STREAM)?;
        tcp.set_reuse_address(true)?;
        if tcp.bind(&from.into()).is_ok() {
            udp.set_nonblocking(true)?;
            return Ok((udp, from));
        }
    }
    Err(io::Error::other("no local port free for UDP and TCP both"))
}

/// A try of dialing `to` from `from`, begun: the socket does not wait, `writable` says when it ends.
fn dial_from(from: SocketAddr, to: SocketAddr, receive_buffer: Option<usize>) -> io::Result<Socket> {
    let tcp = sockets::socket(Domain::IPV4, Type::STREAM)?;
    shared(&tcp)?;
    if let Some(size) = receive_buffer {
        let _ = tcp.set_recv_buffer_size(size); // before the SYN: only then is the scale of the window right
    }
    tcp.bind(&from.into())?;
    tcp.set_nonblocking(true)?;
    match tcp.connect(&to.into()) {
        Ok(()) => Ok(tcp),
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(tcp),
        #[cfg(unix)]
        Err(e) if e.raw_os_error() == Some(libc::EINPROGRESS) => Ok(tcp),
        Err(e) => Err(e),
    }
}

/// The try on `tcp` ended within `wait`: connected, or refused - `take_error` says which.
#[cfg(unix)]
fn writable(tcp: &Socket, wait: Duration) -> bool {
    use std::os::fd::AsRawFd;
    let mut fd = libc::pollfd { fd: tcp.as_raw_fd(), events: libc::POLLOUT, revents: 0 };
    let ms = wait.as_millis().min(i32::MAX as u128) as libc::c_int;
    unsafe { libc::poll(&mut fd, 1, ms) > 0 && fd.revents != 0 }
}

#[cfg(windows)]
fn writable(tcp: &Socket, wait: Duration) -> bool {
    use std::os::windows::io::AsRawSocket;
    let mut fd = ws2::WSAPOLLFD { fd: tcp.as_raw_socket() as usize, events: ws2::POLLWRNORM, revents: 0 };
    let ms = wait.as_millis().min(i32::MAX as u128) as i32;
    unsafe { ws2::WSAPoll(&mut fd, 1, ms) > 0 && fd.revents != 0 }
}

/// The relay refused a knock: an ICMP port unreachable came back to the socket of the knocks, connected to the port of meeting - the
/// key is right, the address another than it was bound from. What else came to it is read and passed over.
fn refused(udp: &UdpSocket) -> bool {
    let refusal = |e: &io::Error| matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::ConnectionReset);
    if let Ok(Some(e)) = udp.take_error() {
        if refusal(&e) {
            return true;
        }
    }
    let mut got = [0u8; 64];
    loop {
        match udp.recv(&mut got) {
            Ok(_) => continue,
            Err(e) => return refusal(&e),
        }
    }
}

pub(crate) fn ipv4(host: &str) -> io::Result<Ipv4Addr> {
    super::super::names::resolve(host, 0)?
        .into_iter()
        .find_map(|a| match a {
            SocketAddr::V4(a) => Some(*a.ip()),
            SocketAddr::V6(_) => None,
        })
        .ok_or_else(|| io::Error::other("no IPv4 address"))
}

// the direct way ( README of AdHoc Relay, "Directly, when the two can" )

/// The key of a call of `token`, 8 bytes: the first 8 of SHA-256 of `adhoc-relay call` and the token. The server knocks with it after
/// the key of its knocks; a client calls with it.
pub fn call_key(token: &[u8]) -> [u8; 8] {
    let h = Sha256::new().chain_update(b"adhoc-relay call").chain_update(token).finalize();
    h[..8].try_into().expect("8 of 32")
}

/// STUN at the first port of the relay ( RFC 8489, a Binding Request with no attributes ), up to 3 tries of a second, from `udp` - not
/// waiting, not connected: the public address and port the relay sees it at. None - no answer.
pub fn stun(udp: &UdpSocket, asks: SocketAddr) -> Option<SocketAddrV4> {
    const MAGIC: u32 = 0x2112_A442;
    let mut request = [0u8; 20];
    request[1] = 1; // a Binding Request, no attributes
    request[4..8].copy_from_slice(&MAGIC.to_be_bytes());
    let mut got = [0u8; 64];
    for _ in 0..3 {
        getrandom::fill(&mut request[8..]).ok()?;
        udp.send_to(&request, asks).ok()?;
        let until = Instant::now() + ANSWER;
        while let Some(left) = until.checked_duration_since(Instant::now()).filter(|l| !l.is_zero()) {
            if !poll(&mut [Pfd::of(udp, READ)], left) {
                break;
            }
            let Ok((n, _)) = udp.recv_from(&mut got) else { continue };
            // a Binding Success Response to this request, its XOR-MAPPED-ADDRESS of IPv4 first: 32 bytes
            if n != 32 || got[8..20] != request[8..] || got[20..24] != [0, 0x20, 0, 8] || got[25] != 1 {
                continue;
            }
            let ip = u32::from_be_bytes(got[28..32].try_into().unwrap()) ^ MAGIC;
            let port = u16::from_be_bytes([got[26], got[27]]) ^ (MAGIC >> 16) as u16;
            return Some(SocketAddrV4::new(Ipv4Addr::from(ip), port));
        }
    }
    None
}

/// Where one can be reached, 30 bytes: the public IPv4 address and port the relay sees by STUN - none when that port is not the local
/// one, the NAT changes ports -, the IPv4 address in the LAN - of the way to the relay - and the local port, the IPv6 address of the way
/// out - none of the link only - and the local port. Zeros where none. The STUN goes from `udp`, bound to `local` and not connected yet,
/// to the first port of the relay.
pub fn here(udp: &UdpSocket, asks: SocketAddr, local: u16) -> [u8; 30] {
    let mut me = [0u8; 30];
    if let Some(public) = stun(udp, asks).filter(|p| p.port() == local) {
        me[..4].copy_from_slice(&public.ip().octets());
        me[4..6].copy_from_slice(&local.to_be_bytes());
    }
    let way = |from: SocketAddr, to: SocketAddr| sockets::udp(from).and_then(|u| u.connect(to).and_then(|_| u.local_addr()));
    if let Ok(SocketAddr::V4(lan)) = way((Ipv4Addr::UNSPECIFIED, 0).into(), asks) {
        me[6..10].copy_from_slice(&lan.ip().octets());
        me[10..12].copy_from_slice(&local.to_be_bytes());
    }
    // no packet goes: the system only picks the way out. The port must be free over IPv6 too
    if let Ok(SocketAddr::V6(v6)) = way((std::net::Ipv6Addr::UNSPECIFIED, 0).into(), "[2001:db8::1]:9".parse().expect("an address")) {
        let link = (v6.ip().segments()[0] & 0xffc0) == 0xfe80 || (v6.ip().segments()[0] & 0xffc0) == 0xfec0;
        let free = || -> io::Result<()> {
            let t = sockets::socket(Domain::IPV6, Type::STREAM)?;
            t.set_only_v6(true)?;
            shared(&t)?;
            t.bind(&SocketAddr::from((std::net::Ipv6Addr::UNSPECIFIED, local)).into())
        };
        if !link && free().is_ok() {
            me[12..28].copy_from_slice(&v6.ip().octets());
            me[28..30].copy_from_slice(&local.to_be_bytes());
        }
    }
    me
}

/// Where to dial the other, by its 30 bytes and those of this one: over IPv6 when both have it - no NAT there, the firewalls of their
/// routers let in what answers their own SYNs -; behind one NAT - one public address - in its LAN; else at its public address, when
/// both have one.
pub fn targets(me: &[u8], other: &[u8]) -> Vec<SocketAddr> {
    let any = |b: &[u8]| b.iter().any(|&x| x != 0);
    let port = |b: &[u8]| u16::from_be_bytes([b[0], b[1]]);
    let mut to = Vec::with_capacity(2);
    if any(&me[12..28]) && any(&other[12..28]) {
        to.push(SocketAddr::from((std::net::Ipv6Addr::from(<[u8; 16]>::try_from(&other[12..28]).unwrap()), port(&other[28..]))));
    }
    if any(&me[..4]) && any(&other[..4]) {
        if me[..4] != other[..4] {
            to.push(SocketAddr::from((Ipv4Addr::new(other[0], other[1], other[2], other[3]), port(&other[4..]))));
        } else if any(&other[6..10]) {
            to.push(SocketAddr::from((Ipv4Addr::new(other[6], other[7], other[8], other[9]), port(&other[10..]))));
        }
    }
    to
}

/// The local port shared by the sockets that dial from it at once - the try at the relay and the punches: a connection of each
/// dialed somewhere else.
fn shared(tcp: &Socket) -> io::Result<()> {
    tcp.set_reuse_address(true)?;
    #[cfg(all(unix, not(any(target_os = "solaris", target_os = "illumos"))))]
    let _ = tcp.set_reuse_port(true);
    Ok(())
}

/// A punch: a TCP socket from `local`, dialing `to` - over IPv4 or IPv6 -, not waiting.
fn dial_to(local: u16, to: SocketAddr) -> io::Result<Socket> {
    let tcp = sockets::socket(Domain::for_address(to), Type::STREAM)?;
    let from: SocketAddr = if to.is_ipv6() {
        tcp.set_only_v6(true)?;
        (std::net::Ipv6Addr::UNSPECIFIED, local).into()
    } else {
        (Ipv4Addr::UNSPECIFIED, local).into()
    };
    shared(&tcp)?;
    tcp.bind(&from.into())?;
    tcp.set_nonblocking(true)?;
    match tcp.connect(&to.into()) {
        Ok(()) => Ok(tcp),
        Err(e) if e.kind() == io::ErrorKind::WouldBlock => Ok(tcp),
        #[cfg(unix)]
        Err(e) if e.raw_os_error() == Some(libc::EINPROGRESS) => Ok(tcp),
        Err(e) => Err(e),
    }
}

/// The socket that met, for whoever takes it: waiting on its reads, keepalive on - after a minute of silence a probe each 10 s, 6 of
/// them: a peer gone without a word is found, and a silent session stays known to the NATs on the way.
fn kept(tcp: Socket) -> TcpStream {
    let _ = tcp.set_nonblocking(false);
    let probes = TcpKeepalive::new().with_time(Duration::from_secs(60));
    #[cfg(not(target_os = "espidf"))] // socket2 sets no interval on lwIP: its own stays
    let probes = probes.with_interval(Duration::from_secs(10));
    #[cfg(any(target_os = "linux", target_os = "android", target_os = "macos", target_os = "ios", target_os = "freebsd", windows))]
    let probes = probes.with_retries(6);
    let _ = tcp.set_tcp_keepalive(&probes);
    tcp.into()
}

/// A punch of the server: where the client that called can be reached, its socket - a new one each 300 ms while nothing came back,
/// and at once after a refusal -, when it was dialed.
struct Punch {
    to:     SocketAddr,
    socket: Option<Socket>,
    at:     Instant,
}

/// A connection made, by whichever way, till it brings the token or 10 s go by; `got` - the bytes of the token it brought so far.
struct Ready {
    socket: Socket,
    until:  Instant,
    got:    usize,
}

/// The direct way of a server: the token of its clients, and what it is doing on that way.
pub(crate) struct Direct {
    token:       Vec<u8>,
    /// the knockers of the local ports before, each till 6 s after its meeting: the relay sends a call to where the server dialed it
    /// from up to 5 s before - it cannot change that from the path of a packet -, and the server answers it there too
    olds:        Vec<(UdpSocket, Instant)>,
    punches:     Vec<Punch>,
    punch_until: Instant,
    ready:       Vec<Ready>,
    /// where this server can be reached from the local port of now: the answer to a call
    me:          [u8; 30],
    /// the try of dialing the relay under way, when it began; the next one no sooner than `next_try`; a meeting under way at the end
    /// of the try - it is given 2 s more
    trying:      Option<Socket>,
    try_from:    Instant,
    next_try:    Instant,
    began:       bool,
    fds:         Vec<Pfd>,
    /// where the socket of the knocks of now is connected: the port of meeting it knocks at
    knocks_to:   Option<SocketAddr>,
}

impl Direct {
    fn new(token: &[u8]) -> Direct {
        let now = Instant::now();
        Direct { token: token.to_vec(), olds: Vec::new(), punches: Vec::new(), punch_until: now, ready: Vec::new(), me: [0; 30], trying: None, try_from: now, next_try: now, began: false, fds: Vec::new(), knocks_to: None }
    }
}

impl Waiter {
    /// As [`once`](Self::once), with the token: the server knocks with its key of a call too, and the relay sends it the calls of the
    /// clients - the key of the call and where the client can be reached. It answers where it can be reached, the same way back, and
    /// dials the client from its local port while the client dials it: over IPv6, in the LAN, at the public addresses. Each connection
    /// made - by a meeting at the relay too - brings the token first; the first that brings it is returned, any other is cut off.
    /// `asks` - the first port of the relay: the STUN of where this one is.
    fn once_direct(&mut self, at: SocketAddrV4, asks: SocketAddrV4, until: Instant) -> Option<TcpStream> {
        let to = SocketAddr::V4(at);
        while Instant::now() < until && !self.closed() {
            if self.relay.holding() {
                if !self.hold_once(to, Some(SocketAddr::V4(asks))) {
                    return None;
                }
                continue;
            }
            if self.knocker.is_none() {
                match pick() {
                    Ok(k) => self.knocker = Some(k),
                    Err(e) => {
                        self.tell(format!("no free local port: {e}"));
                        if self.pause(Duration::from_secs(1)) {
                            return None;
                        }
                        continue;
                    }
                }
                // the knock and the try first: a client calls only while the server dials. Then where this one can be reached, from the
                // socket of the knocks not connected yet - the answer of STUN comes from the first port of the relay
                let (udp, from) = self.knocker.as_ref().expect("picked just now");
                let _ = udp.send_to(&self.knock[..self.knock_len], to);
                let me = here(udp, SocketAddr::V4(asks), from.port());
                let _ = udp.connect(to); // a refusal of the relay comes back to it from now on
                self.knocked = Some(Instant::now());
                let d = self.direct.as_mut().expect("the direct way");
                (d.me, d.knocks_to) = (me, Some(to));
                self.start_try(to);
                continue;
            }
            // bound anew at another port, or the relay moved: the knocks go there now
            if let Some((udp, _)) = &self.knocker {
                let d = self.direct.as_mut().expect("the direct way");
                if d.knocks_to != Some(to) {
                    let _ = udp.connect(to);
                    (d.knocks_to, self.knocked) = (Some(to), None);
                }
            }
            let d = self.direct.as_mut().expect("the direct way");
            if d.trying.is_none() && d.next_try <= Instant::now() {
                self.start_try(to);
                continue;
            }
            let now = Instant::now();
            let d = self.direct.as_mut().expect("the direct way");
            let mut wake = until.min(self.knocked.map_or(now, |k| k + self.times.knock));
            wake = wake.min(if d.trying.is_some() { d.try_from + self.times.dial + if d.began { Duration::from_secs(2) } else { Duration::ZERO } } else { d.next_try });
            if !d.punches.is_empty() {
                wake = wake.min(d.punch_until).min(now + Duration::from_millis(50));
            }
            // what the poll waits on, in this order: the knocker, the knockers before, the connections that bring the token, the try,
            // the punches
            let mut fds = std::mem::take(&mut d.fds);
            fds.clear();
            fds.push(Pfd::of(&self.knocker.as_ref().expect("the knocker").0, READ));
            for (o, until) in &d.olds {
                fds.push(Pfd::of(o, READ));
                wake = wake.min(*until);
            }
            for r in &d.ready {
                fds.push(Pfd::of(&r.socket, READ));
                wake = wake.min(r.until);
            }
            if let Some(t) = &d.trying {
                fds.push(Pfd::of(t, WRITE));
            }
            for p in d.punches.iter().filter_map(|p| p.socket.as_ref()) {
                fds.push(Pfd::of(p, WRITE));
            }
            poll(&mut fds, wake.saturating_duration_since(now).min(Duration::from_secs(1))); // closed: seen within a second
            let (olds, ready) = (d.olds.len(), d.ready.len());
            if self.closed() {
                return None;
            }
            let came = |i: usize| fds[i].revents != 0;
            // the connections that bring the token: the first whole is served
            for i in (0..ready).rev() {
                if came(1 + olds + i) {
                    if let Some(winner) = self.brought(i) {
                        self.direct.as_mut().expect("the direct way").fds = fds;
                        return Some(winner);
                    }
                }
            }
            // the try and the punches that ended
            let d = self.direct.as_mut().expect("the direct way");
            let mut at = 1 + olds + ready;
            if d.trying.is_some() {
                if came(at) {
                    self.try_ended();
                }
                at += 1;
            }
            let d = self.direct.as_mut().expect("the direct way");
            let mut i = 0;
            for p in d.punches.iter_mut() {
                if p.socket.is_none() {
                    continue;
                }
                if came(at + i) {
                    let s = p.socket.take().expect("dialing");
                    match s.take_error() {
                        Ok(None) if s.peer_addr().is_ok() => {
                            d.ready.push(Ready { socket: s, until: Instant::now() + Duration::from_secs(10), got: 0 });
                            p.at = d.punch_until; // done: not dialed again
                        }
                        _ => {} // refused: dialed again at once
                    }
                }
                i += 1;
            }
            // the calls, and a refusal of a knock
            let refused = came(0) && self.heard(None);
            for k in 0..olds {
                if came(1 + k) {
                    let kept = std::mem::take(&mut self.direct.as_mut().expect("the direct way").olds);
                    if let Some((o, _)) = kept.get(k) {
                        self.heard(Some(o));
                    }
                    self.direct.as_mut().expect("the direct way").olds = kept;
                }
            }
            self.direct.as_mut().expect("the direct way").fds = fds;
            if refused || self.lost {
                return None;
            }
            self.timers(to);
            if self.lost {
                return None;
            }
        }
        None
    }

    /// A try of dialing the port of meeting from the local port, begun; that port cannot be bound now - a new one.
    fn start_try(&mut self, to: SocketAddr) {
        let from = self.knocker.as_ref().map(|k| k.1);
        let tried = from.map(|from| dial_from(from, to, self.buffer));
        let d = self.direct.as_mut().expect("the direct way");
        match tried {
            Some(Ok(tcp)) => {
                (d.trying, d.try_from, d.began) = (Some(tcp), Instant::now(), false);
            }
            _ => {
                d.next_try = Instant::now() + Duration::from_secs(1);
                self.rotate();
            }
        }
    }

    /// A new local port from now on, its knock at once: the socket of the knocks of this one kept 6 s more for calls.
    fn rotate(&mut self) {
        let d = self.direct.as_mut().expect("the direct way");
        if let Some((k, _)) = self.knocker.take() {
            d.olds.push((k, Instant::now() + Duration::from_secs(6)));
        }
        d.punches.clear();
        self.knocked = None;
    }

    /// The try at the relay ended: met - it brings the token; refused - as a try is.
    fn try_ended(&mut self) {
        let d = self.direct.as_mut().expect("the direct way");
        let Some(tcp) = d.trying.take() else { return };
        d.began = false;
        match tcp.take_error() {
            Ok(None) if tcp.peer_addr().is_ok() => {
                // met at the relay: the meeting closed the port - a new local port, its knock at once
                d.ready.push(Ready { socket: tcp, until: Instant::now() + Duration::from_secs(10), got: 0 });
                d.next_try = Instant::now();
                self.refusals = 0;
                self.rotate();
            }
            other => {
                d.next_try = d.try_from + PAUSE; // refused at once, or the network is down: a pause, not a storm of tries
                if let Ok(Some(e)) | Err(e) = other {
                    if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::ConnectionReset) {
                        self.knocked = None; // the port is not open: knocked again at once
                        if e.kind() == io::ErrorKind::ConnectionRefused {
                            self.refusals += 1;
                            if self.refusals >= REFUSALS {
                                (self.refusals, self.lost) = (0, true);
                            }
                        }
                    }
                }
            }
        }
    }

    /// What came to a socket of the knocks - `old`, or the knocker of now: a call is answered where this one can be reached, and its
    /// client dialed. True - a refusal of a knock at the knocker of now: the relay knows the key of the knocks from another address.
    fn heard(&mut self, old: Option<&UdpSocket>) -> bool {
        let mut got = [0u8; 64];
        let d = self.direct.as_mut().expect("the direct way");
        let Some(s) = old.or(self.knocker.as_ref().map(|k| &k.0)) else { return false };
        loop {
            match s.recv(&mut got) {
                // a call, sent on by the relay from the port of meeting: the key of the call, where the client can be reached
                Ok(38) if got[..8] == self.knock[16..24] => {
                    let _ = s.send(&d.me); // the answer goes back the way the call came
                    let now = Instant::now();
                    d.punches = targets(&d.me, &got[8..38]).into_iter().map(|to| Punch { to, socket: None, at: now }).collect();
                    d.punch_until = now + Duration::from_secs(3);
                }
                Ok(_) => {}
                Err(e) if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::ConnectionReset) => {
                    if old.is_some() {
                        return false; // of a local port before: nothing to do with it now
                    }
                    (self.lost, self.knocked) = (true, None);
                    return true;
                }
                Err(_) => return false,
            }
        }
    }

    /// Reads what connection `i` brought: the token whole - it is served, the others cut off, the punches ended, a new local port from
    /// now on. Anything else, or its end: cut off.
    fn brought(&mut self, i: usize) -> Option<TcpStream> {
        use std::io::Read;
        let d = self.direct.as_mut().expect("the direct way");
        let mut got = [0u8; 64];
        let r = &mut d.ready[i];
        let want = (d.token.len() - r.got).min(got.len());
        match (&r.socket).read(&mut got[..want]) {
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => return None,
            Ok(n) if 0 < n && got[..n] == d.token[r.got..r.got + n] => {
                r.got += n;
                if r.got < d.token.len() {
                    return None;
                }
            }
            _ => {
                d.ready.swap_remove(i); // a stranger, or gone
                return None;
            }
        }
        let winner = d.ready.swap_remove(i).socket;
        d.ready.clear();
        d.trying = None;
        d.next_try = Instant::now();
        (self.refusals, self.told) = (0, None);
        self.rotate();
        Some(kept(winner))
    }

    /// The times of the direct way: the end of a try, the knock, the punches, the knockers and the connections that waited too long.
    fn timers(&mut self, _to: SocketAddr) {
        let now = Instant::now();
        let dial = self.times.dial;
        let d = self.direct.as_mut().expect("the direct way");
        if let Some(t) = &d.trying {
            if d.try_from + dial + if d.began { Duration::from_secs(2) } else { Duration::ZERO } <= now {
                // a meeting that came at the end of the try is under way - the SYN of the client here, its answer not yet back -: closed
                // now, it would end the connection the client already has. It is given the time to come
                if !d.began && meeting(t) {
                    d.began = true;
                } else {
                    let began = d.began;
                    (d.trying, d.next_try, d.began) = (None, now, false);
                    self.refusals = 0; // the port is open, the server waits at it
                    if began {
                        self.rotate(); // a meeting began and did not come: for the relay it was a meeting all the same
                    }
                }
            }
        }
        if self.knocker.is_some() && self.due() {
            // what came meanwhile read first - a call is answered, not dropped; a refusal: bound again
            let pending = self.knocker.as_ref().and_then(|(udp, _)| udp.take_error().ok().flatten());
            if pending.is_some_and(|e| matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::ConnectionReset)) || self.heard(None) {
                (self.lost, self.knocked) = (true, None);
                return;
            }
            let (udp, _) = self.knocker.as_ref().expect("the knocker");
            if let Err(e) = udp.send(&self.knock[..self.knock_len]) {
                if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::ConnectionReset) {
                    (self.lost, self.knocked) = (true, None);
                    return;
                }
            }
            self.knocked = Some(now);
        }
        let local = self.knocker.as_ref().map(|k| k.1.port());
        let d = self.direct.as_mut().expect("the direct way");
        if !d.punches.is_empty() {
            if d.punch_until <= now {
                d.punches.clear();
            } else if let Some(local) = local {
                for p in d.punches.iter_mut().filter(|p| p.at < d.punch_until) {
                    // the first SYN of one may reach the router of the other before that router saw the SYN of its own side: the next
                    // one meets
                    if p.socket.as_ref().is_none_or(|s| Duration::from_millis(300) <= now - p.at && syn_sent(s)) {
                        p.socket = dial_to(local, p.to).ok();
                        p.at = now;
                    }
                }
            }
        }
        d.olds.retain(|(_, until)| now < *until);
        d.ready.retain(|r| now < r.until); // silent: no token in time
    }
}

/// The client of a server that waits at a relay with a token: a TCP socket to it, directly when the two can, else through the relay
/// ( README of AdHoc Relay, "Directly, when the two can" ). The client learns where it can be reached - the public address by STUN at
/// `first`, the first port of the relay; its LAN; its IPv6 -, calls the server at the port of meeting - the key of the call of `token`
/// and those 30 bytes -, and the relay sends the call on: the server answers where it can be reached. Both dial each other from the
/// local ports they called and knock from, for up to `wait`; nothing met, nothing to call with - a NAT that changes ports and no IPv6
/// -, or the call refused - the server does not dial the relay this moment -: the client dials the port of meeting, and meets the
/// server there. The token goes first on the connection, by whichever way: the server takes the first that brings it. Blocks:
/// seconds at most.
///
/// The relay sends nobody to anybody by itself, and never sees that the two are behind one NAT: directly only when the server waits
/// with the token too ( [`Server::bind_relay`], [`Relay::wait`] ) - it then cuts off a client that dials the port of meeting as an
/// address. A server that waits with no token is dialed as any, and every byte crosses the relay.
pub fn dial(host: &str, port: u16, token: &[u8], wait: Duration, first: u16) -> io::Result<TcpStream> {
    use std::io::Write;
    let ip = ipv4(host)?;
    let meeting = SocketAddr::V4(SocketAddrV4::new(ip, port));
    let asks = SocketAddr::V4(SocketAddrV4::new(ip, first));
    let mut call = [0u8; 38]; // the key of the call, and where this one can be reached
    call[..8].copy_from_slice(&call_key(token));
    let open = |call: &mut [u8; 38]| -> io::Result<(UdpSocket, u16)> {
        let (udp, from) = pick()?;
        call[8..].copy_from_slice(&here(&udp, asks, from.port()));
        Ok((udp, from.port()))
    };
    let (mut udp, mut local) = open(&mut call)?;
    let any = |b: &[u8]| b.iter().any(|&x| x != 0);
    let mut aims = Vec::new();
    if any(&call[8..14]) || any(&call[20..38]) {
        // no answer in 1 s: again. Refused - the server does not dial the relay this moment, or the relay still sends to its local port
        // before the last meeting, up to 5 s after it -: again each second, 6 s at most, from a new local port - the call before is bound
        // to that old port of the server for conntrack, and each call from the same port would go there
        let calling = Instant::now() + Duration::from_secs(6);
        let mut got = [0u8; 64];
        while Instant::now() < calling {
            udp.connect(meeting)?;
            let _ = udp.send(&call);
            if !poll(&mut [Pfd::of(&udp, READ)], ANSWER) {
                continue;
            }
            match udp.recv(&mut got) {
                Ok(30) => {
                    aims = targets(&call[8..], &got[..30]);
                    break;
                }
                Err(e) if matches!(e.kind(), io::ErrorKind::ConnectionRefused | io::ErrorKind::ConnectionReset) => {
                    thread::sleep(Duration::from_secs(1));
                    (udp, local) = open(&mut call)?;
                }
                _ => {}
            }
        }
    }
    drop(udp);
    let tcp = match (!aims.is_empty()).then(|| punch(local, &aims, wait)).flatten() {
        Some(met) => kept(met),
        None => {
            // through the relay, as any client: from any local port
            let tcp = sockets::dial(meeting, Duration::from_secs(10))?;
            kept(Socket::from(tcp))
        }
    };
    (&tcp).write_all(token)?; // the token first
    Ok(tcp)
}

/// Dials `aims` from `local` for up to `wait`: a new SYN each 300 ms while nothing came back, and at once after a refusal. The first
/// connected; None - none.
fn punch(local: u16, aims: &[SocketAddr], wait: Duration) -> Option<Socket> {
    let mut sockets: Vec<(Option<Socket>, Instant)> = aims.iter().map(|_| (None, Instant::now())).collect();
    let until = Instant::now() + wait;
    let mut fds = Vec::with_capacity(aims.len());
    while let Some(left) = until.checked_duration_since(Instant::now()).filter(|l| !l.is_zero()) {
        let now = Instant::now();
        for (i, (s, at)) in sockets.iter_mut().enumerate() {
            if s.as_ref().is_none_or(|s| Duration::from_millis(300) <= now - *at && syn_sent(s)) {
                *s = dial_to(local, aims[i]).ok();
                *at = now;
            }
        }
        fds.clear();
        let mut which = Vec::with_capacity(aims.len());
        for (i, (s, _)) in sockets.iter().enumerate() {
            if let Some(s) = s {
                fds.push(Pfd::of(s, WRITE));
                which.push(i);
            }
        }
        if fds.is_empty() {
            thread::sleep(Duration::from_millis(50).min(left));
            continue;
        }
        poll(&mut fds, Duration::from_millis(50).min(left));
        for (k, &i) in which.iter().enumerate() {
            if fds[k].revents == 0 {
                continue;
            }
            let s = sockets[i].0.take().expect("dialing");
            if let (Ok(None), Ok(_)) = (s.take_error(), s.peer_addr()) {
                return Some(s);
            }
            // refused: dialed again at once
        }
    }
    None
}

// several relays: the door that meets directly ( RELAY.md, "Several relays: the door that meets directly" )

/// How the doors of one server went last, by its doors and their tokens ( [`doors_key`] ): the door taken, whether it met directly,
/// and till when «none meets directly» is believed. The door that met directly is dialed first next time; none met directly - so it
/// stays [`NO_DIRECT_MS`], and meanwhile the first door that meets at all is taken, with no dial of the rest. Kept per process.
static WAYS: std::sync::LazyLock<parking_lot::Mutex<std::collections::HashMap<String, (usize, bool, Instant)>>> = std::sync::LazyLock::new(Default::default);

/// How long «no door meets directly» is believed, in ms: the doors are not all dialed again before it is over - a dial through a
/// relay costs `wait`, and a redial must not pay it at every door each time.
pub const NO_DIRECT_MS: u64 = 600_000;

/// The key of the ways of a server: the first 8 bytes of SHA-256 of the tokens of its doors, in hex, and its doors in order,
/// `host:port` each.
pub fn doors_key<H: AsRef<str>, T: AsRef<[u8]>>(doors: &[(H, u16, T)]) -> String {
    let mut sha = Sha256::new();
    for (_, _, token) in doors {
        sha.update(token.as_ref());
    }
    let h = sha.finalize();
    let mut key: String = h[..8].iter().map(|b| format!("{b:02X}")).collect();
    key.push('|');
    key.push_str(&doors.iter().map(|(host, port, _)| format!("{}:{port}", host.as_ref())).collect::<Vec<_>>().join(","));
    key
}

/// The door taken the last time for these doors of a server: its index and whether it met directly; None - not dialed yet by this
/// process.
pub fn way<H: AsRef<str>, T: AsRef<[u8]>>(doors: &[(H, u16, T)]) -> Option<(usize, bool)> { WAYS.lock().get(&doors_key(doors)).map(|&(door, direct, _)| (door, direct)) }

/// The way of these doors of a server is forgotten: the next dial tries every door directly again, «none met directly» or not.
pub fn forget<H: AsRef<str>, T: AsRef<[u8]>>(doors: &[(H, u16, T)]) { WAYS.lock().remove(&doors_key(doors)); }

/// Whether the socket of a meeting at the relay `relay` went directly: its far end is the server, not the relay.
pub fn direct(socket: &TcpStream, relay: &str) -> bool {
    let far = match socket.peer_addr() {
        Ok(SocketAddr::V4(a)) => *a.ip(),
        Ok(SocketAddr::V6(a)) => match a.ip().to_ipv4_mapped() {
            Some(ip) => ip,
            None => return true, // over IPv6: never the relay, which is reached at its IPv4 address
        },
        Err(_) => return false,
    };
    ipv4(relay).is_ok_and(|at| at != far)
}

/// One server that waits at several relays - its doors, each a relay, the port of meeting there and the token it waits with there -:
/// the client takes the door that meets **directly**, else the best it has. The door that met directly the last time is dialed first;
/// a door that meets only through its relay is kept as the spare while the next is dialed; one that meets directly is taken at once,
/// the spare closed. None directly: the spare - the first that met at all -, and for [`NO_DIRECT_MS`] the first door that meets is
/// taken with no dial of the rest. A door that fails is passed over. Each door is dialed by [`dial`], `wait` and `first` as there.
/// The socket and the index of the door taken; `Err` - no door met, not even through its relay: the error of the last door that
/// failed. Blocks: seconds, a few more for each door dialed.
pub fn dial_doors<H: AsRef<str>, T: AsRef<[u8]>>(doors: &[(H, u16, T)], wait: Duration, first: u16) -> io::Result<(TcpStream, usize)> {
    pick_door(doors.len(), &doors_key(doors), |i| dial(doors[i].0.as_ref(), doors[i].1, doors[i].2.as_ref(), wait, first), |s, i| direct(s, doors[i].0.as_ref()), drop)
}

/// The choice of a door, apart from the sockets ( the tests give it doors of their own ): `dial` meets at door i or fails, `direct`
/// tells whether that meeting went directly, `close` drops a meeting not taken. The ways are kept under `key`. What was met and the
/// index of its door; `Err` - none met: the error of the last that failed, or of no door at all.
pub(crate) fn pick_door<T>(count: usize, key: &str, mut dial: impl FnMut(usize) -> io::Result<T>, mut direct: impl FnMut(&T, usize) -> bool, mut close: impl FnMut(T)) -> io::Result<(T, usize)> {
    let was = WAYS.lock().get(key).copied();
    let now = Instant::now();
    let mut order: Vec<usize> = (0..count).collect();
    // the door that met directly: first
    if let Some((door, true, _)) = was.filter(|&(door, ..)| door < count) {
        order.remove(door);
        order.insert(0, door);
    }
    // no door met directly lately: the first that meets will do
    let scan = !was.is_some_and(|(_, direct, until)| !direct && now < until);
    let mut spare: Option<(T, usize)> = None;
    let mut last = None;
    for i in order {
        let got = match dial(i) {
            Ok(got) => got,
            Err(e) => {
                last = Some(e);
                continue;
            }
        };
        if direct(&got, i) {
            if let Some((s, _)) = spare.take() {
                close(s);
            }
            WAYS.lock().insert(key.to_string(), (i, true, now));
            return Ok((got, i));
        }
        // through its relay: the first such is the spare, a later one is closed at once
        if spare.is_none() {
            spare = Some((got, i));
        } else {
            close(got);
        }
        if !scan {
            break;
        }
    }
    let Some((s, at)) = spare else {
        return Err(last.unwrap_or_else(|| io::Error::new(io::ErrorKind::NotFound, "host not found")));
    };
    WAYS.lock().insert(key.to_string(), (at, false, now + Duration::from_millis(NO_DIRECT_MS)));
    Ok((s, at))
}

/// For the tests: a port of meeting on the loopback, its TCP and its UDP - one number free for both. Picked below the dynamic
/// range, spread by the clock: there the system hands out its own ports one after another, and whole runs of them may be excluded
/// for UDP ( Hyper-V on Windows ) - a pair made of a dynamic port of one kind then fails again and again.
// The line of connection strings

/// What a server's `bind_relay(line…)` and a client's `connect_relay_line(line…)` read the line they are given with; the program
/// only gives the line. The connection strings a line holds, in order. `👉<name>` ( `>`<name> ) - the TXT records of the name in DNS
/// ( [`value`](crate::lib::adhoc::dns::value) ): each record's items comma-separated, the records a pool, kept in order. Any other
/// line is the only entry itself, as given. A line may be a list itself, comma-separated - `👉main.example.org, ws://backup:8080` -:
/// each of its items in order, a `👉<name>` among them read as above. An entry is a connection string of any kind - a line of a
/// relay, a `relay:port`, a `ws:// wss:// noise://` URL -: the caller tells them apart. None - a `👉<name>` whose records none
/// answered.
pub(crate) fn entries(line: &str) -> Option<Vec<String>> {
    // a list given as it is: the entries in order ( a comma never occurs inside a line ), a `>`<name> among them read in its turn
    if line.contains(',') {
        return Some(line.split(',').map(str::trim).filter(|e| !e.is_empty()).flat_map(|e| entries(e).unwrap_or_default()).collect());
    }
    let p = plain(line);
    let t = p.strip_suffix('>').unwrap_or(&p);
    // not a `>`<name>: the line itself - signs and all, as given
    let Some(name) = t.strip_prefix('>') else {
        return Some(vec![line.to_string()]);
    };
    // a `>` of something that is not a bare name ( a `:` or any other sign in it ): the line itself
    if name.contains(':') || place(name, Some(FIRST)).is_none() {
        return Some(vec![line.to_string()]);
    }
    let records = crate::lib::adhoc::dns::value(name)?;
    let mut out = Vec::new();
    for r in records {
        // each record a comma-separated list of entries, the records a pool, kept in order
        let Ok(record) = std::str::from_utf8(&r) else { continue };
        for one in record.split(',') {
            let s = one.trim();
            if !s.is_empty() {
                out.push(s.to_string());
            }
        }
    }
    Some(out)
}

// The server: it waits at relays

impl super::server::Waits for Relay {
    fn close(&self) {
        Relay::close(self)
    }

    fn as_any(&self) -> &dyn std::any::Any {
        self
    }
}

impl Server {
    /// Waits for clients at a relay of AdHoc Relay too, from now on: this server, behind its NAT, is reached with no port forwarded
    /// on the routers. The client needs nothing of it - it connects to the address and the port of meeting as to any server; each
    /// connection that meets there is served as one this server accepted ([`adopt`](Self::adopt)): the same admission, the same
    /// protocol, Noise and multiplexing included.
    ///
    /// `line` is the line the owner of the relay gives: its key - the password of the relay, the key of a fixed port or of a user -,
    /// 👉, the relay and its first port - `Tr7kQ2xZp4Lm9sWd👉router.example.org:40000👉` -; or, of a relay whose address changes, where
    /// it is read - `Fx2pL8wNq7Rk3mZa🌐Rk8mP2qLx3Vb7NtY👉203.0.113.7:40000🌐40000👉`. 👉 and 🌐 may be typed as `>` and `@`. `where_` is
    /// told the address and the port of meeting - [`Relay::at`] - as soon as the relay gives them, and again each time they change,
    /// on the thread of the relay. The line for the clients is [`Relay::line`]: of a relay whose address is read, the line with 🌐
    /// that stays the same when that address changes. `id` - [`Relay::id`] of a start before: the port it holds comes back;
    /// None - new random bytes. `token` - the token of the clients, bytes they have in their line already: given, the traffic need
    /// not pass the relay at all - a client that connects by [`Client::connect_relay`](super::Client::connect_relay) calls this
    /// server through the relay, the two learn where each can be reached and dial each other ( IPv6, the LAN, the public addresses ),
    /// and meet at the relay only when that fails ( README of AdHoc Relay, "Directly, when the two can" ); a WebSocket client
    /// meets so by [`web_socket::client::Client::connect_relay`](super::web_socket::client::Client::connect_relay). The relay sends
    /// nobody to this server directly by itself, and never sees that a client is behind the same NAT: directly only when both use
    /// the token. Every connection then begins with the token, by whichever way it came: the first that brings it is served, any
    /// other cut off - a client that dials the port of meeting as an address too. None - only through the relay, the clients dial
    /// it as any server, and every byte crosses the relay, the two in one LAN too. An error: not a line of a server at a relay - the line of a client too.
    pub fn bind_relay(&self, line: &str, where_: impl FnMut(&Relay) + Send + 'static, id: Option<[u8; 8]>, token: Option<&[u8]>) -> std::io::Result<Relay> {
        let relay = Relay::start(self.clone(), line, Box::new(where_), id, token)?;
        self.relays.lock().push(Box::new(relay.clone()));
        Ok(relay)
    }

    /// The relays it waits at.
    pub fn relays(&self) -> Vec<Relay> { self.relays.lock().iter().filter_map(|w| w.as_any().downcast_ref::<Relay>().cloned()).collect() }
}

// The clients: a connect to a server that waits at relays, and by a line

/// The doors of a server at relays a client keeps for its connects: each a relay, the port of meeting there and the token it waits
/// with there. The door that meets directly is taken, else the first that meets through its relay ( [`dial_doors`] ).
struct Doors(Arc<[(String, u16, Arc<[u8]>)]>);

impl super::client::Meet for Doors {
    fn meet(&self) -> io::Result<(TcpStream, super::Met)> {
        let (socket, door) = dial_doors(&self.0, Duration::from_millis(2500), FIRST)?;
        let met = if direct(&socket, &self.0[door].0) { super::Met::Direct } else { super::Met::Relayed };
        Ok((socket, met))
    }

    fn forget(&self) {
        forget(&self.0)
    }
}

/// The doors of a server at relays as a client keeps them for its connects.
pub(crate) fn ways<H: AsRef<str>, T: AsRef<[u8]>>(doors: &[(H, u16, T)]) -> Arc<dyn super::client::Meet> {
    Arc::new(Doors(doors.iter().map(|(host, port, token)| (host.as_ref().to_string(), *port, Arc::from(token.as_ref()))).collect()))
}

mod of_client {
    use super::super::client::*;
    use super::super::*;

    impl Client {
        /// Connects to a server that waits at a relay of AdHoc Relay with `token` ( [`Server::bind_relay`](super::Server::bind_relay) ):
        /// directly when the two can, else through the relay at `relay`:`port` - the line the server gave its clients. See
        /// [`relay::dial`](super::dial). The session goes on the socket as on any; a reconnect meets the server the same way,
        /// [`connect`](Self::connect) dials as any from then on.
        ///
        /// The relay sends nobody to anybody by itself, and never sees that the two are behind one NAT: they meet directly only when
        /// both use the token - the server waits with it, the client dials by this call. A server that waits with a token cuts off a
        /// client that dials the port of meeting as an address ( [`connect`](Self::connect) ): the token goes first on every
        /// connection. A server that waits with no token is dialed by [`connect`](Self::connect), and every byte then crosses the
        /// relay. An empty `token` dials the port of meeting as an ordinary address too - [`connect`](Self::connect): no direct meeting
        /// is tried, no STUN; every connect then met through the relay ( [`Met::Relayed`] ).
        pub fn connect_relay(
            &self,
            relay: &str,
            port: u16,
            token: &[u8],
            timeout: Option<Duration>,
            on_connected: impl FnOnce(std::io::Result<Arc<ExternalConnection>>) + Send + 'static,
        ) -> std::io::Result<()> {
            self.relay(relay, port, token, timeout, Hear::Once(Box::new(on_connected)))
        }

        /// As [`connect_relay`](Self::connect_relay), `on_connect` hearing every connect - see [`connect_every`](Self::connect_every).
        pub fn connect_relay_every(
            &self,
            relay: &str,
            port: u16,
            token: &[u8],
            timeout: Option<Duration>,
            on_connect: impl Fn(std::io::Result<Arc<ExternalConnection>>, Met) -> bool + Send + Sync + 'static,
        ) -> std::io::Result<()> {
            self.relay(relay, port, token, timeout, Hear::Every(Arc::new(on_connect)))
        }

        fn relay(&self, relay: &str, port: u16, token: &[u8], timeout: Option<Duration>, hear: Hear) -> std::io::Result<()> {
            if token.is_empty() {
                let ip = super::ipv4(relay)?;
                return self.dial_to(SocketAddr::new(ip.into(), port), timeout, true, hear); // no token: dialed as any, through the relay
            }
            self.doors(&[(relay, port, token)], timeout, hear)
        }

        /// Connects to a server that waits at several relays: its `doors`, each a relay, the port of meeting there and the token it
        /// waits with there. The door that meets directly is taken, else the first that meets through its relay
        /// ( [`relay::dial_doors`](super::dial_doors) ); a reconnect keeps the doors and chooses again, by what the last one
        /// learned ( [`relay::way`](super::way) ). As [`connect_relay`](Self::connect_relay) otherwise. `Err` of `InvalidInput` -
        /// no doors.
        pub fn connect_doors<H: AsRef<str>, T: AsRef<[u8]>>(
            &self,
            doors: &[(H, u16, T)],
            timeout: Option<Duration>,
            on_connected: impl FnOnce(std::io::Result<Arc<ExternalConnection>>) + Send + 'static,
        ) -> std::io::Result<()> {
            self.doors(doors, timeout, Hear::Once(Box::new(on_connected)))
        }

        /// As [`connect_doors`](Self::connect_doors), `on_connect` hearing every connect - see [`connect_every`](Self::connect_every).
        pub fn connect_doors_every<H: AsRef<str>, T: AsRef<[u8]>>(
            &self,
            doors: &[(H, u16, T)],
            timeout: Option<Duration>,
            on_connect: impl Fn(std::io::Result<Arc<ExternalConnection>>, Met) -> bool + Send + Sync + 'static,
        ) -> std::io::Result<()> {
            self.doors(doors, timeout, Hear::Every(Arc::new(on_connect)))
        }

        fn doors<H: AsRef<str>, T: AsRef<[u8]>>(&self, doors: &[(H, u16, T)], timeout: Option<Duration>, hear: Hear) -> std::io::Result<()> {
            let Some((host, port, _)) = doors.first() else {
                return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "no doors"));
            };
            let ip = super::ipv4(host.as_ref())?;
            self.core.set_way(Some(super::ways(doors)), false);
            self.core.connect(SocketAddr::new(ip.into(), *port), timeout, None, hear)
        }

        /// Connects by the whole line the server gave its clients - a `relay:port`, the line with 🌐 of a relay whose address is read
        /// ( [`Line::relay`](super::Line::relay) ), a `noise://host:port` URL, `👉<name>` ( `>`<name> ) whose TXT record in DNS holds
        /// one or more such entries, or such entries comma-separated in the line itself; the line is given as it is and read here -,
        /// read anew at each connect, so a change of the record moves the
        /// clients too. The first entry this client can reach is taken, in the order of the records: a `relay:port` through the relay
        /// ( directly with the `token` when the two can ), a `noise://` one by an ordinary socket, its Noise the protocol's. With a
        /// `token`, the `relay:port` entries from the first one on are the doors of one server at several relays when they are more than
        /// one: [`connect_doors`](Self::connect_doors). A `ws://`/`wss://` entry is a WebSocket client's, not this raw one's, and is
        /// skipped here. `token` None - dialed through the relay as any server ( [`connect`](Self::connect) ): no direct meeting is
        /// tried. `Err` of `InvalidInput` - no entry this client can reach.
        pub fn connect_relay_line(
            &self,
            line: &str,
            token: Option<&[u8]>,
            timeout: Option<Duration>,
            on_connected: impl FnOnce(std::io::Result<Arc<ExternalConnection>>) + Send + 'static,
        ) -> std::io::Result<()> {
            self.line(line, token, timeout, Hear::Once(Box::new(on_connected)))
        }

        /// As [`connect_relay_line`](Self::connect_relay_line), `on_connect` hearing every connect - see
        /// [`connect_every`](Self::connect_every).
        pub fn connect_relay_line_every(
            &self,
            line: &str,
            token: Option<&[u8]>,
            timeout: Option<Duration>,
            on_connect: impl Fn(std::io::Result<Arc<ExternalConnection>>, Met) -> bool + Send + Sync + 'static,
        ) -> std::io::Result<()> {
            self.line(line, token, timeout, Hear::Every(Arc::new(on_connect)))
        }

        fn line(&self, line: &str, token: Option<&[u8]>, timeout: Option<Duration>, hear: Hear) -> std::io::Result<()> {
            if let Some(es) = super::entries(line) {
                for (i, one) in es.iter().enumerate() {
                    if let Some(u) = url(one) {
                        // noise:// with a port - an ordinary socket, its Noise the protocol's; ws:// wss:// are a WebSocket client's, skipped here
                        if u.scheme == "noise" {
                            if let Some(port) = u.port {
                                let addr = crate::lib::network::names::addresses(&u.host, port)?[0];
                                return self.dial_to(addr, timeout, false, hear);
                            }
                        }
                        continue;
                    }
                    if let Some((host, port)) = super::Line::relay(one) {
                        // the doors of the server at every relay of the line, from here on: the one that meets directly is taken. This
                        // one as read already: a line with 🌐 is read at its keepers once
                        if let Some(token) = token.filter(|t| !t.is_empty()) {
                            let doors: Vec<_> = std::iter::once((host.clone(), port)).chain(es[i + 1..].iter().filter_map(|e| super::Line::relay(e))).map(|(h, p)| (h, p, token)).collect();
                            if 1 < doors.len() {
                                return self.doors(&doors, timeout, hear);
                            }
                        }
                        return self.relay(&host, port, token.unwrap_or(&[]), timeout, hear); // None - an empty token, dialed as any
                    }
                }
            }
            Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("no entry this client can reach: {line}")))
        }

    }
}

mod of_web_socket {
    use std::net::SocketAddr;
    use std::sync::Arc;
    use std::time::Duration;

    use super::super::client::{Hear, Met, Upgrade};
    use super::super::web_socket::client::{every, once, Client};
    use super::super::web_socket::WebSocket;

    impl Client {
        /// Connects to a server that waits at a relay of AdHoc Relay with `token` ( [`Server::bind_relay`](super::super::Server::bind_relay) )
        /// and upgrades: the socket is the one of the meeting, as of [`super::super::Client::connect_relay`] - directly when the two
        /// can, else through the relay at `relay`:`port`, the line the server gave its clients; the token first on it -, and the
        /// upgrade, the Noise and the multiplexing go on it as on any. The root is asked for, `Host` the relay and the port. A dial of
        /// the client's own meets the server the same way; [`connect`](Self::connect) dials as any from then on.
        ///
        /// The relay sends nobody to anybody by itself, and never sees that the two are behind one NAT: they meet directly only when
        /// both use the token - the server waits with it, the client dials by this call. A server that waits with a token cuts off a
        /// client that dials the port of meeting as an address ( [`connect`](Self::connect) ): the token goes first on every
        /// connection. A server that waits with no token is dialed by [`connect`](Self::connect), and every byte then crosses the
        /// relay. An empty `token` dials the port of meeting as an ordinary address too - [`connect_addr`](Self::connect_addr): no direct
        /// meeting is tried, no STUN; every connect then met through the relay ( [`Met::Relayed`] ).
        pub fn connect_relay(
            &self,
            relay: &str,
            port: u16,
            token: &[u8],
            timeout: Option<Duration>,
            on_connected: impl FnOnce(std::io::Result<WebSocket>) + Send + 'static,
        ) -> std::io::Result<()> {
            self.relay(relay, port, token, timeout, once(on_connected))
        }

        /// As [`connect_relay`](Self::connect_relay), `on_connect` hearing every connect - see [`connect_every`](Self::connect_every).
        pub fn connect_relay_every(
            &self,
            relay: &str,
            port: u16,
            token: &[u8],
            timeout: Option<Duration>,
            on_connect: impl Fn(std::io::Result<WebSocket>, Met) -> bool + Send + Sync + 'static,
        ) -> std::io::Result<()> {
            self.relay(relay, port, token, timeout, every(on_connect))
        }

        fn relay(&self, relay: &str, port: u16, token: &[u8], timeout: Option<Duration>, hear: Hear) -> std::io::Result<()> {
            if token.is_empty() {
                let ip = super::ipv4(relay)?;
                return self.addr(SocketAddr::new(ip.into(), port), timeout, true, hear); // no token: dialed as any, through the relay
            }
            self.doors(&[(relay, port, token)], timeout, hear)
        }

        /// Connects to a server that waits at several relays and upgrades: its `doors`, each a relay, the port of meeting there and the
        /// token it waits with there. The door that meets directly is taken, else the first that meets through its relay
        /// ( [`relay::dial_doors`](super::dial_doors) ); a dial of the client's own keeps the doors and chooses again, by
        /// what the last one learned ( [`relay::way`](super::way) ). The root is asked for, `Host` the relay and the port
        /// of the first door. As [`connect_relay`](Self::connect_relay) otherwise. `Err` of `InvalidInput` - no doors.
        pub fn connect_doors<H: AsRef<str>, T: AsRef<[u8]>>(
            &self,
            doors: &[(H, u16, T)],
            timeout: Option<Duration>,
            on_connected: impl FnOnce(std::io::Result<WebSocket>) + Send + 'static,
        ) -> std::io::Result<()> {
            self.doors(doors, timeout, once(on_connected))
        }

        /// As [`connect_doors`](Self::connect_doors), `on_connect` hearing every connect - see [`connect_every`](Self::connect_every).
        pub fn connect_doors_every<H: AsRef<str>, T: AsRef<[u8]>>(
            &self,
            doors: &[(H, u16, T)],
            timeout: Option<Duration>,
            on_connect: impl Fn(std::io::Result<WebSocket>, Met) -> bool + Send + Sync + 'static,
        ) -> std::io::Result<()> {
            self.doors(doors, timeout, every(on_connect))
        }

        fn doors<H: AsRef<str>, T: AsRef<[u8]>>(&self, doors: &[(H, u16, T)], timeout: Option<Duration>, hear: Hear) -> std::io::Result<()> {
            let Some((relay, port, _)) = doors.first() else {
                return Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, "no doors"));
            };
            let (relay, port) = (relay.as_ref(), *port);
            let ip = super::ipv4(relay)?;
            let header = if port == 80 { relay.to_string() } else { format!("{relay}:{port}") };
            super::super::web_socket::client::drop_tls(&self.core);
            self.core.set_way(Some(super::ways(doors)), false);
            // no name to resolve anew: the relay is looked up by each meeting itself
            let upgrade = Arc::new(Upgrade { header, target: "/".to_string(), masking: self.masking.load(std::sync::atomic::Ordering::Relaxed), name: None, frames: super::super::web_socket::client_frames, addresses: crate::lib::network::names::addresses });
            self.core.connect(SocketAddr::new(ip.into(), port), timeout, Some(upgrade), hear)
        }

        /// Connects by the whole line the server gave its clients - a `ws://`/`wss://` URL, a `relay:port`, the line with 🌐 of a relay
        /// whose address is read ( [`Line::relay`](super::Line::relay) ), `👉<name>` ( `>`<name> ) whose TXT record in DNS holds one
        /// or more such entries, or such entries comma-separated in the line itself; the line is given as it is and read here -, read
        /// anew at each connect, so a change of the record moves
        /// the clients too. The first entry this client can reach is taken, in the order of the records: a `ws://`/`wss://` one connected
        /// as to any server, a `relay:port` through the relay ( directly with the `token` when the two can ). With a `token`, the
        /// `relay:port` entries from the first one on are the doors of one server at several relays when they are more than one:
        /// [`connect_doors`](Self::connect_doors). A `noise://` entry is a raw client's, not a WebSocket's, and is skipped here. `token` None -
        /// dialed through the relay as any server ( [`connect_addr`](Self::connect_addr) ): no direct meeting is tried. `Err` of
        /// `InvalidInput` - no entry this client can reach.
        pub fn connect_relay_line(
            &self,
            line: &str,
            token: Option<&[u8]>,
            timeout: Option<Duration>,
            on_connected: impl FnOnce(std::io::Result<WebSocket>) + Send + 'static,
        ) -> std::io::Result<()> {
            self.line(line, token, timeout, once(on_connected))
        }

        /// As [`connect_relay_line`](Self::connect_relay_line), `on_connect` hearing every connect - see
        /// [`connect_every`](Self::connect_every).
        pub fn connect_relay_line_every(
            &self,
            line: &str,
            token: Option<&[u8]>,
            timeout: Option<Duration>,
            on_connect: impl Fn(std::io::Result<WebSocket>, Met) -> bool + Send + Sync + 'static,
        ) -> std::io::Result<()> {
            self.line(line, token, timeout, every(on_connect))
        }

        fn line(&self, line: &str, token: Option<&[u8]>, timeout: Option<Duration>, hear: Hear) -> std::io::Result<()> {
            if let Some(es) = super::entries(line) {
                for (i, one) in es.iter().enumerate() {
                    if let Some(u) = super::super::client::url(one) {
                        // ws:// wss:// - connected as to any server; noise:// is a raw client's, skipped here
                        if u.scheme == "ws" || u.scheme == "wss" {
                            return self.url(one.trim(), timeout, hear);
                        }
                        continue;
                    }
                    if let Some((host, port)) = super::Line::relay(one) {
                        // the doors of the server at every relay of the line, from here on: the one that meets directly is taken. This
                        // one as read already: a line with 🌐 is read at its keepers once
                        if let Some(token) = token.filter(|t| !t.is_empty()) {
                            let doors: Vec<_> = std::iter::once((host.clone(), port)).chain(es[i + 1..].iter().filter_map(|e| super::Line::relay(e))).map(|(h, p)| (h, p, token)).collect();
                            if 1 < doors.len() {
                                return self.doors(&doors, timeout, hear);
                            }
                        }
                        return self.relay(&host, port, token.unwrap_or(&[]), timeout, hear); // None - an empty token, dialed as any
                    }
                }
            }
            Err(std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("no entry this client can reach: {line}")))
        }

    }
}

#[cfg(test)]
pub(crate) fn meeting_pair() -> (std::net::TcpListener, UdpSocket) {
    let seed = (crate::lib::network::engine::clock() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    (0..1000u64)
        .find_map(|i| {
            let port = 20_000 + (seed.wrapping_add(i.wrapping_mul(7_919)) >> 20) % 29_000;
            let at = SocketAddr::from((Ipv4Addr::LOCALHOST, port as u16));
            let meeting = sockets::socket(Domain::IPV4, Type::STREAM).ok()?;
            meeting.bind(&at.into()).ok()?;
            meeting.listen(128).ok()?;
            let calls = sockets::udp(at).ok()?;
            let meeting: std::net::TcpListener = meeting.into();
            Some((meeting, calls))
        })
        .expect("no port free for TCP and UDP both")
}

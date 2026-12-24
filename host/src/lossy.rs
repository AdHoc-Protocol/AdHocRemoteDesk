// The channel of datagrams of the direct way: a second data channel of the same WebRTC meeting, unordered, with no retransmission
// ( `maxRetransmits` 0 ). The stream of the session - one reliable, ordered data channel under Noise - holds back what comes after
// a lost piece until the piece is sent again: for the pointer and the sound that is a delay of a round trip or more for each loss.
// A datagram that is lost is not worth sending again: a newer one follows within 10 or 20 ms. So these go as datagrams, and only
// these - they are idempotent, and the newest wins:
//
//   machine to page   where the pointer of the machine is ( `Machine.HostCursorPosition` ), the sound of the machine ( Opus )
//   page to machine   where the pointer of the page is ( the absolute `Viewer.MouseMove` ), the microphone ( Opus )
//
// Everything else - buttons, wheel, keys, text, touch, the video, the files - stays on the stream, as it is.
//
// The security. The channel is one more stream of the SCTP association of the meeting, inside its DTLS: the fingerprint of the page
// went to the machine in the offer, the one of the machine in the answer, both over the session, and no one else can write on it.
// The Noise of the stream is not used here: its cipher is a counter, a lost message would break it. Each datagram stands alone: its
// kind, a sequence number, its fields. The machine takes a datagram only after the viewer of the meeting is in - the token was
// accepted on the stream -, from the first `Hello` of that viewer; a rate limit and a size limit stand before the parser; and
// the parser never trusts a length.
//
// The datagram: `kind` ( 1 byte ), `seq` ( 4 bytes, big endian ), the fields of the kind:
//
//   1 Hello    page to machine   `version`                     the page asks for the channel; sent again until the machine answers
//   2 Ready    machine to page   `version`                     the machine takes the channel: from now on both send on it
//   3 Pointer  page to machine   `x` u16, `y` u16, `screen` u8   an absolute position, as `FractionalCoordinate`
//   4 Cursor   machine to page   `flags` u8 ( bit 0: shown ), `x` u16, `y` u16, `screen` u8
//   5 Audio    both ways         one Opus packet of 20 ms, 1 to 1276 bytes
//
// Each kind has a sequence of its own, counted by its sender. The receiver keeps the newest and drops what is not newer: a late
// datagram and a copy are dropped, and the gap tells how many packets of sound were lost ( the decoder conceals them ).
//
// The fallback. A source asks `send_cursor` / `send_audio`: true - the datagram is taken ( or dropped as late: it is not sent on the
// stream then, either ), false - the channel is not up, and the source sends on the stream as it always did. The channel is up
// from the `Hello` of the logged-in viewer until its close, or the end of the meeting. It never comes up on a meeting whose page
// does not know it: it sends no `Hello`.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The data channel of the datagrams: negotiated, the same id on both sides - no DCEP. The stream of the session has id 0.
pub const CHANNEL: u16 = 1;
/// The version of this format: a page and a machine of another one stay on the stream.
pub const VERSION: u8 = 1;
/// The longest datagram the machine reads: more is dropped before it is looked at.
pub const MAX_DATAGRAM: usize = 1400;
/// The longest packet of Opus ( RFC 6716 ).
pub const MAX_AUDIO: usize = crate::opus::MAX_PACKET;
/// What the channel may hold unsent, in bytes: past it the datagram is dropped - it would be late.
pub const MAX_BUFFERED: usize = 32 * 1024;
/// What the session of the meeting keeps for the datagrams besides its own limit: the room `str0m` counts over all the streams.
pub const ROOM: usize = 64 * 1024;
/// Packets of sound waiting for the loop of the meeting, at most: a slow loop drops the oldest.
const AUDIO_QUEUED: usize = 6;
/// A position is told again, after the last change, at these distances in time: the last one must arrive even if the datagram of
/// the change was lost. Three copies: one lost of every 100 leaves one in a million.
pub const REPEATS: [Duration; 3] = [Duration::from_millis(30), Duration::from_millis(80), Duration::from_millis(250)];
/// What a viewer may send: datagrams and bytes in a second, and the burst. Far above what a page sends ( a position 125 times, a
/// packet of sound 50 times a second ).
const RATE_DATAGRAMS: f64 = 600.0;
const BURST_DATAGRAMS: f64 = 300.0;
const RATE_BYTES: f64 = 256.0 * 1024.0;
const BURST_BYTES: f64 = 64.0 * 1024.0;

const HELLO: u8 = 1;
const READY: u8 = 2;
const POINTER: u8 = 3;
const CURSOR: u8 = 4;
const AUDIO: u8 = 5;
/// The head of every datagram: the kind and the sequence number.
const HEAD: usize = 5;

/// Where a pointer is: as `FractionalCoordinate` - the fractions of the display in 16 bits each, the display.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Spot {
    pub x:      u16,
    pub y:      u16,
    pub screen: u8,
}

impl Spot {
    pub fn of(at: crate::gen::__::FractionalCoordinate) -> Spot { Spot { x: at.x(), y: at.y(), screen: at.screen() } }

    pub fn fractional(self) -> crate::gen::__::FractionalCoordinate {
        let mut at = crate::gen::__::FractionalCoordinate::new(0);
        at.set_x(self.x);
        at.set_y(self.y);
        at.set_screen(self.screen);
        at
    }
}

/// A datagram read: the fields of its kind. The sequence number is beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Datagram<'a> {
    Hello { version: u8 },
    Ready { version: u8 },
    Pointer(Spot),
    /// `None` - the pointer is not shown.
    Cursor(Option<Spot>),
    Audio(&'a [u8]),
}

/// The datagram `bytes` and its sequence number; None - it is not a datagram of this format: a wrong length for its kind, a kind or
/// a bit nobody knows, a display past 15. Takes any bytes, whatever their number: no length is trusted, nothing panics.
pub fn parse(bytes: &[u8]) -> Option<(u32, Datagram<'_>)> {
    if bytes.len() < HEAD || bytes.len() > MAX_DATAGRAM {
        return None;
    }
    let seq = u32::from_be_bytes([bytes[1], bytes[2], bytes[3], bytes[4]]);
    let body = &bytes[HEAD..];
    let spot = |b: &[u8]| -> Option<Spot> {
        let screen = b[4];
        (screen <= 15).then(|| Spot { x: u16::from_be_bytes([b[0], b[1]]), y: u16::from_be_bytes([b[2], b[3]]), screen })
    };
    let datagram = match (bytes[0], body.len()) {
        (HELLO, 1) => Datagram::Hello { version: body[0] },
        (READY, 1) => Datagram::Ready { version: body[0] },
        (POINTER, 5) => Datagram::Pointer(spot(body)?),
        (CURSOR, 6) => match body[0] {
            0 => Datagram::Cursor(None),
            1 => Datagram::Cursor(Some(spot(&body[1..])?)),
            _ => return None,
        },
        (AUDIO, 1..=MAX_AUDIO) => Datagram::Audio(body),
        _ => return None,
    };
    Some((seq, datagram))
}

fn put_spot(out: &mut Vec<u8>, at: Spot) {
    out.extend_from_slice(&at.x.to_be_bytes());
    out.extend_from_slice(&at.y.to_be_bytes());
    out.push(at.screen & 15);
}

/// The bytes of a datagram: `seq`, and the fields of `datagram`. A packet of sound longer than `MAX_AUDIO` is cut: the sender never
/// makes one.
pub fn encode(seq: u32, datagram: Datagram<'_>) -> Vec<u8> {
    let mut out = Vec::with_capacity(HEAD + 6);
    let kind = match datagram {
        Datagram::Hello { .. } => HELLO,
        Datagram::Ready { .. } => READY,
        Datagram::Pointer(_) => POINTER,
        Datagram::Cursor(_) => CURSOR,
        Datagram::Audio(_) => AUDIO,
    };
    out.push(kind);
    out.extend_from_slice(&seq.to_be_bytes());
    match datagram {
        Datagram::Hello { version } | Datagram::Ready { version } => out.push(version),
        Datagram::Pointer(at) => put_spot(&mut out, at),
        Datagram::Cursor(None) => out.extend_from_slice(&[0, 0, 0, 0, 0, 0]),
        Datagram::Cursor(Some(at)) => {
            out.push(1);
            put_spot(&mut out, at);
        }
        Datagram::Audio(data) => out.extend_from_slice(&data[..data.len().min(MAX_AUDIO)]),
    }
    out
}

/// The newest sequence number seen on one kind of datagram: what is not newer is late, or a copy. Numbers wrap round: `a` is newer
/// than `b` when it is less than 2^31 ahead of it.
#[derive(Default, Debug)]
pub struct Newest(Option<u32>);

impl Newest {
    /// The datagram `seq` came: None - drop it ( late, or a copy ); Some(n) - take it, `n` datagrams of this kind went missing before it.
    pub fn take(&mut self, seq: u32) -> Option<u32> {
        match self.0 {
            None => {
                self.0 = Some(seq);
                Some(0)
            }
            Some(last) => {
                let ahead = seq.wrapping_sub(last) as i32;
                if ahead <= 0 {
                    return None;
                }
                self.0 = Some(seq);
                Some(ahead as u32 - 1)
            }
        }
    }
}

/// A bucket of tokens: `rate` a second, `burst` at the most. What is not paid for is refused.
#[derive(Debug)]
pub struct Bucket {
    rate:   f64,
    burst:  f64,
    tokens: f64,
    at:     Option<Instant>,
}

impl Bucket {
    pub fn new(rate: f64, burst: f64) -> Bucket { Bucket { rate, burst, tokens: burst, at: None } }

    /// `cost` is paid at `now`: false - there is not enough, nothing is paid.
    pub fn pay(&mut self, now: Instant, cost: f64) -> bool {
        if let Some(before) = self.at {
            self.tokens = (self.tokens + now.saturating_duration_since(before).as_secs_f64() * self.rate).min(self.burst);
        }
        self.at = Some(now);
        if self.tokens < cost {
            return false;
        }
        self.tokens -= cost;
        true
    }
}

/// What the machine has counted of the datagrams of one meeting.
#[derive(Default)]
pub struct Counts {
    pub sent:     AtomicU64,
    pub received: AtomicU64,
    /// Not sent: the channel was full, or the sound waited too long.
    pub dropped:  AtomicU64,
    /// Not taken: late, a copy, not a datagram, over the rate.
    pub refused:  AtomicU64,
}

/// What the sources of the machine put out for the page, and the loop of the meeting takes.
struct Outbox {
    ready:   Option<Vec<u8>>,
    /// The pointer of the machine as told last; `fresh` - not sent yet; `repeats` - copies still to go, the next at `due`.
    cursor:  Option<Option<Spot>>,
    fresh:   bool,
    repeats: usize,
    due:     Instant,
    audio:   VecDeque<Vec<u8>>,
    /// The sequence numbers: one for each kind.
    seq_cursor: u32,
    seq_audio:  u32,
}

/// The way from the sources of the machine to the datagrams of one meeting. Shared: the sources live on threads of their own.
pub struct Link {
    live:   AtomicBool,
    out:    Mutex<Outbox>,
    /// The loop of the meeting is told: a datagram waits.
    wake:   Box<dyn Fn() + Send + Sync>,
    woken:  AtomicBool,
    pub counts: Counts,
}

impl Link {
    pub fn new(wake: Box<dyn Fn() + Send + Sync>) -> Link {
        Link {
            live:   AtomicBool::new(false),
            out:    Mutex::new(Outbox { ready: None, cursor: None, fresh: false, repeats: 0, due: Instant::now(), audio: VecDeque::new(), seq_cursor: 0, seq_audio: 0 }),
            wake,
            woken:  AtomicBool::new(false),
            counts: Counts::default(),
        }
    }

    pub fn is_live(&self) -> bool { self.live.load(Ordering::Acquire) }

    fn tell(&self) {
        if !self.woken.swap(true, Ordering::AcqRel) {
            (self.wake)();
        }
    }

    /// The machine takes the channel: `Ready` goes to the page, and the sources send on it from now on.
    fn open(&self) {
        let mut out = self.out.lock().unwrap();
        out.ready = Some(encode(0, Datagram::Ready { version: VERSION }));
        drop(out);
        self.live.store(true, Ordering::Release);
        self.tell();
    }

    /// The channel is down: the sources send on the stream again. What waited is dropped.
    pub fn close(&self) {
        self.live.store(false, Ordering::Release);
        let mut out = self.out.lock().unwrap();
        out.audio.clear();
        out.cursor = None;
        out.repeats = 0;
        out.ready = None;
    }

    /// The pointer of the machine is `at` ( None - not shown ). True - it goes as a datagram, not on the stream. The same as told
    /// before: nothing new to send, true.
    pub fn cursor(&self, at: Option<Spot>) -> bool {
        if !self.is_live() {
            return false;
        }
        let mut out = self.out.lock().unwrap();
        if out.cursor != Some(at) {
            out.cursor = Some(at);
            out.fresh = true;
            drop(out);
            self.tell();
        }
        true
    }

    /// A packet of sound of the machine. True - it goes as a datagram ( or is dropped as late ), not on the stream.
    pub fn audio(&self, data: &[u8]) -> bool {
        if !self.is_live() {
            return false;
        }
        if data.is_empty() || data.len() > MAX_AUDIO {
            return true; // not a packet: nothing to send, and not for the stream either
        }
        let mut out = self.out.lock().unwrap();
        if out.audio.len() >= AUDIO_QUEUED {
            out.audio.pop_front();
            self.counts.dropped.fetch_add(1, Ordering::Relaxed);
        }
        let seq = out.seq_audio;
        out.seq_audio = seq.wrapping_add(1);
        out.audio.push_back(encode(seq, Datagram::Audio(data)));
        drop(out);
        self.tell();
        true
    }

    /// The loop of the meeting takes what waits: each datagram goes to `put`, which says whether the channel took it. Returns when
    /// the next copy of the pointer is due, if one is.
    pub fn drain(&self, now: Instant, mut put: impl FnMut(&[u8]) -> bool) -> Option<Instant> {
        self.woken.store(false, Ordering::Release);
        let mut out = self.out.lock().unwrap();
        let mut sent = |bytes: &[u8], counts: &Counts| {
            if put(bytes) {
                counts.sent.fetch_add(1, Ordering::Relaxed);
            } else {
                counts.dropped.fetch_add(1, Ordering::Relaxed);
            }
        };
        if let Some(ready) = out.ready.take() {
            sent(&ready, &self.counts);
        }
        if let Some(at) = out.cursor {
            let go = if out.fresh {
                out.fresh = false;
                out.repeats = REPEATS.len();
                out.due = now + REPEATS[0];
                true
            } else if out.repeats > 0 && now >= out.due {
                out.repeats -= 1;
                if out.repeats > 0 {
                    out.due = now + REPEATS[REPEATS.len() - out.repeats];
                }
                true
            } else {
                false
            };
            if go {
                let seq = out.seq_cursor;
                out.seq_cursor = seq.wrapping_add(1);
                sent(&encode(seq, Datagram::Cursor(at)), &self.counts);
            }
        }
        while let Some(bytes) = out.audio.pop_front() {
            sent(&bytes, &self.counts);
        }
        (out.repeats > 0).then_some(out.due)
    }
}

/// The links of the meetings up, by the viewer of each ( the address of its `Connection` ).
static LINKS: Mutex<Vec<(usize, Arc<Link>)>> = Mutex::new(Vec::new());

fn link_of(key: usize) -> Option<Arc<Link>> { LINKS.lock().unwrap().iter().find(|(k, _)| *k == key).map(|(_, l)| l.clone()) }

fn key_of(conn: &crate::gen::session::Connection) -> usize { conn as *const crate::gen::session::Connection as usize }

/// The pointer of the machine for the viewer on `conn`: true - it goes as a datagram, nothing for the stream.
pub fn send_cursor(conn: &crate::gen::session::Connection, position: crate::gen::__::Machine_HostCursorPosition) -> bool {
    let Some(link) = link_of(key_of(conn)) else { return false };
    link.cursor(position.hasValue().then(|| Spot::of(position.at())))
}

/// A packet of sound of the machine for the viewer on `conn`: true - it goes as a datagram, nothing for the stream.
pub fn send_audio(conn: &crate::gen::session::Connection, data: &[u8]) -> bool {
    match link_of(key_of(conn)) {
        Some(link) => link.audio(data),
        None => false,
    }
}

/// Whether the machine sends the datagrams: `RDP_LOSSY=0` - it does not ( tests: the stream alone ).
pub fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("RDP_LOSSY").map_or(true, |v| v.trim() != "0"))
}

/// What the loop of a meeting does with a datagram that was taken.
#[derive(Debug, PartialEq, Eq)]
pub enum Taken<'a> {
    /// The page asks for the channel; the viewer must be in.
    Hello,
    Pointer(Spot),
    /// A packet of sound, and how many went missing before it.
    Audio(&'a [u8], u32),
}

/// The reading side of one meeting: the limits, the newest numbers. Used by the loop of the meeting alone.
pub struct Reader {
    datagrams: Bucket,
    bytes:     Bucket,
    pointer:   Newest,
    audio:     Newest,
}

impl Default for Reader {
    fn default() -> Self { Reader::new() }
}

impl Reader {
    pub fn new() -> Reader {
        Reader { datagrams: Bucket::new(RATE_DATAGRAMS, BURST_DATAGRAMS), bytes: Bucket::new(RATE_BYTES, BURST_BYTES), pointer: Newest::default(), audio: Newest::default() }
    }

    /// A datagram of the page, `bytes`, at `now`: what to do with it; None - it is dropped. `up` - the channel is up: only `Hello` is
    /// taken before it. Nothing here panics, whatever the bytes.
    pub fn take<'a>(&mut self, bytes: &'a [u8], now: Instant, up: bool) -> Option<Taken<'a>> {
        if bytes.len() > MAX_DATAGRAM || !self.datagrams.pay(now, 1.0) || !self.bytes.pay(now, bytes.len() as f64) {
            return None;
        }
        let (seq, datagram) = parse(bytes)?;
        match datagram {
            Datagram::Hello { version } if version == VERSION => Some(Taken::Hello),
            Datagram::Pointer(at) if up => self.pointer.take(seq).map(|_| Taken::Pointer(at)),
            Datagram::Audio(data) if up => self.audio.take(seq).map(|lost| Taken::Audio(data, lost.min(3))),
            _ => None,
        }
    }
}

/// The meeting of a page: its link, once the viewer of its session asked for the channel. The loop of the meeting owns it.
pub struct Endpoint {
    reader:  Reader,
    link:    Option<Arc<Link>>,
    /// The viewer of the session of this meeting, once it asked.
    viewer:  Option<Arc<crate::gen::session::Connection>>,
    /// The end of the session's socket on the machine's side: how the viewer is found.
    session: Option<std::net::SocketAddr>,
    /// The channel is open ( SCTP is up and the stream exists ): its event, or the first datagram on it.
    open:    bool,
    /// The channel closed, or the meeting is over: it does not open again.
    dead:    bool,
    wake:    Arc<dyn Fn() + Send + Sync>,
}

impl Endpoint {
    pub fn new(wake: Arc<dyn Fn() + Send + Sync>) -> Endpoint { Endpoint { reader: Reader::new(), link: None, viewer: None, session: None, open: false, dead: false, wake } }

    /// The session of the meeting is on its socket; its local address is how the viewer is found once it has logged in.
    pub fn bind(&mut self, session: std::net::SocketAddr) { self.session = Some(session); }

    pub fn opened(&mut self) { self.open = !self.dead; }

    /// The channel closed, or the meeting ends: the sources send on the stream again.
    pub fn closed(&mut self) {
        self.open = false;
        self.dead = true;
        if let (Some(link), Some(viewer)) = (self.link.take(), self.viewer.take()) {
            let key = key_of(&viewer);
            LINKS.lock().unwrap().retain(|(k, _)| *k != key);
            link.close();
            let c = &link.counts;
            tsay!("📡", Quiet, LossyOff, c.sent.load(Ordering::Relaxed), c.received.load(Ordering::Relaxed), c.dropped.load(Ordering::Relaxed) + c.refused.load(Ordering::Relaxed));
        }
    }

    /// A datagram came on the channel.
    pub fn receive(&mut self, bytes: &[u8], now: Instant) {
        if self.dead {
            return;
        }
        self.open = true; // a datagram came on it: it is open
        let up = self.link.is_some();
        let Some(taken) = self.reader.take(bytes, now, up) else {
            if let Some(link) = &self.link {
                link.counts.refused.fetch_add(1, Ordering::Relaxed);
            }
            return;
        };
        match taken {
            Taken::Hello => self.hello(),
            Taken::Pointer(at) => {
                if let Some(viewer) = &self.viewer {
                    self.counted();
                    crate::input::moved(viewer, at.fractional());
                }
            }
            Taken::Audio(data, lost) => {
                if let Some(viewer) = &self.viewer {
                    self.counted();
                    crate::audio::microphone(viewer, data, lost);
                }
            }
        }
    }

    fn counted(&self) {
        if let Some(link) = &self.link {
            link.counts.received.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// The page asks: the viewer of this meeting must be in - its token accepted on the stream. Then the machine answers `Ready`.
    fn hello(&mut self) {
        if let Some(link) = &self.link {
            link.open(); // a Hello again: the answer was lost
            return;
        }
        let Some(viewer) = self.session.and_then(crate::session::viewer_at) else { return };
        let wake = self.wake.clone();
        let link = Arc::new(Link::new(Box::new(move || wake())));
        LINKS.lock().unwrap().push((key_of(&viewer), link.clone()));
        link.open();
        self.link = Some(link);
        self.viewer = Some(viewer);
        tsay!("📡", Quiet, LossyOn);
    }

    /// The loop of the meeting sends what waits. `put` writes one datagram on the channel, false - it was not taken. Returns when it
    /// needs to be called again, if it does.
    pub fn drain(&mut self, now: Instant, put: impl FnMut(&[u8]) -> bool) -> Option<Instant> {
        if !self.open {
            return None;
        }
        self.link.as_ref().and_then(|link| link.drain(now, put))
    }
}

impl Drop for Endpoint {
    fn drop(&mut self) { self.closed(); }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(x: u16, y: u16) -> Spot { Spot { x, y, screen: 3 } }

    /// A small generator: the tests do not depend on the system for their random bytes.
    struct Random(u64);
    impl Random {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
        fn bytes(&mut self, n: usize) -> Vec<u8> { (0..n).map(|_| self.next() as u8).collect() }
    }

    #[test]
    fn every_kind_goes_round() {
        let audio = [7u8; 300];
        for (seq, d) in [
            (0, Datagram::Hello { version: VERSION }),
            (1, Datagram::Ready { version: VERSION }),
            (u32::MAX, Datagram::Pointer(spot(65535, 0))),
            (77, Datagram::Cursor(None)),
            (78, Datagram::Cursor(Some(spot(1, 2)))),
            (79, Datagram::Audio(&audio)),
        ] {
            let bytes = encode(seq, d);
            assert_eq!(parse(&bytes), Some((seq, d)));
        }
        // the sizes: a position is 10 bytes, a pointer of the machine 11
        assert_eq!(encode(0, Datagram::Pointer(spot(1, 1))).len(), 10);
        assert_eq!(encode(0, Datagram::Cursor(Some(spot(1, 1)))).len(), 11);
        assert_eq!(encode(0, Datagram::Cursor(None)).len(), 11);
    }

    #[test]
    fn the_parser_is_strict() {
        let good = encode(5, Datagram::Pointer(spot(10, 20)));
        assert!(parse(&good).is_some());
        // a length that is not the kind's
        assert!(parse(&good[..9]).is_none());
        let mut long = good.clone();
        long.push(0);
        assert!(parse(&long).is_none());
        assert!(parse(&[]).is_none());
        assert!(parse(&[POINTER, 0, 0, 0]).is_none());
        // a kind nobody knows, kind 0
        for kind in [0u8, 6, 7, 99, 255] {
            let mut b = good.clone();
            b[0] = kind;
            assert!(parse(&b).is_none(), "kind {kind}");
        }
        // a display past 15
        let mut b = good.clone();
        b[9] = 16;
        assert!(parse(&b).is_none());
        // the flags of the pointer of the machine: 0 or 1
        let mut c = encode(0, Datagram::Cursor(Some(spot(1, 1))));
        c[5] = 2;
        assert!(parse(&c).is_none());
        // sound: not empty, not past one packet, not past the datagram
        assert!(parse(&[AUDIO, 0, 0, 0, 0]).is_none());
        assert!(parse(&encode(0, Datagram::Audio(&[1; MAX_AUDIO]))).is_some());
        let mut over = vec![AUDIO, 0, 0, 0, 0];
        over.resize(HEAD + MAX_AUDIO + 1, 1);
        assert!(parse(&over).is_none());
        over.resize(MAX_DATAGRAM + 1, 1);
        assert!(parse(&over).is_none());
    }

    #[test]
    fn random_bytes_never_panic() {
        let mut r = Random(0x9E37_79B9_7F4A_7C15);
        let mut taken = 0;
        for i in 0..300_000 {
            let n = (r.next() % 1500) as usize;
            let mut b = r.bytes(n);
            // a third of them start like a datagram, the way hostile ones do
            if i % 3 == 0 && !b.is_empty() {
                b[0] = 1 + (r.next() % 5) as u8;
            }
            if parse(&b).is_some() {
                taken += 1;
            }
        }
        assert!(taken > 0, "some random bytes are a datagram: the kind and the length match now and then");
        // the same bytes through the reader, with the limits off: the parser is what is under test
        let mut reader = Reader::new();
        let now = Instant::now();
        for _ in 0..50_000 {
            let n = (r.next() % 64) as usize;
            let mut b = r.bytes(n);
            if !b.is_empty() {
                b[0] = 1 + (r.next() % 5) as u8;
            }
            let _ = reader.take(&b, now, true);
        }
    }

    /// Every valid datagram, cut or bent in every byte: it is a datagram or not, and no more.
    #[test]
    fn bent_datagrams_never_panic() {
        let audio = [9u8; 40];
        let all = [
            encode(1, Datagram::Hello { version: 1 }),
            encode(2, Datagram::Pointer(spot(1, 2))),
            encode(3, Datagram::Cursor(Some(spot(3, 4)))),
            encode(4, Datagram::Audio(&audio)),
        ];
        for d in all {
            for cut in 0..=d.len() {
                let _ = parse(&d[..cut]);
            }
            for at in 0..d.len() {
                for v in [0u8, 1, 2, 15, 16, 127, 128, 255] {
                    let mut b = d.clone();
                    b[at] = v;
                    let _ = parse(&b);
                }
            }
        }
    }

    #[test]
    fn the_newest_wins() {
        let mut n = Newest::default();
        assert_eq!(n.take(10), Some(0)); // the first
        assert_eq!(n.take(11), Some(0));
        assert_eq!(n.take(11), None); // a copy
        assert_eq!(n.take(9), None); // late
        assert_eq!(n.take(14), Some(2)); // 12 and 13 went missing
        assert_eq!(n.take(13), None); // 13 comes late: dropped
        assert_eq!(n.take(15), Some(0));
    }

    #[test]
    fn the_numbers_wrap_round() {
        let mut n = Newest::default();
        assert!(n.take(u32::MAX - 1).is_some());
        assert_eq!(n.take(u32::MAX), Some(0));
        assert_eq!(n.take(0), Some(0)); // after the largest comes 0
        assert_eq!(n.take(u32::MAX), None); // and the one before it is late
        assert_eq!(n.take(2), Some(1));
        // a jump of more than half the range is a late one, not a new one
        assert_eq!(n.take(2u32.wrapping_add(1 << 31)), None);
    }

    #[test]
    fn the_bucket_pays_and_refills() {
        let t = Instant::now();
        let mut b = Bucket::new(10.0, 5.0);
        for _ in 0..5 {
            assert!(b.pay(t, 1.0));
        }
        assert!(!b.pay(t, 1.0)); // empty
        assert!(b.pay(t + Duration::from_millis(100), 1.0)); // one refilled
        assert!(!b.pay(t + Duration::from_millis(100), 1.0));
        assert!(b.pay(t + Duration::from_secs(10), 5.0)); // full again, not more
        assert!(!b.pay(t + Duration::from_secs(10), 1.0));
    }

    /// A viewer that floods: past the burst almost nothing gets in, and what gets in is bounded by the rate.
    #[test]
    fn a_flood_is_cut_by_the_rate() {
        let mut reader = Reader::new();
        let t = Instant::now();
        let d = encode(0, Datagram::Hello { version: VERSION });
        let mut taken = 0;
        for i in 0..100_000u32 {
            // 100 000 datagrams in one second
            let now = t + Duration::from_micros(i as u64 * 10);
            if reader.take(&d, now, false).is_some() {
                taken += 1;
            }
        }
        assert!(taken <= (BURST_DATAGRAMS + RATE_DATAGRAMS) as usize + 2, "{taken} taken");
        assert!(taken >= 300);
        // the bytes: big packets of sound, 1.2 KB each, 5000 in a second
        let mut reader = Reader::new();
        let audio = [1u8; 1200];
        let mut bytes = 0usize;
        for i in 0..5000u32 {
            let now = t + Duration::from_micros(i as u64 * 200);
            if reader.take(&encode(i, Datagram::Audio(&audio)), now, true).is_some() {
                bytes += 1200;
            }
        }
        assert!(bytes as f64 <= BURST_BYTES + RATE_BYTES + 2400.0, "{bytes} bytes taken");
        // an oversized one never gets in, and costs nothing
        assert!(reader.take(&vec![AUDIO; MAX_DATAGRAM + 1], t + Duration::from_secs(60), true).is_none());
    }

    #[test]
    fn nothing_but_hello_before_the_channel_is_up() {
        let mut reader = Reader::new();
        let t = Instant::now();
        assert!(reader.take(&encode(1, Datagram::Pointer(spot(1, 1))), t, false).is_none());
        assert!(reader.take(&encode(1, Datagram::Audio(&[1, 2, 3])), t, false).is_none());
        assert_eq!(reader.take(&encode(1, Datagram::Hello { version: VERSION }), t, false), Some(Taken::Hello));
        // a Hello of another version is not taken: the page of it stays on the stream
        assert!(reader.take(&encode(1, Datagram::Hello { version: VERSION + 1 }), t, false).is_none());
        // the machine's own kinds do not come from a page
        assert!(reader.take(&encode(1, Datagram::Ready { version: VERSION }), t, true).is_none());
        assert!(reader.take(&encode(1, Datagram::Cursor(None)), t, true).is_none());
        // up: positions, newest wins
        assert_eq!(reader.take(&encode(5, Datagram::Pointer(spot(1, 1))), t, true), Some(Taken::Pointer(spot(1, 1))));
        assert!(reader.take(&encode(4, Datagram::Pointer(spot(9, 9))), t, true).is_none());
        assert_eq!(reader.take(&encode(7, Datagram::Pointer(spot(2, 2))), t, true), Some(Taken::Pointer(spot(2, 2))));
        // sound: the gap is told, at most three are concealed
        assert_eq!(reader.take(&encode(10, Datagram::Audio(&[1])), t, true), Some(Taken::Audio(&[1], 0)));
        assert_eq!(reader.take(&encode(12, Datagram::Audio(&[2])), t, true), Some(Taken::Audio(&[2], 1)));
        assert_eq!(reader.take(&encode(100, Datagram::Audio(&[3])), t, true), Some(Taken::Audio(&[3], 3)));
        assert!(reader.take(&encode(99, Datagram::Audio(&[4])), t, true).is_none());
    }

    fn link() -> (Link, Arc<std::sync::atomic::AtomicUsize>) {
        let woken = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let w = woken.clone();
        (Link::new(Box::new(move || {
            w.fetch_add(1, Ordering::Relaxed);
        })), woken)
    }

    fn sent(link: &Link, now: Instant) -> (Vec<Vec<u8>>, Option<Instant>) {
        let mut v = Vec::new();
        let next = link.drain(now, |b| {
            v.push(b.to_vec());
            true
        });
        (v, next)
    }

    /// The fallback: a source that is told false sends on the stream.
    #[test]
    fn a_link_that_is_not_up_takes_nothing() {
        let (link, woken) = link();
        assert!(!link.is_live());
        assert!(!link.cursor(Some(spot(1, 1))));
        assert!(!link.audio(&[1, 2, 3]));
        assert_eq!(woken.load(Ordering::Relaxed), 0);
        link.open();
        assert!(link.is_live());
        assert!(link.cursor(Some(spot(1, 1))));
        assert!(link.audio(&[1, 2, 3]));
        link.close();
        assert!(!link.cursor(Some(spot(2, 2))));
        assert!(!link.audio(&[1]));
        // what waited is gone: nothing to send after the close
        assert!(sent(&link, Instant::now()).0.is_empty());
    }

    #[test]
    fn the_pointer_is_latest_wins_and_is_told_again() {
        let (link, _) = link();
        link.open();
        let t = Instant::now();
        // the answer first
        let (first, _) = sent(&link, t);
        assert_eq!(parse(&first[0]).unwrap().1, Datagram::Ready { version: VERSION });
        // ten changes before the loop takes them: one datagram, the last position
        for i in 0..10 {
            assert!(link.cursor(Some(spot(i, i))));
        }
        let (now, next) = sent(&link, t);
        assert_eq!(now.len(), 1);
        assert_eq!(parse(&now[0]).unwrap(), (0, Datagram::Cursor(Some(spot(9, 9)))));
        assert_eq!(next, Some(t + REPEATS[0]));
        // the same position again: nothing new, nothing sent now
        assert!(link.cursor(Some(spot(9, 9))));
        assert!(sent(&link, t + Duration::from_millis(1)).0.is_empty());
        // three copies, each with a number of its own, then no more, and no wake-ups after them
        let mut at = t;
        let mut copies = 0;
        let mut next = next;
        while let Some(due) = next {
            at = due;
            let (v, n) = sent(&link, at);
            copies += v.len();
            for b in &v {
                let (seq, d) = parse(b).unwrap();
                assert_eq!(d, Datagram::Cursor(Some(spot(9, 9))));
                assert!(seq >= 1);
            }
            next = n;
        }
        assert_eq!(copies, 3);
        assert!(at > t + REPEATS[0]);
        assert!(sent(&link, at + Duration::from_secs(5)).0.is_empty());
        // hidden is a state too
        assert!(link.cursor(None));
        let (v, _) = sent(&link, at + Duration::from_secs(6));
        assert_eq!(parse(&v[0]).unwrap().1, Datagram::Cursor(None));
        assert_eq!(parse(&v[0]).unwrap().0, 4);
    }

    #[test]
    fn the_sound_queue_does_not_grow() {
        let (link, woken) = link();
        link.open();
        sent(&link, Instant::now());
        woken.store(0, Ordering::Relaxed);
        for i in 0..1000u32 {
            assert!(link.audio(&i.to_be_bytes()));
        }
        // one wake-up for the lot: the loop was told once, the next comes after it has taken
        assert_eq!(woken.load(Ordering::Relaxed), 1);
        let (v, next) = sent(&link, Instant::now());
        assert_eq!(v.len(), AUDIO_QUEUED);
        assert!(next.is_none());
        // the newest were kept, in order
        let seqs: Vec<u32> = v.iter().map(|b| parse(b).unwrap().0).collect();
        assert_eq!(seqs, (1000 - AUDIO_QUEUED as u32..1000).collect::<Vec<_>>());
        assert_eq!(link.counts.dropped.load(Ordering::Relaxed), 1000 - AUDIO_QUEUED as u64);
        // a bad packet is not sent on the stream either
        assert!(link.audio(&[]));
        assert!(link.audio(&vec![1; MAX_AUDIO + 1]));
        assert!(sent(&link, Instant::now()).0.is_empty());
    }

    #[test]
    fn a_channel_that_is_full_drops() {
        let (link, _) = link();
        link.open();
        link.cursor(Some(spot(1, 1)));
        link.audio(&[1, 2]);
        let mut tried = 0;
        link.drain(Instant::now(), |_| {
            tried += 1;
            false
        });
        assert_eq!(tried, 3); // the answer, the position, the sound: all refused, nothing kept
        assert_eq!(link.counts.dropped.load(Ordering::Relaxed), 3);
        assert_eq!(link.counts.sent.load(Ordering::Relaxed), 0);
        assert!(sent(&link, Instant::now() + Duration::from_millis(1)).0.is_empty());
    }

    /// The registry: the sources find the link of a viewer by key; none - the stream.
    #[test]
    fn the_registry_falls_back_when_the_link_goes() {
        let (link, _) = link();
        let link = Arc::new(link);
        LINKS.lock().unwrap().push((0x7357_0001, link.clone()));
        let found = || link_of(0x7357_0001).is_some_and(|l| l.cursor(Some(spot(1, 1))));
        assert!(!found()); // registered but not up
        link.open();
        assert!(found());
        link.close();
        assert!(!found());
        LINKS.lock().unwrap().retain(|(k, _)| *k != 0x7357_0001);
        assert!(link_of(0x7357_0001).is_none());
        assert!(link_of(0x7357_0002).is_none());
    }
}

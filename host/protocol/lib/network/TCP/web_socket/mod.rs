// Copyright 2025 Chikirev Sirguy, Unirail Group
// Licensed under the Apache License, Version 2.0.

//! WebSocket framing and upgrade negotiation over the TCP engine (RFC 6455).
//!
//! Server and client share a frame state machine and control-frame handling. The client initiates
//! the upgrade and masks outgoing payloads; the server validates and answers it.
//!
//! Incoming payloads are unmasked in the receive buffer. A refused tail remains there until the
//! sink is ready, without decrypting or unmasking it twice. Outgoing frames reserve header space
//! before serializing payload directly into the transmit buffer.
//!
//! A server port may also serve the page of its browser application ( [`Pages`] ): a plain `GET` or
//! `HEAD` gets a static file, so the page and its WebSocket share one port and no web server is needed.

#![allow(dangerous_implicit_autorefs)] // the slots and the state of a loop are reached through raw pointers on purpose: a handler up the
// stack may hold them

use std::sync::atomic::Ordering;

use super::super::engine::{self, active, FrameOps, Frames, Slot};
use super::external_connection::{Event, ExternalConnection};
use std::sync::Arc;

#[path = "ws_client.rs"]
pub mod client;
pub use client::Client;

/// The least buffer a WebSocket works with: its upgrade request and its 101 go out whole, each in
/// one buffer.
pub const MIN_BUFFER: usize = 256;

/// The engine of the WebSocket host `name` has the buffers a WebSocket needs.
pub(crate) fn fits(engine: &super::super::engine::Engine, name: &str) -> std::io::Result<()> {
    if engine.buffer_size < MIN_BUFFER {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("A WebSocket needs buffers of {MIN_BUFFER} bytes at least: its upgrade request and its 101 go out whole, each in one buffer. The buffers of the engine of {name} are {} bytes.", engine.buffer_size),
        ));
    }
    Ok(())
}

mod state {
    pub const HANDSHAKE: u8 = 0;
    pub const NEW_FRAME: u8 = 1;
    pub const PAYLOAD_LENGTH_BYTE: u8 = 2;
    pub const PAYLOAD_LENGTH_BYTES: u8 = 3;
    pub const XOR0: u8 = 4;
    pub const XOR3: u8 = 7;
    pub const DATA: u8 = 8; // unmasking the payload of a data frame (BINARY, TEXT, CONTINUATION)
    pub const CONTROL: u8 = 9; // collecting the payload of a PING or CLOSE, answered once it is complete
    pub const DISCARD: u8 = 10; // skipping the payload of a PONG
}

mod op {
    pub const BINARY: u8 = 0x02;
    pub const CLOSE: u8 = 0x08;
    pub const PING: u8 = 0x09;
    pub const PONG: u8 = 0x0A;
}

const FIN: u8 = 0x80;
const MASK: u8 = 0x80;
const LEN: u8 = 0x7F;

/// The GUID of the handshake (RFC 6455 §1.3).
const GUID: &[u8] = b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11";
const UPGRADE: &[u8] = b"HTTP/1.1 101 Switching Protocols\r\nServer: AdHoc\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Accept: ";

pub use super::external_connection::Control;

impl Control {
    pub fn new(op: u8, payload: &[u8]) -> Self {
        let mut c = Control { op, len: payload.len().min(125) as u8, data: [0; 125] };
        c.data[..c.len as usize].copy_from_slice(&payload[..c.len as usize]);
        c
    }

    /// A CLOSE with a status code and a reason, cut to its first 123 bytes at a character boundary:
    /// the reason of a CLOSE is UTF-8, a cut sequence would make the peer fail the connection (RFC
    /// 6455 §5.5.1).
    pub fn close(code: u16, why: &str) -> Self {
        let mut c = Control { op: op::CLOSE, len: 2, data: [0; 125] };
        c.data[0] = (code >> 8) as u8;
        c.data[1] = code as u8;
        let w = why.as_bytes();
        let mut n = w.len().min(123);
        while !why.is_char_boundary(n) {
            n -= 1;
        }
        c.data[2..2 + n].copy_from_slice(&w[..n]);
        c.len += n as u8;
        c
    }

    pub fn ping(payload: &[u8]) -> Self {
        Self::new(op::PING, payload)
    }

    #[inline]
    pub(crate) fn is_close(&self) -> bool {
        self.op == op::CLOSE
    }
}

/// The WebSocket state of a connection. Loop-thread only.
pub struct Codec {
    client: bool,
    /// Server: a socket at a port of WebSocket and plain TCP at once ( `server::Builder::http` ) whose first byte is not read yet:
    /// that byte says which ( [`sniff`] ).
    sniff: bool,
    state: u8,
    opcode: u8,
    byte: u8,
    length_bytes: u8,
    frame_left: u64,
    mask: u32,
    mask_pos: u32,
    /// Every byte of the receive buffer before it has been through the decoder; between the read
    /// position and it lies only payload the sink has not taken yet.
    decoded: usize,
    /// Client: its upgrade request, and how much of it is out. Server: how much of its 101 is out -
    /// the 101 is made from `accept` straight into the transmit buffer, nothing is kept for it.
    hs: Vec<u8>,
    /// Server: the key of the request was read, its 101 is due.
    answer: bool,
    /// The answer to a PING or a CLOSE of the peer, assembled while its payload comes in: made with
    /// the first such frame, a connection that never hears one holds none.
    reply: Option<Box<Control>>,
    reply_ready: bool,
    sent_closing_frame: bool,
    /// The peer started the closing handshake: once our answer is out, the TCP connection closes.
    peer_closing: bool,
    /// The `Sec-WebSocket-Accept`: the one the server has to answer this client with; the one this
    /// server answers with.
    accept: [u8; 28],
    /// Client: what the lines of the server's answer read so far told (`HEARD_*`).
    heard: u8,
    /// Client: the masking keys, xorshift32; zero - masking is off.
    keys: u32,
    /// Server: the pages of its port, the setting its host shares ( [`Pages`] ); `None` - the client.
    pages_of: Option<super::PagesSetting>,
    /// The pages a request reads: taken from the setting at its first line, let go once the answer is
    /// out or the upgrade is done - a WebSocket session does not hold the image.
    pages: Option<Arc<Pages>>,
    /// What the request told of the page it asks for, so far: read in place as its lines arrive.
    request: Request,
    /// The request is answered with a page ( or an error of one ): no upgrade follows, whatever comes
    /// after it is not read, the FIN goes once the answer is out.
    paged: bool,
    /// The answer, sent from where the image of `pages` lies ( or an error shared by all ) by this connection's own
    /// offsets: from `page_at` to `page_end`.
    page: Answer,
    page_at: usize,
    page_end: usize,
}

impl Codec {
    /// The server end: it waits for the upgrade request - or, at a port with `pages`, a request for a
    /// page. `sniff` - at a port of WebSocket and plain TCP at once ( `server::Builder::http` ): the first
    /// byte says which.
    pub(crate) fn server(pages: super::PagesSetting, sniff: bool) -> Frames {
        let mut ws = Box::new(Self::new(false));
        ws.pages_of = Some(pages);
        ws.sniff = sniff;
        frames(ws)
    }

    /// The client end: its upgrade request for `host` and `target` is the first thing it sends.
    /// `masking` off leaves the key zero - frames stay well-formed and the pass over the payload is
    /// skipped.
    pub(crate) fn client(host: &str, target: &str, masking: bool) -> Frames {
        let mut ws = Box::new(Self::new(true));
        let mut seed = seed();
        let mut nonce = [0u8; 16];
        for b in nonce.iter_mut() {
            seed = xorshift(seed);
            *b = seed as u8;
        }
        let mut key = [0u8; 24];
        base64(&nonce, &mut key);
        let mut hs = Vec::with_capacity(160 + host.len() + target.len());
        hs.extend_from_slice(b"GET ");
        hs.extend_from_slice(if target.is_empty() { b"/" } else { target.as_bytes() });
        hs.extend_from_slice(b" HTTP/1.1\r\nHost: ");
        hs.extend_from_slice(host.as_bytes());
        hs.extend_from_slice(b"\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: ");
        hs.extend_from_slice(&key);
        hs.extend_from_slice(b"\r\n\r\n");
        ws.hs = hs;
        accept_of(&key, &mut ws.accept);
        ws.keys = if masking { xorshift(seed) | 1 } else { 0 };
        frames(ws)
    }

    fn new(client: bool) -> Self {
        Codec {
            client,
            sniff: false,
            state: state::HANDSHAKE,
            opcode: 0,
            byte: 0,
            length_bytes: 0,
            frame_left: 0,
            mask: 0,
            mask_pos: 0,
            decoded: 0,
            hs: Vec::new(),
            answer: false,
            reply: None,
            reply_ready: false,
            sent_closing_frame: false,
            peer_closing: false,
            accept: [0; 28],
            heard: 0,
            keys: 0,
            pages_of: None,
            pages: None,
            request: Request::NONE,
            paged: false,
            page: Answer::Status(NOT_FOUND),
            page_at: 0,
            page_end: 0,
        }
    }

    pub(crate) fn dispose(self: Box<Self>, _l: &engine::Loop) {}

    #[inline(always)]
    pub(crate) fn is_client(&self) -> bool {
        self.client
    }

    /// Where the decoder stands, in the words of the chain: at a new frame, in the data of one, or
    /// anywhere else - that goes through [`decode`].
    #[inline(always)]
    pub(crate) fn chain_state(&self) -> i32 {
        match self.state {
            state::NEW_FRAME => crate::lib::chain::WS_NEW_FRAME,
            state::DATA => crate::lib::chain::WS_DATA,
            _ => crate::lib::chain::WS_OTHER,
        }
    }

    /// What is left of the frame, its key, where in the key it stands.
    #[inline(always)]
    pub(crate) fn chain_view(&self) -> (i32, i32, i32) {
        (self.frame_left as i32, self.mask as i32, self.mask_pos as i32)
    }

    /// The chain has cut the frames: payload up to `end`, and this is where the decoder stands
    /// after them.
    #[inline]
    pub(crate) fn chain_decoded(&mut self, chain_state: i32, left: i32, mask: i32, mask_pos: i32, end: usize) {
        self.state = if chain_state == crate::lib::chain::WS_NEW_FRAME { state::NEW_FRAME } else { state::DATA };
        self.frame_left = left as u64;
        self.mask = mask as u32;
        self.mask_pos = mask_pos as u32;
        self.decoded = end;
    }

    #[inline]
    fn next_key(&mut self) -> u32 {
        if self.keys == 0 {
            return 0;
        }
        self.keys = xorshift(self.keys);
        self.keys
    }
}

#[inline]
fn xorshift(mut k: u32) -> u32 {
    k ^= k << 13;
    k ^= k >> 17;
    k ^= k << 5;
    k
}

fn seed() -> u32 {
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64);
    let a = &t as *const u64 as u64;
    let mut z = t ^ a.rotate_left(32) ^ 0x9E37_79B9_7F4A_7C15;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    let s = (z ^ (z >> 31)) as u32;
    if s == 0 { 1 } else { s }
}

#[inline]
unsafe fn ws<'a>(p: *mut Slot) -> &'a mut Codec {
    (*p).ws.as_ref().unwrap().codec.cast::<Codec>().as_mut()
}

#[inline]
unsafe fn fire(p: *mut Slot, e: Event) {
    (*p).ext.fire(e);
}

// receiving

/// One drain pass over the receive buffer: until the upgrade is done the HTTP of the handshake,
/// then frames - every payload span offered to the sink as soon as it is unmasked.
pub(crate) unsafe fn receive(p: *mut Slot) {
    if ws(p).paged {
        // a request for a page is answered: whatever follows is not read ( the answer said `Connection: close` )
        (*p).r_at = 0;
        (*p).r_end = 0;
        (*p).pending_tail = false;
        return;
    }
    if ws(p).state == state::HANDSHAKE {
        if ws(p).sniff && (*p).r_at < (*p).r_end && !sniff(p) {
            return; // plain TCP at a port of WebSocket and plain TCP: the codec is gone, the engine takes the bytes up again
        }
        let done = if ws(p).client { upgraded(p) } else { upgrade(p) };
        if !done {
            (*p).pending_tail = false; // the request is incomplete (kept at the front of the buffer) or refused
            return;
        }
    }
    loop {
        let pos = (*p).r_at;
        let decoded = ws(p).decoded;
        if pos < decoded {
            // decoded payload the sink has not taken yet
            let r = match (*p).sink.as_mut() {
                Some(s) => {
                    // a region that runs to the end of the bytes received may take the storage over: the frame
                    // headers before it are parsed, its payload unmasked in place, nothing behind it is the
                    // connection's; frames behind it - the storage is the connection's
                    engine::rbuf(p).set_filled(if decoded == (*p).r_end && (*p).link.is_null() { decoded } else { 0 });
                    s.on_block(engine::rbuf(p), pos, decoded) // unmasked in place
                }
                None => Some(decoded - pos),
            };
            if !active(p) {
                return;
            }
            match r {
                None => {
                    (*p).pending_tail = false;
                    return engine::reject(p);
                }
                Some(0) => return, // refused: parked here, the next pass offers the same bytes
                Some(n) => {
                    (*p).r_at = pos + n;
                    continue;
                }
            }
        }
        if (*p).r_at == (*p).r_end {
            if engine::run_over(p) {
                ws(p).decoded = (engine::rec(p).piece_end)((*p).link); // the decoded data of the next run of the chain
                continue;
            }
            ws(p).decoded = 0; // all taken
            return;
        }
        if !decode(p) {
            // the connection is closing: nothing after this frame is read
            if active(p) {
                (*p).r_at = 0;
                (*p).r_end = 0;
                ws(p).decoded = 0;
            }
            (*p).pending_tail = false;
            return;
        }
    }
}

/// The first byte of a socket at a port of WebSocket and plain TCP ( `server::Builder::http` ): true - `G`, a request of HTTP, the
/// upgrade or a page goes on; false - the byte naming a connection of the multiplexer, which lists HTTP and so gives no connection
/// `G`: plain TCP ( [`unframe`] ).
unsafe fn sniff(p: *mut Slot) -> bool {
    if engine::rbyte(p, (*p).r_at) != b'G' {
        // GET: a page and the upgrade of a WebSocket ask by it alone
        unframe(p);
        return false;
    }
    ws(p).sniff = false;
    true
}

/// The socket is plain TCP: no upgrade, the multiplexer takes up the bytes already read, where they are. The codec is gone when it
/// returns. The chain asks the slot for its frames at each read: none there, it cuts none.
unsafe fn unframe(p: *mut Slot) {
    (*p).ext.upgrading.store(false, Ordering::Release); // the session opens with the socket, as at a TCP port
    drop((*p).ws.take()); // this codec ends here: the caller touches nothing of it after
    engine::drain_on_loop(p); // in the middle of a receive: the engine takes up the same bytes again, as plain TCP
    engine::wake_on_loop(p); // what the connection has to send once its byte names it
}

/// Server: the HTTP upgrade. True once the request is complete and answered, the read position at
/// whatever the client pipelined behind it; false while it is incomplete (complete lines are parsed
/// and dropped, the partial one moves to the front and the next read appends to it) or when it
/// failed.
unsafe fn upgrade(p: *mut Slot) -> bool {
    let limit = (*p).r_end;
    let buf = engine::rbytes(p, 0, engine::rbuf(p).len()); // the handshake
    // FORWARD for the end of the header: a client may pipeline frames behind it, the first CRLFCRLF
    // is the header's. A blank line at the very start ends it as well: the lines before it went
    // already.
    let bare = 2 <= limit && buf[0] == b'\r' && buf[1] == b'\n';
    let mut i: isize = if bare { -2 } else { 0 };
    while i <= limit as isize - 4 {
        if (bare && i == -2) || (0 <= i && &buf[i as usize..i as usize + 4] == b"\r\n\r\n") {
            let end = i.max(0) as usize;
            if !ws(p).answer {
                page_lines(ws(p), &buf[..end]);
                parse_key(ws(p), &buf[..end]);
            }
            let w = ws(p);
            if !w.answer && w.request.line && w.pages.is_some() {
                // a plain request at a port that serves pages: its answer, then the FIN ( on_drained ) - no
                // session; a ban only of a peer that asked for no page
                let (page, at, end) = w.pages.as_deref().unwrap().answer(&w.request);
                w.page = page;
                w.page_at = at;
                w.page_end = end;
                w.paged = true;
                let no_page = w.request.found == 0;
                (*p).r_at = 0; // nothing after the request is read: the answer closes the connection
                (*p).r_end = 0;
                engine::answered(p);
                if no_page {
                    // a scan or an attack: the router is asked to ban the peer ( a ban set ); no failure - the answer goes
                    (*p).ext.ban_for(crate::lib::network::failure::BanReason::NoPage);
                    if !active(p) {
                        return false; // the listener of the ban tore it down
                    }
                }
                engine::wake_on_loop(p);
                return false;
            }
            w.pages = None; // an upgrade, or no request of a page: the image is not held
            if !ws(p).answer {
                fire(p, Event::WEBSOCKET_HANDSHAKE_FAILURE);
                (*p).ext.not_protocol(crate::lib::network::failure::BanReason::NotWebSocket, crate::lib::network::failure::protocol(format!("Sec-WebSocket-Key not found in header. Handshake failed: {}", String::from_utf8_lossy(&buf[..end]))));
                engine::disconnect(p, Event::THIS_CLOSE_ABRUPTLY);
                return false;
            }
            ws(p).state = state::NEW_FRAME;
            engine::wake_on_loop(p); // the runner sends the 101 first, then whatever was queued during the handshake
            if !active(p) {
                return false;
            }
            (*p).ext.upgrading.store(false, Ordering::Release); // the session opens with the upgrade
            fire(p, Event::WEBSOCKET_REMOTE_CONNECTED);
            if !active(p) {
                return false;
            }
            (*p).r_at = (i + 4) as usize;
            ws(p).decoded = (*p).r_at;
            return true;
        }
        i += 1;
    }
    // only complete header lines are parsed
    let Some(nl) = buf[..limit].iter().rposition(|&b| b == b'\n') else {
        if limit == buf.len() {
            fire(p, Event::WEBSOCKET_HANDSHAKE_FAILURE);
            (*p).ext.not_protocol(crate::lib::network::failure::BanReason::NotWebSocket, crate::lib::network::failure::protocol("A line of the upgrade request does not fit the buffer. Handshake failed."));
            engine::disconnect(p, Event::THIS_CLOSE_ABRUPTLY); // one header line longer than the buffer
        }
        return false;
    };
    if !ws(p).answer {
        page_lines(ws(p), &buf[..nl + 1]);
        parse_key(ws(p), &buf[..nl + 1]);
    }
    buf.copy_within(nl + 1..limit, 0); // the partial line to the front; the next read appends to it
    (*p).r_at = 0;
    (*p).r_end = limit - (nl + 1);
    false
}

/// Complete lines of a request at a port that serves pages ( [`Pages`] ): what the answer to a request for a page depends
/// on, read in place. The pages are taken from the setting of the port at the first line: none there - the request can
/// only be an upgrade.
fn page_lines(w: &mut Codec, lines: &[u8]) {
    let Some(of) = w.pages_of.as_ref() else { return }; // the client
    if !w.request.line {
        if lines.iter().all(|&b| b == b'\r' || b == b'\n') {
            return; // no line yet
        }
        w.pages = of.load_full();
    }
    if let Some(pages) = w.pages.as_deref() {
        pages.read(&mut w.request, lines);
    } else {
        w.request.line = true; // no pages: the request is an upgrade or nothing
    }
}

/// Finds `Sec-WebSocket-Key` among header lines and stages the 101 that answers it. A value that is
/// not a key stages nothing: the end of the request then fails the handshake.
fn parse_key(ws: &mut Codec, lines: &[u8]) {
    let at = crate::lib::adhoc::utils::boyer_moore::boyer_moore_case_insensitive(lines, &SEC_WEBSOCKET_KEY);
    if at < 0 {
        return;
    }
    let mut k = at as usize + SEC_WEBSOCKET_KEY.len(); // the byte after the name
    while k < lines.len() && (lines[k] == b' ' || lines[k] == b'\t') {
        k += 1;
    }
    let start = k;
    while k < lines.len() && lines[k] != b'\r' && lines[k] != b'\n' {
        k += 1;
    }
    let mut key = &lines[start..k];
    while let [rest @ .., b' ' | b'\t'] = key {
        key = rest;
    }
    if key.is_empty() || 125 < key.len() {
        return;
    }
    accept_of(key, &mut ws.accept);
    ws.answer = true;
}

/// The header names looked for, as Boyer-Moore patterns: made once.
static SEC_WEBSOCKET_KEY: std::sync::LazyLock<Vec<u32>> = std::sync::LazyLock::new(|| crate::lib::adhoc::utils::boyer_moore::boyer_moore_pattern(b"Sec-WebSocket-Key:"));
static SEC_WEBSOCKET_ACCEPT: std::sync::LazyLock<Vec<u32>> = std::sync::LazyLock::new(|| crate::lib::adhoc::utils::boyer_moore::boyer_moore_pattern(b"Sec-WebSocket-Accept:"));

/// The lines of the server's answer read: some, the first a `101`.
const HEARD_LINES: u8 = 1;
/// `Sec-WebSocket-Accept` among them, the answer to this client's key.
const HEARD_ACCEPT: u8 = 2;

/// Client: the server's answer to the upgrade request, read line by line as the server reads the
/// request - only one line has to fit the buffer. True once it is complete and right, the read
/// position at whatever the server sent behind it; false while it is incomplete or when it is not
/// the answer asked for.
unsafe fn upgraded(p: *mut Slot) -> bool {
    let limit = (*p).r_end;
    let buf = engine::rbytes(p, 0, engine::rbuf(p).len()); // the handshake
    // a blank line at the very start ends the answer: the lines before it went already
    let bare = ws(p).heard & HEARD_LINES != 0 && 2 <= limit && buf[0] == b'\r' && buf[1] == b'\n';
    let mut i: isize = if bare { -2 } else { 0 };
    while i <= limit as isize - 4 {
        if (bare && i == -2) || (0 <= i && &buf[i as usize..i as usize + 4] == b"\r\n\r\n") {
            let end = if bare { 0 } else { i as usize + 2 };
            if let Err(why) = answer_lines(ws(p), &buf[..end]) {
                return refused(p, why);
            }
            if ws(p).heard & HEARD_LINES == 0 {
                return refused(p, "the server did not switch protocols");
            }
            if ws(p).heard & HEARD_ACCEPT == 0 {
                return refused(p, "no Sec-WebSocket-Accept in the server's answer");
            }
            ws(p).state = state::NEW_FRAME;
            (*p).ext.upgrading.store(false, Ordering::Release); // the session opens with the upgrade
            engine::connect_heard(p); // the connect of the session, before its readiness
            if !active(p) {
                return false;
            }
            fire(p, Event::WEBSOCKET_THIS_CONNECT);
            if !active(p) {
                return false;
            }
            if (*p).report.is_some() {
                engine::session_started(p); // the wait for the 101 is over
                engine::report(p, Ok(())); // the session has started: whoever waits for the connect has its answer
            }
            if !active(p) {
                return false;
            }
            engine::wake_on_loop(p); // whatever was queued during the handshake
            if !active(p) {
                return false;
            }
            (*p).r_at = (i + 4) as usize;
            ws(p).decoded = (*p).r_at;
            return true;
        }
        i += 1;
    }
    // only complete lines are read
    let Some(nl) = buf[..limit].iter().rposition(|&b| b == b'\n') else {
        if limit == buf.len() {
            return refused(p, "a line of the server's answer does not fit the buffer");
        }
        return false;
    };
    if let Err(why) = answer_lines(ws(p), &buf[..nl + 1]) {
        return refused(p, why);
    }
    buf.copy_within(nl + 1..limit, 0); // the partial line to the front; the next read appends to it
    (*p).r_at = 0;
    (*p).r_end = limit - (nl + 1);
    false
}

/// Complete lines of the server's answer: the first of them all must be the status line of a `101`;
/// `Sec-WebSocket-Accept`, wherever it comes, must answer this client's key.
fn answer_lines(ws: &mut Codec, lines: &[u8]) -> Result<(), &'static str> {
    if lines.is_empty() {
        return Ok(());
    }
    if ws.heard & HEARD_LINES == 0 {
        // "HTTP/1.1 101..."
        if lines.len() < 12 || lines[0] != b'H' || lines[4] != b'/' || lines[8] != b' ' || &lines[9..12] != b"101" {
            return Err("the server did not switch protocols");
        }
        ws.heard |= HEARD_LINES;
    }
    let at = crate::lib::adhoc::utils::boyer_moore::boyer_moore_case_insensitive(lines, &SEC_WEBSOCKET_ACCEPT);
    if 0 <= at {
        let mut k = at as usize + SEC_WEBSOCKET_ACCEPT.len(); // the byte after the name
        while k < lines.len() && (lines[k] == b' ' || lines[k] == b'\t') {
            k += 1;
        }
        if lines.len() < k + 28 || lines[k..k + 28] != ws.accept {
            return Err("Sec-WebSocket-Accept is not the answer to this client's key");
        }
        ws.heard |= HEARD_ACCEPT;
    }
    Ok(())
}

unsafe fn refused(p: *mut Slot, why: &str) -> bool {
    fire(p, Event::WEBSOCKET_HANDSHAKE_FAILURE); // why goes to the handler with the failed connect (`dial`)
    engine::report(p, Err(std::io::Error::new(std::io::ErrorKind::ConnectionRefused, why.to_string())));
    engine::disconnect(p, Event::THIS_CLOSE_ABRUPTLY);
    false
}

/// A protocol violation: its event, then `why` to the handler of the host, the connection torn
/// down.
unsafe fn fail(p: *mut Slot, why: &str) -> bool {
    fire(p, Event::WEBSOCKET_PROTOCOL_ERROR);
    (*p).ext.failure(&crate::lib::network::failure::protocol(why));
    engine::disconnect(p, Event::THIS_CLOSE_ABRUPTLY);
    false
}

/// Advances the frame automaton from the read position. Header bytes are consumed as they come; a
/// data payload is unmasked in place and left before `decoded` for [`receive`] to offer; control
/// payloads are collected, a PONG's is skipped. False once the connection is being torn down.
unsafe fn decode(p: *mut Slot) -> bool {
    let end = (*p).r_end;
    loop {
        let w = ws(p);
        match w.state {
            state::NEW_FRAME => {
                if (*p).r_at == end {
                    return true;
                }
                let b = engine::rbyte(p, (*p).r_at);
                (*p).r_at += 1;
                w.decoded = (*p).r_at;
                w.byte = b;
                if b & 0x70 != 0 {
                    return fail(p, "Protocol Error: RSV bits set with no negotiated extension.");
                }
                w.opcode = b & 0x0F;
                if (0x2 < w.opcode && w.opcode < 0x8) || 0xA < w.opcode {
                    return fail(p, &format!("Protocol Error: reserved opcode 0x{:x}", w.opcode));
                }
                if 0x8 <= w.opcode && b & FIN == 0 {
                    return fail(p, "Protocol Error: fragmented control frame (FIN=0)");
                }
                w.state = state::PAYLOAD_LENGTH_BYTE;
            }
            state::PAYLOAD_LENGTH_BYTE => {
                if (*p).r_at == end {
                    return true;
                }
                let b = engine::rbyte(p, (*p).r_at);
                (*p).r_at += 1;
                w.decoded = (*p).r_at;
                if (b & MASK == 0) != w.client {
                    return fail(p, if w.client { "Protocol Error: Server frame is masked." } else { "Protocol Error: Client frame is not masked." });
                }
                if 0x8 <= w.opcode && 125 < (b & LEN) {
                    return fail(p, "Protocol Error: control frame payload > 125 bytes");
                }
                w.length_bytes = 0;
                w.frame_left = (b & LEN) as u64;
                if 125 < w.frame_left {
                    w.length_bytes = if w.frame_left == 126 { 2 } else { 8 };
                    w.frame_left = 0;
                }
                w.state = state::PAYLOAD_LENGTH_BYTES;
            }
            state::PAYLOAD_LENGTH_BYTES => {
                while 0 < w.length_bytes {
                    if (*p).r_at == end {
                        return true;
                    }
                    // RFC 6455 5.2: the 64-bit form can carry a length past what a frame here may
                    // be: 0x7F_FF_FF is the largest that survives one more byte
                    if 0x7F_FF_FF < w.frame_left {
                        return fail(p, "Protocol Error: payload length exceeds Integer.MAX_VALUE");
                    }
                    w.frame_left = (w.frame_left << 8) | engine::rbyte(p, (*p).r_at) as u64;
                    (*p).r_at += 1;
                    w.decoded = (*p).r_at;
                    w.length_bytes -= 1;
                }
                w.mask = 0;
                if w.client {
                    if !header_done(p) {
                        return false;
                    }
                    continue;
                }
                w.state = state::XOR0;
            }
            state::XOR0..=state::XOR3 => {
                loop {
                    if (*p).r_at == end {
                        return true;
                    }
                    w.mask |= (engine::rbyte(p, (*p).r_at) as u32) << ((w.state - state::XOR0) << 3);
                    (*p).r_at += 1;
                    w.decoded = (*p).r_at;
                    if w.state == state::XOR3 {
                        break;
                    }
                    w.state += 1;
                }
                w.mask_pos = 0;
                if !header_done(p) {
                    return false;
                }
            }
            state::DATA => {
                if (*p).r_at == end {
                    return true;
                }
                let pos = (*p).r_at;
                let span = (w.frame_left.min((end - pos) as u64)) as usize;
                if !w.client {
                    unmask(w, engine::rbytes(p, pos, pos + span));
                }
                w.decoded = pos + span;
                w.frame_left -= span as u64;
                if w.frame_left == 0 {
                    w.state = state::NEW_FRAME;
                }
                return true;
            }
            state::CONTROL => {
                if (*p).r_at == end {
                    return true;
                }
                let pos = (*p).r_at;
                let span = (w.frame_left.min((end - pos) as u64)) as usize;
                let buf = engine::rbytes(p, pos, pos + span);
                if !w.client {
                    unmask(w, buf);
                }
                let r = w.reply.as_mut().unwrap(); // made by header_done
                let at = r.len as usize;
                let n = span.min(125 - at);
                r.data[at..at + n].copy_from_slice(&buf[..n]); // the payload of a PING or CLOSE: echoed
                r.len += n as u8;
                (*p).r_at += span;
                w.decoded = (*p).r_at;
                w.frame_left -= span as u64;
                if 0 < w.frame_left {
                    return true;
                }
                w.state = state::NEW_FRAME;
                control_done(p);
                if !active(p) {
                    return false;
                }
            }
            state::DISCARD => {
                if (*p).r_at == end {
                    return true;
                }
                let span = (w.frame_left.min((end - (*p).r_at) as u64)) as usize;
                (*p).r_at += span;
                w.decoded = (*p).r_at;
                w.frame_left -= span as u64;
                if 0 < w.frame_left {
                    return true;
                }
                w.state = state::NEW_FRAME;
            }
            _ => return false, // HANDSHAKE: nothing is decoded before the upgrade
        }
    }
}

/// The frame header is complete: the payload state, and a frame with no payload handled at once.
/// False - the connection is closing.
unsafe fn header_done(p: *mut Slot) -> bool {
    let w = ws(p);
    match w.opcode {
        op::PING => {
            let r = w.reply.get_or_insert_with(|| Box::new(Control { op: 0, len: 0, data: [0; 125] }));
            r.op = op::PONG; // the PONG echoes the PING's payload
            r.len = 0;
            w.reply_ready = false;
        }
        op::CLOSE => {
            if w.sent_closing_frame {
                // the peer echoed our CLOSE: the closing handshake is done, the TCP one follows -
                // the peer's FIN closes
                fire(p, Event::WEBSOCKET_THIS_CLOSE_GRACEFUL);
                if !active(p) {
                    return false;
                }
                (*p).ext.ws_closing.store(false, Ordering::Relaxed); // Reset graceful-close state before starting another session.
                // the FIN goes from the runner, once our CLOSE is written: sent_closing_frame is set
                // when the CLOSE is put in the transmit buffer, and a FIN before the write would cut
                // it off
                ws(p).peer_closing = true;
                engine::wake_on_loop(p);
                return false;
            }
            w.peer_closing = true;
            let r = w.reply.get_or_insert_with(|| Box::new(Control { op: 0, len: 0, data: [0; 125] }));
            r.op = op::CLOSE; // the answer echoes the peer's status
            r.len = 0;
            w.reply_ready = false;
        }
        op::PONG => {
            w.state = if w.frame_left == 0 { state::NEW_FRAME } else { state::DISCARD };
            fire(p, Event::WEBSOCKET_PONG);
            return active(p);
        }
        _ => {
            // data frames: BINARY, TEXT, CONTINUATION
            if w.frame_left == 0 {
                w.state = state::NEW_FRAME;
                fire(p, Event::WEBSOCKET_EMPTY_FRAME);
                return active(p);
            }
            w.state = state::DATA;
            return true;
        }
    }
    if w.frame_left == 0 {
        w.state = state::NEW_FRAME;
        control_done(p);
        return active(p);
    }
    w.state = state::CONTROL;
    true
}

/// A PING or a CLOSE is complete: announced, and its answer goes out.
unsafe fn control_done(p: *mut Slot) {
    let ping = ws(p).opcode == op::PING;
    fire(p, if ping { Event::WEBSOCKET_PING } else { Event::WEBSOCKET_REMOTE_CLOSE_GRACEFUL });
    if !active(p) {
        return;
    }
    ws(p).reply_ready = true;
    engine::wake_on_loop(p);
}

/// Unmasks in place, continuing the key from `mask_pos`.
#[inline]
fn unmask(w: &mut Codec, buf: &mut [u8]) {
    w.mask_pos = xor_key(buf, w.mask, w.mask_pos);
}

/// XORs `buf` with the key `m`, its byte `pos & 3` first: the position after it. Eight bytes at a
/// time once the key is aligned.
#[inline]
fn xor_key(buf: &mut [u8], m: u32, mut pos: u32) -> u32 {
    let mut i = 0;
    let n = buf.len();
    while i < n && pos & 3 != 0 {
        buf[i] ^= (m >> ((pos & 3) << 3)) as u8;
        i += 1;
        pos += 1;
    }
    xor8(&mut buf[i..], m); // whole words: the position stays aligned
    i += (n - i) / 8 * 8;
    while i < n {
        buf[i] ^= (m >> ((pos & 3) << 3)) as u8;
        i += 1;
        pos += 1;
    }
    pos & 3
}

/// XORs the whole 8-byte words of `buf` with the key repeated - the first key byte lowest, as the
/// bytes lie.
#[inline]
fn xor8(buf: &mut [u8], m: u32) {
    let k = (m as u64) | ((m as u64) << 32);
    let k = u64::from_le(k);
    let words = buf.len() / 8;
    let ptr = buf.as_mut_ptr();
    for j in 0..words {
        // SAFETY: inside `buf`, unaligned access
        unsafe {
            let q = ptr.add(j * 8) as *mut u64;
            q.write_unaligned(q.read_unaligned() ^ k);
        }
    }
}

// transmitting

/// Fills the transmit buffer: the handshake first and on its own, then - after the upgrade - a
/// control frame and a data frame with what the source serializes behind the room left for their
/// headers.
pub(crate) unsafe fn fill(p: *mut Slot) -> bool {
    (*p).held = false;
    let w = ws(p);
    let (lo, hi) = ((*p).t_lo, (*p).t_hi);
    let buf = &mut (*p).tbuf.as_mut().unwrap()[lo..hi];
    if w.paged {
        // the answer to a request for a page, piece by piece from where the image lies: nothing else goes on this connection
        let Some(pages) = w.pages.as_deref() else { return false }; // out
        let n = buf.len().min(w.page_end - w.page_at);
        buf[..n].copy_from_slice(&pages.answer_bytes(w.page)[w.page_at..w.page_at + n]);
        w.page_at += n;
        if w.page_at == w.page_end {
            w.pages = None; // out: the image is let go
        }
        (*p).t_at = lo;
        (*p).t_end = lo + n;
        return true;
    }
    if w.client && !w.hs.is_empty() {
        // the upgrade request, whole, in the one buffer: a target too long for it fails the connect
        let n = w.hs.len();
        if buf.len() < n {
            let e = std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("the upgrade request of {n} bytes does not fit the buffer of {} bytes", buf.len()));
            if (*p).report.is_some() {
                engine::report(p, Err(e)); // the connect hears why (the handler too, then the teardown), as `refused` does
            } else {
                (*p).ext.failure(&e);
            }
            engine::disconnect(p, Event::THIS_CLOSE_ABRUPTLY);
            return false;
        }
        buf[..n].copy_from_slice(&w.hs);
        w.hs = Vec::new();
        (*p).t_at = lo;
        (*p).t_end = lo + n;
        return true;
    }
    if w.answer && w.state != state::HANDSHAKE {
        // the 101, written where it goes: the buffer holds it whole (MIN_BUFFER)
        let at = UPGRADE.len();
        buf[..at].copy_from_slice(UPGRADE);
        buf[at..at + 28].copy_from_slice(&w.accept);
        buf[at + 28..at + 32].copy_from_slice(b"\r\n\r\n");
        w.answer = false;
        (*p).t_at = lo;
        (*p).t_end = lo + at + 32;
        return true;
    }
    if w.state == state::HANDSHAKE {
        return false; // no frames before the upgrade
    }
    let mut ctl: Option<Control> = None;
    if (*p).ext.ws_urgent_set.load(Ordering::Acquire) {
        (*p).ext.ws_urgent_set.store(false, Ordering::Release);
        ctl = (*p).ext.ws_urgent.lock().take();
    }
    let mut from_reply = false;
    if ctl.is_none() && w.reply_ready {
        from_reply = true;
    }
    let key4 = if w.client { 4 } else { 0 };
    let masked = if w.client { MASK } else { 0 };
    let ctl_len = match (&ctl, from_reply) {
        (Some(c), _) => c.len as usize + 2 + key4,
        (None, true) => w.reply.as_ref().map_or(0, |r| r.len as usize) + 2 + key4,
        _ => 0,
    };
    // nothing after a CLOSE (RFC 6455 §5.5.1): a CLOSE goes alone, and once it is out no data frame
    // follows
    let close_now = match (&ctl, from_reply) {
        (Some(c), _) => c.is_close(),
        (None, true) => w.reply.as_ref().is_some_and(|r| r.is_close()),
        _ => false,
    };
    if w.sent_closing_frame || close_now {
        (*p).held = false; // drained as far as the runner goes: a closing handshake goes on
        if ctl_len == 0 || close_now && w.sent_closing_frame {
            // CLOSE once: the answer to a peer's CLOSE that crossed ours does not go
            if from_reply {
                w.reply_ready = false;
            }
            return false;
        }
        put_control(w, buf, 0, ctl.as_ref());
        (*p).t_at = lo;
        (*p).t_end = lo + ctl_len;
        return true;
    }
    let start = ctl_len + 10 + key4;
    // a small buffer with a long control frame: the control frame goes alone, the data in the next
    // buffer
    let n = if buf.len() <= start {
        -1
    } else {
        match (*p).source.as_mut() {
            Some(s) => s.read(&mut buf[start..]), // after the space left for the headers: nothing is moved
            None => -1,
        }
    };
    if !active(p) {
        return false;
    }
    (*p).held = n == 0;
    let w = ws(p);
    if 0 < n {
        let len = n as usize;
        let mut begin = start;
        if w.client {
            let key = w.next_key();
            if (*p).link.is_null() {
                mask(&mut buf[start - 4..start + len], key);
            } else {
                // goes with the rest of this buffer's chain, behind its seal of Noise
                buf[start - 4..start].copy_from_slice(&key.to_le_bytes());
                if key != 0 {
                    (engine::rec(p).op_mask)((*p).link, buf.as_mut_ptr().add(start), len, key);
                }
            }
            begin -= 4;
        }
        if len < 126 {
            begin -= 2;
            buf[begin] = FIN | op::BINARY;
            buf[begin + 1] = masked | len as u8;
        } else if len < 0x1_0000 {
            begin -= 4;
            buf[begin] = FIN | op::BINARY;
            buf[begin + 1] = masked | 126;
            buf[begin + 2] = (len >> 8) as u8;
            buf[begin + 3] = len as u8;
        } else {
            begin -= 10;
            buf[begin] = FIN | op::BINARY;
            buf[begin + 1] = masked | 127;
            buf[begin + 2..begin + 10].copy_from_slice(&(len as u64).to_be_bytes());
        }
        if 0 < ctl_len {
            begin -= ctl_len;
            put_control(w, buf, begin, ctl.as_ref());
        }
        (*p).t_at = lo + begin;
        (*p).t_end = lo + start + len;
        return true;
    }
    if ctl_len == 0 {
        return false;
    }
    put_control(w, buf, 0, ctl.as_ref());
    (*p).t_at = lo;
    (*p).t_end = lo + ctl_len;
    true
}

/// A control frame at `at`: as it is from a server, with a key and masked from a client. `None` -
/// the reply.
fn put_control(w: &mut Codec, buf: &mut [u8], at: usize, urgent: Option<&Control>) {
    let c = match urgent {
        Some(c) => c.clone(),
        None => {
            w.reply_ready = false;
            (**w.reply.as_ref().unwrap()).clone()
        }
    };
    if c.op == op::CLOSE {
        w.sent_closing_frame = true;
    }
    let len = c.len as usize;
    buf[at] = FIN | c.op;
    if w.client {
        buf[at + 1] = MASK | c.len;
        buf[at + 6..at + 6 + len].copy_from_slice(&c.data[..len]);
        let key = w.next_key();
        mask(&mut buf[at + 2..at + 6 + len], key);
    } else {
        buf[at + 1] = c.len;
        buf[at + 2..at + 2 + len].copy_from_slice(&c.data[..len]);
    }
}

/// Writes the key into the first four bytes of `frame` - first key byte lowest - and masks the rest
/// in place with it.
#[inline]
fn mask(frame: &mut [u8], m: u32) {
    frame[..4].copy_from_slice(&m.to_le_bytes());
    if m == 0 {
        return;
    }
    let body = &mut frame[4..];
    xor8(body, m);
    let n = body.len();
    let mut i = n / 8 * 8;
    while i < n {
        body[i] ^= (m >> ((i & 3) << 3)) as u8;
        i += 1;
    }
}

/// The source is empty: the closing handshake goes on.
pub(crate) unsafe fn on_drained(p: *mut Slot) {
    let w = ws(p);
    if w.paged {
        if w.pages.is_none() {
            // the answer to a request for a page is out: the FIN, and the wait for the peer's
            engine::shutdown_output(p);
            if !(*p).reading {
                engine::wait_for_data(p);
            }
        }
        return;
    }
    if w.peer_closing && w.sent_closing_frame {
        // the peer's CLOSE is answered and the answer is out: the TCP connection closes (RFC 6455
        // §7.1.1)
        w.peer_closing = false;
        return engine::shutdown_output(p);
    }
    // a CLOSE out already (ours, or the answer to the peer's) is the closing handshake under way:
    // no second one
    if engine::closing(p) && w.state != state::HANDSHAKE && !w.sent_closing_frame && !(*p).ext.ws_closing.swap(true, Ordering::AcqRel) {
        // the CLOSE asked for (close_graceful), or 1000 for a negative timeout
        let c = (*p).ext.ws_close.lock().take().unwrap_or_else(|| Control::close(1000, "Normal Closure"));
        *(*p).ext.ws_urgent.lock() = Some(c);
        (*p).ext.ws_urgent_set.store(true, Ordering::Release);
        engine::wake_on_loop(p);
    }
}

// the handshake's arithmetic

/// `base64(sha1(key + GUID))`: 28 characters.
fn accept_of(key: &[u8], out: &mut [u8; 28]) {
    let mut h = Sha1::new();
    h.update(key);
    h.update(GUID);
    base64(&h.finish(), out);
}

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn base64(src: &[u8], dst: &mut [u8]) {
    let mut o = 0;
    let mut chunks = src.chunks_exact(3);
    for c in &mut chunks {
        let b = (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32;
        dst[o] = B64[(b >> 18) as usize & 63];
        dst[o + 1] = B64[(b >> 12) as usize & 63];
        dst[o + 2] = B64[(b >> 6) as usize & 63];
        dst[o + 3] = B64[b as usize & 63];
        o += 4;
    }
    let r = chunks.remainder();
    match r.len() {
        1 => {
            let b = (r[0] as u32) << 16;
            dst[o] = B64[(b >> 18) as usize & 63];
            dst[o + 1] = B64[(b >> 12) as usize & 63];
            dst[o + 2] = b'=';
            dst[o + 3] = b'=';
        }
        2 => {
            let b = (r[0] as u32) << 16 | (r[1] as u32) << 8;
            dst[o] = B64[(b >> 18) as usize & 63];
            dst[o + 1] = B64[(b >> 12) as usize & 63];
            dst[o + 2] = B64[(b >> 6) as usize & 63];
            dst[o + 3] = b'=';
        }
        _ => {}
    }
}

/// SHA-1, for the handshake only.
struct Sha1 {
    h: [u32; 5],
    block: [u8; 64],
    fill: usize,
    total: u64,
}

impl Sha1 {
    fn new() -> Self {
        Sha1 { h: [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0], block: [0; 64], fill: 0, total: 0 }
    }

    fn update(&mut self, mut data: &[u8]) {
        self.total += data.len() as u64;
        while !data.is_empty() {
            let n = (64 - self.fill).min(data.len());
            self.block[self.fill..self.fill + n].copy_from_slice(&data[..n]);
            self.fill += n;
            data = &data[n..];
            if self.fill == 64 {
                let b = self.block;
                self.compress(&b);
                self.fill = 0;
            }
        }
    }

    fn finish(mut self) -> [u8; 20] {
        let bits = self.total * 8;
        self.update(&[0x80]);
        while self.fill != 56 {
            self.update(&[0]);
        }
        self.update(&bits.to_be_bytes());
        let mut out = [0u8; 20];
        for (i, v) in self.h.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
        }
        out
    }

    fn compress(&mut self, b: &[u8; 64]) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([b[i * 4], b[i * 4 + 1], b[i * 4 + 2], b[i * 4 + 3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut bb, mut c, mut d, mut e] = self.h;
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((bb & c) | (!bb & d), 0x5A827999),
                20..=39 => (bb ^ c ^ d, 0x6ED9EBA1),
                40..=59 => ((bb & c) | (bb & d) | (c & d), 0x8F1BBCDC),
                _ => (bb ^ c ^ d, 0xCA62C1D6),
            };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(wi);
            e = d;
            d = c;
            c = bb.rotate_left(30);
            bb = a;
            a = t;
        }
        self.h[0] = self.h[0].wrapping_add(a);
        self.h[1] = self.h[1].wrapping_add(bb);
        self.h[2] = self.h[2].wrapping_add(c);
        self.h[3] = self.h[3].wrapping_add(d);
        self.h[4] = self.h[4].wrapping_add(e);
    }
}

/// A WebSocket connection: the connection - its events, its timeouts - and what only a WebSocket
/// says: a PING, a CLOSE with a status. Its frames go ahead of the data.
#[derive(Clone)]
pub struct WebSocket {
    pub state: Arc<ExternalConnection>,
}

impl std::ops::Deref for WebSocket {
    type Target = Arc<ExternalConnection>;
    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl WebSocket {
    /// A PING frame; the payload at most 125 bytes (RFC 6455 §5.5).
    pub fn ping(&self, payload: Option<&[u8]>) -> Result<(), &'static str> {
        let p = payload.unwrap_or(&[]);
        if 125 < p.len() {
            return Err("PING payload exceeds 125 bytes (RFC 6455 §5.5)");
        }
        if self.state.ws_control(Control::ping(p)) { Ok(()) } else { Err("WebSocket connection torn down") }
    }

    /// Closes gracefully with a CLOSE frame of a status code and a reason - its first 123 bytes,
    /// cut at a character boundary (RFC 6455 §5.5.1): what is queued goes out first, then the CLOSE
    /// - after a CLOSE no data frame may follow, a CLOSE ahead of the data would lose it; the
    /// peer's answer closes the connection. Once: a CLOSE asked for already makes it a no-op.
    pub fn close_graceful(&self, code: u16, reason: &str) -> Result<(), &'static str> {
        if !self.state.is_open() {
            return Err("WebSocket connection torn down");
        }
        {
            let mut staged = self.state.ws_close.lock();
            if staged.is_some() || self.state.ws_closing.load(Ordering::Acquire) {
                return Ok(());
            }
            *staged = Some(Control::close(code, reason));
        }
        self.state.close_gracefully(); // the queue drains, then on_drained sends it
        Ok(())
    }

    /// Graceful close with 1000 ("Normal Closure").
    #[inline]
    pub fn close(&self) -> Result<(), &'static str> {
        self.close_graceful(1000, "AdHoc server closing")
    }
}

// The page of a browser application, at its WebSocket port

/// The files of a browser application, answered at its WebSocket port to a plain `GET` or `HEAD` ( a request that is no
/// upgrade, [`Builder::pages`](super::server::Builder::pages) ): the page and its connection share one port, the
/// application needs no web server. The whole HTTP of the port: static files and the upgrade, nothing else
/// ( Code/PAGES.md ).
///
/// Every answer is made in advance, by the build: [`Pages::image`] walks the folder once and lays each answer - status
/// line, headers and body - out in one block of bytes, the image. [`Pages::of`] takes the image up where it lies - a
/// file mapped read-only, or memory already there ( [`Pages::of_bytes`]: a partition of flash mapped ) - and keeps none
/// of its bytes in RAM, only the table to look a name up in. A request is read in the receive buffer where it lies and
/// answered by copies from the image by offset: nothing is allocated per request, no file is opened, nothing outside the
/// image can be named. Every answer closes its connection: a page loads a handful of files once, its lasting traffic is
/// the WebSocket.
///
/// Compression is the build's: `name.br` and `name.gz` beside `name` are its encoded copies, sent to a browser that
/// accepts them ( brotli first ) - the runtime compresses nothing, a build compresses once and best.
///
/// Caching: a name under an immutable prefix carries its content's hash ( a bundler's output ) and is kept for a year;
/// the others are asked again each time and answered 304 by their ETag while unchanged.
pub struct Pages {
    /// The pages by the hash of their names, open addressing, at most half full: the index of a page + 1, 0 - empty.
    table: Box<[u32]>,
    pages: Box<[Page]>,
    /// The bytes of the image: the answers, the names, the ETags - read where they lie.
    bytes: Image,
    /// What the answers take in the image: of every file, every copy and its 304 - head and body.
    answers: u64,
}

/// One file, as the image lays it out: offsets into the bytes of the image, nothing of them copied - 16 words.
#[derive(Clone, Copy, Default)]
struct Page {
    /// The FNV-1a of the name: most other names are passed over by it.
    hash: u32,
    /// The UTF-8 bytes of the name, `/` in front: `/static/js/a.js`.
    name: u32,
    name_end: u32,
    /// The ETag, 18 bytes, quotes included: what an `If-None-Match` is searched for.
    tag: u32,
    plain: Reply,
    br: Reply,
    gzip: Reply,
    /// The 304.
    unchanged: Reply,
}

/// One answer in the bytes of the image: `[at, end)` the whole of it, `[at, head)` its head alone ( `HEAD` ).
/// `at == end` - no such copy.
#[derive(Clone, Copy, Default)]
struct Reply {
    at: u32,
    head: u32,
    end: u32,
}

impl Reply {
    /// The page has this copy.
    #[inline]
    fn there(&self) -> bool {
        self.at != self.end
    }
}

/// Which bytes the answer of a connection is read from: an error shared by all files, or the image.
#[derive(Clone, Copy)]
enum Answer {
    Status(&'static [u8]),
    Image,
}

/// The bytes of an image where they lie: in a view of its file this owns, or in memory that was already there.
struct Image {
    at: *const u8,
    len: usize,
    /// The view of the file, unmapped with the pages; `None` - memory the program gave.
    _map: Option<map::Map>,
}

// SAFETY: the bytes are only read, never changed while the pages are in use, and live as long as the pages: theirs, or
// `'static`.
unsafe impl Send for Image {}
unsafe impl Sync for Image {}

impl Image {
    #[inline]
    fn bytes(&self) -> &[u8] {
        // SAFETY: `len` bytes from `at`, checked against the image when it was taken up
        unsafe { std::slice::from_raw_parts(self.at, self.len) }
    }
}

/// What a request for a page told so far, kept per connection while its lines arrive: no copy of any of it.
#[derive(Clone, Copy)]
struct Request {
    /// Its first line is read.
    line: bool,
    /// `HEAD`: the answer goes to the end of its head.
    head: bool,
    /// Its `If-None-Match` holds the ETag of the file.
    unchanged: bool,
    /// What its `Accept-Encoding` lines accept: [`BR`], [`GZIP`].
    encodings: u8,
    /// The file it names: its index + 1; 0 - none, `status` says why.
    found: u32,
    status: &'static [u8],
}

impl Request {
    const NONE: Request = Request { line: false, head: false, unchanged: false, encodings: 0, found: 0, status: NOT_FOUND };
}

/// The encodings a request accepts.
const GZIP: u8 = 1;
const BR: u8 = 2;

/// The errors, shared by all files: made by the compiler.
const BAD: &[u8] = b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const NOT_FOUND: &[u8] = b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
const NOT_ALLOWED: &[u8] = b"HTTP/1.1 405 Method Not Allowed\r\nAllow: GET, HEAD\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

/// The file a name that ends with `/` names in it.
const INDEX: &[u8] = b"index.html";

/// FNV-1a, 32 bits: the hash of the names.
const FNV: u32 = 0x811C_9DC5;
const PRIME: u32 = 0x0100_0193;

/// The image of pages ( [`Pages::image`] ): words of 32 bits, little-endian whatever the machine - `AdPg`, the version,
/// the files, the slots of the table, what the answers take, the length of the bytes; then [`WORDS`] words of each page,
/// the table, the bytes ( Code/PAGES.md ).
const MAGIC: u32 = 0x6750_6441; // "AdPg"
const VERSION: u32 = 1;
const HEAD: usize = 6;
const WORDS: usize = 16;

impl Pages {
    /// The image of the files under `folder`, each named by its path from there ( `/index.html`, `/static/js/a.js` ):
    /// every answer made now and laid out in one block of bytes, to be written to a file or into the partition a
    /// controller maps, and taken up by [`of`](Self::of) / [`of_bytes`](Self::of_bytes) of any runtime. The build's: the
    /// only time a folder is read, and only inside it - a link, a junction, a part starting with `.` are skipped
    /// ( [`walk`] ). `name.br` and `name.gz` are the encoded copies of `name`; without `name` they are the only copies of
    /// the page `name`, sent encoded to any browser.
    ///
    /// `immutable` - the prefixes of the names that carry their content's hash, such as `"/static/"`: kept by the browser
    /// for a year.
    pub fn image(folder: impl AsRef<std::path::Path>, immutable: &[&str]) -> std::io::Result<Vec<u8>> {
        let top = std::fs::canonicalize(folder)?; // the top: the links in the path to it resolved, once
        let mut files = std::collections::BTreeMap::new();
        walk(&top, &top, &mut String::new(), &mut files)?;
        // the pages, in the order of the bytes of their names: every file but an encoded copy, and the name of an encoded copy
        // whose file is not there - a page kept only encoded
        let mut names = std::collections::BTreeSet::new();
        for name in files.keys() {
            if name.ends_with(".br") || name.ends_with(".gz") {
                let plain = &name[..name.len() - 3];
                if 1 < plain.len() && !plain.ends_with('/') {
                    names.insert(plain); // an answer of its file, or the only copies of a page
                    continue;
                }
            }
            names.insert(name.as_str());
        }
        let too_big = || std::io::Error::new(std::io::ErrorKind::InvalidInput, "the pages do not fit an image: its numbers are of 32 bits");
        if u32::MAX as usize <= names.len() {
            return Err(too_big());
        }
        let slots = 16.max((names.len() * 2 + 1).next_power_of_two());
        let base = (HEAD + names.len() * WORDS + slots) * 4; // the words, written once the bytes behind them are laid out
        let mut image = vec![0u8; base];
        let at = |image: &Vec<u8>| (image.len() - base) as u32;
        let mut pages = Vec::with_capacity(names.len());
        let mut answers = 0u64;
        for name in names {
            let plain = files.get(name);
            let br = files.get(&format!("{name}.br"));
            let gzip = files.get(&format!("{name}.gz"));
            // the ETag of the plain content; of the gzip copy for a page kept only encoded ( the br one without it )
            let tag = etag(plain.or(gzip).or(br).map_or(&[][..], |b| b.as_slice()));
            let tag_text = std::str::from_utf8(&tag).unwrap_or_default();
            let kept = immutable.iter().any(|prefix| name.starts_with(prefix));
            let cache = format!("Cache-Control: {}\r\nETag: {tag_text}\r\n", if kept { "public, max-age=31536000, immutable" } else { "no-cache" });
            let vary = if br.is_none() && gzip.is_none() { "" } else { "Vary: Accept-Encoding\r\n" };
            let common = format!("HTTP/1.1 200 OK\r\nContent-Type: {}\r\n{cache}{vary}X-Content-Type-Options: nosniff\r\nConnection: close\r\n", type_of(name));
            let mut page = Page::default();
            for (reply, encoding, body) in [(&mut page.plain, "", plain), (&mut page.br, "Content-Encoding: br\r\n", br), (&mut page.gzip, "Content-Encoding: gzip\r\n", gzip)] {
                if let Some(body) = body {
                    reply.at = at(&image);
                    image.extend_from_slice(format!("{common}{encoding}Content-Length: {}\r\n\r\n", body.len()).as_bytes());
                    reply.head = at(&image);
                    image.extend_from_slice(body);
                    reply.end = at(&image);
                }
            }
            page.unchanged.at = at(&image);
            image.extend_from_slice(format!("HTTP/1.1 304 Not Modified\r\n{cache}Connection: close\r\n\r\n").as_bytes());
            page.unchanged.head = at(&image);
            page.unchanged.end = page.unchanged.head;
            page.name = at(&image);
            image.extend_from_slice(name.as_bytes());
            page.name_end = at(&image);
            page.tag = at(&image);
            image.extend_from_slice(&tag);
            page.hash = name.bytes().fold(FNV, |h, b| (h ^ b as u32).wrapping_mul(PRIME));
            for reply in [page.plain, page.br, page.gzip, page.unchanged] {
                answers += (reply.end - reply.at) as u64;
            }
            pages.push(page);
        }
        let length = image.len() - base;
        if u32::MAX as usize <= length {
            return Err(too_big());
        }
        let mut table = vec![0u32; slots];
        let mask = slots - 1;
        for (i, page) in pages.iter().enumerate() {
            let mut at = page.hash as usize & mask;
            while table[at] != 0 {
                at = (at + 1) & mask;
            }
            table[at] = i as u32 + 1;
        }
        let mut words = Vec::with_capacity(base / 4);
        words.extend_from_slice(&[MAGIC, VERSION, pages.len() as u32, slots as u32, answers as u32, length as u32]);
        for page in &pages {
            words.extend_from_slice(&page.words());
        }
        words.extend_from_slice(&table);
        for (to, word) in image[..base].chunks_exact_mut(4).zip(&words) {
            to.copy_from_slice(&word.to_le_bytes());
        }
        Ok(image)
    }

    /// The pages of the image in the file `image` ( [`image`](Self::image) ), taken up without a copy: the file is mapped
    /// read-only ( `mmap`, `MapViewOfFile` ) and the answers are read from the view - the system pages them in from the
    /// disk as they are read; only the table to look a name up in is made in RAM. The view is the pages' own, unmapped
    /// with them. The file must not change while they are in use.
    pub fn of(image: impl AsRef<std::path::Path>) -> std::io::Result<Pages> {
        let map = map::Map::of(image.as_ref())?;
        // SAFETY: the view is the pages' own from here: it lives as long as they do
        let bytes = unsafe { std::slice::from_raw_parts(map.at, map.len) };
        Pages::take(bytes, Some(map))
    }

    /// The pages of an image that is already in memory, read where it lies: a partition of flash mapped by the controller
    /// ( `esp_partition_mmap` on an ESP32 ), a constant of the program. Whatever follows the image is not read, so the
    /// bytes may be the whole partition it was written into.
    pub fn of_bytes(image: &'static [u8]) -> std::io::Result<Pages> {
        Pages::take(image, None)
    }

    /// The pages of `image`: every number of it checked against its length - a broken or foreign block is an error, never a
    /// read outside it nor a lookup that never ends.
    fn take(image: &[u8], map: Option<map::Map>) -> std::io::Result<Pages> {
        let broken = || std::io::Error::new(std::io::ErrorKind::InvalidData, "not an image of pages");
        let word = |i: usize| u32::from_le_bytes([image[i * 4], image[i * 4 + 1], image[i * 4 + 2], image[i * 4 + 3]]);
        if image.len() < HEAD * 4 || word(0) != MAGIC || word(1) != VERSION {
            return Err(broken());
        }
        let (files, slots, length) = (word(2) as u64, word(3) as u64, word(5));
        let words = HEAD as u64 + files * WORDS as u64 + slots;
        if slots < 16 || !slots.is_power_of_two() || slots <= files || (image.len() as u64) < words * 4 + length as u64 {
            return Err(broken()); // a table with no empty slot would never end a lookup
        }
        let (files, slots, words) = (files as usize, slots as usize, words as usize);
        // an answer: inside the bytes and in order; none at all ( at == end ) for a copy the page has not
        let fits = |r: Reply| r.at <= r.head && r.head <= r.end && r.end <= length;
        let mut pages = Vec::with_capacity(files);
        for index in 0..files {
            let from = HEAD + index * WORDS;
            let page = Page::of(std::array::from_fn(|i| word(from + i)));
            if !(page.name <= page.name_end
                && page.name_end <= length
                && page.tag as u64 + 18 <= length as u64
                && fits(page.plain)
                && fits(page.br)
                && fits(page.gzip)
                && fits(page.unchanged)
                && page.unchanged.there()
                && (page.plain.there() || page.br.there() || page.gzip.there()))
            {
                return Err(broken());
            }
            pages.push(page);
        }
        let from = HEAD + files * WORDS;
        let table: Box<[u32]> = (0..slots).map(|at| word(from + at)).collect();
        if table.iter().any(|&slot| files < slot as usize) || !table.contains(&0) {
            return Err(broken());
        }
        let bytes = Image { at: image[words * 4..].as_ptr(), len: length as usize, _map: map }; // what follows is not read
        Ok(Pages { table, pages: pages.into_boxed_slice(), bytes, answers: word(4) as u64 })
    }

    /// How many files it holds.
    pub fn files(&self) -> usize {
        self.pages.len()
    }

    /// The bytes its answers take in the image: of every file, every copy and its 304 - head and body.
    pub fn bytes(&self) -> u64 {
        self.answers
    }

    /// Complete lines of a request, the last one may have no line end: the first of them, then the two headers the
    /// answer depends on. Read in place.
    fn read(&self, r: &mut Request, lines: &[u8]) {
        for line in lines.split(|&b| b == b'\n') {
            let line = line.strip_suffix(b"\r").unwrap_or(line);
            if line.is_empty() {
                continue;
            }
            if !r.line {
                self.request_line(r, line);
            } else {
                self.header(r, line);
            }
        }
    }

    /// The request line: `GET` or `HEAD` and the name of a file.
    fn request_line(&self, r: &mut Request, line: &[u8]) {
        r.line = true;
        let path = if 4 <= line.len() && is(&line[..4], b"get ") {
            4
        } else if 5 <= line.len() && is(&line[..5], b"head ") {
            r.head = true;
            5
        } else {
            r.status = NOT_ALLOWED;
            return;
        };
        let target = &line[path..];
        let target = &target[..target.iter().position(|&b| b == b' ' || b == b'?' || b == b'#').unwrap_or(target.len())]; // no query, no fragment
        if target.first() != Some(&b'/') {
            r.status = BAD; // empty, or the absolute form: not served
            return;
        }
        match self.find(target, target[target.len() - 1] == b'/') {
            Some(i) => r.found = i + 1,
            None => r.status = NOT_FOUND,
        }
    }

    /// A header line: `Accept-Encoding` and `If-None-Match`, the others are skipped.
    fn header(&self, r: &mut Request, line: &[u8]) {
        let colon = line.iter().position(|&b| b == b':').unwrap_or(line.len());
        let name = trim_end(&line[..colon]);
        let value = line.get(colon + 1..).unwrap_or(&[]);
        if is(name, b"accept-encoding") {
            r.encodings |= accepted(value);
        } else if 0 < r.found && is(name, b"if-none-match") {
            let tag = self.pages[r.found as usize - 1].tag as usize;
            r.unchanged |= holds(value, &self.bytes.bytes()[tag..tag + 18]);
        }
    }

    /// The answer to the request, complete: the bytes it is read from, where it starts and where it ends. An error found
    /// on its first line; 304; the br copy, the gzip one or the plain one - a page kept only encoded goes encoded all the
    /// same, gzip first; `HEAD` - the same, to the end of its head.
    fn answer(&self, r: &Request) -> (Answer, usize, usize) {
        if r.found == 0 {
            return (Answer::Status(r.status), 0, r.status.len());
        }
        let p = &self.pages[r.found as usize - 1];
        let reply = if r.unchanged {
            p.unchanged
        } else if r.encodings & BR != 0 && p.br.there() {
            p.br
        } else if r.encodings & GZIP != 0 && p.gzip.there() {
            p.gzip
        } else if p.plain.there() {
            p.plain
        } else if p.gzip.there() {
            p.gzip // kept only encoded: sent so anyway
        } else {
            p.br
        };
        (Answer::Image, reply.at as usize, if r.head { reply.head } else { reply.end } as usize)
    }

    /// The bytes an answer is read from.
    #[inline]
    fn answer_bytes(&self, a: Answer) -> &[u8] {
        match a {
            Answer::Status(s) => s,
            Answer::Image => self.bytes.bytes(),
        }
    }

    /// The page the target names: its bytes, `%XX` decoded as they are read, then `index.html` when `index` ( the
    /// target ends with `/` ). `None` - no such file, or a broken `%XX`. Reads in place.
    fn find(&self, target: &[u8], index: bool) -> Option<u32> {
        let mut h = FNV;
        let mut i = 0;
        while i < target.len() {
            let mut b = target[i];
            if b == b'%' {
                if target.len() <= i + 2 {
                    return None;
                }
                b = hex(target[i + 1], target[i + 2])?;
                i += 2;
            }
            h = (h ^ b as u32).wrapping_mul(PRIME);
            i += 1;
        }
        if index {
            for &b in INDEX {
                h = (h ^ b as u32).wrapping_mul(PRIME);
            }
        }
        let mask = self.table.len() - 1;
        let mut at = h as usize & mask;
        loop {
            let page = self.table[at];
            if page == 0 {
                return None;
            }
            let p = &self.pages[page as usize - 1];
            if p.hash == h && named(&self.bytes.bytes()[p.name as usize..p.name_end as usize], target, index) {
                return Some(page - 1);
            }
            at = (at + 1) & mask;
        }
    }
}

impl std::fmt::Debug for Pages {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Pages {{ files: {}, bytes: {} }}", self.files(), self.answers)
    }
}

impl Page {
    /// A page from its [`WORDS`] words in the image.
    fn of(w: [u32; WORDS]) -> Page {
        let reply = |at: usize| Reply { at: w[at], head: w[at + 1], end: w[at + 2] };
        Page { hash: w[0], name: w[1], name_end: w[2], tag: w[3], plain: reply(4), br: reply(7), gzip: reply(10), unchanged: reply(13) }
    }

    /// Its [`WORDS`] words in the image: the hash of the name, the name ( from, to ), the ETag, the answers plain, br, gzip
    /// and 304 ( from, end of the head, end each ).
    fn words(&self) -> [u32; WORDS] {
        let (p, b, g, u) = (self.plain, self.br, self.gzip, self.unchanged);
        [self.hash, self.name, self.name_end, self.tag, p.at, p.head, p.end, b.at, b.head, b.end, g.at, g.head, g.end, u.at, u.head, u.end]
    }
}

/// The ETag of a content: the first 8 bytes of its SHA-1 as 16 lower-case hex digits, in double quotes.
fn etag(body: &[u8]) -> [u8; 18] {
    let mut sha = Sha1::new();
    sha.update(body);
    let digest = sha.finish();
    let mut tag = [b'"'; 18];
    for (i, &b) in digest[..8].iter().enumerate() {
        tag[1 + i * 2] = HEX[(b >> 4) as usize];
        tag[2 + i * 2] = HEX[(b & 15) as usize];
    }
    tag
}

const HEX: &[u8; 16] = b"0123456789abcdef";

/// The regular files under `dir`, by their names from the top ( `name` - the one of `dir` ). One level at a time, each
/// entry looked at without following links: a link, a junction, any reparse point or other special entry ( a device, a
/// pipe ) is skipped whatever it points to, so is a part starting with `.` ( `.git`, `.env` ) with all under it, and - the
/// last guard - an entry whose real path is not under the top.
fn walk(top: &std::path::Path, dir: &std::path::Path, name: &mut String, files: &mut std::collections::BTreeMap<String, Vec<u8>>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let part = entry.file_name();
        let part = part.to_string_lossy();
        if part.starts_with('.') {
            continue;
        }
        let meta = entry.metadata()?; // of the entry itself: a link is not followed
        if meta.file_type().is_symlink() || reparse(&meta) || !(meta.is_dir() || meta.is_file()) {
            continue;
        }
        let path = entry.path();
        if !std::fs::canonicalize(&path).is_ok_and(|real| real.starts_with(top)) {
            continue;
        }
        let at = name.len();
        name.push('/');
        name.push_str(&part);
        if meta.is_dir() {
            walk(top, &path, name, files)?;
        } else if let Some(bytes) = read_regular(&path)? {
            files.insert(name.clone(), bytes);
        }
        name.truncate(at);
    }
    Ok(())
}

/// A regular file, read whole, opened without following a link ( `O_NOFOLLOW`; on Windows the reparse point itself )
/// and checked by its opened handle: `None` - it is no regular file ( any more ).
fn read_regular(path: &std::path::Path) -> std::io::Result<Option<Vec<u8>>> {
    use std::io::Read;
    let mut open = std::fs::OpenOptions::new();
    open.read(true);
    #[cfg(all(unix, not(target_os = "espidf")))] // the file system of ESP-IDF has no links
    {
        use std::os::unix::fs::OpenOptionsExt;
        open.custom_flags(libc::O_NOFOLLOW);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        open.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT: the link itself, not where it points
    }
    let mut file = match open.open(path) {
        Ok(f) => f,
        #[cfg(unix)]
        Err(e) if e.raw_os_error() == Some(libc::ELOOP) => return Ok(None), // a link put in its place
        Err(e) => return Err(e),
    };
    let meta = file.metadata()?;
    if !meta.is_file() || reparse(&meta) {
        return Ok(None);
    }
    let mut bytes = Vec::with_capacity(meta.len() as usize);
    file.read_to_end(&mut bytes)?;
    Ok(Some(bytes))
}

/// A reparse point of Windows: a link, a junction, a mount point, a placeholder - not followed, whatever it is.
#[cfg(windows)]
fn reparse(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & 0x400 != 0 // FILE_ATTRIBUTE_REPARSE_POINT
}

/// No reparse points but links, which the file type tells.
#[cfg(not(windows))]
fn reparse(_: &std::fs::Metadata) -> bool {
    false
}

/// The view of an image file, mapped read-only: the system pages it in from the disk as it is read and drops it when it
/// likes - the heap holds none of it.
mod map {
    pub(super) struct Map {
        pub(super) at: *const u8,
        pub(super) len: usize,
    }

    impl Map {
        /// The whole of the file at `path`, mapped read-only. A file shorter than the head of an image is no image: not
        /// mapped.
        pub(super) fn of(path: &std::path::Path) -> std::io::Result<Map> {
            let file = std::fs::File::open(path)?;
            let len = file.metadata()?.len();
            if len < (super::HEAD * 4) as u64 {
                return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "not an image of pages"));
            }
            let len = usize::try_from(len).map_err(|_| std::io::Error::new(std::io::ErrorKind::InvalidData, "the image does not fit the address space"))?;
            // SAFETY: a view of `len` bytes of an open file, unmapped by `drop` only; the file may be closed after
            let at = unsafe { os::map(&file, len)? };
            Ok(Map { at, len })
        }
    }

    impl Drop for Map {
        fn drop(&mut self) {
            // SAFETY: the view of this `Map`, not read after it
            unsafe { os::unmap(self.at, self.len) };
        }
    }

    #[cfg(windows)]
    mod os {
        use std::ffi::c_void;
        use std::os::windows::io::AsRawHandle;

        #[link(name = "kernel32")]
        extern "system" {
            fn CreateFileMappingW(file: *mut c_void, attributes: *const c_void, protect: u32, high: u32, low: u32, name: *const u16) -> *mut c_void;
            fn MapViewOfFile(mapping: *mut c_void, access: u32, high: u32, low: u32, bytes: usize) -> *mut c_void;
            fn UnmapViewOfFile(at: *const c_void) -> i32;
            fn CloseHandle(handle: *mut c_void) -> i32;
        }

        const PAGE_READONLY: u32 = 0x02;
        const FILE_MAP_READ: u32 = 0x04;

        /// The view of the first `len` bytes of `file`, read-only.
        pub(super) unsafe fn map(file: &std::fs::File, len: usize) -> std::io::Result<*const u8> {
            let section = CreateFileMappingW(file.as_raw_handle(), core::ptr::null(), PAGE_READONLY, 0, 0, core::ptr::null());
            if section.is_null() {
                return Err(std::io::Error::last_os_error());
            }
            let p = MapViewOfFile(section, FILE_MAP_READ, 0, 0, len);
            let e = std::io::Error::last_os_error();
            CloseHandle(section); // the view keeps it
            if p.is_null() {
                return Err(e);
            }
            Ok(p as *const u8)
        }

        pub(super) unsafe fn unmap(at: *const u8, _len: usize) {
            UnmapViewOfFile(at as *const c_void);
        }
    }

    #[cfg(all(unix, not(target_os = "espidf")))]
    mod os {
        use std::os::unix::io::AsRawFd;

        /// The view of the first `len` bytes of `file`, read-only.
        pub(super) unsafe fn map(file: &std::fs::File, len: usize) -> std::io::Result<*const u8> {
            let p = libc::mmap(core::ptr::null_mut(), len, libc::PROT_READ, libc::MAP_PRIVATE, file.as_raw_fd(), 0);
            if p == libc::MAP_FAILED {
                return Err(std::io::Error::last_os_error());
            }
            Ok(p as *const u8)
        }

        pub(super) unsafe fn unmap(at: *const u8, len: usize) {
            libc::munmap(at as *mut libc::c_void, len);
        }
    }

    // ESP-IDF maps no file, nor does a platform of neither kind: there the image is memory given to `Pages::of_bytes` - a
    // partition of flash mapped by `esp_partition_mmap`.
    #[cfg(not(any(windows, all(unix, not(target_os = "espidf")))))]
    mod os {
        pub(super) unsafe fn map(_: &std::fs::File, _: usize) -> std::io::Result<*const u8> {
            Err(std::io::Error::new(std::io::ErrorKind::Unsupported, "no file is mapped here: give the image as memory ( Pages::of_bytes )"))
        }

        pub(super) unsafe fn unmap(_: *const u8, _: usize) {}
    }
}

/// The media type by the name's extension: the part after its last `.`, if that `.` is after the last `/`.
fn type_of(name: &str) -> &'static str {
    let ext = match (name.rfind('.'), name.rfind('/')) {
        (Some(dot), slash) if slash.is_none_or(|s| s < dot) => name[dot + 1..].to_ascii_lowercase(),
        _ => String::new(),
    };
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" | "map" => "application/json",
        "webmanifest" => "application/manifest+json",
        "wasm" => "application/wasm",
        "txt" => "text/plain; charset=utf-8",
        "xml" => "application/xml",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "avif" => "image/avif",
        "ico" => "image/x-icon",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ogg" => "audio/ogg",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "mp4" => "video/mp4",
        "webm" => "video/webm",
        "pdf" => "application/pdf",
        _ => "application/octet-stream",
    }
}

/// The name is the target decoded ( and `index.html` ): `%XX` checked by [`Pages::find`] already.
fn named(name: &[u8], target: &[u8], index: bool) -> bool {
    let mut n = 0;
    let mut i = 0;
    while i < target.len() {
        let mut b = target[i];
        if b == b'%' {
            b = hex(target[i + 1], target[i + 2]).unwrap_or(0);
            i += 2;
        }
        if name.len() <= n || name[n] != b {
            return false;
        }
        n += 1;
        i += 1;
    }
    if index {
        if !name[n..].starts_with(INDEX) {
            return false;
        }
        n += INDEX.len();
    }
    n == name.len()
}

/// Two hex digits, any case.
#[inline]
fn hex(high: u8, low: u8) -> Option<u8> {
    let digit = |c: u8| match c {
        b'0'..=b'9' => Some(c - b'0'),
        b'a'..=b'f' => Some(c - b'a' + 10),
        b'A'..=b'F' => Some(c - b'A' + 10),
        _ => None,
    };
    Some(digit(high)? << 4 | digit(low)?)
}

/// The encodings an `Accept-Encoding` value accepts: [`BR`], [`GZIP`]. A coding named with `q=0` is refused; other
/// weights are not compared - brotli is smaller whenever both are there. Reads in place.
fn accepted(value: &[u8]) -> u8 {
    let mut accepted = 0;
    for coding in value.split(|&b| b == b',') {
        let semicolon = coding.iter().position(|&b| b == b';').unwrap_or(coding.len());
        let name = trim_end(trim_start(&coding[..semicolon]));
        if weighed_zero(&coding[semicolon..]) {
            continue;
        }
        if is(name, b"br") {
            accepted |= BR;
        } else if is(name, b"gzip") {
            accepted |= GZIP;
        } else if name == b"*" {
            accepted |= BR | GZIP;
        }
    }
    accepted
}

/// The parameters of a coding, each after its `;`, say `q=0` ( `q=0.0`, `q=0.000` ).
fn weighed_zero(params: &[u8]) -> bool {
    for param in params.split(|&b| b == b';').skip(1) {
        let param = trim_start(param);
        if 2 < param.len() && param[0] | 0x20 == b'q' && param[1] == b'=' {
            return param[2..].iter().take_while(|&&c| !space(c)).all(|&c| c == b'0' || c == b'.');
        }
    }
    false
}

#[inline]
fn space(b: u8) -> bool {
    b == b' ' || b == b'\t'
}

fn trim_start(mut s: &[u8]) -> &[u8] {
    while let [first, rest @ ..] = s {
        if !space(*first) {
            break;
        }
        s = rest;
    }
    s
}

fn trim_end(mut s: &[u8]) -> &[u8] {
    while let [rest @ .., last] = s {
        if !space(*last) {
            break;
        }
        s = rest;
    }
    s
}

/// The bytes are `word` ( lower-case letters and `-` ), whatever their case.
#[inline]
fn is(bytes: &[u8], word: &[u8]) -> bool {
    bytes.len() == word.len() && bytes.iter().zip(word).all(|(&b, &w)| b | 0x20 == w)
}

/// The value holds `tag`, anywhere: `W/"…"` and lists included.
fn holds(value: &[u8], tag: &[u8]) -> bool {
    value.windows(tag.len()).any(|w| w == tag)
}

// What the engine and the server know of a WebSocket: its frames

/// What the codec of a slot does for its loop ( [`Frames`] ).
static OPS: FrameOps = FrameOps {
    receive,
    fill,
    on_drained,
    drop: drop_codec,
    is_client: |c| unsafe { c.cast::<Codec>().as_ref() }.is_client(),
    chain_state: |c| unsafe { c.cast::<Codec>().as_ref() }.chain_state(),
    chain_view: |c| unsafe { c.cast::<Codec>().as_ref() }.chain_view(),
    chain_decoded: |c, chain_state, left, mask, mask_pos, end| unsafe { c.cast::<Codec>().as_mut() }.chain_decoded(chain_state, left, mask, mask_pos, end),
};

unsafe fn drop_codec(c: std::ptr::NonNull<()>) {
    drop(Box::from_raw(c.cast::<Codec>().as_ptr()));
}

/// The frames of a slot with `ws` as their codec.
fn frames(ws: Box<Codec>) -> Frames {
    Frames { codec: std::ptr::NonNull::from(Box::leak(ws)).cast(), ops: &OPS }
}

/// The frames of a WebSocket client's connect ( [`Upgrade`](super::client::Upgrade) ).
pub(crate) fn client_frames(u: &super::client::Upgrade) -> Frames {
    Codec::client(&u.header, &u.target, u.masking)
}

/// The frames of a WebSocket server's connections.
static FRAMING: super::Framing = super::Framing { fits, make: |host| Codec::server(host.pages.clone(), false) };

/// The same, at a port of WebSocket and plain TCP at once ( `server::Builder::http` ).
static SHARED: super::Framing = super::Framing { fits, make: |host| Codec::server(host.pages.clone(), true) };

impl super::server::Builder {
    /// The connections speak RFC 6455: each one a [`super::web_socket::WebSocket`].
    pub fn web_socket(mut self) -> Self {
        self.ws = Some(&FRAMING);
        self
    }

    /// A port of WebSocket and plain TCP at once, multiplexed ( `on_connect( mux::factory( … ) )` ), its multiplexer listing HTTP
    /// ( `Multiplex<( …, HTTP )>` of the description: no connection of it has the byte `G` ). A socket that opens with `G` is a
    /// request of HTTP - a page ( [`pages`](Self::pages) ) or the upgrade of a WebSocket, the byte of its connection then in the
    /// frames -, any other is plain TCP, its first byte naming its connection. Decided by that one byte: nothing waits, nothing is
    /// copied. In place of [`web_socket`](Self::web_socket).
    pub fn http(mut self) -> Self {
        self.ws = Some(&SHARED);
        self
    }

    /// The page of the browser application, at its WebSocket port ( [`web_socket`](Self::web_socket) ): a request that
    /// is no upgrade - a plain `GET` or `HEAD` - gets a file of `pages` and no ban follows; one port serves the page and
    /// its connection. Not set: such a request is a peer that does not speak the protocol of the port
    /// ( `BanReason::NotWebSocket` ). [`Server::set_pages`](super::server::Server::set_pages) changes it later.
    pub fn pages(self, pages: impl Into<Arc<Pages>>) -> Self {
        self.pages.store(Some(pages.into()));
        self
    }
}

impl super::server::Server {
    /// The live WebSocket connection `id`: its PING, its CLOSE.
    pub fn web_socket(&self, id: super::external_connection::ConnId) -> Option<WebSocket> {
        self.pool.get_connection(id.0).map(|state| WebSocket { state: state.clone() })
    }

    /// The files its WebSocket port answers a request that is no upgrade with, from the next request on: a new image may
    /// be taken up while the port listens. `None` - no page: such a request is a peer that does not speak the protocol.
    pub fn set_pages(&self, pages: Option<Arc<Pages>>) {
        self.host.pages.store(pages);
    }

    /// The files its WebSocket port answers a request that is no upgrade with ( [`set_pages`](Self::set_pages) ).
    pub fn pages(&self) -> Option<Arc<Pages>> {
        self.host.pages.load_full()
    }
}

impl ExternalConnection {
    /// A WebSocket control frame from the application: ahead of the data. False - not a WebSocket,
    /// or closed.
    pub(crate) fn ws_control(&self, c: Control) -> bool {
        if !self.is_open.load(Ordering::Acquire) {
            return false;
        }
        if c.is_close() && self.ws_closing.swap(true, Ordering::AcqRel) {
            return true; // closing already
        }
        {
            let mut u = self.ws_urgent.lock();
            if !c.is_close() && u.as_ref().is_some_and(|staged| staged.is_close()) {
                return true; // a CLOSE staged and not out yet goes: the PING yields to it
            }
            *u = Some(c);
        }
        self.ws_urgent_set.store(true, Ordering::Release);
        self.wake_transmit();
        true
    }
}

// The datagrams of the direct way: a second data channel of the same WebRTC meeting, unordered, with no retransmission ( see
// host/src/lossy.rs, which has the whole description of the format and of the reasons ). On it go only what a newer one replaces: the
// absolute position of the pointer of this page, the microphone, and from the machine the position of its pointer and its sound.
// Everything else stays on the stream of the session.
//
// The datagram: `kind` ( 1 byte ), `seq` ( 4 bytes, big endian ), the fields of the kind:
//
//   1 Hello    page to machine   `version`
//   2 Ready    machine to page   `version`
//   3 Pointer  page to machine   `x` u16, `y` u16, `screen` u8
//   4 Cursor   machine to page   `flags` u8 ( bit 0: shown ), `x` u16, `y` u16, `screen` u8
//   5 Audio    both ways         one Opus packet of 20 ms, 1 to 1276 bytes
//
// This file is the format and the logic, with no browser in it: the time and the way to the channel are given to it, so the tests run
// it as it is. The worker of the session ( worker/lossy.ts ) joins it with the port of the channel.

export const CHANNEL = 1;
export const VERSION = 1;
export const MAX_DATAGRAM = 1400;
export const MAX_AUDIO = 1276;
const HEAD = 5;

export const enum Kind { HELLO = 1, READY = 2, POINTER = 3, CURSOR = 4, AUDIO = 5 }

/** Where a pointer is: fractions of the display, 0 … 65535, and the display. */
export interface Spot { x: number; y: number; screen: number }

/** A datagram read; `seq` is its number. */
export type Datagram =
    | { kind: Kind.HELLO | Kind.READY; seq: number; version: number }
    | { kind: Kind.POINTER; seq: number; at: Spot }
    /** `at` undefined - the pointer is not shown. */
    | { kind: Kind.CURSOR; seq: number; at: Spot | undefined }
    | { kind: Kind.AUDIO; seq: number; data: Uint8Array };

/** The datagram `bytes` says; undefined - it is not one: a wrong length for its kind, a kind or a bit nobody knows, a display past 15.
 *  Takes any bytes: no length is trusted. */
export function parse(bytes: Uint8Array): Datagram | undefined {
    if (bytes.length < HEAD || bytes.length > MAX_DATAGRAM) return undefined;
    const seq = ((bytes[1]! << 24) | (bytes[2]! << 16) | (bytes[3]! << 8) | bytes[4]!) >>> 0;
    const n = bytes.length - HEAD;
    const spot = (at: number): Spot | undefined => {
        const screen = bytes[at + 4]!;
        return screen <= 15 ? { x: bytes[at]! << 8 | bytes[at + 1]!, y: bytes[at + 2]! << 8 | bytes[at + 3]!, screen } : undefined;
    };
    switch (bytes[0]) {
        case Kind.HELLO:
        case Kind.READY: return n === 1 ? { kind: bytes[0] as Kind.HELLO | Kind.READY, seq, version: bytes[HEAD]! } : undefined;
        case Kind.POINTER: {
            const at = n === 5 ? spot(HEAD) : undefined;
            return at && { kind: Kind.POINTER, seq, at };
        }
        case Kind.CURSOR: {
            if (n !== 6 || bytes[HEAD]! > 1) return undefined;
            if (bytes[HEAD] === 0) return { kind: Kind.CURSOR, seq, at: undefined };
            const at = spot(HEAD + 1);
            return at && { kind: Kind.CURSOR, seq, at };
        }
        case Kind.AUDIO: return n >= 1 && n <= MAX_AUDIO ? { kind: Kind.AUDIO, seq, data: bytes.subarray(HEAD) } : undefined;
        default: return undefined;
    }
}

function head(kind: Kind, seq: number, body: number): Uint8Array {
    const out = new Uint8Array(HEAD + body);
    out[0] = kind;
    out[1] = seq >>> 24; out[2] = seq >>> 16 & 255; out[3] = seq >>> 8 & 255; out[4] = seq & 255;
    return out;
}

export function hello(seq: number): Uint8Array {
    const out = head(Kind.HELLO, seq, 1);
    out[HEAD] = VERSION;
    return out;
}

export function pointer(seq: number, at: Spot): Uint8Array {
    const out = head(Kind.POINTER, seq, 5);
    out[HEAD] = at.x >> 8 & 255; out[HEAD + 1] = at.x & 255;
    out[HEAD + 2] = at.y >> 8 & 255; out[HEAD + 3] = at.y & 255;
    out[HEAD + 4] = at.screen & 15;
    return out;
}

/** The packet `data[0 … length]` as a datagram. */
export function audio(seq: number, data: Uint8Array): Uint8Array {
    const n = Math.min(data.length, MAX_AUDIO);
    const out = head(Kind.AUDIO, seq, n);
    out.set(data.subarray(0, n), HEAD);
    return out;
}

/** The datagram of the machine's pointer; the tests make them, the machine does in the real thing ( host/src/lossy.rs ). */
export function cursor(seq: number, at: Spot | undefined): Uint8Array {
    const out = head(Kind.CURSOR, seq, 6);
    if (at === undefined) return out;
    out[HEAD] = 1;
    out[HEAD + 1] = at.x >> 8 & 255; out[HEAD + 2] = at.x & 255;
    out[HEAD + 3] = at.y >> 8 & 255; out[HEAD + 4] = at.y & 255;
    out[HEAD + 5] = at.screen & 15;
    return out;
}

/** The newest sequence number seen on one kind of datagram: what is not newer is late, or a copy. Numbers wrap round: `a` is newer than
 *  `b` when it is less than 2^31 ahead of it. */
export class Newest {
    private last: number | undefined;

    /** undefined - drop it; else how many went missing before it. */
    take(seq: number): number | undefined {
        if (this.last === undefined) { this.last = seq; return 0; }
        const ahead = (seq - this.last) | 0;
        if (ahead <= 0) return undefined;
        this.last = seq;
        return ahead - 1;
    }
}

/** A bucket of tokens: `rate` a second, `burst` at the most. What is not paid for is refused. */
export class Bucket {
    private tokens: number;
    private at: number | undefined;
    constructor(private readonly rate: number, private readonly burst: number) { this.tokens = burst; }

    pay(now: number, cost: number): boolean {
        if (this.at !== undefined) this.tokens = Math.min(this.burst, this.tokens + (now - this.at) / 1000 * this.rate);
        this.at = now;
        if (this.tokens < cost) return false;
        this.tokens -= cost;
        return true;
    }
}

/** A position is told again, after the last change, at these distances in time ( ms ): the last one must arrive even if the datagram
 *  of the change was lost. */
export const REPEATS = [30, 80, 250];
/** `Hello` is sent again at this distance until the machine answers, at most `HELLOS` times: a machine that does not answer stays on the stream. */
export const HELLO_EVERY = 500;
export const HELLOS = 20;
/** What the channel may hold unsent, bytes: past it the datagram is dropped - it would be late. */
export const MAX_BUFFERED = 32 * 1024;

/** What `Datagrams` needs of its surroundings. */
export interface Surroundings {
    /** A datagram to the channel; false - it was not taken ( the channel holds too much, or is gone ). */
    send(bytes: Uint8Array): boolean;
    /** `fn` after `ms`, once; the returned function takes it back. */
    later(ms: number, fn: () => void): () => void;
    now(): number;
}

/** What it tells the session. */
export interface Sinks {
    /** The pointer of the machine; undefined - not shown. */
    cursor(at: Spot | undefined): void;
    /** A packet of sound of the machine, how many went missing before it ( at most 3 ), and its number. */
    audio(data: Uint8Array, lost: number, seq: number): void;
    /** The channel is up, or down: what goes on it, and what goes on the stream. */
    live(on: boolean): void;
}

export interface Counts {
    sent: number;
    received: number;
    /** Not sent: the channel held too much. */
    dropped: number;
    /** Not taken: late, a copy, not a datagram, over the rate. */
    refused: number;
    /** Went missing, by the gaps of the numbers of the sound and of the pointer of the machine. */
    lost: number;
    /** Later than the newest. */
    late: number;
}

/**
 * The page's end of the channel: it asks for it when the channel is open ( `Hello`, again every 500 ms till the machine answers ),
 * and from the answer on it is `live`: `pointer` and `audio` send on it and say true; else they say false, and the caller sends on the
 * stream - the fallback is the same one for a machine that does not know the channel, a channel that closes, and a link that is down.
 */
export class Datagrams {
    private open = false;
    private ready = false;
    private dead = false;
    private hellos = 0;
    private cancelHello: (() => void) | undefined;
    private seqPointer = 0;
    private seqAudio = 0;
    private seqHello = 0;
    private lastPointer: Spot | undefined;
    private copies = 0;
    private cancelCopy: (() => void) | undefined;
    private readonly cursorSeq = new Newest();
    private readonly audioSeq = new Newest();
    private readonly datagrams = new Bucket(600, 300);
    private readonly bytes = new Bucket(256 * 1024, 64 * 1024);
    readonly counts: Counts = { sent: 0, received: 0, dropped: 0, refused: 0, lost: 0, late: 0 };

    constructor(private readonly around: Surroundings, private readonly sinks: Sinks) {}

    get live(): boolean { return this.open && this.ready && !this.dead; }

    /** The channel is open, or closed ( the page tells it ). */
    channel(open: boolean): void {
        if (this.dead) return;
        // closed for good: what was ready is not, and the caller is told so it sends on the stream
        if (!open) return this.close();
        this.open = true;
        if (!this.ready) this.ask();
    }

    /** Ends it: the channel is down. */
    close(): void {
        const was = this.live;
        this.dead = true;
        this.open = false;
        this.ready = false;
        this.cancelHello?.();
        this.cancelCopy?.();
        this.cancelHello = this.cancelCopy = undefined;
        if (was) this.sinks.live(false);
    }

    private ask(): void {
        this.cancelHello?.();
        this.cancelHello = undefined;
        if (!this.open || this.ready || this.dead || this.hellos >= HELLOS) return;
        this.hellos++;
        this.emit(hello(this.seqHello++));
        this.cancelHello = this.around.later(HELLO_EVERY, () => this.ask());
    }

    private emit(bytes: Uint8Array): boolean {
        if (this.around.send(bytes)) {
            this.counts.sent++;
            return true;
        }
        this.counts.dropped++;
        return false;
    }

    /** A datagram came. */
    receive(bytes: Uint8Array): void {
        if (this.dead || !this.open) return;
        const now = this.around.now();
        if (bytes.length > MAX_DATAGRAM || !this.datagrams.pay(now, 1) || !this.bytes.pay(now, bytes.length)) {
            this.counts.refused++;
            return;
        }
        const d = parse(bytes);
        if (d === undefined) {
            this.counts.refused++;
            return;
        }
        if (d.kind === Kind.READY) {
            if (d.version !== VERSION || this.ready) return;
            this.ready = true;
            this.cancelHello?.();
            this.cancelHello = undefined;
            this.sinks.live(true);
            return;
        }
        if (!this.ready) return;
        this.counts.received++;
        if (d.kind === Kind.CURSOR) {
            const lost = this.cursorSeq.take(d.seq);
            if (lost === undefined) { this.counts.late++; return; }
            this.counts.lost += lost;
            this.sinks.cursor(d.at);
        } else if (d.kind === Kind.AUDIO) {
            const lost = this.audioSeq.take(d.seq);
            if (lost === undefined) { this.counts.late++; return; }
            this.counts.lost += lost;
            this.sinks.audio(d.data, Math.min(lost, 3), d.seq);
        }
    }

    /**
     * The pointer of this page is at `at`. True - it went as a datagram ( the same position as the last one: nothing new to send );
     * false - the channel is not up: the caller sends it on the stream. The position is sent again 30, 80 and 250 ms after the last
     * change, so the last one arrives though the datagram of the change was lost.
     */
    pointer(at: Spot): boolean {
        if (!this.live) return false;
        const same = this.lastPointer !== undefined && this.lastPointer.x === at.x && this.lastPointer.y === at.y && this.lastPointer.screen === at.screen;
        if (!same) {
            this.lastPointer = at;
            this.copies = 0;
            this.emit(pointer(this.seqPointer++, at));
            this.schedule();
        }
        return true;
    }

    private schedule(): void {
        this.cancelCopy?.();
        this.cancelCopy = undefined;
        if (this.copies >= REPEATS.length || !this.live) return;
        const ms = REPEATS[this.copies]!;
        this.cancelCopy = this.around.later(ms, () => {
            this.cancelCopy = undefined;
            if (!this.live || this.lastPointer === undefined) return;
            this.copies++;
            this.emit(pointer(this.seqPointer++, this.lastPointer));
            this.schedule();
        });
    }

    /** A packet of the microphone. True - it went as a datagram; false - the caller sends it on the stream. */
    audio(data: Uint8Array): boolean {
        if (!this.live) return false;
        if (data.length > 0 && data.length <= MAX_AUDIO) this.emit(audio(this.seqAudio++, data));
        return true;
    }
}

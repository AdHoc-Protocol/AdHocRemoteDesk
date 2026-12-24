// The channel of datagrams in the worker of the session: the page keeps the data channel ( ../direct.ts ) and passes its datagrams over
// a port, each message its buffer, moved. The logic - what goes on the channel, what stays on the stream, the fallback - is in
// ../lossy.ts; here it is joined with the port, and with the pointer, the sound and the video of the session.
//
// The port speaks: `true` / `false` from the page - the channel is open, closed; an ArrayBuffer - a datagram; to the page an
// ArrayBuffer - a datagram to send; `undefined` - close the channel.

import { Datagrams, type Spot } from "../lossy";
import { M } from "../messages";
import { toPage } from "./page";

/** What the session does with what comes on the channel. */
export interface Uses {
    cursor(at: Spot | undefined): void;
    audio(data: Uint8Array, lost: number): void;
}


let port: MessagePort | undefined;
let portOpen = false;
let session: Datagrams | undefined;
/** The session runs over a data channel ( the direct way ), with or without the channel of datagrams. */
let direct = false;
/** The traces of the tests ( the query `lossytest=1` of the page ): when, and by which way, each pointer and each packet of sound came. */
let tracing = false;
let traceCursor: [number, number, number, string][] = [];
let traceAudio: [number, string, number][] = [];
/** How many came by each way, for the stats. */
const via = { cursorU: 0, cursorS: 0, audioU: 0, audioS: 0 };

/** The port of the channel came with the connect: the page tells whether the channel is open, and passes its datagrams. */
export function attach(on: MessagePort | undefined, isDirect: boolean, traced: boolean): void {
    detach();
    direct = isDirect;
    tracing = traced;
    port = on;
    if (on === undefined) return;
    on.onmessage = e => {
        const d = e.data as unknown;
        if (typeof d === "boolean") {
            portOpen = d;
            session?.channel(d);
        } else if (d instanceof ArrayBuffer) {
            session?.receive(new Uint8Array(d));
        }
    };
}

/** The session is in ( the machine welcomed the page ): the datagrams may begin. */
export function start(uses: Uses): void {
    session?.close();
    session = undefined;
    const p = port;
    if (p === undefined) return;
    session = new Datagrams({
        send(bytes) {
            if (!portOpen) return false;
            const copy = bytes.buffer.slice(bytes.byteOffset, bytes.byteOffset + bytes.byteLength) as ArrayBuffer;
            p.postMessage(copy, [copy]);
            return true;
        },
        later(ms, fn) {
            const timer = setTimeout(fn, ms);
            return () => clearTimeout(timer);
        },
        now: () => performance.now(),
    }, {
        cursor(at) {
            via.cursorU++;
            if (tracing) traceCursor.push([stamp(), at?.x ?? -1, at?.y ?? -1, "u"]);
            uses.cursor(at);
        },
        audio(data, lost, seq) {
            via.audioU++;
            if (tracing) traceAudio.push([stamp(), "u", seq]);
            uses.audio(data, lost);
        },
        live() {
            // the stats of the next second say it
        },
    });
    if (portOpen) session.channel(true);
}

/** The session ended: the channel of datagrams is of no use to it. */
export function stop(): void {
    session?.close();
    session = undefined;
}

/** The connection is dropped: the port too. */
export function detach(): void {
    stop();
    port?.close();
    port = undefined;
    portOpen = false;
    direct = false;
}

/** For the stats: 0 - the session is not over a data channel; 1 - it is, the datagrams are not up: the pointer and the sound go on the
 *  stream; 2 - the datagrams are up. */
export function mode(): number { return !direct ? 0 : session?.live ? 2 : 1; }

/** The pointer of this page is at `x`, `y` ( fractions, 0 … 65535 ) on `screen`: true - it went as a datagram; false - send it on the stream. */
export function pointer(x: number, y: number, screen: number): boolean { return session?.pointer({ x, y, screen }) ?? false; }

/** A packet of the microphone: true - it went as a datagram; false - send it on the stream. */
export function audio(data: Uint8Array): boolean { return session?.audio(data) ?? false; }

/** A pointer of the machine came on the stream. */
export function cursorOnStream(at: Spot | undefined): void {
    via.cursorS++;
    if (tracing) traceCursor.push([stamp(), at?.x ?? -1, at?.y ?? -1, "s"]);
}

/** A packet of sound came on the stream. */
export function audioOnStream(): void {
    via.audioS++;
    if (tracing) traceAudio.push([stamp(), "s", -1]);
}

const stamp = () => performance.timeOrigin + performance.now();

/** The tests ask: what was traced, and the counts; `reset` - the traces start again. */
export function trace(reset: boolean): void {
    toPage({
        t: M.TRACE, cursor: traceCursor, audio: traceAudio,
        stats: { live: session?.live ?? false, mode: mode(), ...via, ...(session?.counts ?? { sent: 0, received: 0, dropped: 0, refused: 0, lost: 0, late: 0 }) },
    });
    if (reset) {
        traceCursor = [];
        traceAudio = [];
        via.cursorU = via.cursorS = via.audioU = via.audioS = 0;
    }
}

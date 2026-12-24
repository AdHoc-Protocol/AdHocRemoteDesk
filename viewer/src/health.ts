// How the video link of a session is doing, from what the page already measures each second ( ./worker/video.ts, `M.STATS` ): the dot
// of the bar is green, amber or red, and a link that is weak for a while is told once - with the choice of the data limit. Pure.

export const enum Quality { GOOD, FAIR, POOR }

/** What a second of the video tells: `net` - the time of the input to the frame that shows it, less what the machine and the decoder
 *  took of it: the way there and back, and the wait in the queues of it; `decode` - the time of a frame in the decoder; `queue` - the
 *  chunks the decoder holds. -1 - not measured. */
export interface Sample { net: number; decode: number; queue: number }

/** Over these a link is slow, over the second ones it is weak: ms, ms, chunks. */
export const NET_FAIR = 150, NET_POOR = 300, DECODE_FAIR = 20, DECODE_POOR = 40, QUEUE_FAIR = 3, QUEUE_POOR = 8;

export function rate(s: Sample): Quality {
    if (s.net >= NET_POOR || s.decode >= DECODE_POOR || s.queue >= QUEUE_POOR) return Quality.POOR;
    if (s.net >= NET_FAIR || s.decode >= DECODE_FAIR || s.queue >= QUEUE_FAIR) return Quality.FAIR;
    return Quality.GOOD;
}

/** `net` of a second of the stats; -1 - no input in it, or the machine does not take it. */
export function netOf(latency: number, fresh: boolean, capture: number, encode: number, decode: number): number {
    return fresh && latency >= 0 ? Math.max(0, latency - capture - encode - Math.max(0, decode)) : -1;
}

/**
 * The hint of a weak link: not before `warm` seconds of the session passed - the first ones are of the start - and then only after
 * `streak` weak seconds in a row; once for a session. A second that finds the bar busy with another word waits: it does not count.
 */
export class Hint {
    private seen = 0;
    private bad = 0;
    private done = false;

    constructor(private readonly warm = 5, private readonly streak = 4) {}

    /** A new session. */
    reset(): void {
        this.seen = this.bad = 0;
        this.done = false;
    }

    /** A second of `q`: true - tell it now. */
    push(q: Quality, busy = false): boolean {
        if (this.done || busy) return false;
        if (this.seen < this.warm) { this.seen++; return false; }
        this.bad = q === Quality.POOR ? this.bad + 1 : 0;
        if (this.bad < this.streak) return false;
        return this.done = true;
    }
}

/** The tighter limit of the data the video takes that the page may offer, kilobits a second, of those it has ( `limits`, as `DATA_LIMITS`
 *  of the desk: 0 - none, then from the loosest ); `undefined` - the tightest is on. */
export function tighter(limits: readonly number[], now: number, to = 2000): number | undefined {
    const rank = (n: number) => n === 0 ? Infinity : n;
    const want = limits.filter(n => n !== 0 && rank(n) < rank(now)).sort((a, b) => b - a);
    return want.find(n => n <= to) ?? want[want.length - 1];
}

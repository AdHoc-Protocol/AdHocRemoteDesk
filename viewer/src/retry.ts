// When a session that broke is dialed again: the first try soon - most breaks are a blink -, then further apart each time; at once when
// the network comes back; not at all while the page is not seen, a hidden tab dials when it is shown. No state of a desk is in it: the
// timers and the answer to "is the page hidden" are given, so the tests need no browser.

/**
 * Seconds before try number `retry` ( 1, 2, … ): 0.4, then 2, 4, 8, 16 and 30 at the most. A machine that restarts takes minutes to come
 * back: every 10 seconds.
 */
export function delay(retry: number, restarting: boolean): number {
    if (restarting) return 10;
    return retry <= 1 ? 0.4 : Math.min(30, 2 ** (retry - 1));
}

/** A session that lived this long is a good one: a break after it begins the tries anew. */
export const STEADY_MS = 15_000;

/**
 * The tries to dial again after a break. They are counted from the break the session had after it lived `STEADY_MS`; a machine that
 * welcomes and closes at once does not make each of its welcomes a new beginning, so the tries run out.
 */
export class Tries {
    n = 0;
    private since: number | undefined;

    constructor(private readonly now: () => number = Date.now) {}

    /** The machine welcomed: the session lives. */
    welcomed(): void { this.since = this.now(); }

    /** The session broke: after a lasting one the count begins anew. */
    broke(): void {
        if (this.since !== undefined && this.now() - this.since >= STEADY_MS) this.n = 0;
        this.since = undefined;
    }

    /** The next try, from 1. */
    next(): number { return ++this.n; }

    /** The desk is done with the tries. */
    reset(): void {
        this.n = 0;
        this.since = undefined;
    }
}

export interface Timers {
    set(run: () => void, ms: number): unknown;
    clear(timer: unknown): void;
}

const real: Timers = { set: (run, ms) => setTimeout(run, ms), clear: timer => clearTimeout(timer as ReturnType<typeof setTimeout>) };

/** One try waiting to be made. */
export class Dialer {
    private timer: unknown;
    private waiting = false;

    constructor(private readonly dial: () => void, private readonly hidden: () => boolean, private readonly timers: Timers = real) {}

    /** A try is waiting: its time has not come, or the page is hidden. */
    get pending(): boolean { return this.timer !== undefined || this.waiting; }

    /** The try is made in `seconds`; one waiting before is dropped. */
    schedule(seconds: number): void {
        this.cancel();
        this.timer = this.timers.set(() => { this.timer = undefined; this.fire(); }, seconds * 1000);
    }

    /** The network came back: a try waiting is made at once. */
    now(): void {
        if (this.timer === undefined) return void (this.waiting && this.fire());
        this.timers.clear(this.timer);
        this.timer = undefined;
        this.fire();
    }

    /** The page is shown: the try that waited for it is made. */
    visible(): void {
        if (this.waiting) this.fire();
    }

    cancel(): void {
        if (this.timer !== undefined) this.timers.clear(this.timer);
        this.timer = undefined;
        this.waiting = false;
    }

    private fire(): void {
        this.waiting = this.hidden();
        if (!this.waiting) this.dial();
    }
}

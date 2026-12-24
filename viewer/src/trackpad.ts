// A pinch of a trackpad reaches the page as a wheel event with `ctrlKey` set, though Ctrl is not pressed: its `deltaY` is fractional, in
// pixels. The page zooms its own view by it - the zoom of the fingers on a phone ( ./screen.ts ) - and the machine gets no scroll. A
// real Ctrl and a wheel is a wheel of the machine: its Ctrl is pressed there.

/** What the test needs of a wheel event. */
export interface Wheel { ctrlKey: boolean; deltaMode: number; deltaY: number }

/** `ctrlHeld` - a Ctrl key of the keyboard is down: told by its key events, not by `ctrlKey`, which a pinch sets as well. */
export function isPinch(e: Wheel, ctrlHeld: boolean): boolean {
    return e.ctrlKey && !ctrlHeld && e.deltaMode === 0 && (!Number.isInteger(e.deltaY) || Math.abs(e.deltaY) < 20);
}

export interface Timers {
    set(run: () => void, ms: number): unknown;
    clear(timer: unknown): void;
}

const real: Timers = { set: (run, ms) => setTimeout(run, ms), clear: timer => clearTimeout(timer as ReturnType<typeof setTimeout>) };

/** The zoom of the view one wheel event of a pinch makes, as map pages have it: fingers apart ( `deltaY` below 0 ) zoom in. */
export const scaleOf = (deltaY: number): number => Math.exp(-deltaY / 100);

/**
 * The wheel events of one pinch are one gesture for the zoom of the view: it begins at the first, the scales multiply, it ends when no
 * event came for `idle` ms. `pinch` is the callback of the fingers ( ./screen.ts ): ( phase, ratio to the beginning, x, y ).
 */
export class WheelPinch {
    private ratio = 1;
    private timer: unknown;
    private going = false;

    constructor(private readonly pinch: (phase: "start" | "move" | "end", ratio: number, x: number, y: number) => void,
        private readonly idle = 140, private readonly timers: Timers = real) {}

    feed(deltaY: number, x: number, y: number): void {
        if (!this.going) {
            this.going = true;
            this.ratio = 1;
            this.pinch("start", 1, x, y);
        }
        this.ratio *= scaleOf(deltaY);
        this.pinch("move", this.ratio, x, y);
        if (this.timer !== undefined) this.timers.clear(this.timer);
        this.timer = this.timers.set(() => this.end(x, y), this.idle);
    }

    /** The gesture ends now - or its idle time did. */
    end(x = 0, y = 0): void {
        if (this.timer !== undefined) this.timers.clear(this.timer);
        this.timer = undefined;
        if (!this.going) return;
        this.going = false;
        this.pinch("end", this.ratio, x, y);
    }
}

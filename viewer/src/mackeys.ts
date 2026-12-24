// The keyboard of a Mac, for a machine that is not one. Chrome on macOS sends no key-up for a key pressed while Cmd is held - Cmd+C,
// Cmd+V -: the key would stay down on the machine until the window lost the focus. And Cmd is the key of the shortcuts there, where
// the machine has Ctrl: a setting swaps them. Pure: the timers are given, the tests need no browser.

const CONTROL_LEFT = 0x0700e0, CONTROL_RIGHT = 0x0700e4, META_LEFT = 0x0700e3, META_RIGHT = 0x0700e7;

/** This page runs on a Mac: its keyboard is the one of the above. `nav` - the navigator. */
export function isMac(nav: { platform?: string; userAgentData?: { platform?: string } } = navigator): boolean {
    return /mac/i.test(nav.userAgentData?.platform || nav.platform || "");
}

/** The Command keys: the keys that lose the key-up of what is pressed under them. */
export const isMeta = (usb: number): boolean => usb === META_LEFT || usb === META_RIGHT;

/** A modifier ( Ctrl, Shift, Alt, Win ): Chrome sends its key-up under Cmd as it does otherwise. */
const isModifier = (usb: number): boolean => (usb & 0xff) >= 0xe0 && (usb & 0xff) <= 0xe7 && usb >>> 16 === 7;

/** The key the machine gets for the key pressed when Ctrl and Cmd are swapped: Cmd is Ctrl there, Ctrl is the Windows key. */
export function swapped(usb: number): number {
    switch (usb) {
        case CONTROL_LEFT: return META_LEFT;
        case CONTROL_RIGHT: return META_RIGHT;
        case META_LEFT: return CONTROL_LEFT;
        case META_RIGHT: return CONTROL_RIGHT;
        default: return usb;
    }
}

export interface Timers {
    set(run: () => void, ms: number): unknown;
    clear(timer: unknown): void;
}

const real: Timers = { set: (run, ms) => setTimeout(run, ms), clear: timer => clearTimeout(timer as ReturnType<typeof setTimeout>) };

/**
 * The keys pressed under Cmd, which never get their key-up: they go up on the machine when Cmd goes up, or - Cmd held on, a key still
 * down - when no press of the key came for `after` ms: a key held down repeats, the repeats are presses. A key whose key-up came
 * is not waited for.
 */
export class Chords {
    private readonly down_ = new Map<number, unknown>();

    constructor(private readonly release: (usb: number) => void, private readonly after = 250, private readonly timers: Timers = real) {}

    /** A key went down; `underMeta` - Cmd is held. */
    down(usb: number, underMeta: boolean): void {
        if (isModifier(usb)) return;
        this.forget(usb);
        if (!underMeta) return;
        this.down_.set(usb, this.timers.set(() => { this.down_.delete(usb); this.release(usb); }, this.after));
    }

    /** The key-up of a key came: nothing is to be done for it. */
    up(usb: number): void {
        this.forget(usb);
    }

    /** Cmd went up: what was pressed under it goes up first. */
    meta(): void {
        const keys = [...this.down_.keys()];
        for (const usb of keys) {
            this.forget(usb);
            this.release(usb);
        }
    }

    /** Nothing is waited for. */
    clear(): void {
        for (const usb of [...this.down_.keys()]) this.forget(usb);
    }

    private forget(usb: number): void {
        const timer = this.down_.get(usb);
        if (timer === undefined) return;
        this.timers.clear(timer);
        this.down_.delete(usb);
    }
}

// The density of the pixels of a window changes without the window changing size: the browser is zoomed, the window is dragged from a
// screen of one density to a screen of another. Neither a resize observer nor a layout hears it. The media query `(resolution: Ndppx)` of
// the density now flips when it changes - and is then a query of the old one: it is made anew each time.

/** What of a window the watch needs. */
export interface Win {
    readonly devicePixelRatio: number;
    matchMedia(query: string): { addEventListener(type: "change", run: () => void, options?: { once: boolean }): void; removeEventListener(type: "change", run: () => void): void };
}

/** Tells `changed( now, was )` each time `win.devicePixelRatio` changes; returns what stops the watch. */
export function watch(win: Win, changed: (now: number, was: number) => void): () => void {
    let ratio = win.devicePixelRatio || 1;
    let stop = () => undefined as void;
    const arm = () => {
        const query = win.matchMedia(`(resolution: ${ratio}dppx)`);
        const on = () => {
            const was = ratio;
            ratio = win.devicePixelRatio || 1;
            arm();
            if (ratio !== was) changed(ratio, was);
        };
        query.addEventListener("change", on, { once: true });
        stop = () => query.removeEventListener("change", on);
    };
    arm();
    return () => stop();
}

// The screen of a device stays awake while a session is live and the page is seen. A video element would keep a phone or a tablet awake
// by itself; a canvas does not, so the screen dims and locks after the system time while its user watches. The lock is held whatever
// the battery says: the user watches the desktop of a machine, a dark screen is of no use to them. The browser lets it go when the page
// is hidden - it is asked again when the page is shown; a browser without the lock, or one that refuses, is not told: nothing happens.

/** What the page of a window gives: the document ( `hidden`, `visibilitychange` ) and the navigator of its window. */
export interface Place extends EventTarget {
    readonly hidden: boolean;
    readonly defaultView: { readonly navigator: { readonly wakeLock?: { request(type: "screen"): Promise<Sentinel> } } } | null;
}

export interface Sentinel extends EventTarget {
    release(): Promise<void>;
}

export interface Awake {
    /** The session is live and shown, or not: the screen is kept awake, or let go. */
    set(wanted: boolean): void;
    /** The desk went into another window: the lock is asked there. */
    moved(): void;
    stop(): void;
}

/** `place` - the document of the desk now: the desk may move to a window of its own. */
export function start(place: () => Place): Awake {
    let wanted = false;
    let sentinel: Sentinel | undefined;
    /** A request is on its way: another is not made. */
    let asking = false;
    let watched = place();

    const ask = async () => {
        const doc = place();
        if (!wanted || sentinel || asking || doc.hidden) return;
        const lock = doc.defaultView?.navigator.wakeLock;
        if (!lock) return;
        asking = true;
        try {
            const got = await lock.request("screen");
            if (!wanted || place() !== doc) { // it was not wanted any more, or the desk moved, while the browser thought
                void got.release().catch(() => undefined);
                asking = false;
                return void ask(); // the window it moved to asked while this request was on its way: nobody asked for it
            }
            sentinel = got;
            got.addEventListener("release", () => { if (sentinel === got) sentinel = undefined; }); // the browser let go: hidden, or low battery
        } catch { /* refused: the screen does as it did */ } finally {
            asking = false;
        }
    };

    const release = () => {
        const held = sentinel;
        sentinel = undefined;
        void held?.release().catch(() => undefined);
    };

    const onVisibility = () => { void ask(); };
    watched.addEventListener("visibilitychange", onVisibility);

    return {
        set(on) {
            wanted = on;
            if (on) void ask();
            else release();
        },
        moved() {
            watched.removeEventListener("visibilitychange", onVisibility);
            release();
            watched = place();
            watched.addEventListener("visibilitychange", onVisibility);
            void ask();
        },
        stop() {
            wanted = false;
            watched.removeEventListener("visibilitychange", onVisibility);
            release();
        },
    };
}

// For the tests of the channel of datagrams only: an address of the page with `lossytest=1` gives `window.__rdLossy`. A page opened
// without it has none of this. What it holds: `dump()` - what came, by which way ( `{ cursor: [ms, x, y, way][], audio: [ms, way, number][] }`,
// ms since 1970, the way `"u"` a datagram or `"s"` the stream ); `reset()` - the traces start again; `stats()` - the counts and the state of
// the channel; `close()` - the page closes the channel of datagrams: the session goes on over the stream.

import { W, type ToMain, type ToWorker, type M } from "./messages";

type Trace = Extract<ToMain, { t: M.TRACE }>;

export interface Testing {
    /** The channel of datagrams the session uses now. */
    channel(c: RTCDataChannel): void;
    /** The worker answered. */
    traced(m: Trace): void;
}

export function testing(post: (m: ToWorker) => void): Testing | undefined {
    if (!new URLSearchParams(globalThis.location?.search ?? "").has("lossytest")) return undefined;
    let channel: RTCDataChannel | undefined;
    const waiting: ((m: Trace) => void)[] = [];
    const ask = (reset: boolean) => new Promise<Trace>(resolve => { waiting.push(resolve); post({ t: W.TRACE, reset }); });
    (globalThis as unknown as { __rdLossy: unknown }).__rdLossy = {
        async dump() { const m = await ask(false); return { cursor: m.cursor, audio: m.audio }; },
        async reset() { await ask(true); },
        async stats() { const m = await ask(false); return { ...m.stats, channel: channel?.readyState ?? "none" }; },
        close() { channel?.close(); },
    };
    return {
        channel(c) { channel = c; },
        traced(m) { waiting.shift()?.(m); },
    };
}

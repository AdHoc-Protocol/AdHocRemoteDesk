// The small safeguards of the page: the decoder that hangs or fails, the dial that waits for the network and for the page, the screen kept
// awake, the density of the pixels, the keys of a Mac, the pinch of a trackpad, the dot of the link. All pure or given their clocks and
// their browser: no browser is run. Run by `npm test` ( ./run.mjs ).

import { test } from "node:test";
import assert from "node:assert/strict";
import { BIT_H264, BIT_H265, Banned, DecoderWatch, Verdict, codecsFor, probeMask } from "../src/decoding";
import { Dialer, STEADY_MS, Tries, delay } from "../src/retry";
import { Going } from "../src/files";
import * as wake from "../src/wake";
import { watch as watchDensity } from "../src/density";
import { Chords, isMac, isMeta, swapped } from "../src/mackeys";
import { WheelPinch, isPinch, scaleOf } from "../src/trackpad";
import { Hint, Quality, netOf, rate, tighter } from "../src/health";

/** Timers a test winds by hand. */
class Clock {
    now = 0;
    private next = 1;
    private readonly due = new Map<number, { at: number; run: () => void }>();
    set = (run: () => void, ms: number): unknown => { const id = this.next++; this.due.set(id, { at: this.now + ms, run }); return id; };
    clear = (id: unknown): void => { this.due.delete(id as number); };
    get waiting(): number { return this.due.size; }
    advance(ms: number): void {
        const to = this.now + ms;
        for (;;) {
            let first: [number, { at: number; run: () => void }] | undefined;
            for (const e of this.due) if (e[1].at <= to && (!first || e[1].at < first[1].at)) first = e;
            if (!first) break;
            this.due.delete(first[0]);
            this.now = first[1].at;
            first[1].run();
        }
        this.now = to;
    }
}

// ── the decoder ──

test("probe: H.264 by any of its profiles, H.265 only as a picture of 1440p or 4K", async () => {
    const seen: string[] = [];
    const can = (ok: (c: VideoDecoderConfig) => boolean) => async (c: VideoDecoderConfig) => { seen.push(`${c.codec}@${c.codedWidth ?? 0}`); return ok(c); };
    assert.equal(await probeMask(can(() => true)), BIT_H264 | BIT_H265);
    assert.ok(seen.includes("hvc1.1.6.L153.B0@3840"), "the large picture is asked");
    assert.equal(await probeMask(can(() => false)), 0);
    assert.equal(await probeMask(can(c => c.codec.startsWith("avc1.4D"))), BIT_H264);
    // a decoder that stops at 1080p says no to both sizes: no H.265
    assert.equal(await probeMask(can(c => c.codec.startsWith("avc1") || (c.codedWidth ?? 0) <= 1920)), BIT_H264);
    // one that takes 1440p but not 4K is asked for H.265
    assert.equal(await probeMask(can(c => c.codec.startsWith("avc1") || (c.codedWidth ?? 0) <= 2560)), BIT_H264 | BIT_H265);
    // a probe that throws is a no
    assert.equal(await probeMask(async () => false), 0);
});

test("the watch: a chunk without a frame for 2 s is a hang; a still screen, which sends no chunk, is not", () => {
    const w = new DecoderWatch();
    assert.equal(w.stalled(10_000), false, "nothing was fed");
    w.fed(1000);
    assert.equal(w.stalled(2900), false);
    assert.equal(w.stalled(3000), true);
    w.out(3100);
    assert.equal(w.stalled(60_000), false, "the frame came: nothing is waited for");
});

test("the watch: a frame that came moves the wait to the chunks still inside", () => {
    const w = new DecoderWatch();
    w.fed(0);
    w.fed(16);
    w.out(30); // one is out, one is in
    assert.equal(w.stalled(2000), false);
    assert.equal(w.stalled(2030), true);
});

test("the watch: a screen that sends a frame a second waits three of its gaps", () => {
    const w = new DecoderWatch();
    for (let t = 0; t < 5000; t += 1000) { w.fed(t); w.out(t + 5); }
    assert.equal(w.limit(), 3000);
    w.fed(5000);
    assert.equal(w.stalled(7999), false);
    assert.equal(w.stalled(8000), true);
    // a pause of a minute does not make it wait for a minute: the gaps count to 1.5 s
    const v = new DecoderWatch();
    v.fed(0); v.out(1); v.fed(60_000);
    assert.ok(v.limit() <= 4500);
});

test("the watch: a new decoder has nothing inside, the failures stay", () => {
    const w = new DecoderWatch();
    w.fed(0);
    w.failed(true, false);
    w.reset();
    assert.equal(w.stalled(100_000), false);
    assert.equal(w.stalls, 1);
});

test("the watch: a decoder just started has 4 s for its first frame, 2 s after", () => {
    const w = new DecoderWatch();
    w.reset();
    w.fed(0);
    assert.equal(w.stalled(3999), false);
    assert.equal(w.stalled(4000), true);
    w.out(4100);
    w.fed(5000);
    assert.equal(w.stalled(6999), false);
    assert.equal(w.stalled(7000), true);
});

test("verdicts: H.265 two failures in a row, H.264 three, a hang twice; one good frame forgives them", () => {
    const h265 = new DecoderWatch();
    assert.equal(h265.failed(false, true), Verdict.RETRY);
    assert.equal(h265.failed(false, true), Verdict.H264);

    const h264 = new DecoderWatch();
    assert.equal(h264.failed(false, false), Verdict.RETRY);
    assert.equal(h264.failed(false, false), Verdict.RETRY);
    assert.equal(h264.failed(false, false), Verdict.RECONNECT);

    const hang = new DecoderWatch();
    assert.equal(hang.failed(true, false), Verdict.RETRY);
    assert.equal(hang.failed(true, false), Verdict.RECONNECT, "twice: connect again");

    const hevcHang = new DecoderWatch();
    assert.equal(hevcHang.failed(true, true), Verdict.RETRY);
    assert.equal(hevcHang.failed(true, true), Verdict.H264);

    const forgiven = new DecoderWatch();
    for (let i = 0; i < 10; i++) {
        assert.equal(forgiven.failed(false, true), Verdict.RETRY);
        forgiven.fed(i);
        forgiven.out(i + 1);
    }
});

test("banned: the machines H.265 failed on are asked for H.264 only, kept for the visit", () => {
    const kept = new Map<string, string>();
    const storage = { getItem: (k: string) => kept.get(k) ?? null, setItem: (k: string, v: string) => void kept.set(k, v) };
    const a = new Banned(storage);
    assert.equal(a.has("h:1"), false);
    a.add("h:1");
    assert.equal(a.has("h:1"), true);
    assert.equal(new Banned(storage).has("h:1"), true, "a new desk of the same visit");
    assert.equal(new Banned(storage).has("other"), false);
    // no storage, or a broken one: the desk only
    const b = new Banned(undefined);
    b.add("x");
    assert.equal(b.has("x"), true);
    assert.equal(new Banned({ getItem: () => "{not json", setItem: () => { throw new Error("full"); } }).has("x"), false);
    assert.equal(codecsFor(false), BIT_H264 | BIT_H265);
    assert.equal(codecsFor(true), BIT_H264);
});

// ── the dial again ──

test("delay: 0.4 s first, then 2, 4, 8, 16, 30 at the most - the same sum as before; a restart waits 10 s", () => {
    assert.deepEqual([1, 2, 3, 4, 5, 6, 7, 10].map(n => delay(n, false)), [0.4, 2, 4, 8, 16, 30, 30, 30]);
    assert.equal(delay(1, true), 10);
    assert.equal(delay(40, true), 10);
});

test("dialer: dials when its time comes", () => {
    const clock = new Clock();
    let dialed = 0;
    const d = new Dialer(() => dialed++, () => false, clock);
    d.schedule(0.4);
    assert.ok(d.pending);
    clock.advance(399);
    assert.equal(dialed, 0);
    clock.advance(1);
    assert.equal(dialed, 1);
    assert.equal(d.pending, false);
});

test("dialer: the network back dials at once; nothing waiting - nothing", () => {
    const clock = new Clock();
    let dialed = 0;
    const d = new Dialer(() => dialed++, () => false, clock);
    d.now();
    assert.equal(dialed, 0);
    d.schedule(30);
    d.now();
    assert.equal(dialed, 1);
    assert.equal(clock.waiting, 0, "the timer is gone");
    clock.advance(60_000);
    assert.equal(dialed, 1);
});

test("dialer: a hidden page does not dial; it dials when it is shown", () => {
    const clock = new Clock();
    let dialed = 0, hidden = true;
    const d = new Dialer(() => dialed++, () => hidden, clock);
    d.schedule(1);
    clock.advance(1000);
    assert.equal(dialed, 0);
    assert.ok(d.pending, "it waits for the page");
    d.now(); // the network came back, the page is still hidden
    assert.equal(dialed, 0);
    d.visible();
    assert.equal(dialed, 0, "still hidden");
    hidden = false;
    d.visible();
    assert.equal(dialed, 1);
    assert.equal(d.pending, false);
    d.visible();
    assert.equal(dialed, 1);
});

test("dialer: cancelled, it does not dial; scheduled again, only the last counts", () => {
    const clock = new Clock();
    let dialed = 0;
    const d = new Dialer(() => dialed++, () => false, clock);
    d.schedule(1);
    d.cancel();
    clock.advance(5000);
    assert.equal(dialed, 0);
    d.schedule(1);
    d.schedule(3);
    clock.advance(1000);
    assert.equal(dialed, 0);
    clock.advance(2000);
    assert.equal(dialed, 1);
});

// ── the screen kept awake ──

class FakeLock extends EventTarget {
    released = 0;
    async release(): Promise<void> { this.released++; this.dispatchEvent(new Event("release")); }
}

function place(opts: { refuse?: boolean; none?: boolean } = {}) {
    const doc = Object.assign(new EventTarget(), { hidden: false }) as EventTarget & { hidden: boolean; defaultView: unknown };
    const locks: FakeLock[] = [];
    const wakeLock = opts.none ? undefined : { request: async (_: "screen") => { if (opts.refuse) throw new Error("denied"); const l = new FakeLock(); locks.push(l); return l; } };
    doc.defaultView = { navigator: { wakeLock } };
    return { doc: doc as unknown as wake.Place, hide: (on: boolean) => { doc.hidden = on; doc.dispatchEvent(new Event("visibilitychange")); }, locks };
}
const tick = () => new Promise<void>(r => setTimeout(r, 0));

test("wake: held while a session is live and the page is seen, let go at its end", async () => {
    const p = place();
    const a = wake.start(() => p.doc);
    a.set(true);
    await tick();
    assert.equal(p.locks.length, 1);
    a.set(true);
    await tick();
    assert.equal(p.locks.length, 1, "not asked twice");
    a.set(false);
    await tick();
    assert.equal(p.locks[0]!.released, 1);
    a.stop();
});

test("wake: asked again when the page is shown after it was hidden", async () => {
    const p = place();
    const a = wake.start(() => p.doc);
    a.set(true);
    await tick();
    p.hide(true);
    await p.locks[0]!.release(); // the browser lets it go on its own
    p.hide(true);
    await tick();
    assert.equal(p.locks.length, 1, "not asked while hidden");
    p.hide(false);
    await tick();
    assert.equal(p.locks.length, 2);
    a.stop();
    await tick();
    assert.equal(p.locks[1]!.released, 1);
    p.hide(true);
    p.hide(false);
    await tick();
    assert.equal(p.locks.length, 2, "stopped: not asked");
});

test("wake: a browser without it, or one that refuses, is not told; the answer of a lock no more wanted is let go", async () => {
    for (const opts of [{ none: true }, { refuse: true }]) {
        const p = place(opts);
        const a = wake.start(() => p.doc);
        a.set(true);
        await tick();
        a.set(false);
        a.stop();
    }
    const p = place();
    const a = wake.start(() => p.doc);
    a.set(true);
    a.set(false); // before the browser answers
    await tick();
    assert.equal(p.locks.length, 1);
    assert.equal(p.locks[0]!.released, 1);
    a.stop();
});

// ── the density ──

test("density: a change of the pixel ratio is told, the query made anew each time", () => {
    const queries: { text: string; run: (() => void) | undefined }[] = [];
    const win = {
        devicePixelRatio: 1,
        matchMedia(text: string) {
            const q = { text, run: undefined as (() => void) | undefined };
            queries.push(q);
            return {
                addEventListener: (_: "change", run: () => void) => { q.run = run; },
                removeEventListener: (_: "change", run: () => void) => { if (q.run === run) q.run = undefined; },
            };
        },
    };
    const told: [number, number][] = [];
    const stop = watchDensity(win, (now, was) => told.push([now, was]));
    assert.equal(queries.length, 1);
    assert.equal(queries[0]!.text, "(resolution: 1dppx)");
    win.devicePixelRatio = 1.5;
    queries[0]!.run!();
    assert.deepEqual(told, [[1.5, 1]]);
    assert.equal(queries[1]!.text, "(resolution: 1.5dppx)", "re-armed for the new density");
    win.devicePixelRatio = 1;
    queries[1]!.run!();
    assert.deepEqual(told, [[1.5, 1], [1, 1.5]]);
    stop();
    assert.equal(queries[2]!.run, undefined, "stopped");
});

// ── the keys of a Mac ──

test("isMac: by the platform of the browser", () => {
    assert.equal(isMac({ platform: "MacIntel" }), true);
    assert.equal(isMac({ platform: "Win32", userAgentData: { platform: "macOS" } }), true);
    assert.equal(isMac({ platform: "Win32" }), false);
    assert.equal(isMac({ platform: "Linux x86_64", userAgentData: { platform: "Linux" } }), false);
    assert.equal(isMac({}), false);
});

test("swapped: Ctrl and Cmd of both sides trade places, the rest stay", () => {
    assert.equal(swapped(0x0700e0), 0x0700e3);
    assert.equal(swapped(0x0700e3), 0x0700e0);
    assert.equal(swapped(0x0700e4), 0x0700e7);
    assert.equal(swapped(0x0700e7), 0x0700e4);
    assert.equal(swapped(0x070006), 0x070006);
    assert.ok(isMeta(0x0700e3) && isMeta(0x0700e7) && !isMeta(0x0700e0));
});

test("chords: a key pressed under Cmd goes up with Cmd", () => {
    const clock = new Clock(), up: number[] = [];
    const c = new Chords(usb => up.push(usb), 250, clock);
    c.down(0x070006, true); // C
    c.down(0x070019, true); // V
    c.meta();
    assert.deepEqual(up.sort(), [0x070006, 0x070019]);
    assert.equal(clock.waiting, 0);
    c.meta();
    assert.equal(up.length, 2, "once");
});

test("chords: a key down with no key-up and no press again goes up after 250 ms; a repeat waits longer", () => {
    const clock = new Clock(), up: number[] = [];
    const c = new Chords(usb => up.push(usb), 250, clock);
    c.down(0x070006, true);
    clock.advance(200);
    c.down(0x070006, true); // the key repeats
    clock.advance(200);
    assert.deepEqual(up, []);
    clock.advance(50);
    assert.deepEqual(up, [0x070006]);
    clock.advance(10_000);
    assert.equal(up.length, 1);
});

test("chords: keys not under Cmd, modifiers, and keys whose key-up came are not waited for", () => {
    const clock = new Clock(), up: number[] = [];
    const c = new Chords(usb => up.push(usb), 250, clock);
    c.down(0x070006, false);
    c.down(0x0700e1, true); // Shift
    c.down(0x070007, true);
    c.up(0x070007);
    assert.equal(clock.waiting, 0);
    c.meta();
    clock.advance(1000);
    assert.deepEqual(up, []);
    c.down(0x070008, true);
    c.down(0x070008, false); // pressed again with Cmd let go: no longer a chord
    assert.equal(clock.waiting, 0);
    c.down(0x070009, true);
    c.clear();
    assert.equal(clock.waiting, 0);
});

// ── the pinch of a trackpad ──

test("isPinch: a wheel with Ctrl set by no key, in pixels, fractional", () => {
    assert.equal(isPinch({ ctrlKey: true, deltaMode: 0, deltaY: -4.25 }, false), true);
    assert.equal(isPinch({ ctrlKey: true, deltaMode: 0, deltaY: 3 }, false), true, "small, whole - still a pinch");
    assert.equal(isPinch({ ctrlKey: true, deltaMode: 0, deltaY: -100 }, false), false, "a notch of a mouse wheel");
    assert.equal(isPinch({ ctrlKey: true, deltaMode: 0, deltaY: -4.25 }, true), false, "a real Ctrl: the machine's wheel");
    assert.equal(isPinch({ ctrlKey: false, deltaMode: 0, deltaY: -4.25 }, false), false, "no Ctrl at all: a scroll");
    assert.equal(isPinch({ ctrlKey: true, deltaMode: 1, deltaY: -0.5 }, false), false, "lines");
});

test("wheel pinch: one gesture, the scales multiply, it ends when no event comes", () => {
    const clock = new Clock(), log: string[] = [];
    const p = new WheelPinch((phase, ratio, x, y) => log.push(`${phase} ${ratio.toFixed(3)} ${x},${y}`), 140, clock);
    p.feed(-10, 5, 6);
    clock.advance(100);
    p.feed(-10, 5, 6);
    clock.advance(139);
    assert.equal(log.length, 3, "start, move, move so far");
    clock.advance(1);
    assert.deepEqual(log.map(l => l.split(" ")[0]), ["start", "move", "move", "end"]);
    assert.equal(log[2], `move ${(scaleOf(-10) ** 2).toFixed(3)} 5,6`);
    assert.ok(scaleOf(-10) > 1 && scaleOf(10) < 1);
    p.feed(5, 1, 1); // a new gesture starts from 1
    assert.ok(log[4]!.startsWith("start 1.000"));
    p.end();
    assert.equal(log.at(-1)!.split(" ")[0], "end");
    p.end();
    assert.equal(log.filter(l => l.startsWith("end")).length, 2);
});

// ── the dot of the link ──

test("rate: the dot is green, amber or red by the time of the link, of the decoder and its queue", () => {
    assert.equal(rate({ net: -1, decode: -1, queue: 0 }), Quality.GOOD, "nothing measured is no news");
    assert.equal(rate({ net: 20, decode: 6, queue: 0 }), Quality.GOOD);
    assert.equal(rate({ net: 150, decode: 6, queue: 0 }), Quality.FAIR);
    assert.equal(rate({ net: 20, decode: 25, queue: 0 }), Quality.FAIR);
    assert.equal(rate({ net: 20, decode: 6, queue: 3 }), Quality.FAIR);
    assert.equal(rate({ net: 300, decode: 6, queue: 0 }), Quality.POOR);
    assert.equal(rate({ net: 20, decode: 45, queue: 0 }), Quality.POOR);
    assert.equal(rate({ net: 20, decode: 6, queue: 8 }), Quality.POOR);
});

test("netOf: the input-to-frame time less the machine and the decoder; none when it is stale", () => {
    assert.equal(netOf(90, true, 10, 20, 10), 50);
    assert.equal(netOf(20, true, 10, 20, 10), 0, "never below 0");
    assert.equal(netOf(90, false, 10, 20, 10), -1);
    assert.equal(netOf(-1, true, 10, 20, 10), -1);
    assert.equal(netOf(90, true, 10, 20, -1), 60, "no decode time yet");
});

test("hint: after the warm-up, four weak seconds in a row, once a session", () => {
    const h = new Hint(5, 4);
    for (let i = 0; i < 5; i++) assert.equal(h.push(Quality.POOR), false, "warm-up " + i);
    assert.equal(h.push(Quality.POOR), false);
    assert.equal(h.push(Quality.POOR), false);
    assert.equal(h.push(Quality.POOR), false);
    assert.equal(h.push(Quality.POOR), true, "the fourth");
    for (let i = 0; i < 20; i++) assert.equal(h.push(Quality.POOR), false, "once");
    h.reset();
    for (let i = 0; i < 8; i++) assert.equal(h.push(Quality.POOR), false);
    assert.equal(h.push(Quality.POOR), true, "a new session, a new hint");
});

test("hint: a good second, or amber, breaks the run; a busy bar does not count", () => {
    const h = new Hint(0, 4);
    h.push(Quality.POOR); h.push(Quality.POOR); h.push(Quality.POOR);
    assert.equal(h.push(Quality.FAIR), false);
    h.push(Quality.POOR); h.push(Quality.POOR); h.push(Quality.POOR);
    assert.equal(h.push(Quality.POOR, true), false, "busy");
    assert.equal(h.push(Quality.POOR), true, "the run was kept for the bar to be free");
});

test("tighter: the next limit of the data to offer, 2 Mbit/s first", () => {
    const limits = [0, 8000, 4000, 2000, 1000];
    assert.equal(tighter(limits, 0), 2000);
    assert.equal(tighter(limits, 8000), 2000);
    assert.equal(tighter(limits, 4000), 2000);
    assert.equal(tighter(limits, 2000), 1000);
    assert.equal(tighter(limits, 1000), undefined);
});

// ── the tries after a break ──

test("tries: a machine that welcomes and closes at once does not begin the tries anew each time", () => {
    let now = 0;
    const t = new Tries(() => now);
    assert.equal(t.next(), 1);
    for (let i = 2; i <= 10; i++) {
        t.welcomed();
        now += 500; // it closes a moment after its welcome
        t.broke();
        assert.equal(t.next(), i, "the count goes on");
    }
});

test("tries: a session that lived a while begins them anew", () => {
    let now = 0;
    const t = new Tries(() => now);
    t.next(); t.next(); t.next();
    t.welcomed();
    now += STEADY_MS - 1;
    t.broke();
    assert.equal(t.n, 3, "not yet a lasting one");
    t.welcomed();
    now += STEADY_MS;
    t.broke();
    assert.equal(t.n, 0);
    assert.equal(t.next(), 1);
    t.broke(); // a break with no welcome before it changes nothing
    assert.equal(t.n, 1);
    t.reset();
    assert.equal(t.n, 0);
});

// ── the transfer the page knows of ──

test("going: the files of the box wait for the transfer that goes, and ask for themselves when it ends", () => {
    const g = new Going();
    assert.equal(g.brought(), true, "nothing goes: asked at once");
    assert.equal(g.told(true), false);
    assert.equal(g.busy, true);
    assert.equal(g.brought(), false, "a transfer goes: they wait");
    assert.equal(g.told(false), true, "it ended: now");
    assert.equal(g.told(false), false, "once");
});

test("going: a session that ends in the middle of a transfer takes it with it", () => {
    const g = new Going();
    g.told(true);
    g.brought();
    g.reset(); // the link broke, the worker told no end
    assert.equal(g.busy, false, "a drop is taken again");
    assert.equal(g.told(false), false, "what waited is gone");
    assert.equal(g.brought(), true);
});

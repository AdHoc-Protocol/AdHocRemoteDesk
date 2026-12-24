// The channel of datagrams ( src/lossy.ts ): the format, the parser that takes any bytes, the newest wins, the limits, and the page's
// end of the channel with its clock and its channel given: the fallback to the stream, the copies of a position, no timers left
// running when nothing goes on. No browser is run. Run by `npm test` ( ./run.mjs ).

import { test } from "node:test";
import assert from "node:assert/strict";
import * as L from "../src/lossy";
import { Bucket, Datagrams, Kind, MAX_AUDIO, MAX_DATAGRAM, Newest, REPEATS, VERSION, HELLOS, HELLO_EVERY, type Sinks, type Spot } from "../src/lossy";

const spot = (x: number, y: number): Spot => ({ x, y, screen: 3 });

/** A small generator: the tests do not depend on the system for their random bytes. */
function random(seed: number): () => number {
    let s = seed >>> 0 || 1;
    return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s; };
}

test("every kind goes round, and has the size the host has", () => {
    const audio = new Uint8Array(300).fill(7);
    assert.deepEqual(L.parse(L.hello(5)), { kind: Kind.HELLO, seq: 5, version: VERSION });
    assert.deepEqual(L.parse(L.pointer(0xFFFFFFFF, spot(65535, 0))), { kind: Kind.POINTER, seq: 0xFFFFFFFF, at: spot(65535, 0) });
    assert.deepEqual(L.parse(L.cursor(9, undefined)), { kind: Kind.CURSOR, seq: 9, at: undefined });
    assert.deepEqual(L.parse(L.cursor(10, spot(1, 2))), { kind: Kind.CURSOR, seq: 10, at: spot(1, 2) });
    const a = L.parse(L.audio(11, audio));
    assert.equal(a?.kind, Kind.AUDIO);
    assert.deepEqual(a?.kind === Kind.AUDIO ? [...a.data] : [], [...audio]);
    assert.equal(L.pointer(0, spot(1, 1)).length, 10);
    assert.equal(L.cursor(0, spot(1, 1)).length, 11);
    assert.equal(L.cursor(0, undefined).length, 11);
    // the bytes the host writes: kind 3, number 1, x = 0x1234, y = 0x5678, display 2
    assert.deepEqual([...L.pointer(1, { x: 0x1234, y: 0x5678, screen: 2 })], [3, 0, 0, 0, 1, 0x12, 0x34, 0x56, 0x78, 2]);
});

test("the parser is strict", () => {
    const good = L.pointer(5, spot(10, 20));
    assert.ok(L.parse(good));
    assert.equal(L.parse(good.subarray(0, 9)), undefined);
    assert.equal(L.parse(new Uint8Array([...good, 0])), undefined);
    assert.equal(L.parse(new Uint8Array(0)), undefined);
    assert.equal(L.parse(new Uint8Array([3, 0, 0, 0])), undefined);
    for (const kind of [0, 6, 7, 99, 255]) assert.equal(L.parse(Uint8Array.from(good, (v, i) => i === 0 ? kind : v)), undefined, `kind ${kind}`);
    assert.equal(L.parse(Uint8Array.from(good, (v, i) => i === 9 ? 16 : v)), undefined, "a display past 15");
    assert.equal(L.parse(Uint8Array.from(L.cursor(0, spot(1, 1)), (v, i) => i === 5 ? 2 : v)), undefined, "the flags");
    assert.equal(L.parse(new Uint8Array([Kind.AUDIO, 0, 0, 0, 0])), undefined, "no sound");
    assert.ok(L.parse(L.audio(0, new Uint8Array(MAX_AUDIO).fill(1))));
    assert.equal(L.parse(new Uint8Array(5 + MAX_AUDIO + 1).fill(5)), undefined);
    assert.equal(L.parse(new Uint8Array(MAX_DATAGRAM + 1).fill(5)), undefined);
});

test("random bytes never throw, and bent datagrams neither", () => {
    const r = random(0x9E3779B9);
    let taken = 0;
    for (let i = 0; i < 200_000; i++) {
        const b = new Uint8Array(r() % 1500);
        for (let k = 0; k < b.length; k++) b[k] = r() & 255;
        if (i % 3 === 0 && b.length > 0) b[0] = 1 + r() % 5;
        if (L.parse(b)) taken++;
    }
    assert.ok(taken > 0);
    const audio = new Uint8Array(40).fill(9);
    for (const d of [L.hello(1), L.pointer(2, spot(1, 2)), L.cursor(3, spot(3, 4)), L.audio(4, audio)]) {
        for (let cut = 0; cut <= d.length; cut++) L.parse(d.subarray(0, cut));
        for (let at = 0; at < d.length; at++) for (const v of [0, 1, 2, 15, 16, 127, 128, 255]) L.parse(Uint8Array.from(d, (x, i) => i === at ? v : x));
    }
    // through the receiver, its limits off by a clock that moves: nothing throws
    const g = new Datagrams({ send: () => true, later: () => () => undefined, now: () => 0 }, { cursor() {}, audio() {}, live() {} });
    g.channel(true);
    for (let i = 0; i < 20_000; i++) {
        const b = new Uint8Array(r() % 64);
        for (let k = 0; k < b.length; k++) b[k] = r() & 255;
        g.receive(b);
    }
});

test("the newest wins, the numbers wrap round", () => {
    const n = new Newest();
    assert.equal(n.take(10), 0);
    assert.equal(n.take(11), 0);
    assert.equal(n.take(11), undefined); // a copy
    assert.equal(n.take(9), undefined); // late
    assert.equal(n.take(14), 2); // 12 and 13 went missing
    assert.equal(n.take(13), undefined);
    const w = new Newest();
    assert.equal(w.take(0xFFFFFFFE), 0);
    assert.equal(w.take(0xFFFFFFFF), 0);
    assert.equal(w.take(0), 0); // after the largest comes 0
    assert.equal(w.take(0xFFFFFFFF), undefined);
    assert.equal(w.take(2), 1);
    assert.equal(w.take((2 + 2 ** 31) >>> 0), undefined); // more than half the range ahead: a late one
});

test("the bucket pays, refills, and refuses a flood", () => {
    const b = new Bucket(10, 5);
    for (let i = 0; i < 5; i++) assert.ok(b.pay(0, 1));
    assert.ok(!b.pay(0, 1));
    assert.ok(b.pay(100, 1));
    assert.ok(!b.pay(100, 1));
    assert.ok(b.pay(10_000, 5));
    assert.ok(!b.pay(10_000, 1));
});

/** The page's end with a clock and a channel of its own: what it sent, what it told the session. */
function rig() {
    let now = 0, next = 1;
    const due = new Map<number, { at: number; run: () => void }>();
    const sent: Uint8Array[] = [];
    const told = { cursor: [] as (Spot | undefined)[], audio: [] as { data: number[]; lost: number; seq: number }[], live: [] as boolean[] };
    let channelFull = false;
    const sinks: Sinks = { cursor: at => told.cursor.push(at), audio: (data, lost, seq) => told.audio.push({ data: [...data], lost, seq }), live: on => told.live.push(on) };
    const g = new Datagrams({
        send: b => { if (channelFull) return false; sent.push(b.slice()); return true; },
        later: (ms, run) => { const id = next++; due.set(id, { at: now + ms, run }); return () => due.delete(id); },
        now: () => now,
    }, sinks);
    const advance = (ms: number) => {
        const to = now + ms;
        for (;;) {
            let first: [number, { at: number; run: () => void }] | undefined;
            for (const e of due) if (e[1].at <= to && (!first || e[1].at < first[1].at)) first = e;
            if (!first) break;
            due.delete(first[0]);
            now = first[1].at;
            first[1].run();
        }
        now = to;
    };
    return { g, sent, told, advance, waiting: () => due.size, full: (on: boolean) => { channelFull = on; }, at: () => now, kinds: () => sent.map(b => b[0]) };
}

test("nothing goes on a channel that is not up: the caller sends on the stream", () => {
    const r = rig();
    assert.equal(r.g.live, false);
    assert.equal(r.g.pointer(spot(1, 1)), false);
    assert.equal(r.g.audio(new Uint8Array([1, 2])), false);
    r.g.channel(true); // open, but the machine has not answered
    assert.equal(r.g.live, false);
    assert.equal(r.g.pointer(spot(1, 1)), false);
    assert.equal(r.g.audio(new Uint8Array([1, 2])), false);
    assert.deepEqual(r.kinds(), [Kind.HELLO]);
});

test("Hello is sent again until the machine answers, and not more than HELLOS times: a machine that does not know the channel costs nothing", () => {
    const r = rig();
    r.g.channel(true);
    r.advance(HELLO_EVERY * (HELLOS + 5));
    assert.equal(r.sent.length, HELLOS);
    assert.ok(r.sent.every(b => b[0] === Kind.HELLO));
    assert.equal(r.waiting(), 0); // no timer left
    assert.equal(r.g.pointer(spot(5, 5)), false);
    // the numbers go up
    assert.deepEqual(r.sent.map(b => L.parse(b)!.seq), [...Array(HELLOS).keys()]);
});

test("Ready makes it live; a Ready of another version does not; Hello stops", () => {
    const r = rig();
    r.g.channel(true);
    r.g.receive(Uint8Array.from(L.hello(0), (v, i) => i === 0 ? Kind.READY : i === 5 ? VERSION + 1 : v));
    assert.equal(r.g.live, false);
    r.g.receive(Uint8Array.from(L.hello(0), (v, i) => i === 0 ? Kind.READY : v));
    assert.equal(r.g.live, true);
    assert.deepEqual(r.told.live, [true]);
    const before = r.sent.length;
    r.advance(5000);
    assert.equal(r.sent.length, before); // no more Hello
    assert.equal(r.waiting(), 0);
});

function live() {
    const r = rig();
    r.g.channel(true);
    r.g.receive(Uint8Array.from(L.hello(0), (v, i) => i === 0 ? Kind.READY : v));
    r.sent.length = 0;
    return r;
}

test("the pointer: newest, told again at 30, 80 and 250 ms, then silent", () => {
    const r = live();
    assert.equal(r.g.pointer(spot(10, 10)), true);
    assert.equal(r.sent.length, 1);
    assert.equal(r.g.pointer(spot(10, 10)), true); // the same: nothing new
    assert.equal(r.sent.length, 1);
    r.advance(REPEATS[0]! - 1);
    assert.equal(r.sent.length, 1);
    r.advance(1);
    assert.equal(r.sent.length, 2);
    r.advance(REPEATS[1]!);
    assert.equal(r.sent.length, 3);
    r.advance(REPEATS[2]!);
    assert.equal(r.sent.length, 4);
    r.advance(60_000);
    assert.equal(r.sent.length, 4); // three copies and no more
    assert.equal(r.waiting(), 0); // and no timer: an idle page does not wake
    const all = r.sent.map(b => L.parse(b)!);
    assert.deepEqual(all.map(d => d.seq), [0, 1, 2, 3]);
    assert.ok(all.every(d => d.kind === Kind.POINTER && d.at.x === 10));
    // a move in the middle of the copies: the old copies stop, the new position has its own
    r.g.pointer(spot(20, 20));
    r.advance(10);
    r.g.pointer(spot(30, 30));
    r.advance(60_000);
    const last = r.sent.slice(4).map(b => L.parse(b)!);
    assert.deepEqual(last.map(d => d.kind === Kind.POINTER && d.at.x), [20, 30, 30, 30, 30]);
});

test("the sound of the microphone goes as datagrams, each with its number", () => {
    const r = live();
    for (let i = 0; i < 3; i++) assert.equal(r.g.audio(new Uint8Array([i + 1, 2, 3])), true);
    assert.deepEqual(r.sent.map(b => L.parse(b)!.seq), [0, 1, 2]);
    assert.equal(r.g.audio(new Uint8Array(0)), true); // not a packet: nothing sent, and not for the stream
    assert.equal(r.g.audio(new Uint8Array(MAX_AUDIO + 1)), true);
    assert.equal(r.sent.length, 3);
});

test("the pointer and the sound of the machine: the newest wins, the gaps are told", () => {
    const r = live();
    const cursor = (seq: number, at: Spot | undefined) => r.g.receive(L.cursor(seq, at));
    cursor(5, spot(1, 1));
    cursor(7, spot(2, 2));
    cursor(6, spot(9, 9)); // late
    cursor(7, spot(3, 3)); // a copy
    cursor(8, undefined); // hidden
    assert.deepEqual(r.told.cursor, [spot(1, 1), spot(2, 2), undefined]);
    assert.equal(r.g.counts.late, 2);
    assert.equal(r.g.counts.lost, 1);
    const audio = (seq: number, b: number) => r.g.receive(L.audio(seq, new Uint8Array([b])));
    audio(100, 1);
    audio(102, 2);
    audio(150, 3);
    audio(149, 4);
    assert.deepEqual(r.told.audio, [{ data: [1], lost: 0, seq: 100 }, { data: [2], lost: 1, seq: 102 }, { data: [3], lost: 3, seq: 150 }]);
    // what the machine's kinds are not: a page does not take the page's own
    r.g.receive(L.pointer(1, spot(1, 1)));
    r.g.receive(L.hello(1));
    assert.equal(r.told.cursor.length, 3);
});

test("before Ready the datagrams of the machine are not taken", () => {
    const r = rig();
    r.g.channel(true);
    r.g.receive(L.cursor(1, spot(1, 1)));
    r.g.receive(L.audio(1, new Uint8Array([1])));
    assert.equal(r.told.cursor.length + r.told.audio.length, 0);
});

test("a flood from the machine is cut by the rate; what is not a datagram is counted", () => {
    const r = live();
    for (let i = 0; i < 5000; i++) r.g.receive(L.cursor(i, spot(i & 0xFFFF, 1)));
    assert.ok(r.told.cursor.length <= 300 + 2, `${r.told.cursor.length} taken`);
    assert.ok(r.g.counts.refused >= 4000);
    r.advance(10_000);
    r.g.receive(new Uint8Array([1, 2, 3]));
    assert.equal(r.g.counts.refused >= 4001, true);
});

test("the channel closes: the sources go back to the stream at once, timers are gone", () => {
    const r = live();
    r.g.pointer(spot(4, 4)); // copies are due
    assert.equal(r.waiting(), 1);
    r.g.channel(false);
    assert.equal(r.g.live, false);
    assert.deepEqual(r.told.live, [true, false]);
    assert.equal(r.waiting(), 0);
    assert.equal(r.g.pointer(spot(5, 5)), false);
    assert.equal(r.g.audio(new Uint8Array([1])), false);
    r.advance(10_000);
    assert.equal(r.sent.length, 1); // what was sent stays: nothing after the close
    // it does not come back: a channel that closed is gone
    r.g.channel(true);
    assert.equal(r.g.live, false);
    r.g.receive(Uint8Array.from(L.hello(0), (v, i) => i === 0 ? Kind.READY : v));
    assert.equal(r.g.live, false);
});

test("a channel that is full drops the datagram and says so; the position still comes by its copies", () => {
    const r = live();
    r.full(true);
    assert.equal(r.g.pointer(spot(7, 7)), true); // taken: not for the stream either
    assert.equal(r.g.counts.dropped, 1);
    r.full(false);
    r.advance(REPEATS[0]!);
    assert.equal(r.sent.length, 1);
    assert.deepEqual((L.parse(r.sent[0]!) as { at: Spot }).at, spot(7, 7));
});

test("close ends it for good", () => {
    const r = live();
    r.g.close();
    assert.equal(r.g.live, false);
    assert.deepEqual(r.told.live, [true, false]);
    r.g.close();
    assert.deepEqual(r.told.live, [true, false]); // told once
});

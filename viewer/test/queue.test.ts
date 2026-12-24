// The queue of a transfer of files ( src/worker/queue.ts ): the window of files without an answer, the answers matched to the files in
// order - merged, failed in the middle, cancelled - and the answers of the files that come, kept in order. Run by `npm test` ( ./run.mjs ).

import { test } from "node:test";
import assert from "node:assert/strict";
import { Answers, Following, MAX_BYTES, MAX_FILES, Sending, Tally, Window } from "../src/worker/queue";

const MIB = 1024 * 1024;
test("window: 64 files at most, the 65th waits for an answer", () => {
    const w = new Window<{ size: number }>();
    for (let i = 0; i < MAX_FILES; i++) {
        assert.ok(w.fits(1), `file ${i}`);
        w.add({ size: 1 });
    }
    assert.equal(w.count, 64);
    assert.equal(w.fits(1), false);
    w.ok(1);
    assert.ok(w.fits(1));
});

test("window: 64 MiB at most, counted by the bytes of the files without an answer", () => {
    const w = new Window<{ size: number }>();
    w.add({ size: 40 * MIB });
    assert.ok(w.fits(24 * MIB), "exactly 64 MiB fits");
    assert.equal(w.fits(24 * MIB + 1), false);
    w.add({ size: 24 * MIB });
    assert.equal(w.bytes, MAX_BYTES);
    assert.equal(w.fits(1), false);
    w.ok(1); // the first one is answered: its 40 MiB are free
    assert.equal(w.bytes, 24 * MIB);
    assert.ok(w.fits(40 * MIB));
    assert.equal(w.fits(40 * MIB + 1), false);
});

test("window: a file bigger than the window goes alone, and only when nothing waits", () => {
    const w = new Window<{ size: number }>();
    assert.ok(w.fits(200 * MIB));
    w.add({ size: 1 });
    assert.equal(w.fits(200 * MIB), false);
    w.ok(1);
    assert.ok(w.fits(200 * MIB));
    w.add({ size: 200 * MIB });
    assert.equal(w.fits(1), false, "nothing goes behind it before its answer");
    w.ok(undefined);
    assert.ok(w.fits(1));
    assert.equal(w.bytes, 0);
});

test("window: an answer for more files than wait covers only the ones that wait", () => {
    const w = new Window<{ size: number }>();
    w.add({ size: 5 });
    w.add({ size: 7 });
    assert.equal(w.ok(10).length, 2);
    assert.equal(w.bytes, 0);
    assert.equal(w.ok(1).length, 0);
    assert.equal(w.fail(), undefined);
});

test("sending: Success with no count answers one file, with a count, that many in order", () => {
    const s = new Sending<string>(5);
    for (const n of ["a", "b", "c", "d", "e"]) s.send(n, 10);
    assert.deepEqual(s.success(undefined).map(f => f.name), ["a"]);
    assert.deepEqual(s.success(3).map(f => f.name), ["b", "c", "d"]);
    assert.equal(s.tally.saved, 4);
    assert.equal(s.savedBytes, 40);
    assert.deepEqual(s.success(1).map(f => f.name), ["e"]);
    assert.ok(s.window.empty);
    assert.equal(s.tally.failed, 0);
});

test("sending: an Error in the middle fails only the first file that waits; the files after it are answered", () => {
    const s = new Sending<string>(5);
    for (const n of ["a", "b", "c", "d", "e"]) s.send(n, 10);
    s.success(2); // a, b
    const failed = s.failure("denied", 13); // c
    assert.equal(failed?.name, "c");
    assert.equal(failed?.answered, true);
    s.success(2); // d, e
    assert.equal(s.tally.saved, 4);
    assert.deepEqual(s.tally.failures, [{ name: "c", why: "denied", code: 13 }]);
    assert.ok(s.window.empty);
    assert.equal(s.failure("late", -1), undefined, "an answer with no file waiting is nothing");
});

test("sending: several Errors, each for the next file that waits, in order", () => {
    const s = new Sending<string>(4);
    for (const n of ["a", "b", "c", "d"]) s.send(n, 1);
    s.failure("x", -1);
    s.success(1);
    s.failure("y", 5);
    s.success(1);
    assert.deepEqual(s.tally.failures.map(f => f.name), ["a", "c"]);
    assert.equal(s.tally.saved, 2);
});

test("sending: CANCELED ends the group - the files that waited have no answer and are neither saved nor failed", () => {
    const s = new Sending<string>(4);
    for (const n of ["a", "b", "c"]) s.send(n, 10);
    s.success(1);
    const lost = s.end();
    assert.deepEqual(lost.map(f => f.name), ["b", "c"]);
    assert.ok(s.window.empty);
    assert.equal(s.window.bytes, 0);
    assert.equal(s.tally.saved, 1);
    assert.equal(s.tally.failed, 0);
    // an answer that still comes does nothing
    assert.equal(s.success(2).length, 0);
});

test("sending: the page gives up the file it sent last: no answer is waited for, and the next ones go on", () => {
    const s = new Sending<string>(3);
    s.send("a", 10);
    const b = s.send("b", 20);
    assert.ok(s.abandon(b, "io", -1));
    assert.equal(s.window.count, 1);
    assert.equal(s.window.bytes, 10);
    s.send("c", 5);
    s.success(2);
    assert.equal(s.tally.saved, 2);
    assert.deepEqual(s.tally.failures.map(f => f.name), ["b"]);
    // not the last, or answered already: not given up
    const d = s.send("d", 1);
    s.send("e", 1);
    assert.equal(s.abandon(d, "io", -1), false);
    s.success(2);
    assert.equal(s.abandon(d, "io", -1), false);
});

test("a pipeline: the sender never has more than 64 files or 64 MiB without an answer, and every file gets one answer in order", () => {
    // 300 files of 3 MiB: the bytes allow 21, the files 64; 100 of 1 MiB: the files limit it
    const sizes = [...Array(300).fill(3 * MIB), ...Array(100).fill(MIB)];
    const s = new Sending<string>(sizes.length);
    let sentAll = 0, answered = 0, peakFiles = 0, peakBytes = 0, stalls = 0;
    const answerOrder: string[] = [];
    while (answered < sizes.length) {
        if (sentAll < sizes.length && s.window.fits(sizes[sentAll]!)) {
            s.send("f" + sentAll, sizes[sentAll]!);
            sentAll++;
            peakFiles = Math.max(peakFiles, s.window.count);
            peakBytes = Math.max(peakBytes, s.window.bytes);
            continue;
        }
        // the window is full: an answer comes - one or merged - and, now and then, an Error
        stalls++;
        const n = 1 + stalls % 4;
        if (stalls % 7 === 0) {
            const f = s.failure("denied", -1)!;
            answerOrder.push(f.name);
            answered++;
        } else {
            for (const f of s.success(n)) { answerOrder.push(f.name); answered++; }
        }
    }
    assert.ok(peakFiles <= MAX_FILES, "files " + peakFiles);
    assert.ok(peakBytes <= MAX_BYTES, "bytes " + peakBytes);
    assert.ok(peakFiles > 1, "the files are pipelined: more than one waits");
    assert.deepEqual(answerOrder, sizes.map((_, i) => "f" + i), "the answers are in the order of the files");
    assert.equal(s.tally.answered, sizes.length);
    assert.ok(s.window.empty);
});

test("tally: counts, and the unknown total", () => {
    const t = new Tally<string>();
    assert.equal(t.total, 0);
    t.ok();
    t.ok(2);
    t.fail({ name: "a", why: "x", code: -1 });
    assert.equal(t.saved, 3);
    assert.equal(t.failed, 1);
    assert.equal(t.answered, 4);
});

test("answers: successes that follow one another are one Success with a count", () => {
    const a = new Answers<number>();
    const ids = [a.open(), a.open(), a.open()];
    for (const id of ids) a.ok(id);
    assert.deepEqual(a.take(), [{ ok: 3 }]);
    assert.deepEqual(a.take(), []);
    assert.ok(a.settled);
});

test("answers: files finished out of order are answered in the order of the files", () => {
    const a = new Answers<number>();
    const [x, y, z] = [a.open(), a.open(), a.open()] as [number, number, number];
    a.ok(z);
    a.ok(y);
    assert.deepEqual(a.take(), [], "the first file is not finished: nothing goes");
    assert.equal(a.settled, false);
    a.ok(x);
    assert.deepEqual(a.take(), [{ ok: 3 }]);
});

test("answers: an Error in the middle splits the successes; the files after it are answered too", () => {
    const a = new Answers<number>();
    const ids = [a.open(), a.open(), a.open(), a.open(), a.open()];
    a.ok(ids[0]!);
    a.ok(ids[1]!);
    a.fail(ids[2]!, 3);
    a.ok(ids[3]!);
    a.ok(ids[4]!);
    assert.deepEqual(a.take(), [{ ok: 2 }, { failed: 3 }, { ok: 2 }]);
});

test("answers: a part waits for the file that is not finished, and goes when it is", () => {
    const a = new Answers<number>();
    const ids = [a.open(), a.open(), a.open()];
    a.ok(ids[0]!);
    assert.deepEqual(a.take(), [{ ok: 1 }]);
    a.ok(ids[2]!);
    assert.deepEqual(a.take(), []);
    a.fail(ids[1]!, 4);
    assert.deepEqual(a.take(), [{ failed: 4 }, { ok: 1 }]);
    // ids go on after files were taken
    const next = a.open();
    a.ok(next);
    assert.deepEqual(a.take(), [{ ok: 1 }]);
});

test("answers: a file the machine failed itself is not answered", () => {
    const a = new Answers<number>();
    const ids = [a.open(), a.open(), a.open()];
    a.ok(ids[0]!);
    a.skip(ids[1]!);
    a.ok(ids[2]!);
    // the skipped file does not split the successes: one Success covers files that follow one another in the answers owed
    assert.deepEqual(a.take(), [{ ok: 2 }]);
});

test("answers: the group is cancelled - nothing is owed any more", () => {
    const a = new Answers<number>();
    const x = a.open();
    a.ok(a.open());
    a.clear();
    assert.deepEqual(a.take(), []);
    assert.ok(a.settled);
    a.ok(x); // a late file of the group that ended
    assert.deepEqual(a.take(), []);
    const y = a.open();
    a.fail(y, 1);
    assert.deepEqual(a.take(), [{ failed: 1 }]);
});

test("following: the group ends with the file that has none after it", () => {
    const f = new Following();
    f.next(2);
    assert.deepEqual([f.at, f.of, f.over, f.known], [1, 3, false, true]);
    f.next(1);
    f.next(0);
    assert.deepEqual([f.at, f.of, f.over, f.known], [3, 3, true, true]);
});

test("following: a machine that tells none ( 1.0 ) - the end is not known", () => {
    const f = new Following();
    f.next(undefined);
    assert.deepEqual([f.at, f.of, f.over, f.known], [1, 0, false, false]);
});

test("a single file", () => {
    const f = new Following();
    f.next(0);
    assert.deepEqual([f.at, f.of, f.over, f.known], [1, 1, true, true]);
});

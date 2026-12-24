// The queue of a transfer, as the protocol has it ( RemoteDesk.cs, `FileTransfer` ): the pieces that need no browser, so they are tested.
//
// Files go in groups. The sender sends the next `Metadata` before the answer for the file before it arrives; at most `MAX_FILES`
// files and `MAX_BYTES` bytes are without an answer. Each file gets exactly one answer, in the order of the files: `Success` ( alone, or
// merged: `count` files ) or `Error`. An `Error` of any kind but `CANCELED` fails the file it belongs to, the files after it go on.

/** The most files a sender keeps without an answer. */
export const MAX_FILES = 64;
/** The most bytes of the files a sender keeps without an answer. */
export const MAX_BYTES = 64 * 1024 * 1024;

/**
 * The sender's side: the files sent that wait for their answer. A file goes when it fits the window; one that is bigger than the window
 * goes alone, when nothing waits.
 */
export class Window<T extends { size: number }> {
    private list: T[] = [];
    private held = 0;

    constructor(readonly maxFiles = MAX_FILES, readonly maxBytes = MAX_BYTES) {}

    /** How many files wait for an answer. */
    get count(): number { return this.list.length; }
    /** The bytes of the files that wait, as their `Metadata` told. */
    get bytes(): number { return this.held; }
    get empty(): boolean { return this.list.length === 0; }

    /** The next file of `size` bytes may be sent now. */
    fits(size: number): boolean {
        return this.list.length === 0 || (this.list.length < this.maxFiles && this.held + size <= this.maxBytes);
    }

    /** `item` is sent ( its `Metadata` goes ): it waits for its answer. */
    add(item: T): void {
        this.list.push(item);
        this.held += item.size;
    }

    /** The first file that waits - the one the next answer is for. */
    first(): T | undefined { return this.list[0]; }

    /** The last file sent - the one that may be going out still. */
    last(): T | undefined { return this.list[this.list.length - 1]; }

    /** `Success` for `count` files ( absent: 1 ): the files it covers, in order. More than wait: the ones that wait - a machine that says more is wrong, and nothing else is answered. */
    ok(count: number | undefined): T[] {
        return this.take(count === undefined ? 1 : count);
    }

    /** `Error` ( not `CANCELED` ): the file it belongs to; none - nothing waits. */
    fail(): T | undefined {
        return this.take(1)[0];
    }

    /** The sender gives up the file it sent last, in the middle of it: it needs no answer, and does not wait any more. */
    dropLast(): T | undefined {
        const item = this.list.pop();
        if (item) this.held -= item.size;
        return item;
    }

    /** The group ends ( `CANCELED`, or the session ): all that wait. */
    clear(): T[] {
        return this.take(this.list.length);
    }

    private take(n: number): T[] {
        const out = this.list.splice(0, Math.max(0, Math.min(n, this.list.length)));
        for (const item of out) this.held -= item.size;
        return out;
    }
}

/** A file that failed, and why - `code` is of the system of the machine, -1 - none. */
export interface Failed<W = number> { name: string; why: W; code: number }

/** What a group has come to: for the line of the page. */
export class Tally<W = number> {
    saved = 0;
    readonly failures: Failed<W>[] = [];

    /** `total` - the files of the group, 0 - not known. */
    constructor(public total = 0) {}

    get failed(): number { return this.failures.length; }
    /** How many files have an answer. */
    get answered(): number { return this.saved + this.failures.length; }

    ok(count = 1): void { this.saved += count; }
    fail(failure: Failed<W>): void { this.failures.push(failure); }
}

/** A file sent and waiting for its answer. */
export interface Sent { name: string; size: number; answered: boolean }

/** The sender's side of a group: the window, and what the answers made of the files. */
export class Sending<W = number> {
    readonly window = new Window<Sent>();
    readonly tally: Tally<W>;
    /** The bytes of the files that were saved. */
    savedBytes = 0;

    constructor(total: number) {
        this.tally = new Tally<W>(total);
    }

    /** The `Metadata` of a file goes: it waits for its answer. */
    send(name: string, size: number): Sent {
        const file: Sent = { name, size, answered: false };
        this.window.add(file);
        return file;
    }

    /** `Success`, `count` files ( absent: 1 ): the files saved. */
    success(count: number | undefined): Sent[] {
        const files = this.window.ok(count);
        for (const file of files) {
            file.answered = true;
            this.savedBytes += file.size;
        }
        this.tally.ok(files.length);
        return files;
    }

    /** `Error`, not `CANCELED`: the first file that waits fails alone. */
    failure(why: W, code: number): Sent | undefined {
        const file = this.window.fail();
        if (!file) return undefined;
        file.answered = true;
        this.tally.fail({ name: file.name, why, code });
        return file;
    }

    /**
     * The page gives up `file`, the one it sent last, in the middle of it ( it cannot read it any more ): the machine does not answer
     * it. false - it has an answer already, or is not the last.
     */
    abandon(file: Sent, why: W, code: number): boolean {
        if (file.answered || this.window.last() !== file) return false;
        this.window.dropLast();
        file.answered = true;
        this.tally.fail({ name: file.name, why, code });
        return true;
    }

    /** The group ends before its answers ( `CANCELED`, a closed session ): the files that waited have no answer. */
    end(): Sent[] {
        return this.window.clear();
    }
}

/** One answer to send: `Success` for `ok` files, or `Error` of the file `failed`. */
export type Answer<E> = { ok: number } | { failed: E };

/**
 * The receiver's side: the answers of the files that came, in the order of the files. Files are finished in any order - one is written
 * longer than the next - but the answers go in the order of the files, the successes that follow one another merged in one.
 */
export class Answers<E> {
    private slots: ({ done: false } | { done: true; failed: E | undefined; skip: boolean })[] = [];
    /** The id of the first slot kept. */
    private base = 0;

    /** A file begins to come: its place in the answers; give it back to `ok`, `fail` or `skip`. */
    open(): number {
        this.slots.push({ done: false });
        return this.base + this.slots.length - 1;
    }

    /** The file is saved. */
    ok(id: number): void { this.set(id, undefined, false); }
    /** The file cannot be written: `Error` answers it. */
    fail(id: number, failed: E): void { this.set(id, failed, false); }
    /** The file needs no answer: the other side told it failed, so the answer would have no file there. */
    skip(id: number): void { this.set(id, undefined, true); }

    /** Files that came and wait for their place in the answers. */
    get pending(): number { return this.slots.length; }

    /** The answers that may go now: all that are in order, the successes merged. What is behind a file not yet finished stays. */
    take(): Answer<E>[] {
        const out: Answer<E>[] = [];
        let n = 0;
        while (n < this.slots.length) {
            const s = this.slots[n]!;
            if (!s.done) break;
            n++;
            if (s.skip) continue;
            if (s.failed !== undefined) out.push({ failed: s.failed });
            else {
                const last = out[out.length - 1];
                if (last && "ok" in last) last.ok++;
                else out.push({ ok: 1 });
            }
        }
        this.slots.splice(0, n);
        this.base += n;
        return out;
    }

    /** All the files that came have their place in the answers: none is still being written. */
    get settled(): boolean { return this.slots.every(s => s.done); }

    /** The group ends: nothing is answered any more. */
    clear(): void {
        this.base += this.slots.length;
        this.slots = [];
    }

    private set(id: number, failed: E | undefined, skip: boolean): void {
        const s = this.slots[id - this.base];
        if (s) this.slots[id - this.base] = { done: true, failed, skip };
    }
}

/** The files a group has by the `following` of the `Metadata`: the file number `at` ( 1 … ), of `of` - 0, not known. */
export class Following {
    at = 0;
    of = 0;
    /** The last `Metadata` of the group came: `following` was 0. */
    over = false;
    /** Every file told how many follow it. */
    known = true;

    /** The `Metadata` of the next file of the group; `following` - as it is there, undefined - absent. */
    next(following: number | undefined): void {
        this.at++;
        if (following === undefined) {
            this.known = false;
            return;
        }
        this.of = this.at + following;
        if (following === 0) this.over = true;
    }
}

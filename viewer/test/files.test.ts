// The files of the machine in the worker, against a machine that does not behave: one that sends what nobody asked for, more than it
// told, names that turn around, two files of one name at once. The packs come in as the transport hands them over; the folder the
// files are written in is a small one in memory. Run by `npm test` ( ./run.mjs ).

import { posted } from "./setup";
import { test, mock, describe, before, after } from "node:test";
import assert from "node:assert/strict";
import Viewer from "../protocol/gen/Viewer";
import Actor0 from "../protocol/gen/Session/Actor0";
import { start } from "../src/worker/files";
import { start as startBrowse } from "../src/worker/browse";
import { M, FileLine, FileWhy } from "../src/messages";

const Working = Actor0.State.Working;
const F = Viewer.FileTransfer;
const R = Working.OnReceived;
const N = null as any;

// ── a folder in memory ──

class Writer {
    chunks: Uint8Array[] = [];
    constructor(private readonly file: Mem) {}
    async write(bytes: Uint8Array) { this.chunks.push(bytes.slice()); }
    async close() { this.file.data = this.chunks; }
    async abort() {}
}
class Mem {
    kind = "file";
    data: Uint8Array[] = [];
    async createWritable() { return new Writer(this); }
}
const missing = () => Object.assign(new Error("not found"), { name: "NotFoundError" });
class Dir {
    kind = "directory";
    files = new Map<string, Mem>();
    dirs = new Map<string, Dir>();
    async getFileHandle(name: string, options?: { create?: boolean }) {
        let file = this.files.get(name);
        if (!file) {
            if (!options?.create) throw missing();
            this.files.set(name, file = new Mem());
        }
        return file;
    }
    async getDirectoryHandle(name: string, options?: { create?: boolean }) {
        let dir = this.dirs.get(name);
        if (!dir) {
            if (!options?.create) throw missing();
            this.dirs.set(name, dir = new Dir());
        }
        return dir;
    }
    async removeEntry(name: string) { this.files.delete(name); this.dirs.delete(name); }
    get empty() { return this.files.size === 0 && this.dirs.size === 0; }
}

// ── the machine, and the page that asks ──

const sent: string[] = [];
const transmitter = Working.ONE.transmitter as any;
for (const name of ["Success", "Error", "Metadata", "Data", "Done"]) transmitter["send_FileTransfer_" + name] = () => { sent.push(name); return true; };
for (const name of ["send_Viewer_ClipboardFilesRequest", "send_FileTransfer_RequestTransfer", "send_Viewer_FetchRequest"]) transmitter[name] = () => true;
const conn: any = { ext_connection: { isOpen: true } };
const later = (ms = 60) => new Promise(resolve => setTimeout(resolve, ms));

const metadata = (name: string, size: number, following?: number, clipboard = false) => {
    const pack = new F.Metadata();
    pack.filename = name;
    pack.size = size;
    pack.clipboard = clipboard;
    if (following !== undefined) pack.following = following;
    return pack;
};
const chunk = (n: number, byte = 7) => {
    const pack = new F.Data();
    pack.data_new(n).view().fill(byte);
    return pack;
};
/** A whole file comes: `Metadata`, its bytes, `Done`. */
const arrive = (name: string, size: number, following?: number, clipboard = false, byte = 7) => {
    R.FileTransfer_Metadata.notify(metadata(name, size, following, clipboard), conn, N, N);
    if (size > 0) R.FileTransfer_Data.notify(chunk(size, byte), conn, N, N);
    R.FileTransfer_Done.notify(conn, N, N);
};
const copiedOnMachine = (count: number) => {
    const pack = new Viewer.ClipboardFiles();
    pack.names = "a";
    pack.count = count;
    pack.bytes = 100;
    R.ClipboardFiles.notify(pack, conn, N, N);
};
const downloads = () => posted.filter(m => m.t === M.DOWNLOAD);
const lines = () => posted.filter(m => m.t === M.FILE_STATUS);

// The page is told of what the machine does wrong by the console, too: not here.
describe("the machine that does not behave", () => {
    before(() => { mock.method(console, "warn", () => undefined); });
    after(() => { mock.restoreAll(); });

    // ── H1: the machine sends nothing the page did not ask for ──

    test("unasked: a file the page did not ask for is not written into the receive folder", async () => {
        const root = new Dir();
        const files = start(conn, root as any);
        arrive("sub/evil.exe", 3, 0);
        await later();
        assert.ok(root.empty, "nothing was made in the folder");
        assert.equal(lines().length, 0, "the page was told of nothing");
        files.stop();
    });

    test("unasked: no file is handed to the page to be downloaded", async () => {
        posted.length = 0;
        const files = start(conn, undefined);
        arrive("run.bat", 3, 0);
        arrive("run2.bat", 3);
        await later();
        assert.equal(downloads().length, 0);
        assert.equal(lines().length, 0);
        files.stop();
    });

    test("unasked: a flood of `Metadata` makes no file and no folder", async () => {
        const root = new Dir();
        const files = start(conn, root as any);
        for (let i = 0; i < 1000; i++) R.FileTransfer_Metadata.notify(metadata(`d${i}/f`, 0, 1000 - i), conn, N, N);
        await later();
        assert.ok(root.empty);
        files.stop();
    });

    test("asked: the file comes when the page asked for it, and no other after it", async () => {
        posted.length = 0;
        const root = new Dir();
        const files = start(conn, root as any);
        files.request();
        arrive("wanted.txt", 3, 0);
        await later();
        assert.deepEqual([...root.files.keys()], ["wanted.txt"]);
        // the group is over: the machine has no more to send
        arrive("more.txt", 3, 0);
        await later();
        assert.deepEqual([...root.files.keys()], ["wanted.txt"]);
        files.stop();
    });

    test("asked: the files of a group told by `following` come, and a file past its end does not", async () => {
        const root = new Dir();
        const files = start(conn, root as any);
        files.begin(() => undefined);
        arrive("top/a.txt", 1, 1);
        arrive("top/b.txt", 1, 0);
        arrive("top/c.txt", 1, 0);
        await later();
        assert.deepEqual([...root.dirs.get("top")!.files.keys()].sort(), ["a.txt", "b.txt"]);
        files.stop();
    });

    test("asked: a request that was given up, or cancelled, takes no file any more", async () => {
        const root = new Dir();
        const files = start(conn, root as any);
        files.begin(() => undefined);
        files.release();
        arrive("late.txt", 1, 0);
        files.request();
        files.cancel();
        arrive("later.txt", 1, 0);
        await later();
        assert.ok(root.empty);
        files.stop();
    });

    test("asked: a machine that tells no `following` sends the next file of a folder soon after, not later", async () => {
        posted.length = 0;
        const root = new Dir();
        mock.timers.enable({ apis: ["setTimeout"] });
        try {
            const files = start(conn, root as any);
            files.begin(() => undefined);
            arrive("a.txt", 1);
            arrive("b.txt", 1);
            assert.ok(lines().some(m => m.name === "b.txt"), "the next file of the folder is taken");
            arrive("c.txt", 1);
            mock.timers.tick(10_000);
            arrive("d.txt", 1);
            assert.ok(!lines().some(m => m.name === "d.txt"), "a file long after the last is not");
            files.stop();
        } finally {
            mock.timers.reset();
        }
    });

    test("asked: after the page asked for a file, no file of the clipboard comes", async () => {
        posted.length = 0;
        const root = new Dir();
        const files = start(conn, root as any);
        files.request();
        arrive("pasted.txt", 1, 0, true);
        await later();
        assert.ok(root.empty);
        assert.equal(lines().filter(m => m.name === "pasted.txt").length, 0);
        files.stop();
    });

    test("asked: the files of the clipboard come when the page asked for them, and not as other files", async () => {
        posted.length = 0;
        const root = new Dir();
        const files = start(conn, root as any);
        arrive("early.txt", 1, 0, true); // nothing was asked yet
        copiedOnMachine(1);
        arrive("early2.txt", 1, 0, true); // the machine said what it has; the page did not ask for it
        files.clipboard();
        arrive("plain.txt", 1, 0, false); // asked for the clipboard: a file that is not of it is not what was asked
        arrive("copied.txt", 1, 0, true);
        await later();
        assert.deepEqual([...root.files.keys()], ["copied.txt"]);
        files.stop();
    });

    // ── M1: no more bytes than the machine told ──

    test("size: the file that grows past its size fails, and nothing of it is kept", async () => {
        posted.length = 0;
        sent.length = 0;
        const root = new Dir();
        const files = start(conn, root as any);
        files.request();
        R.FileTransfer_Metadata.notify(metadata("a.bin", 10, 0), conn, N, N);
        R.FileTransfer_Data.notify(chunk(6), conn, N, N);
        for (let i = 0; i < 100; i++) R.FileTransfer_Data.notify(chunk(65536), conn, N, N);
        R.FileTransfer_Done.notify(conn, N, N);
        await later(100);
        assert.ok(root.empty, "the half file is removed");
        assert.ok(sent.includes("Error"), "the machine is told");
        const failed = lines().filter(m => m.line === FileLine.FAILED);
        assert.ok(failed.length > 0);
        assert.equal(failed[0].why, FileWhy.PROTOCOL);
        files.stop();
    });

    test("size: without a folder the bytes are kept only up to the size, and the percent stays within 100", async () => {
        posted.length = 0;
        const files = start(conn, undefined);
        files.request();
        R.FileTransfer_Metadata.notify(metadata("a.bin", 10, 0), conn, N, N);
        for (let i = 0; i < 100; i++) R.FileTransfer_Data.notify(chunk(65536), conn, N, N);
        R.FileTransfer_Done.notify(conn, N, N);
        await later(100);
        assert.equal(downloads().length, 0, "no blob of the bytes that were not told");
        assert.ok(lines().every(m => m.n >= 0 && m.n <= 100), "percents: " + lines().map(m => m.n).slice(0, 5));
        files.stop();
    });

    test("size: a file of exactly its size is saved", async () => {
        posted.length = 0;
        const files = start(conn, undefined);
        files.request();
        arrive("exact.bin", 10, 0);
        await later();
        assert.equal(downloads().length, 1);
        assert.equal(downloads()[0].blob.size, 10);
        files.stop();
    });

    // ── M2: the name is cleaned whatever the page does with it ──

    test("name: a name with controls and turned text is cleaned before the page saves it", async () => {
        posted.length = 0;
        const files = start(conn, undefined);
        files.request();
        arrive("x\u202Etxt.exe\u0000", 1, 0);
        await later();
        assert.equal(downloads()[0]?.name, "xtxt.exe");
        files.stop();
    });

    test("name: the path of a file of a folder is kept, cleaned, for the page that saves it", async () => {
        posted.length = 0;
        const files = start(conn, undefined);
        files.begin(() => undefined);
        arrive("top\\x/sub:/a\u200E.txt", 1, 0);
        await later();
        assert.equal(downloads()[0]?.name, "topx/sub/a.txt");
        files.stop();
    });

    test("name: a path that leaves its folder is refused, with or without a receive folder", async () => {
        for (const root of [undefined, new Dir()]) {
            posted.length = 0;
            const files = start(conn, root as any);
            files.request();
            arrive("a/../../b.txt", 1, 0);
            await later();
            assert.equal(downloads().length, 0);
            assert.ok(lines().some(m => m.line === FileLine.FAILED && m.why === FileWhy.PERMISSION));
            files.stop();
        }
    });

    // ── M5: two files of one name that come together ──

    test("same name: files of one name that come together are two files in the folder", async () => {
        const root = new Dir();
        const files = start(conn, root as any);
        files.begin(() => undefined);
        arrive("same.txt", 1, 2, false, 1);
        arrive("same.txt", 1, 1, false, 2);
        arrive("same.txt", 1, 0, false, 3);
        await later(150);
        assert.deepEqual([...root.files.keys()].sort(), ["same (2).txt", "same (3).txt", "same.txt"]);
        assert.deepEqual([...root.files.values()].map(f => f.data[0]![0]).sort(), [1, 2, 3]);
        files.stop();
    });

    // ── L5: a long list is no more arguments than a call takes ──

    test("fetch: the items of a folder of a hundred and fifty thousand names are queued", () => {
        const asked: string[] = [];
        transmitter.send_Viewer_FetchRequest = (r: any) => { asked.push(r.path); return true; };
        const moving: any = { begin: (ask: () => void) => { ask(); return true; }, watch: () => undefined, asking: () => false, release: () => undefined };
        const browse = startBrowse(conn, moving);
        const items = Array.from({ length: 150_000 }, (_, i) => ({ path: "p" + i, folder: false }));
        assert.doesNotThrow(() => browse.fetch(items));
        assert.equal(asked.length, 1);
        assert.equal(asked[0], "p0");
        browse.stop();
    });
});

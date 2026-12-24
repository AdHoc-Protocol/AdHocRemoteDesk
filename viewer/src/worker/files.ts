// Files between the page and the machine, in the worker, one transfer at a time: the protocol does not tell transfers apart.
//
// To the machine: the files the page posts are a group ( a drop, a paste, a picked list ). They go one after another - `Metadata`
// with `following`, `Data` in chunks of 64 KiB read from the File here, `Done` - and the next file goes without waiting for the answer
// for the one before: at most 64 files and 64 MiB wait for their answers ( ./queue.ts ). The answers come in the order of the files, a
// `Success` for one file or for `count` files, or an `Error`, which fails only its file. The user's Cancel, or a `CANCELED` of the
// machine, ends the group. No more than `AHEAD` chunks wait to be sent, so the input is not held behind a file. The machine writes
// each file to the Downloads folder of its user, or where the last drop said.
// A machine of version 1.0 answers each file at once and tells no `following`: it is the same order, a window that never holds more
// than one file.
// From the machine: the page asks, the user of the machine picks the file there. A folder, or the files of a paste, come as a group:
// `following` tells how many files come after this one, so the group ends with the file that has 0 ( a machine that tells none - 1.0 -
// sends each file as a group of its own, and ./browse.ts waits a while for the next ). Each file is answered, in order: the successes of
// files that came together are merged in one `Success` with `count`; a file that cannot be written fails only itself. With a receive folder - a folder the user chose, kept
// by the page - each chunk is written into the file at once, so a file takes no memory; a file that cannot be opened there, and every
// file when there is no such folder, is gathered here in chunks and the page saves the whole of it. How it goes is told to the page
// by codes: the page says it in its words.
// The machine sends nothing the page did not ask for: a `Metadata` is taken only after a request of the page ( `request`, `begin`,
// `clipboard` ), while a group is coming, or - from a machine that tells no `following` - just after a file of one; any other file is dropped, and
// a `Metadata` that says `clipboard` only after the page asked for the files copied there. A file has no more bytes than it told.
// The clipboard: files pasted here go the same way, each with its path and `clipboard` set, then `ClipboardFiles` - the machine puts
// them on its clipboard, and the page lets its paste go. Files copied on the machine are told by `ClipboardFiles`; the page asks for
// them, and they come one after another, each with its path.

import Viewer from "../../protocol/gen/Viewer";
import Session from "../../protocol/gen/Session/Connection";
import Actor0 from "../../protocol/gen/Session/Actor0";
import { M, FileLine, FileWhy, DropKind, type FileFailure, type PastedFile } from "../messages";
import { toPage } from "./page";
import { cleanPath, taken, unique } from "../names";
import { Answers, Following, Sending, Tally } from "./queue";

const Working = Actor0.State.Working;
const F = Viewer.FileTransfer;
const CHUNK = 64 * 1024;
/** A file is read from the disk in blocks of this size and cut into chunks: a read of each chunk is several times slower. */
const BLOCK = 1024 * 1024;
const AHEAD = 2; // 128 KiB at most in front of a key or an acknowledgement of a frame
/** A machine that tells no `following` sends the files of a folder one after another: the next one is taken this long after a file ended. */
const NEXT_MS = 3000;

export interface Files {
    /** Files to the Downloads folder of the machine, or under the target of the last drop; each with its path: one group. */
    send(files: PastedFile[]): void;
    /** The folder the files of the machine are written in; none - the page saves them. */
    folder(folder: FileSystemDirectoryHandle | undefined): void;
    /** Files pasted here: to the clipboard of the machine; `names` - what the user copied, on top. */
    paste(files: PastedFile[], names: string[]): void;
    /** The files copied on the machine come. */
    clipboard(): void;
    /** Asks the machine for a file: its user picks it. */
    request(): void;
    /**
     * Asks the machine for a file of its own choice - the file panel: `ask` sends the request. The line shows it, and a transfer that
     * begins meanwhile waits. false - one goes on.
     */
    begin(ask: () => void): boolean;
    /** The machine sent nothing for what `begin` asked: the wait is given up. */
    release(): void;
    /** A request of `begin` waits for the machine to begin to send. */
    asking(): boolean;
    /**
     * Told whenever a transfer begins or ends - what `M.FILE_STATUS` says as `busy`. `known` - the end was told by the machine
     * ( `following` ), not guessed: no file comes after it.
     */
    watch(fn: (busy: boolean, known: boolean) => void): void;
    /** Stops the transfer going on. */
    cancel(): void;
    stop(): void;
}

const kinds: Record<number, FileWhy> = {
    [F.Error.Kind.CANCELED]: FileWhy.CANCELLED,
    [F.Error.Kind.PROTOCOL_ERROR]: FileWhy.PROTOCOL,
    [F.Error.Kind.PERMISSION_DENIED]: FileWhy.PERMISSION,
    [F.Error.Kind.OUT_OF_DISK_SPACE]: FileWhy.DISK,
    [F.Error.Kind.IO_ERROR]: FileWhy.IO,
};

/** Why a transfer failed: `code` - the error of the system of the machine, -1 - none. */
interface Failure { why: FileWhy; code: number }
const CLOSED: Failure = { why: FileWhy.CLOSED, code: -1 };
const CANCELLED: Failure = { why: FileWhy.CANCELLED, code: -1 };
const ENDED: Failure = { why: FileWhy.ENDED, code: -1 };

/**
 * A file coming from the machine. `sink` - the file in the receive folder, `undefined` after it - there is none, or it could not be
 * opened: the chunks are kept in `chunks`. `writes` - the chunks written one after another; `dead` - nothing more is written: it
 * failed or stopped.
 */
interface Download {
    name: string;
    /** Its path as cleaned, `/` between the parts: what the page saves it by when the receive folder does not. */
    path: string;
    size: number;
    chunks: Uint8Array[];
    got: number;
    clipboard: boolean;
    sink: Promise<Sink | undefined>;
    writes: Promise<void>;
    dead: boolean;
    /** Its place among the answers of the group, and the group. */
    slot: number;
    group: Incoming;
    /** Its `Done` came. */
    received: boolean;
    /** It has its answer: saved, or failed. */
    settled: boolean;
}

/** The group of files coming from the machine: the answers it is owed, and what it has come to. */
interface Incoming {
    follow: Following;
    tally: Tally<FileWhy>;
    answers: Answers<number>;
    /** The last file of the group is there: the group ends when all of them have their answers. */
    closing: boolean;
    timer: ReturnType<typeof setTimeout> | undefined;
    /** The last file saved, for the line of a group of one. */
    lastName: string;
    lastGot: number;
    /** All the files of the group, if the machine told ( a paste ): 0 - not known. */
    bytes: number;
    got: number;
}

/** The files of a drop, a paste or a pick, as the page posted them; a paste ends with `ClipboardFiles`. */
interface Group { files: PastedFile[]; clipboard: boolean; names?: string[] }

/** The group going to the machine. */
interface Upload {
    out: Sending<FileWhy>;
    total: number;
    bytes: number;
    /** The file now going, 1 …; its name. */
    at: number;
    current: string;
    /** Bytes of the files sent. */
    sentBytes: number;
    /** The user cancelled; the machine cancelled. */
    cancelled: boolean;
    hostCancelled: boolean;
}

/** The group a line tells of: the file `at` of `of`, bytes in all and done, and how many files are saved and failed. */
interface Info { at: number; of: number; bytes: number; done: number; saved: number; failed: number }
const NONE: Info = { at: 0, of: 0, bytes: 0, done: 0, saved: 0, failed: 0 };

/** The answers of files that came together are merged: they wait this long for one another. */
const MERGE_MS = 10;

/** A file of the machine being written into the receive folder. */
interface Sink {
    dir: FileSystemDirectoryHandle;
    /** Its name as it is in `dir`: not the one the machine sent when that one was there. */
    name: string;
    path: string;
    writer: FileSystemWritableFileStream;
}

/** The kinds of `Machine.DropTarget`, by `DropKind`. */
const targets: Record<number, DropKind> = {
    [Viewer.Machine_.DropTarget.Kind.NONE]: DropKind.NONE,
    [Viewer.Machine_.DropTarget.Kind.DOWNLOADS]: DropKind.DOWNLOADS,
    [Viewer.Machine_.DropTarget.Kind.FOLDER]: DropKind.FOLDER,
    [Viewer.Machine_.DropTarget.Kind.DESKTOP]: DropKind.DESKTOP,
    [Viewer.Machine_.DropTarget.Kind.APP]: DropKind.APP,
};

/** Opens the file at `parts` under `root` to write: the folders made, a name not taken. */
async function open(root: FileSystemDirectoryHandle, parts: string[]): Promise<Sink> {
    let dir = root;
    for (const part of parts.slice(0, -1)) dir = await dir.getDirectoryHandle(part, { create: true });
    const name = await unique(parts[parts.length - 1]!, taken(dir));
    if (name === undefined) throw new Error("no free name");
    const handle = await dir.getFileHandle(name, { create: true });
    const writer = await handle.createWritable();
    return { dir, name, path: [...parts.slice(0, -1), name].join("/"), writer };
}

export function start(conn: Session, receive?: FileSystemDirectoryHandle): Files {
    /** The groups waiting to go to the machine. */
    const groups: Group[] = [];
    let stopped = false;

    /** The transfer going on: a group to the machine, or one coming from it. */
    let sending: Upload | undefined;
    let incoming: Incoming | undefined;
    /** The file coming: "asked" - the page asked, nothing came yet, or the next file of a paste is waited for. */
    let download: Download | "asked" | undefined;
    /** The group was cancelled: what is still on its way is dropped, till the page asks again. */
    let dropping = false;
    /** What the page asked is the files copied on the machine: only then does a `Metadata` say `clipboard`. */
    let clipAsked = false;
    /** A file of a group that no `following` told ended just now: the machine may send the next one, as a group of its own. */
    let more: ReturnType<typeof setTimeout> | undefined;
    let into = receive;
    /** The files of the receive folder are opened one after another: a name is taken only when the file before has been made. */
    let opening: Promise<unknown> = Promise.resolve();
    /** The files copied on the machine, as it told: how many come when the page asks, and how many came. */
    let copied = 0, copiedBytes = 0, came = 0;
    /** Files of the machine being finished - closed, or turned into a blob; the last of the paste came, and the page is told so when they are done. */
    let finishing = 0, lastCame = false;

    const busy = () => sending !== undefined || incoming !== undefined || download !== undefined;
    const waiting = () => groups.reduce((n, g) => n + g.files.length, 0);

    /** The group the line tells of. */
    const info = (): Info => {
        if (sending) {
            const t = sending.out.tally;
            return { at: sending.at, of: sending.total, bytes: sending.bytes, done: sending.sentBytes, saved: t.saved, failed: t.failed };
        }
        if (incoming) {
            const t = incoming.tally;
            return { at: incoming.follow.at, of: incoming.follow.of, bytes: incoming.bytes, done: incoming.got, saved: t.saved, failed: t.failed };
        }
        return NONE;
    };

    /** The line the page shows now: told again with the files waiting after it. */
    let line = FileLine.PROGRESS, lineName = "", lineN = 0, lineWhy = FileWhy.OTHER, lineCode = -1;
    let watcher: ((busy: boolean, known: boolean) => void) | undefined;
    /** The end of the last group was told by the machine. */
    let endKnown = true;
    /** What the page was told last: a chunk of 64 KiB moves the percent once in many, and the page is told only when the line is new. */
    let told: { line: FileLine; name: string; n: number; more: number; why: FileWhy; code: number; busy: boolean; at: number; of: number; sec: number; saved: number; failed: number; list: number } | undefined;
    const show = (kind: FileLine, name = "", n = 0, more = 0, failure?: Failure, group: Info = info(), list: FileFailure[] = []) => {
        line = kind;
        lineName = name;
        lineN = n;
        lineWhy = failure?.why ?? FileWhy.OTHER;
        lineCode = failure?.code ?? -1;
        const now = busy();
        const t = told;
        // a running transfer is told once a second at least: the page works out the speed and sees a stall from what it hears
        const sec = kind === FileLine.PROGRESS && now ? Math.floor(Date.now() / 1000) : 0;
        if (!t || t.line !== line || t.name !== name || t.n !== n || t.more !== more || t.why !== lineWhy || t.code !== lineCode || t.busy !== now
            || t.at !== group.at || t.of !== group.of || t.sec !== sec || t.saved !== group.saved || t.failed !== group.failed || t.list !== list.length) {
            told = { line, name, n, more, why: lineWhy, code: lineCode, busy: now, at: group.at, of: group.of, sec, saved: group.saved, failed: group.failed, list: list.length };
            toPage({
                t: M.FILE_STATUS, line, name, n, more, why: lineWhy, code: lineCode, busy: now,
                at: group.at, of: group.of, bytes: group.bytes, done: group.done, saved: group.saved, failed: group.failed, list,
            });
        }
        watcher?.(now, endKnown);
    };
    /** The same line, with what the group has come to since. */
    const again = () => show(line, lineName, lineN, waiting(), { why: lineWhy, code: lineCode });

    // ── the flow of chunks ──

    let sent = 0;
    let wake: (() => void) | undefined;
    const poke = () => {
        wake?.();
        wake = undefined;
    };
    const onChunkSent = (_pack: Viewer.FileTransfer.Data, c: Session) => {
        if (c !== conn) return;
        sent++;
        poke();
    };
    const tick = () => new Promise<void>(resolve => { wake = resolve; setTimeout(resolve, 50); });
    const put = async (send: () => boolean) => {
        while (!send()) {
            if (stopped || !conn.ext_connection.isOpen) return false;
            await new Promise(resolve => setTimeout(resolve, 10));
        }
        return true;
    };
    const alive = () => !stopped && conn.ext_connection.isOpen;

    // ── to the machine ──

    const next = async () => {
        if (busy() || stopped) return;
        const group = groups.shift();
        if (!group) return;
        await run(group);
    };

    /** Sends the files of `group`, each without waiting for the answer for the one before, within the window of the protocol. */
    const run = async (group: Group) => {
        const total = group.files.length;
        const up: Upload = {
            out: new Sending<FileWhy>(total), total, bytes: group.files.reduce((n, f) => n + f.file.size, 0),
            at: 0, current: "", sentBytes: 0, cancelled: false, hostCancelled: false,
        };
        sending = up;
        let error: Failure | undefined;
        const over = () => up.cancelled || up.hostCancelled || stopped;

        for (let i = 0; i < total && error === undefined && !over(); i++) {
            const { file, path } = group.files[i]!;
            // a place in the window: an answer makes it
            while (!up.out.window.fits(file.size) && !over() && alive()) await tick();
            if (over()) break;
            if (!alive()) { error = CLOSED; break; }
            const entry = up.out.send(file.name, file.size);
            up.at = i + 1;
            up.current = file.name;

            const meta = new F.Metadata();
            meta.filename = path;
            meta.size = file.size;
            meta.clipboard = group.clipboard;
            meta.following = total - 1 - i;
            show(FileLine.PROGRESS, file.name, 0, waiting());
            if (!await put(() => Working.ONE.transmitter.send_FileTransfer_Metadata(meta, conn))) { error = CLOSED; break; }

            const base = sent;
            let queued = 0;
            let block = new Uint8Array(0), blockAt = 0;
            let cut = false, unreadable = false;
            for (let offset = 0; offset < file.size; offset += CHUNK) {
                while (queued - (sent - base) >= AHEAD && !over()) await tick();
                // the machine answered the file before its end: it fails alone, and drops what comes up to the next `Metadata`
                if (over() || entry.answered) { cut = true; break; }
                if (offset < blockAt || offset >= blockAt + block.length) {
                    try {
                        block = new Uint8Array(await file.slice(offset, offset + BLOCK).arrayBuffer());
                    } catch (e) {
                        console.warn("a file cannot be read:", file.name, e);
                        unreadable = true;
                        break;
                    }
                    blockAt = offset;
                }
                const bytes = block.subarray(offset - blockAt, offset - blockAt + CHUNK);
                const data = new F.Data();
                data.data_new(bytes.length).view().set(bytes);
                if (!await put(() => Working.ONE.transmitter.send_FileTransfer_Data(data, conn))) { error = CLOSED; break; }
                queued++;
                up.sentBytes += bytes.length;
                show(FileLine.PROGRESS, file.name, Math.floor((offset + bytes.length) / Math.max(1, file.size) * 100), waiting());
            }
            if (error !== undefined) break;
            if (unreadable) {
                // the page gives this file up: the machine drops it with no answer, the files after it go on
                if (up.out.abandon(entry, FileWhy.IO, -1)) {
                    if (!await put(() => Working.ONE.transmitter.send_FileTransfer_Error(saidError(F.Error.Kind.IO_ERROR), conn))) error = CLOSED;
                    again();
                }
                if (error !== undefined) break;
                continue;
            }
            if (cut) continue; // no `Done`: the next `Metadata` ends it
            if (over()) break;
            if (!await put(() => Working.ONE.transmitter.send_FileTransfer_Done(conn))) error = CLOSED;
        }
        // the last answers
        while (error === undefined && !up.out.window.empty && !over() && alive()) await tick();
        if (error === undefined && !up.out.window.empty && !over()) error = CLOSED;
        up.out.end();

        // the files of the paste are there: the machine puts what the user copied on its clipboard, the paste of the page goes
        if (group.clipboard && group.names && error === undefined && !stopped && !up.cancelled && !up.hostCancelled) {
            if (up.out.tally.saved > 0) {
                const told = new Viewer.ClipboardFiles();
                told.names = group.names.join("\n");
                told.count = up.out.tally.saved;
                told.bytes = up.out.savedBytes;
                await put(() => Working.ONE.transmitter.send_ClipboardFiles(told, conn));
            }
            toPage({ t: M.CLIP_PASTED });
        }
        sending = undefined;
        if (stopped) return;

        const group_: Info = { at: up.at, of: total, bytes: up.bytes, done: up.sentBytes, saved: up.out.tally.saved, failed: up.out.tally.failed };
        const failures = up.out.tally.failures.map(f => ({ ...f }));
        if (error !== undefined) show(FileLine.FAILED, up.current, 0, waiting(), error, group_);
        else if (up.cancelled) show(FileLine.CANCELLED, "", 0, 0, undefined, group_, failures);
        else if (total <= 1) {
            if (up.hostCancelled) show(FileLine.FAILED, up.current, 0, waiting(), CANCELLED, group_);
            else if (up.out.tally.saved > 0) show(FileLine.SAVED, up.current, 0, waiting(), undefined, group_);
            else show(FileLine.FAILED, up.current, 0, waiting(), up.out.tally.failures[0] ?? ENDED, group_);
        } else if (up.hostCancelled) show(FileLine.CANCELLED, "", 0, waiting(), undefined, group_, failures);
        else show(FileLine.SUMMARY, "", 0, waiting(), undefined, group_, failures);

        void next();
    };

    // ── from the machine ──

    /** A file of the machine is written no more: its writer is aborted, the file made for it is removed. */
    const discard = async (d: Download): Promise<void> => {
        if (d.dead) return;
        d.dead = true;
        try {
            await d.writes;
            const sink = await d.sink;
            if (!sink) return;
            await sink.writer.abort().catch(() => undefined);
            await sink.dir.removeEntry(sink.name).catch(() => undefined);
        } catch {
            // nothing was opened: nothing to remove
        }
    };

    // the answers, one after another in the order they were made
    let outbox: Promise<unknown> = Promise.resolve();
    const reply = (send: () => boolean) => { outbox = outbox.then(() => put(send)); };
    const saidError = (kind: number) => F.Error.set.kind(F.Error.EMPTY_PACK, kind as Viewer.FileTransfer.Error.Kind);

    /** The answers that are in order now go: the successes that follow one another in one `Success`. */
    const flush = (g: Incoming) => {
        if (g.timer !== undefined) clearTimeout(g.timer);
        g.timer = undefined;
        for (const a of g.answers.take()) {
            if ("ok" in a) {
                const count = a.ok === 1 ? undefined : a.ok;
                reply(() => Working.ONE.transmitter.send_FileTransfer_Success(count, conn));
            } else reply(() => Working.ONE.transmitter.send_FileTransfer_Error(saidError(a.failed), conn));
        }
    };
    /** Files that come in a burst finish in a burst: their answers wait a moment, to be one. */
    const soon = (g: Incoming) => {
        if (g.timer === undefined) g.timer = setTimeout(() => { g.timer = undefined; flush(g); }, MERGE_MS);
    };

    /** The group is over: the line says how it went. `cancel` - it was cancelled, by whom and what the file then going was. */
    const endGroup = (g: Incoming, cancel?: { failure: Failure; name: string }) => {
        if (incoming !== g) return;
        if (g.timer !== undefined) clearTimeout(g.timer);
        g.timer = undefined;
        incoming = undefined;
        endKnown = g.follow.known;
        const group: Info = { at: g.follow.at, of: g.follow.of, bytes: g.bytes, done: g.got, saved: g.tally.saved, failed: g.tally.failed };
        const failures = g.tally.failures.map(f => ({ ...f }));
        if (cancel) {
            if (g.follow.at <= 1) show(FileLine.FAILED, cancel.name, 0, 0, cancel.failure, group);
            else show(FileLine.CANCELLED, "", 0, 0, undefined, group, failures);
        } else if (g.follow.at <= 1) {
            if (g.tally.saved > 0) show(FileLine.RECEIVED, g.lastName, g.lastGot, 0, undefined, group);
            else show(FileLine.FAILED, g.tally.failures[0]?.name ?? "", 0, 0, g.tally.failures[0] ?? { why: FileWhy.OTHER, code: -1 }, group);
        } else show(FileLine.SUMMARY, "", 0, 0, undefined, group, failures);
        endKnown = true;
        void next();
    };

    /** All the files of the group have come and have their answers: it ends. */
    const tryEnd = (g: Incoming) => {
        if (incoming !== g || !g.closing || !g.answers.settled) return;
        flush(g);
        endGroup(g);
    };

    /**
     * A file of the machine fails: only it. `answer` - the machine is told ( `kind` ), else the machine told it itself. The files after
     * it go on; a machine that tells no `following` sends nothing more after it, so the group ends here.
     */
    const lose = (d: Download, failure: Failure, kind: number, answer: boolean) => {
        if (d.settled) return;
        d.settled = true;
        void discard(d);
        const g = d.group;
        g.tally.fail({ name: d.name, ...failure });
        if (answer) g.answers.fail(d.slot, kind);
        else g.answers.skip(d.slot);
        if (incoming !== g) return;
        if (!g.follow.known) {
            // the machine of version 1.0 stops at an `Error`: nothing comes after it
            g.closing = true;
            if (download === d) download = undefined;
            return tryEnd(g);
        }
        soon(g);
        again();
        tryEnd(g);
    };

    /** A write failed: the machine is told, the line shows it, what was written is removed. */
    const failed = (d: Download, error: unknown) => {
        if (d.settled) return;
        console.warn("a file of the machine is not written:", error);
        const full = (error as DOMException | undefined)?.name === "QuotaExceededError";
        lose(d, { why: full ? FileWhy.DISK : FileWhy.IO, code: -1 }, full ? F.Error.Kind.OUT_OF_DISK_SPACE : F.Error.Kind.IO_ERROR, true);
    };

    /** The machine may send a file now: the page asked, or a group of what it asked is coming. */
    const expected = (meta: Viewer.FileTransfer.Metadata) =>
        meta.clipboard === clipAsked && (download !== undefined || (incoming !== undefined && !incoming.closing) || more !== undefined);

    const onMetadata = (meta: Viewer.FileTransfer.Metadata, c: Session) => {
        if (c !== conn || dropping) return;
        // the machine is not to push a file the page did not ask for: it is not written, and what comes of it is dropped
        if (!expected(meta)) return void console.warn("the machine sent a file nobody asked for: dropped");
        if (more !== undefined) clearTimeout(more);
        more = undefined;
        // the file before did not end, and the machine went on: it does not come
        if (typeof download === "object" && !download.received) lose(download, { why: FileWhy.PROTOCOL, code: -1 }, F.Error.Kind.PROTOCOL_ERROR, true);
        if (!incoming) {
            incoming = {
                follow: new Following(), tally: new Tally<FileWhy>(0), answers: new Answers<number>(), closing: false, timer: undefined,
                lastName: "", lastGot: 0, bytes: meta.clipboard ? copiedBytes : 0, got: 0,
            };
        }
        const g = incoming;
        g.follow.next(meta.following);
        g.tally.total = g.follow.of;
        // the name is the machine's, not to be trusted: cleaned before it is shown, saved or written
        const parts = cleanPath(meta.filename || "");
        const d: Download = {
            name: parts ? parts[parts.length - 1]! : "file", path: parts ? parts.join("/") : "file", size: meta.size, chunks: [], got: 0,
            clipboard: meta.clipboard, sink: Promise.resolve(undefined), writes: Promise.resolve(),
            dead: false, slot: g.answers.open(), group: g, received: false, settled: false,
        };
        download = d;
        if (!parts) {
            // `..`, or a path too deep: it is not written anywhere; what comes of it is dropped
            d.dead = true;
            lose(d, { why: FileWhy.PERMISSION, code: -1 }, F.Error.Kind.PERMISSION_DENIED, true);
            return;
        }
        if (into) {
            const root = into;
            // a file that cannot be opened there goes the way of a page with no folder: gathered, then saved by the page
            d.sink = opening = opening.then(() => open(root, parts)).catch(e => {
                console.warn("the file of the machine cannot be opened in the receive folder:", e);
                return undefined;
            });
        }
        show(FileLine.PROGRESS, d.name, 0, meta.clipboard ? Math.max(0, copied - came - 1) : 0);
    };

    /** Files were copied on the machine: the page is told, and asks for them when its user pastes. */
    const onCopied = (files: Viewer.ClipboardFiles, c: Session) => {
        if (c !== conn) return;
        copied = files.count;
        copiedBytes = files.bytes;
        toPage({ t: M.CLIP_FILES, names: (files.names ?? "").split("\n").filter(n => n !== ""), count: files.count, bytes: files.bytes });
    };

    const onData = (data: Viewer.FileTransfer.Data, c: Session) => {
        if (c !== conn || typeof download !== "object") return;
        const bytes = data.data?.view();
        if (!bytes) return;
        const d = download;
        if (d.dead || d.settled) return; // a file that failed: what comes of it is dropped up to the next `Metadata`
        // no more than the size it told: the machine sends no more, and a file that grows is not followed
        if (d.got + bytes.length > d.size) {
            console.warn("the machine sent more of a file than it told:", d.name);
            return lose(d, { why: FileWhy.PROTOCOL, code: -1 }, F.Error.Kind.PROTOCOL_ERROR, true);
        }
        d.got += bytes.length;
        d.group.got += bytes.length;
        // in the order they came: into the file when there is one, else kept
        d.writes = d.writes.then(async () => {
            if (d.dead) return;
            const sink = await d.sink;
            if (sink) await sink.writer.write(bytes as unknown as BufferSource);
            else d.chunks.push(bytes);
        }).catch(e => failed(d, e));
        show(FileLine.PROGRESS, d.name, Math.min(100, Math.floor(d.got / Math.max(1, d.size) * 100)));
    };

    const onDone = (c: Session) => {
        if (c !== conn || typeof download !== "object") return;
        const d = download;
        const g = d.group;
        const { name, got, clipboard } = d;
        // the files of a paste come one after another: the next one is waited for, as the first was
        if (clipboard) came++;
        // a group told by `following` ends with the file that has none after it; one that is not told - a file is a group
        const last = g.follow.known ? g.follow.over : !clipboard || came >= copied;
        download = clipboard && !last ? "asked" : undefined;
        d.received = true;
        if (g.follow.known ? g.follow.over : true) g.closing = true;
        // a machine that tells no `following` sends the next file of a folder as a group of its own, soon after this one
        if (!g.follow.known && !clipboard) {
            if (more !== undefined) clearTimeout(more);
            more = setTimeout(() => { more = undefined; }, NEXT_MS);
        }
        if (d.settled) {
            // it failed before its end, and the machine has been told: the paste only needs to know it is over
            if (clipboard && last) {
                if (finishing === 0) toPage({ t: M.SAVED, path: "", clipboard, last: true, failed: true });
                else lastCame = true;
            }
            return tryEnd(g);
        }
        finishing++;
        if (clipboard && last) lastCame = true;
        void (async () => {
            await d.writes;
            if (d.dead || d.settled) {
                finishing--;
                return tryEnd(g);
            }
            const sink = await d.sink;
            if (sink) {
                try {
                    await sink.writer.close();
                } catch (e) {
                    finishing--;
                    // the others of the paste are told by the files that end; this one is a failure
                    const end = !clipboard || (lastCame && finishing === 0);
                    if (clipboard && end) lastCame = false;
                    if (clipboard) toPage({ t: M.SAVED, path: "", clipboard, last: end, failed: true });
                    return failed(d, e);
                }
                d.dead = true;
            }
            // the files of a paste are finished in any order: the last one told is the one that ends them all
            finishing--;
            const end = !clipboard || (lastCame && finishing === 0);
            if (clipboard && end) lastCame = false;
            if (sink) toPage({ t: M.SAVED, path: sink.path, clipboard, last: end, failed: false });
            else toPage({ t: M.DOWNLOAD, blob: new Blob(d.chunks as BlobPart[]), name: d.path, clipboard, last: end });
            d.settled = true;
            g.tally.ok();
            g.answers.ok(d.slot);
            g.lastName = name;
            g.lastGot = got;
            soon(g);
            tryEnd(g);
        })();
    };

    /** What the files dragged over the screen would go to: the page shows it. */
    const onTarget = (target: Viewer.Machine_.DropTarget, c: Session) => {
        if (c !== conn) return;
        toPage({ t: M.DROP_TARGET, kind: targets[target.kind] ?? DropKind.NONE, label: target.label ?? "" });
    };

    // ── either way ──

    const onSuccess = (pack: Viewer.FileTransfer.Success, c: Session) => {
        if (c !== conn || !sending) return;
        const up = sending;
        up.out.success(F.Success.hasValue.count(pack) ? F.Success.get.count(pack) : undefined);
        again();
        poke();
    };

    const onError = (error: Viewer.FileTransfer.Error, c: Session) => {
        if (c !== conn) return;
        const kind = F.Error.get.kind(error);
        const failure: Failure = {
            why: kinds[kind] ?? FileWhy.OTHER,
            code: F.Error.hasValue.api_error_code(error) ? F.Error.get.api_error_code(error) : -1,
        };
        const cancel = kind === F.Error.Kind.CANCELED;
        if (sending) {
            const up = sending;
            if (cancel) up.hostCancelled = true; // the whole group ends
            else {
                // the answer of the first file that waits: it fails alone
                if (up.out.failure(failure.why, failure.code)) again();
            }
            return poke();
        }
        if (!incoming && !download) return;
        const g = incoming;
        const current = typeof download === "object" ? download : undefined;
        if (cancel) {
            if (current) void discard(current);
            const name = current?.name ?? "";
            download = undefined;
            dropping = true;
            g?.answers.clear();
            if (g) return endGroup(g, { failure, name });
            show(FileLine.FAILED, name, 0, 0, failure);
            return void next();
        }
        if (current) {
            // the machine could not read its own file: it ends there with no `Done`, and wants no answer; the next one goes on
            lose(current, failure, 0, false);
            return onDone(conn);
        }
        if (download === "asked" && !g) {
            download = undefined;
            show(FileLine.FAILED, "", 0, 0, failure);
            void next();
        }
    };

    Working.OnReceived.FileTransfer_Metadata.handlers.subscribe(onMetadata);
    Working.OnReceived.ClipboardFiles.handlers.subscribe(onCopied);
    Working.OnReceived.Machine_DropTarget.handlers.subscribe(onTarget);
    Working.OnReceived.FileTransfer_Data.handlers.subscribe(onData);
    Working.OnReceived.FileTransfer_Done.handlers.subscribe(onDone);
    Working.OnReceived.FileTransfer_Success.handlers.subscribe(onSuccess);
    Working.OnReceived.FileTransfer_Error.handlers.subscribe(onError);
    Working.OnSerialized.FileTransfer_Data.handlers.subscribe(onChunkSent);

    /** No file is waited for after the one that ended. */
    const forget = () => {
        if (more !== undefined) clearTimeout(more);
        more = undefined;
    };

    /** The page asks the machine for something: what still comes of the group cancelled is not what it asks for. */
    const asked = (clipboard = false) => {
        dropping = false;
        clipAsked = clipboard;
        forget();
        download = "asked";
    };

    return {
        send(files) {
            if (files.length === 0) return;
            groups.push({ files, clipboard: false });
            if (busy()) again();
            void next();
        },
        folder(folder) {
            into = folder;
        },
        paste(files, names) {
            if (files.length === 0) return void toPage({ t: M.CLIP_PASTED });
            groups.push({ files, clipboard: true, names });
            void next();
        },
        clipboard() {
            if (busy()) return show(FileLine.WAIT);
            if (copied === 0) return;
            came = 0;
            asked(true);
            Working.ONE.transmitter.send_Viewer_ClipboardFilesRequest(conn);
            show(FileLine.PROGRESS, "", 0, copied);
        },
        begin(ask) {
            if (busy()) {
                show(FileLine.WAIT);
                return false;
            }
            asked();
            ask();
            show(FileLine.PROGRESS, "", 0, 0);
            return true;
        },
        release() {
            if (download !== "asked") return;
            download = undefined;
            show(FileLine.FAILED, "", 0, 0, { why: FileWhy.OTHER, code: -1 });
            void next();
        },
        asking: () => download === "asked",
        watch(fn) {
            watcher = fn;
        },
        request() {
            if (busy()) return show(FileLine.WAIT);
            asked();
            Working.ONE.transmitter.send_FileTransfer_RequestTransfer(conn);
            show(FileLine.PICKING);
        },
        cancel() {
            groups.length = 0;
            forget();
            if (!busy()) return;
            Working.ONE.transmitter.send_FileTransfer_Error(saidError(F.Error.Kind.CANCELED), conn);
            if (sending) {
                sending.cancelled = true;
                poke();
                return;
            }
            const g = incoming;
            if (typeof download === "object") void discard(download);
            download = undefined;
            dropping = true;
            if (g) {
                g.answers.clear();
                endGroup(g, { failure: CANCELLED, name: "" });
            } else show(FileLine.CANCELLED);
        },
        stop() {
            stopped = true;
            watcher = undefined;
            forget();
            poke();
            if (incoming?.timer !== undefined) clearTimeout(incoming.timer);
            if (typeof download === "object") void discard(download);
            groups.length = 0;
            Working.OnReceived.FileTransfer_Metadata.handlers.unsubscribe(onMetadata);
            Working.OnReceived.ClipboardFiles.handlers.unsubscribe(onCopied);
            Working.OnReceived.Machine_DropTarget.handlers.unsubscribe(onTarget);
            Working.OnReceived.FileTransfer_Data.handlers.unsubscribe(onData);
            Working.OnReceived.FileTransfer_Done.handlers.unsubscribe(onDone);
            Working.OnReceived.FileTransfer_Success.handlers.unsubscribe(onSuccess);
            Working.OnReceived.FileTransfer_Error.handlers.unsubscribe(onError);
            Working.OnSerialized.FileTransfer_Data.handlers.unsubscribe(onChunkSent);
        },
    };
}

// The file panel in the worker: the requests of the page made into packs for the machine, its answers made into messages for the page.
// A listing and a new folder carry an `id`, the machine copies it into its answer; the page matches them. The files that go to a folder
// of the machine, and those the machine sends from it, move by ./files.ts as any transfer does: `DropInto` names the folder before the
// files, and the answer to it - `Machine.DropTarget` - is told by ./files.ts.

import Viewer from "../../protocol/gen/Viewer";
import Session from "../../protocol/gen/Session/Connection";
import Actor0 from "../../protocol/gen/Session/Actor0";
import { M, BrowseResult, type BrowseEntry, type EntryKind } from "../messages";
import { toPage } from "./page";
import type { Files } from "./files";

const Working = Actor0.State.Working;
const V = Viewer.Viewer_;
const Mc = Viewer.Machine_;

export interface Browse {
    /** Lists `path` - undefined: the roots - from the entry `skip` on. */
    list(id: number, path: string | undefined, skip: number): void;
    /** Makes the folder `name` in `path`. */
    make(id: number, path: string, name: string): void;
    /** Asks for the files and folders of `items`, one after another: the machine sends one item at a time. */
    fetch(items: { path: string; folder: boolean }[]): void;
    /** What waits to be asked is dropped. */
    cancel(): void;
    /** The files that follow go into `path`. */
    into(path: string): void;
    /** The item `path` is called `name` from now on, in its folder. */
    rename(id: number, path: string, name: string): void;
    /** The items `paths` go into the folder `to`, or are copied there. */
    move(id: number, paths: string[], to: string, copy: boolean): void;
    /** The items `paths` go to the trash of the user of the machine. */
    remove(id: number, paths: string[]): void;
    stop(): void;
}

/** The numbers of the machine are the numbers of the page: `BrowseResult` and `EntryKind` have the same order. */
const result = (r: Viewer.Machine_.Browsed.Result): BrowseResult => (r >= 0 && r <= BrowseResult.PROTECTED ? r : BrowseResult.FAILED) as BrowseResult;

const entryOf = (e: Viewer.Machine_.Entry): BrowseEntry => ({
    name: e.name ?? "",
    kind: e.kind as number as EntryKind,
    size: e.size,
    modified: e.modified,
    hidden: e.hidden,
    free: e.free,
    total: e.total,
    label: e.label ?? "",
});

/**
 * The machine tells with `following` which file is the last of a folder, and the folder is done at once. A machine that tells none
 * ( version 1.0 ) sends the files of a folder one after another: this long after the last one ended with none after it, the folder is done.
 */
const QUIET_MS = 2500;
/** The machine did not begin to send in this time: it ignored the request. */
const BEGIN_MS = 30_000;

export function start(conn: Session, moving: Files): Browse {
    // ── the files asked from the machine: the machine takes a request while no file of it is on the way ──
    const queue: { path: string; folder: boolean }[] = [];
    let current: { folder: boolean } | undefined;
    let timer: ReturnType<typeof setTimeout> | undefined;
    let stopped = false;
    const clear = () => {
        if (timer !== undefined) clearTimeout(timer);
        timer = undefined;
    };
    /** The one asked is done: the next. */
    const done = () => {
        clear();
        current = undefined;
        pump();
    };
    const pump = () => {
        if (stopped || current) return;
        const item = queue.shift();
        if (!item) return void toPage({ t: M.FETCHING, on: false });
        const mine = { folder: item.folder };
        current = mine;
        const asked = moving.begin(() => {
            const r = new V.FetchRequest();
            r.path = item.path;
            Working.ONE.transmitter.send_Viewer_FetchRequest(r, conn);
        });
        if (!asked) {
            // another transfer goes on: nothing more is asked
            current = undefined;
            queue.length = 0;
            return void toPage({ t: M.FETCHING, on: false });
        }
        timer = setTimeout(() => {
            if (current === mine && moving.asking()) moving.release(); // ignored by the machine: the watcher goes on to the next
            else if (current === mine) done();
        }, BEGIN_MS);
    };
    moving.watch((busy, known) => {
        if (!current) return;
        if (busy) return clear(); // the next file of a folder began
        // the group ended; when the machine did not tell that it was the last, a folder may have more after it
        clear();
        if (!current.folder || known) return done();
        timer = setTimeout(done, QUIET_MS);
    });

    const onBrowsed = (b: Viewer.Machine_.Browsed, c: Session) => {
        if (c !== conn) return;
        const entries = (b.entries ?? []).filter(e => e !== undefined).map(entryOf);
        toPage({ t: M.BROWSED, id: b.id, result: result(b.result), path: b.path, entries, more: b.more });
    };
    const onMade = (pack: Viewer.Machine_.MadeFolder, c: Session) => {
        if (c !== conn) return;
        toPage({ t: M.MADE_FOLDER, id: Mc.MadeFolder.get.id(pack), result: result(Mc.MadeFolder.get.result(pack) as number) });
    };
    const onChanged = (c: Viewer.Machine_.Changed, from: Session) => {
        if (from !== conn) return;
        toPage({ t: M.CHANGED, id: c.id, result: result(c.result), done: c.done, failed: c.failed, failedName: c.failed_name ?? "" });
    };
    Working.OnReceived.Machine_Browsed.handlers.subscribe(onBrowsed);
    Working.OnReceived.Machine_MadeFolder.handlers.subscribe(onMade);
    Working.OnReceived.Machine_Changed.handlers.subscribe(onChanged);

    return {
        list(id, path, skip) {
            const r = new V.BrowseRequest();
            r.id = id;
            r.path = path;
            r.skip = skip;
            Working.ONE.transmitter.send_Viewer_BrowseRequest(r, conn);
        },
        make(id, path, name) {
            const r = new V.MakeFolder();
            r.id = id;
            r.path = path;
            r.name = name;
            Working.ONE.transmitter.send_Viewer_MakeFolder(r, conn);
        },
        fetch(items) {
            for (const item of items) queue.push(item); // not `push(...items)`: a long list is more arguments than a call takes
            toPage({ t: M.FETCHING, on: true });
            pump();
        },
        cancel() {
            queue.length = 0;
            clear();
            current = undefined;
            toPage({ t: M.FETCHING, on: false });
        },
        into(path) {
            const r = new V.DropInto();
            r.path = path;
            Working.ONE.transmitter.send_Viewer_DropInto(r, conn);
        },
        rename(id, path, name) {
            const r = new V.RenameRequest();
            r.id = id;
            r.path = path;
            r.name = name;
            Working.ONE.transmitter.send_Viewer_RenameRequest(r, conn);
        },
        move(id, paths, to, copy) {
            const r = new V.MoveRequest();
            r.id = id;
            r.paths = paths;
            r.to = to;
            r.copy = copy;
            Working.ONE.transmitter.send_Viewer_MoveRequest(r, conn);
        },
        remove(id, paths) {
            const r = new V.DeleteRequest();
            r.id = id;
            r.paths = paths;
            Working.ONE.transmitter.send_Viewer_DeleteRequest(r, conn);
        },
        stop() {
            stopped = true;
            clear();
            Working.OnReceived.Machine_Browsed.handlers.unsubscribe(onBrowsed);
            Working.OnReceived.Machine_MadeFolder.handlers.unsubscribe(onMade);
            Working.OnReceived.Machine_Changed.handlers.unsubscribe(onChanged);
        },
    };
}

// The file panel, the part that needs no page: the paths of the machine, a listing and its pages, the selection of rows, the words for
// a size and a date. The panel ( ./panel.ts ) draws what is worked out here; the worker ( ./worker/browse.ts ) sends the requests.
//
// A path of the machine: absolute, `/` between the parts, no `.`, no `..`, no empty part, no `/` at the end but for a root; the root of a
// disk is `C:/`, a machine of Windows has no other; the others begin with `/`. The page cleans a path before it asks, the machine checks it
// again.

import { EntryKind, type BrowseEntry } from "./messages";

/** The longest path, and the most parts: as the machine takes them. */
export const MAX_PATH = 4096;
export const MAX_PARTS = 64;
/** The most entries the machine answers with at once. */
export const PAGE = 500;

// eslint-disable-next-line no-control-regex
const CONTROL = /[\u0000-\u001f\u007f]/;
const DRIVE = /^([A-Za-z]):(?:\/|$)/;
/** What a name on a disk of Windows cannot have. */
const WINDOWS_FORBIDDEN = /[<>:"|?*]/;

/** The path as the machine takes it; `undefined` - it is not a path of the machine. `\` is `/`; a drive letter is a capital. */
export function normalize(raw: string): string | undefined {
    const text = raw.trim().replace(/\\/g, "/");
    if (text === "" || text.length > MAX_PATH || CONTROL.test(text)) return undefined;
    const drive = DRIVE.exec(text);
    if (!drive && !text.startsWith("/")) return undefined;
    if (!drive && text.startsWith("//")) return undefined; // a network share by name: not a path of the machine
    const rest = drive ? text.slice(2) : text;
    const parts: string[] = [];
    for (const part of rest.split("/")) {
        if (part === "") continue;
        if (part === "." || part === "..") return undefined;
        if (drive && WINDOWS_FORBIDDEN.test(part)) return undefined;
        parts.push(part);
    }
    if (parts.length > MAX_PARTS) return undefined;
    const head = drive ? drive[1]!.toUpperCase() + ":/" : "/";
    const path = head + parts.join("/");
    return path.length > MAX_PATH ? undefined : path;
}

/** The path of the entry `name` in the folder `parent`; `undefined` - the name is not one name of a folder. */
export function join(parent: string, name: string): string | undefined {
    if (name === "" || name === "." || name === ".." || name.includes("/") || CONTROL.test(name)) return undefined;
    return parent.endsWith("/") ? parent + name : parent + "/" + name;
}

/** The folder of `path`; `null` - `path` is a root: above it are the roots of the machine. */
export function parent(path: string): string | null {
    const cut = path.lastIndexOf("/");
    if (cut < 0) return null;
    const head = path.slice(0, cut);
    if (head === "" || /^[A-Za-z]:$/.test(head)) return path.length === head.length + 1 ? null : head + "/"; // `/a`, `C:/a`
    return head;
}

/** The last part of `path`: its name; a root - itself. */
export function leaf(path: string): string {
    if (parent(path) === null) return path;
    return path.slice(path.lastIndexOf("/") + 1);
}

/** The steps from the root to `path`, one each: `C:/Users/x` - `C:/`, `C:/Users`, `C:/Users/x`. */
export function crumbs(path: string): { name: string; path: string }[] {
    const drive = DRIVE.exec(path);
    const head = drive ? path.slice(0, 3) : "/";
    const out = [{ name: head, path: head }];
    let at = head;
    for (const part of path.slice(head.length).split("/")) {
        if (part === "") continue;
        at = at.endsWith("/") ? at + part : at + "/" + part;
        out.push({ name: part, path: at });
    }
    return out;
}

// ── the roots: the disks and the shortcuts ──

/** A root of a disk or a shortcut: the machine told it as an entry of the roots. */
export const isRoot = (kind: EntryKind): boolean => kind >= EntryKind.DRIVE;

/** A folder the page may open, and drop files into. A link is shown, never entered. */
export const isFolder = (kind: EntryKind): boolean => kind === EntryKind.FOLDER || kind >= EntryKind.DRIVE;

/** What the page may ask the machine to send. */
export const canFetch = (kind: EntryKind): boolean => kind === EntryKind.FILE || kind === EntryKind.FOLDER;

/** The machine shows a name it could not take as it is - control or direction characters, too long - with U+FFFD in it: the path of
 *  such an entry does not exist, so it is shown and nothing is done with it. */
export const usable = (e: BrowseEntry): boolean => isRoot(e.kind) || !e.name.includes("\uFFFD");

/** The shortcuts first, then the disks of each kind; the order the machine gave is kept inside each. */
export function orderRoots(entries: BrowseEntry[]): BrowseEntry[] {
    const rank = (e: BrowseEntry) => e.kind === EntryKind.HOME ? 0 : e.kind - EntryKind.DRIVE + 1;
    return entries.map((e, i) => ({ e, i })).sort((a, b) => rank(a.e) - rank(b.e) || a.i - b.i).map(x => x.e);
}

/**
 * Where the entry of the roots leads. A disk: its name is its root, `C:` or `C:/`, or `/` or `/Volumes/x`. A shortcut: the machine
 * puts its path in the name, or in the label, as the one of the two that is a path; `undefined` - neither is.
 */
export function rootPath(e: BrowseEntry): string | undefined {
    if (e.kind === EntryKind.HOME) return (e.label !== "" ? normalize(e.label) : undefined) ?? normalize(e.name);
    return normalize(e.name);
}

/** What the roots list shows as the name of an entry: a disk - its label and its letter; a shortcut - its name. */
export function rootName(e: BrowseEntry): string {
    if (e.kind === EntryKind.HOME) return e.label !== "" && normalize(e.label) === undefined ? e.label : e.name.includes("/") ? leaf(normalize(e.name) ?? e.name) : e.name;
    const where = e.name.replace(/[\\/]+$/, "");
    return e.label !== "" && e.label !== e.name ? `${e.label} (${where === "" ? "/" : where})` : where === "" ? "/" : where;
}

// ── the pages of a listing ──

/** The page that began at `skip` is added to `have` - in place - but for the names `known` has already; `false` - it is not the next one
 *  (it came twice, or late): nothing is added. `known` holds the names of `have`, and takes those of the page: a listing of a hundred
 *  thousand names is not gone over again for each page. */
export function addPage(have: BrowseEntry[], known: Set<string>, page: BrowseEntry[], skip: number): boolean {
    if (skip !== have.length) return false;
    for (const e of page) {
        if (known.has(e.name)) continue;
        known.add(e.name);
        have.push(e);
    }
    return true;
}

/**
 * The listing goes on after a page: the machine said `more` and the page brought rows. A page of nothing - or only of names that were
 * there - that says `more` is the last: asking again would be asking the same, for as long as the panel is open.
 */
export const moreAfter = (said: boolean, before: number, after: number): boolean => said && after > before;

/** The page that began at `skip` joins what is there; `undefined` - it is not the next one (it came twice, or late): drop it. */
export function mergePage(have: BrowseEntry[], page: BrowseEntry[], skip: number): BrowseEntry[] | undefined {
    const out = have.slice();
    return addPage(out, new Set(have.map(e => e.name)), page, skip) ? out : undefined;
}

/** The entries shown: the hidden ones only when `hidden`. */
export const visible = (entries: BrowseEntry[], hidden: boolean): BrowseEntry[] => hidden ? entries : entries.filter(e => !e.hidden);

// ── the rows selected ──

/** The rows selected, by key; `anchor` - where a range with Shift begins; `focus` - the row of the keyboard. -1: none. */
export interface Selection { keys: Set<string>; anchor: number; focus: number }

export const none = (): Selection => ({ keys: new Set(), anchor: -1, focus: -1 });

/** A press on row `index` of `keys`: plain - it alone; Ctrl - it is toggled; Shift - the range from the anchor, with Ctrl added to what is. */
export function press(sel: Selection, keys: string[], index: number, ctrl: boolean, shift: boolean): Selection {
    const key = keys[index];
    if (key === undefined) return sel;
    if (shift && sel.anchor >= 0 && sel.anchor < keys.length) {
        const out = new Set(ctrl ? sel.keys : []);
        const [a, b] = sel.anchor < index ? [sel.anchor, index] : [index, sel.anchor];
        for (let i = a; i <= b; i++) out.add(keys[i]!);
        return { keys: out, anchor: sel.anchor, focus: index };
    }
    if (ctrl) {
        const out = new Set(sel.keys);
        if (out.has(key)) out.delete(key);
        else out.add(key);
        return { keys: out, anchor: index, focus: index };
    }
    return { keys: new Set([key]), anchor: index, focus: index };
}

/** An arrow, Home or End: `to` is the row the keyboard goes to; Shift extends from the anchor; else the row alone is selected. */
export function move(sel: Selection, keys: string[], to: number, shift: boolean): Selection {
    if (keys.length === 0) return none();
    const index = Math.max(0, Math.min(keys.length - 1, to));
    if (shift) return press(sel.anchor < 0 ? { ...sel, anchor: Math.max(0, sel.focus) } : sel, keys, index, false, true);
    return press(sel, keys, index, false, false);
}

/** The keyboard only moves, nothing is selected: Ctrl with an arrow. */
export const focusAt = (sel: Selection, keys: string[], to: number): Selection =>
    ({ keys: sel.keys, anchor: sel.anchor, focus: Math.max(0, Math.min(keys.length - 1, to)) });

export const selectAll = (keys: string[]): Selection => ({ keys: new Set(keys), anchor: keys.length === 0 ? -1 : 0, focus: keys.length - 1 });

/** What is selected still, once the list changed: the keys that are still in it. */
export function keep(sel: Selection, keys: string[]): Selection {
    if (sel.keys.size === 0) return { keys: sel.keys, anchor: -1, focus: -1 };
    const have = new Set(keys);
    const out = new Set([...sel.keys].filter(k => have.has(k)));
    const index = (i: number) => (i >= 0 && i < keys.length && out.size > 0 ? i : -1);
    return { keys: out, anchor: index(sel.anchor), focus: index(sel.focus) };
}

// ── words for numbers ──

/** `3.4 MB`, `512 B`: the units of 1000, as the bar of the page says them. */
export function sizeText(n: number): string {
    if (!Number.isFinite(n) || n < 0) return "";
    if (n < 1000) return n + " B";
    const units = ["KB", "MB", "GB", "TB", "PB"];
    let v = n / 1000, i = 0;
    while (v >= 1000 && i < units.length - 1) { v /= 1000; i++; }
    return v.toFixed(v < 10 ? 1 : 0) + " " + units[i];
}

/** One formatter for each pattern and language, made once: a new one for each of tens of thousands of rows is slow. */
const FORMATS: Record<"time" | "day" | "date" | "full", Intl.DateTimeFormatOptions> = {
    time: { hour: "2-digit", minute: "2-digit" },
    day: { day: "numeric", month: "short" },
    date: { day: "2-digit", month: "2-digit", year: "2-digit" },
    full: { year: "numeric", month: "short", day: "numeric", hour: "2-digit", minute: "2-digit", second: "2-digit" },
};
const formatters = new Map<string, Intl.DateTimeFormat>();
function format(kind: keyof typeof FORMATS, locale: string | undefined, ms: number): string {
    const key = kind + "|" + (locale ?? "");
    let f = formatters.get(key);
    if (!f) formatters.set(key, f = new Intl.DateTimeFormat(locale, FORMATS[kind]));
    return f.format(ms);
}

/**
 * The time of a file as a narrow column shows it: today - the time; this year - the day and the month; before - the numeric date with
 * a year of two digits. "" - not known. `now` is for the tests.
 */
export function dateText(ms: number, locale?: string, now = Date.now()): string {
    if (!ms || !Number.isFinite(ms)) return "";
    try {
        const d = new Date(ms), n = new Date(now);
        if (d.getFullYear() !== n.getFullYear()) return format("date", locale, ms);
        if (d.getMonth() !== n.getMonth() || d.getDate() !== n.getDate()) return format("day", locale, ms);
        return format("time", locale, ms);
    } catch {
        return "";
    }
}

/** The whole time of a file, with seconds: for the tooltip. */
export function dateTitle(ms: number, locale?: string): string {
    if (!ms || !Number.isFinite(ms)) return "";
    try {
        return format("full", locale, ms);
    } catch {
        return "";
    }
}

/** How much of a disk is used, 0 … 1; -1 - not known. */
export const usedPart = (e: BrowseEntry): number => e.total > 0 ? Math.min(1, Math.max(0, (e.total - e.free) / e.total)) : -1;

/** A name for a new folder that the machine may take: one part, no `/`, `\` or control character, `.` and `..` out. Cleaned text, or `undefined`. */
export function folderName(raw: string): string | undefined {
    const name = raw.trim();
    if (name === "" || name === "." || name === ".." || name.length > 255) return undefined;
    if (/[\\/]/.test(name) || CONTROL.test(name)) return undefined;
    return name;
}

// ── changes: a new name, a move, a copy, the trash ──

/** The path is on a disk of Windows: the names there are the stricter, and the case of a letter is not told. */
export const windowsPath = (path: string): boolean => DRIVE.test(path);

/** What the page may change on the machine: a file or a folder it can name. A root, a link, a name the machine cleaned are not. */
export const changeable = (e: BrowseEntry): boolean => (e.kind === EntryKind.FILE || e.kind === EntryKind.FOLDER) && usable(e);

/** The most the machine takes in one request. */
export const MAX_ITEMS = 256;

// eslint-disable-next-line no-control-regex
const CONTROLS = /[\u0000-\u001f\u007f-\u009f]/;
/** The marks of the direction of the text: they make a name read other than it is. */
const BIDI = /[\u202a-\u202e\u2066-\u2069\u200e\u200f\u061c]/;
const MAX_NAME = 255;

/** Why a new name is refused: the same rules as the machine has, told at once. */
export type NameError = "empty" | "dots" | "chars" | "long" | "windows" | "ending" | "reserved";

/** A name Windows takes for a device: `CON`, `NUL.txt`, `COM1`. */
export function reservedName(name: string): boolean {
    const base = (name.split(".")[0] ?? "").trimEnd().toUpperCase();
    return base === "CON" || base === "PRN" || base === "AUX" || base === "NUL" || /^(COM|LPT)\d$/.test(base);
}

/**
 * The new name of an item, as the machine takes it: not empty, not `.` or `..`, no control or direction character, no `/` or `\`, at most
 * 255 characters; on a disk of Windows also none of `< > : " | ? *`, no dot or space at the end, no name of a device. The machine checks
 * again; this is for the answer at once. `name` - the name to send; `error` - why not.
 */
export function itemName(raw: string, windows: boolean): { name: string; error?: undefined } | { name?: undefined; error: NameError } {
    const name = raw;
    if (name === "") return { error: "empty" };
    if (name === "." || name === "..") return { error: "dots" };
    if ([...name].length > MAX_NAME) return { error: "long" };
    if (CONTROLS.test(name) || BIDI.test(name) || /[\\/]/.test(name)) return { error: "chars" };
    if (windows) {
        if (/[<>:"|?*]/.test(name)) return { error: "windows" };
        if (/[. ]$/.test(name)) return { error: "ending" };
        if (reservedName(name)) return { error: "reserved" };
    }
    return { name };
}

/** How much of a name an inline edit selects first: the name without its last extension; a folder, and a name that is only an extension
 *  (`.git`), all. */
export function stemLength(name: string, folder: boolean): number {
    const dot = name.lastIndexOf(".");
    return folder || dot <= 0 ? name.length : dot;
}

/** The paths of the entries, in the folder `parent`; entries that cannot be changed are left out and counted. */
export function pathsOf(parent: string, chosen: BrowseEntry[]): { paths: string[]; names: string[]; skipped: number } {
    const paths: string[] = [], names: string[] = [];
    let skipped = 0;
    for (const e of chosen) {
        const p = changeable(e) ? join(parent, e.name) : undefined;
        if (p === undefined) skipped++;
        else {
            paths.push(p);
            names.push(e.name);
        }
    }
    return { paths: paths.slice(0, MAX_ITEMS), names: names.slice(0, MAX_ITEMS), skipped: skipped + Math.max(0, paths.length - MAX_ITEMS) };
}

/** The same path: the letters of a disk of Windows are the same in either case, the others are not. */
export function samePath(a: string, b: string): boolean {
    return a === b || (windowsPath(a) && windowsPath(b) && a.toLowerCase() === b.toLowerCase());
}

/** `inner` is `outer` or lies under it. */
export function within(outer: string, inner: string): boolean {
    if (samePath(outer, inner)) return true;
    const head = outer.endsWith("/") ? outer : outer + "/";
    return inner.length > head.length && samePath(inner.slice(0, head.length), head);
}

/** What a move or a copy of `paths` into `to` comes to: the paths that go, and those left out - the item itself or a folder under it (it
 *  cannot go into itself), and, for a move, an item already in `to` (nothing to do). A copy into the folder it is in is sent: the machine
 *  says the name is taken. */
export function moveTargets(paths: string[], to: string, copy: boolean): { paths: string[]; into: number; same: number } {
    const go: string[] = [];
    let into = 0, same = 0;
    for (const p of paths) {
        if (within(p, to)) into++;
        else if (!copy && parent(p) !== null && samePath(parent(p) as string, to)) same++;
        else go.push(p);
    }
    return { paths: go, into, same };
}

/** What the user cut or copied in the panel: kept in the page - not on the clipboard of any system -, till the session ends. */
export interface Buffer { copy: boolean; from: string; paths: string[]; names: string[] }

export function toBuffer(copy: boolean, from: string, chosen: BrowseEntry[]): Buffer | undefined {
    const got = pathsOf(from, chosen);
    return got.paths.length === 0 ? undefined : { copy, from, paths: got.paths, names: got.names };
}

/** The `names` of the buffer that are in the folder `path` as the ones cut: they are shown dimmed. */
export const cutNames = (buffer: Buffer | undefined, path: string | null): Set<string> =>
    buffer && !buffer.copy && path !== null && samePath(buffer.from, path) ? new Set(buffer.names) : new Set();

/** The words that say how many items and which: the first three names, then the rest counted. */
export function firstNames(names: string[], show = 3): { shown: string[]; more: number } {
    return { shown: names.slice(0, show), more: Math.max(0, names.length - show) };
}

/** A row dragged: it is the whole selection when it is one of the rows selected, else it alone. */
export function dragged(selected: Set<string>, key: string, keys: string[]): string[] {
    return selected.has(key) ? keys.filter(k => selected.has(k)) : [key];
}

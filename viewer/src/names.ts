// The names of files and folders the machine sends are not to be trusted: before a file is written on this device, its path is cleaned
// here. Pure, no page and no worker is needed: the page and the worker of the session both use it.

/** The longest part of a path, and the most parts. */
export const MAX_SEGMENT = 240;
export const MAX_DEPTH = 32;

/**
 * Control characters, the marks of the direction of the text ( U+200E, U+200F, U+061C, U+202A … U+202E, U+2066 … U+2069 ), the characters with no width
 * ( U+200B, U+2060, U+FEFF ) that make one name look like another, `\` and `:`. U+200C and U+200D stay: names of some scripts need them.
 */
// eslint-disable-next-line no-control-regex
const FORBIDDEN = /[\u0000-\u001f\u007f-\u009f\u061c\u200b\u200e\u200f\u202a-\u202e\u2060\u2066-\u2069\ufeff\\:]/g;

/** One part of a path: the forbidden characters out, at most `MAX_SEGMENT` characters; "" - nothing is left of it. */
function segment(name: string): string {
    let s = name.replace(FORBIDDEN, "").trim();
    if (s.length > MAX_SEGMENT) {
        s = s.slice(0, MAX_SEGMENT);
        const last = s.charCodeAt(s.length - 1);
        if (last >= 0xd800 && last <= 0xdbff) s = s.slice(0, -1); // not half of a pair
    }
    return s;
}

/**
 * The parts of `path` - `/` between them - to write a file by: folders, then the name of the file. `undefined` - the path is refused:
 * a part is `.` or `..`, or there are more than `MAX_DEPTH` parts. A part with nothing left of it is dropped; no part at all - `file`.
 */
export function cleanPath(path: string): string[] | undefined {
    const parts: string[] = [];
    for (const raw of path.split("/")) {
        const s = segment(raw);
        if (s === "") continue;
        if (s === "." || s === "..") return undefined;
        parts.push(s);
    }
    if (parts.length > MAX_DEPTH) return undefined;
    return parts.length === 0 ? ["file"] : parts;
}

/** `name (n)` before the extension: `a.txt` - `a (2).txt`. */
export function numbered(name: string, n: number): string {
    const dot = name.lastIndexOf(".");
    return dot > 0 ? `${name.slice(0, dot)} (${n})${name.slice(dot)}` : `${name} (${n})`;
}

/** The first of `name`, `name (2)`, `name (3)` … that `taken` does not say is there; `undefined` after `tries`. */
export async function unique(name: string, taken: (name: string) => Promise<boolean>, tries = 10_000): Promise<string | undefined> {
    if (!await taken(name)) return name;
    for (let n = 2; n <= tries; n++) {
        const candidate = numbered(name, n);
        if (!await taken(candidate)) return candidate;
    }
    return undefined;
}

/** `name` is not in `dir` ( a folder of that name: taken, too ). */
export const taken = (dir: FileSystemDirectoryHandle) => async (name: string): Promise<boolean> => {
    try {
        await dir.getFileHandle(name);
        return true;
    } catch (e) {
        return (e as DOMException).name !== "NotFoundError";
    }
};

/** Control characters, the marks of the direction of the text, and the characters with no width that make one name look like another. */
// eslint-disable-next-line no-control-regex
const UNSEEN = /[\u0000-\u001f\u007f-\u009f\u061c\u200b\u200e\u200f\u202a-\u202e\u2060\u2066-\u2069\ufeff]/g;

/** Text of the machine as it is shown: what could turn it around, hide in it or break its line is U+FFFD. Only for showing - a name that
 *  goes back to the machine goes as it came. */
export const plain = (text: string): string => text.replace(UNSEEN, "\ufffd");

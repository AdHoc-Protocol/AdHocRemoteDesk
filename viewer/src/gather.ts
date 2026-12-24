// The files a user hands the page - dropped on the screen, or pasted - as a list of files, each with its path under the folder it came
// in. A folder is walked all the way down; the paths have `/` between their parts, the same as the machine sends them.

import type { PastedFile } from "./messages";

/** The most files one drop or paste gives: the same as the walk of the machine. */
export const MAX_FILES = 100_000;

/** A folder has more files than the page sends. */
export class TooManyFiles extends Error {
    constructor(readonly limit: number) {
        super(`more than ${limit} files`);
    }
}

/** What a drop or a paste gave, taken at once - the data of the event cannot be read after it: the entries of the file system, and, for
 *  a page that cannot make entries, the plain files. Empty - no files. */
export interface Taken { entries: FileSystemEntry[]; files: File[] }

/** Takes the files of `data`: call it in the event itself, before any `await`. */
export function take(data: DataTransfer | null): Taken {
    if (!data) return { entries: [], files: [] };
    const entries = [...data.items].filter(i => i.kind === "file")
        .map(i => (typeof i.webkitGetAsEntry === "function" ? i.webkitGetAsEntry() : null))
        .filter((e): e is FileSystemEntry => e !== null);
    return { entries, files: [...data.files] };
}

/**
 * Every file of `taken` and of the folders among them, each with its path. A page that gave no entries gives its plain files, by name.
 * A folder with no files gives none. A file or a folder that cannot be read fails the whole: nothing is left out unnoticed. More than
 * `limit` files: `TooManyFiles`.
 */
export async function gather(taken: Taken, limit = MAX_FILES): Promise<PastedFile[]> {
    if (taken.entries.length === 0) {
        if (taken.files.length > limit) throw new TooManyFiles(limit);
        return taken.files.map(file => ({ file, path: file.name }));
    }
    const out: PastedFile[] = [];
    const walk = async (entry: FileSystemEntry, path: string): Promise<void> => {
        if (entry.isFile) {
            if (out.length >= limit) throw new TooManyFiles(limit);
            const file = await new Promise<File>((resolve, reject) => (entry as FileSystemFileEntry).file(resolve, reject));
            out.push({ file, path });
        } else if (entry.isDirectory) {
            const reader = (entry as FileSystemDirectoryEntry).createReader();
            // a folder is read in batches - a hundred or so at a time - till one comes empty
            for (;;) {
                const batch = await new Promise<FileSystemEntry[]>((resolve, reject) => reader.readEntries(resolve, reject));
                if (batch.length === 0) break;
                for (const inside of batch) await walk(inside, path + "/" + inside.name);
            }
        }
    };
    for (const entry of taken.entries) await walk(entry, entry.name);
    return out;
}

/** The files and folders at the top of `taken`, by name: what the user copied. */
export const names = (taken: Taken): string[] => taken.entries.map(entry => entry.name);

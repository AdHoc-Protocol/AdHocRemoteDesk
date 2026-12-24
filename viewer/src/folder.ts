// The receive folder: a folder of this device the user chose once, to write the files of the machine in. The page keeps its handle in
// IndexedDB - a handle cannot go in a string - and asks the browser again, when a session starts, if it may still write there.

const DATABASE = "adhoc-remotedesk";
const STORE = "kept";
const KEY = "receive-folder";

/** What the browser has of a handle that the DOM types of TypeScript do not name. */
interface Permitted {
    queryPermission?(options: { mode: "readwrite" }): Promise<PermissionState>;
    requestPermission?(options: { mode: "readwrite" }): Promise<PermissionState>;
}

/** The page can ask the user for a folder. */
export const canPick = (view: Window): boolean => typeof (view as unknown as { showDirectoryPicker?: unknown }).showDirectoryPicker === "function";

/** The folder the user picks; `undefined` - the user closed the dialog. */
export async function pick(view: Window): Promise<FileSystemDirectoryHandle | undefined> {
    try {
        return await (view as unknown as { showDirectoryPicker(o: object): Promise<FileSystemDirectoryHandle> }).showDirectoryPicker({ mode: "readwrite", id: "adhoc-remotedesk" });
    } catch {
        return undefined;
    }
}

const database = (): Promise<IDBDatabase> => new Promise((resolve, reject) => {
    const request = indexedDB.open(DATABASE, 1);
    request.onupgradeneeded = () => request.result.createObjectStore(STORE);
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
});

/** Does `action` on the store of the database. A browser with no IndexedDB, or one that refuses it: `undefined`. */
async function use<T>(mode: IDBTransactionMode, action: (store: IDBObjectStore) => IDBRequest<T>): Promise<T | undefined> {
    try {
        const db = await database();
        try {
            return await new Promise<T>((resolve, reject) => {
                const request = action(db.transaction(STORE, mode).objectStore(STORE));
                request.onsuccess = () => resolve(request.result);
                request.onerror = () => reject(request.error);
            });
        } finally {
            db.close();
        }
    } catch (e) {
        console.warn("the receive folder is not kept:", e);
        return undefined;
    }
}

/** The folder kept; `undefined` - none. */
export async function kept(): Promise<FileSystemDirectoryHandle | undefined> {
    const handle = await use<unknown>("readonly", store => store.get(KEY));
    return handle && typeof (handle as FileSystemHandle).kind === "string" ? handle as FileSystemDirectoryHandle : undefined;
}

/** Keeps `handle`; none - forgets the one kept. */
export async function keep(handle: FileSystemDirectoryHandle | undefined): Promise<void> {
    await use<unknown>("readwrite", store => (handle ? store.put(handle, KEY) : store.delete(KEY)) as IDBRequest<unknown>);
}

/** Can the page write in `handle` now. A browser that cannot tell: it cannot write there either. */
export async function granted(handle: FileSystemDirectoryHandle): Promise<boolean> {
    try {
        return await (handle as unknown as Permitted).queryPermission?.({ mode: "readwrite" }) === "granted";
    } catch {
        return false;
    }
}

/** Asks the user to allow the writing: only in the event of a press or a key. */
export async function allow(handle: FileSystemDirectoryHandle): Promise<boolean> {
    try {
        return await (handle as unknown as Permitted).requestPermission?.({ mode: "readwrite" }) === "granted";
    } catch {
        return false;
    }
}

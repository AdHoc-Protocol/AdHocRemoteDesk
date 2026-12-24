// The messages between the page ( desk.ts, the main thread ) and the worker of the session ( worker/session.ts ): small objects
// told apart by `t`, numbers and strings in them, bytes moved - transferred - not copied. The page posts the input once an
// animation frame at most, the worker the numbers of the video once a second. The worker sends no words: what happened, by codes - the
// page says it in the language of its texts ( `Texts` of desk.ts ).

/** What the page tells the worker. */
export const enum W {
    /** Dial the machine: the canvas the video is drawn on goes with it, one for each connection. */
    CONNECT,
    /** The user leaves: the connection closes. */
    LEAVE,
    /** What the pointer and the wheel did in one animation frame of the page. */
    POINTER,
    /** A burst of input begins: the machine returns the time with the first frame after it. */
    STAMP,
    KEY,
    TEXT,
    BUTTON,
    TOUCH,
    /** The page is seen, or not: a page not seen takes no video. */
    VISIBLE,
    FPS,
    /** The resolution of the machine follows the size of the screen of the page, or is restored. */
    FIT,
    /** The display to show. */
    SELECT,
    /** Ask for the rights of an administrator on the machine. */
    ELEVATE,
    /** The sound of the machine on or off. */
    SOUND,
    /** The port of the worklet that plays the sound of the machine. */
    PLAYER,
    /** The port of the worklet of the microphone: it is on. */
    MIC,
    /** The microphone is off; `tell` - the machine is told so. */
    MIC_OFF,
    /** The text on the clipboard of this device: sent to the machine when it is new. */
    CLIPBOARD,
    /** Files to the machine. */
    FILES,
    /** A file from the machine: its user picks it. */
    FILE_REQUEST,
    FILE_CANCEL,
    /** This viewer takes the control of the machine. */
    TAKE_CONTROL,
    /** A piece of a mark drawn over the screen of the machine: every viewer draws, not only the one that controls. */
    MARK,
    /** A picture pasted here, PNG: to the clipboard of the machine. */
    PICTURE,
    /** The privacy mode of the machine on or off. */
    PRIVACY,
    /** The machine restarts. */
    RESTART,
    /** The machine wakes another computer of its network. */
    WAKE,
    /** Files pasted here: to the clipboard of the machine, then the paste goes. */
    CLIP_FILES,
    /** The files copied on the machine: they come, `DOWNLOAD` each with its path. */
    CLIP_FILES_GET,
    /** The line of WebRTC of the page, `rd1o.…`: the machine is asked for the direct way, past the relay. */
    DIRECT_OFFER,
    /** The most the video may take, kilobits a second: the machine goes up to it at the most. */
    MAX_KBPS,
    /** The folder the files of the machine are written in, as they come; none - they are gathered and saved by the page. */
    RECEIVE_FOLDER,
    /** The tests ask what came by which way ( the datagrams, the stream ): the answer is `M.TRACE`; `reset` - the traces start again. */
    TRACE,
    /** Files are dragged over the screen, at a point: the machine says what is under it; `commit` - they are dropped there. */
    DROP_AT,
    /** The machine puts the files selected in its file manager on its clipboard, as told by `M.CLIP_FILES`. */
    GRAB,
    /** The box on the screen of the machine, where its user drags files to, shown or hidden. */
    CATCHER,
    /** The file panel: a folder of the machine is listed. */
    BROWSE,
    /** The file panel: a new folder is made. */
    MAKE_FOLDER,
    /** The file panel: the machine sends these files and folders. */
    FETCH,
    /** The file panel: the files that follow go into this folder. */
    DROP_INTO,
    /** The file panel: a file or a folder gets a new name. */
    RENAME,
    /** The file panel: files and folders go to another folder, or are copied there. */
    MOVE,
    /** The file panel: files and folders go to the trash of the user of the machine. */
    DELETE,
}

/** What the worker tells the page. */
export const enum M {
    /** The key the machine proved by the handshake, and whether it is the key kept for the address. */
    PROVED,
    /** The connection failed: why, in the words of the browser. */
    STATUS,
    /** The connect is done: `ok` - the socket is up, the login is sent. */
    DIALED,
    WELCOME,
    DENIED,
    /** Who watches the machine and who controls it: the input, the fit, the microphone, the clipboard and the files to the machine are
     *  of the one that controls. */
    AUDIENCE,
    /** The connection of the session closed. */
    CLOSED,
    /** How the request for the rights of an administrator goes: a notice of the bar. */
    NOTICE,
    /** The rights of an administrator on the machine. */
    ADMIN,
    /** The size of the frames: the canvas has it now. */
    SIZE,
    /** The display shown now. */
    SCREEN,
    DISPLAYS,
    /** A new shape of the pointer of the machine. */
    CURSOR,
    /** Where the pointer of the machine is. */
    HOST_AT,
    /** How the frames went in the last second. */
    STATS,
    /** Text the machine copied. */
    CLIPBOARD,
    /** How the transfer of a file goes. */
    FILE_STATUS,
    /** A file from the machine, all of it, to save. */
    DOWNLOAD,
    /** The machine cannot play the microphone. */
    MIC_ERROR,
    /** A picture the machine copied, PNG. */
    PICTURE,
    /** The privacy mode of the machine. */
    PRIVACY,
    /** What became of the restart asked. */
    RESTART,
    /** Files were copied on the machine: they come when the page asks. */
    CLIP_FILES,
    /** The files pasted here are on the clipboard of the machine: the paste goes. */
    CLIP_PASTED,
    /** The answer of the machine to `DIRECT_OFFER`: its line, `rd1a.…`; "" - no direct way. */
    DIRECT_ANSWER,
    /** A file of the machine is written in the receive folder; the page has nothing to save. */
    SAVED,
    /** What the files dragged over the screen would go to, as the machine told. */
    DROP_TARGET,
    /** The answer to `BROWSE`. */
    BROWSED,
    /** The answer to `MAKE_FOLDER`. */
    MADE_FOLDER,
    /** The files asked by `FETCH` are on their way, or all came. */
    FETCHING,
    /** The answer to `RENAME`, `MOVE` or `DELETE`. */
    CHANGED,
    /** The video decoder cannot go on: why - `Decoder`. The worker stops decoding; the page connects again. */
    DECODER,
    /** What came by which way: the answer to `W.TRACE`. */
    TRACE,
}

/** Why the decoder gave up: H.265 does not play on this device - the next connect asks for H.264 only; it hangs or fails again and again. */
export const enum Decoder { H265, STUCK }

/** What the machine tells of the place a drop goes to: nothing can be dropped there; the Downloads folder; a folder of the file
 *  manager; the desktop; a program that takes no drop, the files go to the Downloads folder. */
export const enum DropKind { NONE, DOWNLOADS, FOLDER, DESKTOP, APP }

/** What a listing of the file panel holds: the kinds of the machine. The last five are the roots. */
export const enum EntryKind { FILE, FOLDER, LINK, DRIVE, REMOVABLE, NETWORK, OPTICAL, HOME }

/** How a request of the file panel ended, as the machine told, in the numbers of the wire. `TRASH_FAILED` - the machine has no trash for the
 *  item; `PROTECTED` - a path the machine never changes. `TIMEOUT` and `CLOSED` are made by the page: no answer came. */
export const enum BrowseResult { OK, NOT_FOUND, DENIED, NOT_A_FOLDER, BAD_PATH, OFF, BUSY, EXISTS, FAILED, TRASH_FAILED, PROTECTED, TIMEOUT, CLOSED }

/** One entry of a listing; `free`, `total`, `label` only for a root, "" - none. `size`, `modified` ( ms since 1970 ) 0 - not known. */
export interface BrowseEntry {
    name: string;
    kind: EntryKind;
    size: number;
    modified: number;
    hidden: boolean;
    free: number;
    total: number;
    label: string;
}

/** The privacy mode of the machine: on, off; it could not be turned on; the system of the machine has none. */
export const enum Privacy { ON, OFF, FAILED, NOT_SUPPORTED }

/** What became of a restart: the machine restarts; its system refused; its user does not let the viewers. */
export const enum Restart { STARTED, FAILED, NOT_ALLOWED }

/** What the user of the machine lets the viewers do. */
export interface Allowed {
    input: boolean;
    clipboard: boolean;
    files: boolean;
    sound: boolean;
    microphone: boolean;
    privacy: boolean;
    restart: boolean;
    /** The file panel: the owner of the machine turned it on. */
    browse: boolean;
    /** The file panel may rename, move, copy and delete: the owner of the machine turned it on, with `browse`. */
    modify: boolean;
}

/** A file pasted or dropped here: `path` - under the folder copied, `/` between the parts. */
export interface PastedFile { file: File; path: string }

/** The kinds of a touch event. */
export const enum Touch { START, MOVE, END, CANCEL }

/** The numbers of a touch point in `TOUCH.points`, one point after another: id, x, y, radius x, radius y, angle, pressure. */
export const TOUCH_POINT = 7;

/** The rights of an administrator: not yet - the button asks for them; there; not needed by the system of the machine. */
export const enum Admin { ASK, YES, NOT_NEEDED }

/** Why the machine refused the login. */
export const enum Refusal { UNEXPECTED, WRONG_TOKEN, OVERLOAD, OTHER, FULL }

/** The notice of the request for the rights of an administrator: none; the user of the machine is asked; confirmed; declined; failed. */
export const enum Elevation { NONE, ASKING, CONFIRMED, DECLINED, FAILED }

/** The line of a transfer of a file: how far; saved on the machine; received here; failed; wait - one goes on; the user picks; cancelled;
 *  the end of a group of files: how many were saved, and the ones that failed. */
export const enum FileLine { PROGRESS, SAVED, RECEIVED, FAILED, WAIT, PICKING, CANCELLED, SUMMARY }

/** Why a transfer failed. */
export const enum FileWhy { CANCELLED, PROTOCOL, PERMISSION, DISK, IO, OTHER, CLOSED, ENDED }

/** A file of a group that failed: its name, why, and the error of the system of the machine ( -1 - none ). */
export interface FileFailure { name: string; why: FileWhy; code: number }

export interface Display {
    screen: number;
    name: string;
    width: number;
    height: number;
}

/** x and y are fractions of the display, 0 … 65535. */
export type ToWorker =
    /** `check` - what the line carries of the key of the machine, after the token ( src/worker/session.ts, keyCheck ): undefined - nothing;
     *  `codecs` - the bits of `Hello.codecs` the page lets itself ask for ( ../decoding.ts ), those its decoder has aside. */
    | { t: W.CONNECT; address: string; token: string; check: string | undefined; codecs: number; name: string; secret: Uint8Array; kept: Uint8Array | undefined; origin: number; canvas: OffscreenCanvas; port?: MessagePort | undefined; datagrams?: MessagePort | undefined; traced?: boolean }
    | { t: W.TRACE; reset: boolean }
    | { t: W.LEAVE }
    /** `moved` - the pointer is at x, y; dx, dy - pixels of the machine the locked pointer moved; wx, wy - 120ths of a notch. */
    | { t: W.POINTER; moved: boolean; x: number; y: number; dx: number; dy: number; wx: number; wy: number }
    /** `ms` - `performance.now()` of the page. */
    | { t: W.STAMP; ms: number }
    /** `usb` - the USB HID usage; the locks are told only with a key going down. */
    | { t: W.KEY; usb: number; pressed: boolean; caps?: boolean; num?: boolean }
    | { t: W.TEXT; text: string }
    /** `button` - of `PointerEvent.button`, 0 … 4; `locked` - the pointer is locked in the page: the click goes where the pointer of the machine is. */
    | { t: W.BUTTON; button: number; down: boolean; x: number; y: number; locked: boolean }
    /** `points` - `TOUCH_POINT` numbers each. */
    | { t: W.TOUCH; kind: Touch; points: number[] }
    | { t: W.VISIBLE; on: boolean }
    | { t: W.FPS; fps: number }
    /** `kbps`: 250 … 200000, the whole range - no limit. */
    | { t: W.MAX_KBPS; kbps: number }
    /** w, h - the screen of the page in pixels of the device; `now` - else once the window settles. */
    | { t: W.FIT; on: boolean; now: boolean; w: number; h: number }
    | { t: W.SELECT; screen: number }
    | { t: W.ELEVATE }
    | { t: W.SOUND; on: boolean }
    | { t: W.PLAYER; port: MessagePort }
    | { t: W.MIC; port: MessagePort }
    | { t: W.MIC_OFF; tell: boolean }
    | { t: W.CLIPBOARD; text: string }
    | { t: W.PICTURE; png: ArrayBuffer }
    /** `files` - each with its path, `/` between the parts: the path goes as `FileTransfer.Metadata.filename`. */
    | { t: W.FILES; files: PastedFile[] }
    | { t: W.FILE_REQUEST }
    | { t: W.FILE_CANCEL }
    | { t: W.TAKE_CONTROL }
    /** `kind`: 0 a line, 1 a ring, 2 an arrow; `points`: x, y, … added to the stroke, fractions of the canvas, 0 … 65535. */
    | { t: W.MARK; kind: number; stroke: number; done: boolean; color: number; points: number[] }
    | { t: W.PRIVACY; on: boolean }
    | { t: W.RESTART }
    /** `mac` - 48 bits, of `Welcome` of the computer to wake. */
    | { t: W.WAKE; mac: number }
    /** `names` - what the user copied, the files and folders on top. */
    | { t: W.CLIP_FILES; files: PastedFile[]; names: string[] }
    | { t: W.CLIP_FILES_GET }
    | { t: W.DIRECT_OFFER; line: string }
    /** `folder` - undefined: the page saves the files. */
    | { t: W.RECEIVE_FOLDER; folder: FileSystemDirectoryHandle | undefined }
    /** x, y - fractions of the canvas, 0 … 65535. */
    | { t: W.DROP_AT; x: number; y: number; commit: boolean }
    | { t: W.GRAB; x: number; y: number }
    | { t: W.CATCHER; on: boolean }
    /** `path` - undefined: the roots; `skip` - the entries of the folder the answer leaves out: the page asks the next part with it. */
    | { t: W.BROWSE; id: number; path: string | undefined; skip: number }
    /** `path` - the folder the new one is made in. */
    | { t: W.MAKE_FOLDER; id: number; path: string; name: string }
    /** The files and folders of the machine to take, in order: the machine sends one at a time, the worker asks for the next after the one before. */
    | { t: W.FETCH; items: { path: string; folder: boolean }[] }
    | { t: W.DROP_INTO; path: string }
    /** `path` - the item; `name` - its new name, in the same folder. */
    | { t: W.RENAME; id: number; path: string; name: string }
    /** `paths` - 1 … 256; `to` - the folder they go into, with the names they have; `copy` - they stay where they are. */
    | { t: W.MOVE; id: number; paths: string[]; to: string; copy: boolean }
    /** `paths` - 1 … 256: never deleted for good, they go to the trash. */
    | { t: W.DELETE; id: number; paths: string[] };

export type ToMain =
    /** `checked` - by the check of the line, not by the key kept: `accepted` - it is the machine of the line. */
    | { t: M.PROVED; key: Uint8Array; accepted: boolean; checked: boolean }
    /** `error` - why, in the words of the browser. */
    | { t: M.STATUS; error: string }
    /** `error` - why the connect failed, in the words of the browser; "" - the reason went by `STATUS`, or there is none. */
    | { t: M.DIALED; ok: boolean; error: string }
    /** `autostart` - the machine comes back by itself after a restart; `mac`, `network`, `bits` - to wake it through another one of
     *  its network, -1 - unknown. */
    | { t: M.WELCOME; host: string | undefined; administrator: boolean; phone: boolean; allowed: Allowed; autostart: boolean; mac: number; network: number; bits: number }
    /** `code` - the number of the reason the machine sent; `left` - the attempts left, -1 - not told; `forget` - the token was wrong: it is not kept. */
    | { t: M.DENIED; reason: Refusal; code: number; left: number; forget: boolean }
    /** `watchers` - the viewers in, this one among them; `yours` - this one controls; `controller` - the name of the one that does. */
    | { t: M.AUDIENCE; watchers: number; yours: boolean; controller: string; noInput: boolean }
    | { t: M.CLOSED }
    | { t: M.NOTICE; elevation: Elevation }
    | { t: M.ADMIN; admin: Admin }
    | { t: M.SIZE; w: number; h: number }
    | { t: M.SCREEN; screen: number }
    /** `active` - the display the user of the machine works on, -1 - not told. */
    | { t: M.DISPLAYS; displays: Display[]; active: number }
    /** `rgba` - w × h pixels, the hot spot at x, y. */
    | { t: M.CURSOR; w: number; h: number; x: number; y: number; rgba: ArrayBuffer }
    | { t: M.HOST_AT; x: number; y: number; screen: number }
    /** `latency` - from the input to the frame that shows it, ms; -1 - no input yet; `fresh` - it was measured in the last seconds.
     *  `decode` - from a chunk into the decoder to its frame, ms, smoothed; -1 - no frame yet; `queue` - the chunks the decoder holds.
     *  `datagrams` - 0 the session is not over a data channel, 1 over one, the pointer and the sound on the stream, 2 they are datagrams. */
    | { t: M.STATS; w: number; h: number; fps: number; mbps: number; capture: number; encode: number; latency: number; fresh: boolean; decode: number; queue: number; saving: boolean; datagrams: number }
    | { t: M.DECODER; why: Decoder }
    /** `cursor` - [ms since 1970, x, y, way]; `audio` - [ms since 1970, way, number of the datagram]; the way: "u" a datagram, "s" the stream. */
    | { t: M.TRACE; cursor: [number, number, number, string][]; audio: [number, string, number][]; stats: Record<string, number | boolean> }
    | { t: M.CLIPBOARD; text: string }
    | { t: M.PICTURE; png: ArrayBuffer }
    /**
     * `name` - of the file, "" - not known yet; `n` - the percent ( PROGRESS ) or the bytes ( RECEIVED ); `more` - files waiting after it;
     * `code` - the error of the system of the machine, -1 - none; `busy` - a transfer goes on: it can be cancelled.
     * The group of files the file belongs to ( a drop, a paste, a folder ): the file number `at` of `of` ( 0 - not known ), `bytes` of all
     * the files ( 0 - not known ) and how many of them are `done` ( sent, or received ), how many are `saved` and how many `failed` so far; `list` - the ones that failed, with `SUMMARY` and
     * `CANCELLED` only: a failure does not stop the files after it.
     */
    | { t: M.FILE_STATUS; line: FileLine; name: string; n: number; more: number; why: FileWhy; code: number; busy: boolean; at: number; of: number; bytes: number; done: number; saved: number; failed: number; list: FileFailure[] }
    /** `clipboard` - a file of the paste of the files copied on the machine: `name` is its path, `/` between the parts; `last` - the
     *  last of them. */
    | { t: M.DOWNLOAD; blob: Blob; name: string; clipboard: boolean; last: boolean }
    | { t: M.MIC_ERROR }
    | { t: M.PRIVACY; state: Privacy }
    | { t: M.RESTART; state: Restart }
    /** `names` - the files and folders copied, on top; `count`, `bytes` - all the files, of the folders too. */
    | { t: M.CLIP_FILES; names: string[]; count: number; bytes: number }
    | { t: M.CLIP_PASTED }
    | { t: M.DIRECT_ANSWER; line: string }
    /** `path` - where it is in the receive folder, `/` between the parts; `clipboard`, `last` - as of `DOWNLOAD`; `failed` - it could not
     *  be written ( `path` is "" ): it only ends the paste when it was the last. */
    | { t: M.SAVED; path: string; clipboard: boolean; last: boolean; failed: boolean }
    /** `label` - the name of the folder or of the program, "" - none. */
    | { t: M.DROP_TARGET; kind: DropKind; label: string }
    /** `path` - the folder as the machine cleaned it, undefined: the roots; `more` - the folder has entries after these. */
    | { t: M.BROWSED; id: number; result: BrowseResult; path: string | undefined; entries: BrowseEntry[]; more: boolean }
    | { t: M.MADE_FOLDER; id: number; result: BrowseResult }
    /** Files asked from the machine go on, or are all done: no other transfer begins meanwhile. */
    | { t: M.FETCHING; on: boolean }
    /** `result` - OK: all done, else the first that failed; `done`, `failed` - the items; `failedName` - the first that failed, "" - none told. */
    | { t: M.CHANGED; id: number; result: BrowseResult; done: number; failed: number; failedName: string };

// The file panel: a drawer over the left side of the desk that shows the disks and folders of the machine, as a file manager does. The
// user opens a folder there, and what is dropped into the panel goes into exactly that folder - no guess of what lies under the pointer
// of the machine. Files and folders of the machine are taken from it to this device by the receive folder, or as downloads.
//
// The panel talks to the machine through the worker ( ./worker/browse.ts ): a request has an `id`, the answer carries it; only the
// listing asked last is shown, a late answer of an older one is dropped; no answer in 10 seconds is an error. What needs no page - the
// paths, the pages of a listing, the selection - is in ./browse.ts. The names the machine sends are text: they never go through innerHTML.

import { W, M, DropKind, EntryKind, FileLine, BrowseResult, type BrowseEntry, type PastedFile, type ToMain, type ToWorker } from "./messages";
import { take, gather, TooManyFiles, type Taken } from "./gather";
import * as model from "./browse";
import { plain } from "./names";
import type { PluralKey } from "./i18n";

/** The words of the panel: keys of ./i18n/en.ts; the counts ( `host.many` ) are apart. */
const WORDS = [
    "files", "filesTitle", "panelClose", "panelBack", "panelUp", "panelRefresh", "panelRoots", "panelNewFolder", "panelFolderName", "panelCreate",
    "panelCancel", "panelUpload", "panelUploadFolder", "panelDownload", "panelDownloadTitle", "panelHidden", "panelEmpty", "panelLoading",
    "panelLoadingMore", "panelRetry", "panelSelected", "panelFree", "panelColName", "panelColSize", "panelColModified",
    "panelCopyTo", "panelDropNowhere", "panelNothingSelected", "panelBadName", "panelBadPath", "panelLink", "panelDropRefused",
    "panelOpenFirst", "panelEditPath", "panelDroppedOut",
    "browseNotFound", "browseDenied", "browseNotFolder", "browseBadPath", "browseOff", "browseBusy", "browseExists", "browseFailed",
    "browseTimeout", "browseClosed",
    "panelRename", "panelRenameTitle", "panelDelete", "panelDeleteTitle", "panelCut", "panelCutTitle", "panelCopy", "panelCopyTitle", "panelPaste",
    "panelPasteTitle", "panelChanges", "panelPickOne", "panelRenameName",
    "nameEmpty", "nameDots", "nameChars", "nameLong", "nameWindows", "nameEnding", "nameReserved",
    "deleteTitle", "deleteMore", "deleteNote", "deleteGo", "deleteNoTrash",
    "changeRenamed", "changeDeleted", "changeDeleted1", "changeMoved", "changeMoved1", "changeCopied", "changeCopied1", "changePartial",
    "changeAllFailed", "changeExists", "changeNotFound", "changeDenied", "changeOff", "changeProtected", "changeTrashFailed", "changeWait",
    "changeStill", "changeIntoSelf", "changeSame", "changeTooMany",
    "panelViewCompact", "panelViewTable", "panelView", "panelNavigate", "panelActions",
    "panelSaved", "fileWait", "dropNothing", "dropTooMany", "dropFailed", "cancel",
] as const;
export type PanelWords = Record<typeof WORDS[number], string>;

export interface PanelHost {
    post(message: ToWorker): void;
    t: PanelWords;
    fill(template: string, vars: Record<string, string | number>): string;
    /** The text of a count in the language of the desk: `panelItems` is `panelItems_one` or `panelItems_other`, by `n`. */
    many(key: PluralKey, n: number, vars?: Record<string, string | number>): string;
    /** What the panel keeps for the session of the page: the hidden files shown or not. */
    store: { get(name: string): string | undefined; set(name: string, value: string | undefined): void };
    /** A short notice in the bar of the desk. */
    notice(text: string): void;
    /** Before files of the machine are asked: the receive folder is asked for, when there is none; in the event of a press. */
    prepareDownload(): Promise<void>;
    /** Whether prepareDownload would ask the user: the browser then wants a press. */
    willAsk(): boolean;
    /** The user closed the panel - the button or Esc: the keys go back to the machine. */
    closed(): void;
}

export interface Panel {
    readonly element: HTMLElement;
    /** Slides in or out. */
    show(on: boolean): void;
    shown(): boolean;
    /** The machine lets the page browse, and this viewer controls it; else the panel is out, and nothing is asked. `modify` - the machine
     *  lets the page rename, move, copy and delete too; `phone` - the machine is a phone: it has no trash. */
    enable(on: boolean, modify?: boolean, phone?: boolean): void;
    /** The panel has the keys: they are not the machine's. */
    focused(): boolean;
    /** The keys come to the panel. */
    focus(): void;
    /** Where the bar ends: the panel lies under it, pixels from the top. */
    top(px: number): void;
    /** What the worker told; `true` - it is the panel's. */
    take(m: ToMain, text?: string): boolean;
    /** A session begins: what was asked is gone, what is shown is asked again. */
    reset(): void;
    stop(): void;
}

const ICONS: Record<string, string> = {
    back: '<path d="m12 19-7-7 7-7"/><path d="M19 12H5"/>',
    up: '<path d="m5 12 7-7 7 7"/><path d="M12 19V5"/>',
    refresh: '<path d="M21 12a9 9 0 1 1-3-6.7L21 8"/><path d="M21 3v5h-5"/>',
    close: '<path d="M18 6 6 18"/><path d="m6 6 12 12"/>',
    newfolder: '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.7-.9l-.8-1.2A2 2 0 0 0 7.9 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/><path d="M12 10v6"/><path d="M9 13h6"/>',
    upload: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m17 8-5-5-5 5"/><path d="M12 3v12"/>',
    download: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m7 10 5 5 5-5"/><path d="M12 15V3"/>',
    folder: '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.7-.9l-.8-1.2A2 2 0 0 0 7.9 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>',
    file: '<path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8Z"/><path d="M14 2v6h6"/>',
    link: '<path d="M10 13a5 5 0 0 0 7.5.5l3-3a5 5 0 0 0-7-7l-1.7 1.7"/><path d="M14 11a5 5 0 0 0-7.5-.5l-3 3a5 5 0 0 0 7 7l1.7-1.7"/>',
    drive: '<rect x="2" y="13" width="20" height="8" rx="2"/><path d="M6 17h.01"/><path d="m5.5 13 2-8h9l2 8"/>',
    removable: '<rect x="6" y="8" width="12" height="13" rx="2"/><path d="M9 8V3h6v5"/><path d="M10 12h4"/>',
    network: '<rect x="3" y="3" width="18" height="8" rx="2"/><rect x="3" y="13" width="18" height="8" rx="2"/><path d="M7 7h.01M7 17h.01"/>',
    optical: '<circle cx="12" cy="12" r="10"/><circle cx="12" cy="12" r="3"/>',
    home: '<path d="m3 11 9-8 9 8"/><path d="M5 10v10h14V10"/><path d="M10 20v-6h4v6"/>',
    rename: '<path d="M12 20h9"/><path d="M16.4 3.6a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4Z"/>',
    trash: '<path d="M3 6h18"/><path d="M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6"/><path d="M8 6V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/><path d="M10 11v6M14 11v6"/>',
    cut: '<circle cx="6" cy="6" r="3"/><circle cx="6" cy="18" r="3"/><path d="M20 4 8.1 15.9"/><path d="M14.5 14.5 20 20"/><path d="M8.1 8.1 12 12"/>',
    copy: '<rect x="9" y="9" width="13" height="13" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>',
    folderup: '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.7-.9l-.8-1.2A2 2 0 0 0 7.9 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/><path d="m9 13 3-3 3 3"/><path d="M12 10v7"/>',
    list: '<path d="M8 6h13"/><path d="M8 12h13"/><path d="M8 18h13"/><path d="M3 6h.01"/><path d="M3 12h.01"/><path d="M3 18h.01"/>',
    table: '<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18"/><path d="M3 15h18"/><path d="M12 9v12"/>',
    eye: '<path d="M2 12s3.6-7 10-7 10 7 10 7-3.6 7-10 7S2 12 2 12Z"/><circle cx="12" cy="12" r="3"/>',
    eyeoff: '<path d="M9.9 4.2A10 10 0 0 1 12 4c6.4 0 10 8 10 8a17 17 0 0 1-2.4 3.4"/><path d="M6.6 6.6A17 17 0 0 0 2 12s3.6 8 10 8a10 10 0 0 0 5.4-1.6"/><path d="m2 2 20 20"/><path d="M10.6 10.6a3 3 0 0 0 4.2 4.2"/>',
    paste: '<path d="M16 4h2a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2h2"/><rect x="8" y="2" width="8" height="4" rx="1"/>',
};

const svg = (name: string, size = 16) =>
    `<svg viewBox="0 0 24 24" width="${size}" height="${size}" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICONS[name] ?? ""}</svg>`;

const KIND_ICON: Record<number, string> = {
    [EntryKind.FILE]: "file", [EntryKind.FOLDER]: "folder", [EntryKind.LINK]: "link", [EntryKind.DRIVE]: "drive",
    [EntryKind.REMOVABLE]: "removable", [EntryKind.NETWORK]: "network", [EntryKind.OPTICAL]: "optical", [EntryKind.HOME]: "home",
};

/** The style of the panel, with the style of the desk: its variables ( `--rd-*` ) are the desk's. */
export const PANEL_STYLE = `
.rdp{position:absolute;left:0;bottom:0;top:40px;z-index:4;width:min(460px,100%);display:flex;flex-direction:column;container:rdp/inline-size;background:var(--rd-panel);color:var(--rd-fg);border-right:1px solid var(--rd-line);box-shadow:4px 0 16px rgba(0,0,0,.25);transform:translateX(-102%);visibility:hidden;transition:transform .18s ease,visibility 0s .18s,top .18s ease;overscroll-behavior:contain;outline:none}
.rdp.rdp-open{transform:none;visibility:visible;transition:transform .18s ease,visibility 0s,top .18s ease}
@container (max-width:560px){.rdp{width:100%;border-right:0}}
.rdp *{box-sizing:border-box}
.rdp [hidden]{display:none!important}
.rdp button{margin:0;padding:0 8px;height:28px;border:0;border-radius:6px;background:transparent;color:var(--rd-fg);font:inherit;cursor:pointer;white-space:nowrap;flex:none;display:inline-flex;align-items:center;gap:5px}
.rdp button:hover:not(:disabled){background:var(--rd-hover)}
.rdp button:disabled{color:var(--rd-muted);opacity:.55;cursor:default}
.rdp button:focus-visible,.rdp input:focus-visible,.rdp-list:focus-visible{outline:2px solid var(--rd-accent);outline-offset:-2px}
.rdp-head{display:flex;align-items:center;gap:4px;padding:6px 8px 2px;font-weight:600}
.rdp-head .rdp-title{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.rdp-tools{display:flex;align-items:center;flex-wrap:wrap;gap:2px 2px;padding:3px 8px}
.rdp-actions{gap:2px 10px}
.rdp-group{display:inline-flex;align-items:center;gap:2px}
.rdp-changes{display:inline-flex;align-items:center;flex-wrap:wrap;gap:2px 10px}
.rdp-changes[hidden]{display:none}
.rdp-group+.rdp-group,.rdp-changes{padding-left:10px;border-left:1px solid var(--rd-line)}
.rdp-grow{flex:1}
.rdp button.rdp-ib{width:30px;padding:0;justify-content:center}
.rdp button[aria-pressed=true]{background:color-mix(in srgb,var(--rd-accent) 24%,transparent);color:var(--rd-accent)}
.rdp-seg{display:inline-flex;border:1px solid var(--rd-line);border-radius:6px;overflow:hidden}
.rdp-seg button{height:26px;border-radius:0;width:30px}
.rdp-seg button[aria-pressed=true]{background:var(--rd-accent);color:#fff}
.rdp-path{display:flex;align-items:center;gap:0;margin:2px 8px 4px;min-height:30px;padding:0 4px;border:1px solid var(--rd-line);border-radius:6px;overflow-x:auto;scrollbar-width:none;white-space:nowrap;cursor:text}
.rdp-path::-webkit-scrollbar{display:none}
.rdp-path button{height:24px;padding:0 5px;color:var(--rd-accent)}
.rdp-path .rdp-here{color:var(--rd-fg);font-weight:600}
.rdp-path .rdp-spacer{flex:1;align-self:stretch;min-width:28px}
.rdp-path .rdp-div{color:var(--rd-muted);flex:none}
.rdp-path input{flex:1;min-width:0;height:26px;border:0;background:transparent;color:var(--rd-fg);font:inherit;padding:0 4px;outline:none}
.rdp-make{display:flex;flex-wrap:wrap;align-items:center;gap:4px;padding:2px 8px 6px}
.rdp-make[hidden]{display:none}
.rdp-make input{flex:1;min-width:8ch;height:28px;padding:0 8px;border:1px solid var(--rd-line);border-radius:6px;background:transparent;color:var(--rd-fg);font:inherit}
.rdp-error{color:var(--rd-bad);flex-basis:100%;white-space:normal}
.rdp-error:empty{display:none}
.rdp-cols{display:grid;grid-template-columns:minmax(0,1fr) 72px 76px;gap:8px;padding:2px 14px;color:var(--rd-muted);font-size:12px;border-bottom:1px solid var(--rd-line);user-select:none}
.rdp-cols span:nth-child(2),.rdp-row .rdp-size{text-align:right}
.rdp-body{position:relative;flex:1;min-height:0;display:flex;flex-direction:column}
.rdp-list{flex:1;min-height:0;overflow-y:auto;overscroll-behavior:contain;outline:none;touch-action:pan-y;user-select:none;-webkit-user-select:none}
.rdp-box{position:relative}
.rdp-slab.rdp-win{position:absolute;left:0;right:0;top:0}
.rdp-ic{display:inline-flex}
.rdp-hold{position:absolute;left:0;top:0;width:0;height:0;overflow:hidden}
.rdp-row{display:grid;grid-template-columns:minmax(0,1fr) 72px 76px;gap:8px;align-items:center;padding:0 14px;height:30px;cursor:default;content-visibility:auto;contain-intrinsic-size:auto 30px;border-left:3px solid transparent}
/* the compact view is the list of the File Explorer: the names go down a column, then in the next one to the right; it scrolls aside */
.rdp-list.rdp-compact{overflow-x:scroll;overflow-y:hidden;touch-action:pan-x}
.rdp-compact .rdp-box{width:max-content;min-width:100%}
.rdp-compact .rdp-slab{display:grid;grid-auto-flow:column;grid-auto-columns:220px}
.rdp-compact .rdp-slab.rdp-win{right:auto}
.rdp-compact .rdp-row{grid-template-columns:minmax(0,1fr);height:var(--rh);contain-intrinsic-size:auto var(--rh);padding:0 8px}
.rdp-compact .rdp-row.rdp-root{min-height:0;padding-top:0;padding-bottom:0}
.rdp-compact .rdp-size,.rdp-compact .rdp-mod,.rdp-compact .rdp-free{display:none}
.rdp-compact .rdp-name{gap:6px}
.rdp-compact .rdp-edit{height:20px;padding:0 4px}
.rdp-body>.rdp-note{position:absolute;left:0;right:0;top:0}
.rdp-more:empty{display:none}
.rdp-body>.rdp-more{position:absolute;right:10px;bottom:18px;padding:2px 8px;border-radius:4px;background:var(--rd-panel)}
.rdp-row:hover{background:var(--rd-hover)}
.rdp-row.rdp-sel{background:color-mix(in srgb,var(--rd-accent) 22%,transparent)}
.rdp-row.rdp-focus{border-left-color:var(--rd-accent)}
.rdp-list:focus-visible .rdp-row.rdp-focus{box-shadow:inset 0 0 0 1px var(--rd-accent)}
.rdp-row.rdp-target,.rdp-list.rdp-target{background:color-mix(in srgb,var(--rd-accent) 30%,transparent);outline:2px dashed var(--rd-accent);outline-offset:-2px}
.rdp-row.rdp-hiddenfile{opacity:.6}
.rdp-row.rdp-unusable{opacity:.4;text-decoration:line-through}
.rdp-name{display:flex;align-items:center;gap:8px;min-width:0}
.rdp-name svg{flex:none;color:var(--rd-muted)}
.rdp-name .rdp-kind-folder,.rdp-name .rdp-kind-home{color:var(--rd-accent)}
.rdp-name span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.rdp-size,.rdp-mod{color:var(--rd-muted);font-size:12px;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.rdp-row.rdp-root{height:auto;min-height:32px;padding-top:5px;padding-bottom:5px;contain-intrinsic-size:auto 46px;grid-template-columns:minmax(0,1fr)}
.rdp-root .rdp-name{align-items:flex-start;flex-direction:row}
.rdp-root .rdp-name svg{margin-top:2px}
.rdp-rootbox{min-width:0;flex:1;display:flex;flex-direction:column;gap:3px}
/* too narrow for the tools in one row: they wrap by group, the dividers would stand at the start of a line */
@container rdp (max-width:340px){.rdp-changes,.rdp-group+.rdp-group{padding-left:0;border-left:0}}
/* after the rows: a narrow panel has no column of dates */
@container rdp (max-width:380px){.rdp-cols,.rdp-row{grid-template-columns:minmax(0,1fr) 72px}.rdp-mod,.rdp-cols span:nth-child(3){display:none}}
.rdp-meter{height:5px;border-radius:3px;background:var(--rd-line);overflow:hidden}
.rdp-meter i{display:block;height:100%;background:var(--rd-accent)}
.rdp-meter.rdp-full i{background:var(--rd-bad)}
.rdp-free{color:var(--rd-muted);font-size:12px}
.rdp-note{padding:18px 14px;color:var(--rd-muted);text-align:center;white-space:normal}
.rdp-note.rdp-bad{color:var(--rd-bad)}
.rdp-note button{margin-top:8px;border:1px solid var(--rd-line)}
.rdp-more{padding:6px 14px;color:var(--rd-muted);text-align:center;font-size:12px}
.rdp-spin{position:absolute;right:10px;top:8px;width:18px;height:18px;border:2px solid var(--rd-line);border-top-color:var(--rd-accent);border-radius:50%;animation:rdp-turn .8s linear infinite;pointer-events:none}
.rdp-spin[hidden]{display:none}
@keyframes rdp-turn{to{transform:rotate(360deg)}}
@media (prefers-reduced-motion:reduce){.rdp,.rdp.rdp-open{transition:none}.rdp-spin{animation-duration:2.4s}}
.rdp-foot{display:flex;flex-direction:column;gap:2px;padding:5px 12px 7px;border-top:1px solid var(--rd-line);color:var(--rd-muted);font-size:12px}
.rdp-foot .rdp-line{display:flex;align-items:center;gap:6px;min-height:20px}
.rdp-foot .rdp-line span{flex:1;min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.rdp-hint{color:var(--rd-accent);font-weight:600}
.rdp-foot button{height:22px;border:1px solid var(--rd-line)}
.rdp-changes{padding-top:0}
.rdp-row.rdp-cut{opacity:.5}
.rdp-row[draggable=true]{-webkit-user-drag:element}
.rdp-edit{flex:1;min-width:0;height:24px;padding:0 6px;border:1px solid var(--rd-accent);border-radius:4px;background:var(--rd-bg);color:var(--rd-fg);font:inherit;user-select:text;-webkit-user-select:text}
.rdp-edit.rdp-badname{border-color:var(--rd-bad);outline:1px solid var(--rd-bad)}
.rdp-path button.rdp-target{background:color-mix(in srgb,var(--rd-accent) 30%,transparent);outline:2px dashed var(--rd-accent);outline-offset:-2px}
.rdp-modal{position:absolute;inset:0;z-index:5;display:flex;align-items:center;justify-content:center;padding:16px;background:rgba(0,0,0,.45)}
.rdp-modal[hidden]{display:none}
.rdp-dialog{width:min(380px,100%);max-height:100%;overflow:auto;padding:16px;border:1px solid var(--rd-line);border-radius:10px;background:var(--rd-panel);color:var(--rd-fg);box-shadow:0 8px 28px rgba(0,0,0,.4)}
.rdp-dialog h2{margin:0 0 8px;font-size:16px}
.rdp-dialog p{margin:6px 0}
.rdp-dialog ul{margin:6px 0;padding-left:20px}
.rdp-dialog li{overflow-wrap:anywhere}
.rdp-dialog .rdp-quiet{color:var(--rd-muted)}
.rdp-buttons{display:flex;justify-content:flex-end;gap:8px;margin-top:14px}
.rdp-buttons button{height:32px;padding:0 14px;border:1px solid var(--rd-line)}
.rdp-buttons button.rdp-danger{background:var(--rd-bad);border-color:var(--rd-bad);color:#fff}
.rdp-buttons button.rdp-danger:hover:not(:disabled){background:var(--rd-bad);filter:brightness(1.1)}
@media (prefers-color-scheme:dark){.rdp-buttons button.rdp-danger{color:#1a0805}}
.rdp-ghost{position:fixed;left:-999px;top:0;padding:4px 10px;border-radius:6px;background:var(--rd-accent);color:#fff;font-size:13px}
`;

/** A row is `ROW_TABLE` high, in pixels, or `ROW_COMPACT` in the compact view (`ROOT_COMPACT` for a disk there); `--rh` of the list says so to the style.
 *  The compact view is columns `COL_W` wide. A list of more than `WINDOW_MIN` rows draws only the rows in view and `OVER` rows (`OVER_COLS`
 *  columns) beyond each edge of it. */
const ROW_TABLE = 30, ROW_COMPACT = 24, ROOT_COMPACT = 40;
const COL_W = 220;
const WINDOW_MIN = 300;
const OVER = 12, OVER_COLS = 2;

/** The most a list waits for an answer. */
const WAIT_MS = 10_000;
/** After the last file of a transfer, the list is asked again once nothing more is coming for so long. */
const REFRESH_MS = 700;

/** A change of the machine asked: `n` items; `name` - the first of them, or the new name of a rename; `to` - the name of the folder they go
 *  into; `cut` - the buffer is spent when it is done; `select` - the names to select once the list is asked again. */
interface Change { op: "rename" | "delete" | "move" | "copy"; n: number; name: string; to: string; cut: boolean; select: string[] }

/** A change may run this long: the machine stops it then, too. */
const CHANGE_WAIT_MS = 10 * 60_000;
/** The private type of the data of a drag of rows of this panel: a drop from the system carries `Files`, never this. */
const ROWS_TYPE = "application/x-adhoc-remotedesk-rows";
const OUT_TYPE = "application/x-adhoc-remotedesk-out"; // rows dragged only to be taken out of the window

/** What a request waits for: a listing of the folder asked ( `list` ), the next part of it ( `page` ), a new folder ( `make` ), a change
 *  ( `change` ). A change that ran out of time ( `late` ) is waited for no more, its answer is still taken. */
interface Request { kind: "list" | "page" | "make" | "change"; timer: ReturnType<typeof setTimeout>; name: string; skip: number; change?: Change; late?: boolean }

export function start(root: HTMLElement, host: PanelHost): Panel {
    const { t, fill } = host;
    const doc = root.ownerDocument;
    const el = <K extends keyof HTMLElementTagNameMap>(tag: K, className = "", text = ""): HTMLElementTagNameMap[K] => {
        const e = doc.createElement(tag);
        if (className) e.className = className;
        if (text) e.textContent = text;
        return e;
    };
    /** A button with an icon: `label` - its name for the readers of the screen; `title` - what the pointer tells, `label` when none. */
    const tool = (icon: string, label: string, title = label): HTMLButtonElement => {
        const b = el("button", "rdp-ib");
        b.type = "button";
        b.title = title;
        b.setAttribute("aria-label", label);
        b.innerHTML = svg(icon);
        return b;
    };
    /** A row of tools: a toolbar, the keys of the page are not its own - the Tab goes through the buttons. */
    const bar = (label: string, className: string, ...parts: HTMLElement[]): HTMLElement => {
        const row = el("div", "rdp-tools " + className);
        row.setAttribute("role", "toolbar");
        row.setAttribute("aria-label", label);
        row.append(...parts);
        return row;
    };
    const group = (...buttons: HTMLElement[]): HTMLElement => {
        const g = el("span", "rdp-group");
        g.setAttribute("role", "group");
        g.append(...buttons);
        return g;
    };

    // ── the elements ──

    const panel = el("div", "rdp");
    panel.tabIndex = -1;
    panel.setAttribute("role", "dialog");
    panel.setAttribute("aria-label", t.files);
    panel.setAttribute("inert", "");
    const head = el("div", "rdp-head");
    const closeButton = tool("close", t.panelClose);
    head.append(el("span", "rdp-title", t.files), closeButton);

    const backButton = tool("back", t.panelBack);
    const upButton = tool("up", t.panelUp);
    const refreshButton = tool("refresh", t.panelRefresh);
    const newButton = tool("newfolder", t.panelNewFolder);
    const uploadButton = tool("upload", t.panelUpload);
    const folderButton = tool("folderup", t.panelUploadFolder);
    const downloadButton = tool("download", t.panelDownload, t.panelDownloadTitle);
    // how the list looks: kept by the page, for every machine
    let compact = host.store.get("panel.view") !== "table";
    let showHidden = host.store.get("panel.hidden") === "1";
    const hiddenButton = tool("eye", t.panelHidden);
    const compactButton = tool("list", t.panelViewCompact);
    const tableButton = tool("table", t.panelViewTable);
    const views = el("span", "rdp-seg");
    views.setAttribute("role", "group");
    views.setAttribute("aria-label", t.panelView);
    views.append(compactButton, tableButton);
    const nav = bar(t.panelNavigate, "rdp-nav", group(backButton, upButton, refreshButton), el("span", "rdp-grow"), hiddenButton, views);

    // what changes the machine: only when its owner lets the page ( `modify` )
    const renameButton = tool("rename", t.panelRename, t.panelRenameTitle);
    const deleteButton = tool("trash", t.panelDelete, t.panelDeleteTitle);
    const cutButton = tool("cut", t.panelCut, t.panelCutTitle);
    const copyButton = tool("copy", t.panelCopy, t.panelCopyTitle);
    const pasteButton = tool("paste", t.panelPaste, t.panelPasteTitle);
    const changeTools = el("span", "rdp-changes");
    changeTools.setAttribute("role", "group");
    changeTools.setAttribute("aria-label", t.panelChanges);
    changeTools.hidden = true;
    changeTools.append(group(renameButton, deleteButton), group(cutButton, copyButton, pasteButton));
    const actions = bar(t.panelActions, "rdp-actions", group(newButton, uploadButton, folderButton, downloadButton), changeTools);

    const pathBar = el("div", "rdp-path");
    pathBar.title = t.panelEditPath;
    const makeForm = el("form", "rdp-make");
    makeForm.hidden = true;
    makeForm.noValidate = true;
    const makeInput = el("input");
    makeInput.type = "text";
    makeInput.maxLength = 255;
    makeInput.placeholder = t.panelFolderName;
    makeInput.setAttribute("aria-label", t.panelFolderName);
    makeInput.autocomplete = "off";
    const makeOk = el("button", "", t.panelCreate);
    makeOk.type = "submit";
    const makeCancel = el("button", "", t.panelCancel);
    makeCancel.type = "button";
    const makeError = el("div", "rdp-error");
    makeError.setAttribute("role", "alert");
    makeForm.append(makeInput, makeOk, makeCancel, makeError);

    const cols = el("div", "rdp-cols");
    cols.append(el("span", "", t.panelColName), el("span", "", t.panelColSize), el("span", "", t.panelColModified));
    const list = el("div", "rdp-list");
    list.tabIndex = 0;
    list.setAttribute("role", "listbox");
    list.setAttribute("aria-multiselectable", "true");
    list.setAttribute("aria-label", t.files);
    const spinner = el("div", "rdp-spin");
    spinner.hidden = true;
    spinner.setAttribute("role", "status");
    spinner.title = t.panelLoading;
    const body = el("div", "rdp-body");
    body.append(list, spinner);

    const count = el("span");
    const hint = el("span", "rdp-hint");
    hint.hidden = true;
    const transfer = el("span");
    const cancelButton = el("button", "", t.cancel);
    cancelButton.type = "button";
    cancelButton.hidden = true;
    const foot = el("div", "rdp-foot");
    const line1 = el("div", "rdp-line"), line2 = el("div", "rdp-line");
    line1.append(count, hint);
    line2.append(transfer, cancelButton);
    foot.append(line1, line2);

    const pickFiles = el("input");
    pickFiles.type = "file";
    pickFiles.multiple = true;
    pickFiles.hidden = true;
    const pickFolder = el("input");
    pickFolder.type = "file";
    pickFolder.hidden = true;
    pickFolder.setAttribute("webkitdirectory", "");

    // the question before the trash: over the panel, inside the page
    const modal = el("div", "rdp-modal");
    modal.hidden = true;
    const dialog = el("div", "rdp-dialog");
    dialog.setAttribute("role", "alertdialog");
    dialog.setAttribute("aria-modal", "true");
    const dialogTitle = el("h2", "", t.deleteTitle);
    dialogTitle.id = "rdp-delete-title-" + Math.random().toString(36).slice(2, 8);
    const dialogBody = el("div");
    dialogBody.id = "rdp-delete-body-" + Math.random().toString(36).slice(2, 8);
    dialog.setAttribute("aria-labelledby", dialogTitle.id);
    dialog.setAttribute("aria-describedby", dialogBody.id);
    const dialogCancel = el("button", "", t.panelCancel);
    dialogCancel.type = "button";
    const dialogGo = el("button", "rdp-danger", t.deleteGo);
    dialogGo.type = "button";
    const dialogButtons = el("div", "rdp-buttons");
    dialogButtons.append(dialogCancel, dialogGo);
    dialog.append(dialogTitle, dialogBody, dialogButtons);
    modal.append(dialog);

    panel.append(head, nav, actions, pathBar, makeForm, cols, body, foot, pickFiles, pickFolder, modal);
    root.append(panel);

    // ── the state ──

    let enabled = false;
    let open = false;
    /** The folder shown, or asked: `null` - the roots. */
    let path: string | null = null;
    let entries: BrowseEntry[] = [];
    let more = false;
    let failure = "";
    let failedPaging = false;
    let pagingError = "";
    let loaded = false;
    let selection = model.none();
    /** The rows shown, in order: the entries with the hidden ones out when they are. */
    let rows: BrowseEntry[] = [];
    let rowKeys: string[] = [];
    /** The names in `entries`: a page that comes is told from what is there without a pass over the whole listing. */
    const known = new Set<string>();
    /** Changes when the rows are made anew: what is worked out from the rows and the selection is kept till then. */
    let rowsVersion = 0;
    /** The folders visited: Back goes along them. */
    let history: (string | null)[] = [null];
    let at = 0;
    let nextId = 1;
    /** The request of the listing now shown: an answer of any other listing is dropped. */
    let listId = 0;
    const requests = new Map<number, Request>();
    /** After a new folder is made, an item renamed, items pasted: these names are selected once the list comes. */
    let selectAfter: string[] = [];
    /** The machine lets the page rename, move, copy and delete; the machine is a phone: it has no trash. */
    let modify = false;
    let phone = false;
    /** What was cut or copied here: kept in the page till the session ends. */
    let buffer: model.Buffer | undefined;
    /** The rows being dragged: their paths, and their names. */
    let dragRows: { paths: string[]; names: string[] } | undefined;
    /** The rows being dragged that can be fetched: dropped outside the window, they are downloaded. */
    let dragOut: BrowseEntry[] = [];

    const keyOf = (e: BrowseEntry): string => e.name;

    // ── requests ──

    const ask = (kind: Request["kind"], make: (id: number) => void, name = "", skip = 0, change?: Change): number => {
        const id = nextId++;
        const timer = setTimeout(() => (kind === "change" ? still(id) : answered(id, BrowseResult.TIMEOUT)), kind === "change" ? CHANGE_WAIT_MS : WAIT_MS);
        const r: Request = { kind, timer, name, skip };
        if (change) r.change = change;
        requests.set(id, r);
        make(id);
        return id;
    };

    /** A list is being asked: not a new folder, not a change. */
    const isList = (r: Request) => r.kind === "list" || r.kind === "page";
    /** A change is on its way, and the page waits for it. */
    const changing = () => [...requests.values()].some(r => r.kind === "change" && !r.late);

    /** The machine does not answer a change in 10 minutes: it is told, the buttons are free; the answer, if it comes, is taken. */
    function still(id: number): void {
        const r = requests.get(id);
        if (!r || r.kind !== "change") return;
        r.late = true;
        host.notice(t.changeStill);
        paint();
    }

    const forget = () => {
        for (const r of requests.values()) clearTimeout(r.timer);
        requests.clear();
    };

    /** `change` - the words for an item that was to be changed, not for a folder that was to be listed. */
    const why = (result: BrowseResult, change = false): string => {
        if (change) {
            switch (result) {
                case BrowseResult.NOT_FOUND: return t.changeNotFound;
                case BrowseResult.DENIED: return t.changeDenied;
                case BrowseResult.OFF: return t.changeOff;
                case BrowseResult.PROTECTED: return t.changeProtected;
                case BrowseResult.TRASH_FAILED: return phone ? t.deleteNoTrash : t.changeTrashFailed;
            }
        }
        switch (result) {
            case BrowseResult.NOT_FOUND: return t.browseNotFound;
            case BrowseResult.DENIED: return t.browseDenied;
            case BrowseResult.NOT_A_FOLDER: return t.browseNotFolder;
            case BrowseResult.BAD_PATH: return t.browseBadPath;
            case BrowseResult.OFF: return t.browseOff;
            case BrowseResult.BUSY: return t.browseBusy;
            case BrowseResult.EXISTS: return t.browseExists;
            case BrowseResult.PROTECTED: return t.changeProtected;
            case BrowseResult.TRASH_FAILED: return phone ? t.deleteNoTrash : t.changeTrashFailed;
            case BrowseResult.TIMEOUT: return t.browseTimeout;
            case BrowseResult.CLOSED: return t.browseClosed;
            default: return t.browseFailed;
        }
    };

    /** The listing of `to` is asked; the old one stays on the screen, dimmed by the spinner, till the answer comes. */
    function go(to: string | null, how: "push" | "replace" | "keep" = "push"): void {
        if (how === "push") {
            if (history[at] !== to) {
                history = history.slice(0, at + 1);
                history.push(to);
                at = history.length - 1;
            }
        } else if (how === "replace") history[at] = to;
        const moved = to !== path;
        path = to;
        if (moved) {
            selection = model.none();
            closeMake();
            cancelEdit();
        }
        failure = "";
        failedPaging = false;
        for (const [id, r] of requests) {
            if (!isList(r)) continue;
            clearTimeout(r.timer);
            requests.delete(id);
        }
        listId = ask("list", id => host.post({ t: W.BROWSE, id, path: to ?? undefined, skip: 0 }));
        paint();
    }

    const listing = () => [...requests.values()].some(isList);

    /** The next part of a long folder is asked. */
    function loadMore(): void {
        if (!more || failedPaging || listing()) return;
        const skip = entries.length;
        ask("page", id => host.post({ t: W.BROWSE, id, path: path ?? undefined, skip }), "", skip);
        paint();
    }

    function answered(id: number, result: BrowseResult, got?: Extract<ToMain, { t: M.BROWSED }>): void {
        const r = requests.get(id);
        if (!r) return; // late, or of a listing given up
        clearTimeout(r.timer);
        requests.delete(id);
        if (r.kind === "make") {
            if (result === BrowseResult.OK) {
                selectAfter = [r.name];
                closeMake();
                list.focus();
                go(path, "keep");
            } else {
                makeError.textContent = why(result);
                makeInput.focus();
                paint();
            }
            return;
        }
        if (r.kind === "list" && id !== listId) return;
        if (result !== BrowseResult.OK || !got) {
            if (r.kind === "list") {
                failure = why(result);
                entries = [];
                known.clear();
                more = false;
                loaded = true;
                rebuild();
            } else {
                failedPaging = true;
                pagingError = why(result);
                paint();
            }
            return;
        }
        if (r.kind === "list") {
            // the folder the machine says it listed: its clean form
            if (got.path !== undefined && got.path !== path) {
                path = got.path;
                history[at] = got.path;
            }
            entries = path === null ? model.orderRoots(got.entries) : got.entries;
            known.clear();
            for (const e of entries) known.add(e.name);
            more = model.moreAfter(got.more, 0, entries.length);
            loaded = true;
            failure = "";
            if (selectAfter.length > 0) {
                const keys = visibleEntries().map(keyOf);
                const wanted = new Set(selectAfter);
                selectAfter = [];
                const at = keys.map((k, i) => (wanted.has(k) ? i : -1)).filter(i => i >= 0);
                if (at.length > 0) selection = { keys: new Set(at.map(i => keys[i]!)), anchor: at[0]!, focus: at[0]! };
            }
            rebuild();
            if (selection.focus >= 0) scrollTo(selection.focus);
        } else {
            // a page that is not the next one - it came twice, or after the list changed - is not added
            const before = entries.length;
            if (!model.addPage(entries, known, got.entries, r.skip)) return paint();
            more = model.moreAfter(got.more, before, entries.length);
            append(before);
        }
    }

    const visibleEntries = () => model.visible(entries, showHidden);

    // ── drawing ──
    //
    // A folder of tens of thousands of names is not drawn whole: past `WINDOW_MIN` rows only the rows in view and a few around them are
    // in the page, the rest of the height is a box of the size they would make. Every row has the height of its view then.

    const rowH = () => compact ? (path === null ? ROOT_COMPACT : ROW_COMPACT) : ROW_TABLE;
    /** The rows in a column of the compact view: as many as the list is high. */
    let perCol = 1;
    const fitCol = () => Math.max(1, Math.floor((list.clientHeight || 600) / rowH()));
    const protos = new Map<string, Element>();
    /** The icon `name` of `size`: made once, copied after - parsing a string for each of thousands of rows is slow. */
    const iconOf = (name: string, size: number): Element => {
        const key = name + size;
        let proto = protos.get(key);
        if (!proto) {
            const holder = doc.createElement("template");
            holder.innerHTML = svg(name, size);
            protos.set(key, proto = holder.content.firstElementChild!);
        }
        return proto.cloneNode(true) as Element;
    };

    const rowId = "rdp-" + Math.random().toString(36).slice(2, 8) + "-";
    const frame = el("div", "rdp-box");
    const slab = el("div", "rdp-slab");
    /** Where the row being dragged waits when it is scrolled out of the page: the browser tells the end of a drag to the row it began on, and
     *  only a row that is in the page passes it on. */
    const hold = el("div", "rdp-hold");
    frame.append(slab, hold);
    list.append(frame);
    let dragRow: HTMLElement | undefined;
    const leave = (row: ChildNode) => { if (row === dragRow) hold.append(row); else row.remove(); };
    /** The rows in the page: `drawnFrom` up to `drawnTo`, not including it. */
    let drawnFrom = 0, drawnTo = 0;
    let windowed = false;
    /** What follows the rows: a note, or the line that more is coming. */
    let tail: HTMLElement | undefined;
    /** The names cut here, for the rows' dimming: kept from the last `decorate`. */
    let cutSet = new Set<string>();
    let watching: Window | undefined;
    let sizes: ResizeObserver | undefined;

    function makeRow(e: BrowseEntry, i: number): HTMLElement {
        const row = el("div", "rdp-row");
        row.dataset["i"] = String(i);
        row.id = rowId + i;
        row.setAttribute("role", "option");
        if (windowed) {
            row.setAttribute("aria-posinset", String(i + 1));
            row.setAttribute("aria-setsize", more ? "-1" : String(rows.length));
        }
        if (e.hidden) row.classList.add("rdp-hiddenfile");
        if (!model.usable(e)) row.classList.add("rdp-unusable");
        if (path !== null && draggable(e)) row.draggable = true;
        const name = el("div", "rdp-name");
        const ic = el("span", "rdp-ic" + (e.kind === EntryKind.HOME ? " rdp-kind-home" : e.kind === EntryKind.FOLDER ? " rdp-kind-folder" : ""));
        ic.append(iconOf(KIND_ICON[e.kind] ?? "file", compact && !model.isRoot(e.kind) ? 16 : 18));
        name.append(ic);
        if (model.isRoot(e.kind)) {
            row.classList.add("rdp-root");
            const box = el("div", "rdp-rootbox");
            const label = el("span", "", plain(model.rootName(e)));
            box.append(label);
            let free = "";
            const used = model.usedPart(e);
            if (used >= 0) {
                const meter = el("div", "rdp-meter" + (used > 0.9 ? " rdp-full" : ""));
                const bar = el("i");
                bar.style.width = Math.round(used * 100) + "%";
                meter.append(bar);
                free = fill(t.panelFree, { free: model.sizeText(e.free), total: model.sizeText(e.total) });
                box.append(meter, el("span", "rdp-free", free));
            }
            name.append(box);
            row.title = plain(model.rootPath(e) ?? e.name) + (free ? "\n" + free : "");
            row.append(name);
        } else {
            const label = plain(e.name);
            name.append(el("span", "", label));
            row.title = label;
            const mod = el("div", "rdp-mod", model.dateText(e.modified));
            if (e.modified) mod.title = model.dateTitle(e.modified);
            row.append(name, el("div", "rdp-size", e.kind === EntryKind.FILE ? model.sizeText(e.size) : ""), mod);
        }
        mark(row, i);
        return row;
    }

    /** The marks of selection and of the keyboard on the row `i`. */
    function mark(row: HTMLElement, i: number): void {
        const key = rowKeys[i] ?? "";
        const on = selection.keys.has(key);
        row.classList.toggle("rdp-sel", on);
        row.setAttribute("aria-selected", String(on));
        row.classList.toggle("rdp-focus", i === selection.focus);
        row.classList.toggle("rdp-cut", cutSet.has(key));
    }

    /** Sizes the box for the rows, and says if they are drawn by the window. */
    function layoutBox(): void {
        windowed = path !== null && rows.length > WINDOW_MIN;
        perCol = compact ? fitCol() : 1;
        list.style.setProperty("--rh", rowH() + "px");
        if (compact) {
            slab.style.gridTemplateRows = `repeat(${perCol}, ${rowH()}px)`;
            frame.style.width = windowed ? Math.ceil(rows.length / perCol) * COL_W + "px" : "";
            frame.style.height = perCol * rowH() + "px";
        } else {
            slab.style.gridTemplateRows = "";
            frame.style.width = "";
            frame.style.height = windowed ? rows.length * rowH() + "px" : "";
        }
        slab.classList.toggle("rdp-win", windowed);
        if (!windowed) slab.style.transform = "";
        watchSize();
    }

    /** The size of the list changes with the window it is in: the rows to draw follow it, and the rows of a column. */
    function watchSize(): void {
        const view = doc.defaultView;
        if (!view || view === watching) return;
        sizes?.disconnect();
        watching = view;
        sizes = new view.ResizeObserver(() => {
            if (compact && fitCol() !== perCol) {
                const first = firstVisible();
                layoutBox();
                setScroll(first);
                drawnFrom = drawnTo = 0;
                drawRows(true);
            } else drawRows();
        });
        sizes.observe(list);
    }

    /** The first row in view, and the list scrolled so that this row is the first in view. */
    const firstVisible = () => compact ? Math.floor(list.scrollLeft / COL_W) * perCol : Math.floor(list.scrollTop / rowH());
    function setScroll(first: number): void {
        list.scrollLeft = compact ? Math.floor(first / perCol) * COL_W : 0;
        list.scrollTop = compact ? 0 : first * rowH();
    }

    /** The rows that are to be in the page are there, and no more: rows that came into view are made, those that left are dropped. `all` -
     *  the rows are made anew. */
    function drawRows(all = false): void {
        let a = 0, b = rows.length;
        if (windowed && compact) {
            const columns = Math.ceil(rows.length / perCol);
            const c0 = Math.max(0, Math.floor(list.scrollLeft / COL_W) - OVER_COLS);
            const c1 = Math.min(columns, Math.ceil((list.scrollLeft + (list.clientWidth || 600)) / COL_W) + OVER_COLS);
            a = c0 * perCol;
            b = Math.max(a, Math.min(rows.length, c1 * perCol));
            slab.style.transform = `translateX(${c0 * COL_W}px)`;
        } else if (windowed) {
            const height = list.clientHeight || 600;
            a = Math.max(0, Math.floor(list.scrollTop / rowH()) - OVER);
            b = Math.min(rows.length, Math.ceil((list.scrollTop + height) / rowH()) + OVER);
            if (b < a) b = a;
            slab.style.transform = `translateY(${a * rowH()}px)`;
        }
        if (!all && a === drawnFrom && b === drawnTo) return;
        if (all || b <= drawnFrom || a >= drawnTo) {
            const frag = doc.createDocumentFragment();
            for (let i = a; i < b; i++) frag.append(makeRow(rows[i]!, i));
            if (dragRow?.parentNode === slab) hold.append(dragRow);
            slab.replaceChildren(frag);
        } else {
            while (drawnFrom < a && slab.firstChild) { leave(slab.firstChild); drawnFrom++; }
            while (drawnTo > b && slab.lastChild) { leave(slab.lastChild); drawnTo--; }
            if (a < drawnFrom) {
                const frag = doc.createDocumentFragment();
                for (let i = a; i < drawnFrom; i++) frag.append(makeRow(rows[i]!, i));
                slab.prepend(frag);
            }
            if (b > drawnTo) {
                const frag = doc.createDocumentFragment();
                for (let i = drawnTo; i < b; i++) frag.append(makeRow(rows[i]!, i));
                slab.append(frag);
            }
        }
        drawnFrom = a;
        drawnTo = b;
        markFocus();
    }

    /** The list tells the row of the keyboard to the readers of the screen, when it is in the page. */
    function markFocus(): void {
        if (selection.focus >= drawnFrom && selection.focus < drawnTo) list.setAttribute("aria-activedescendant", rowId + selection.focus);
        else list.removeAttribute("aria-activedescendant");
    }

    /** All the rows anew: a new folder, another filter. */
    function rebuild(): void {
        cancelEdit();
        rows = visibleEntries();
        if (rows === entries) rows = entries.slice(); // `entries` grows by pages in place: the rows are not the same array
        rowKeys = rows.map(keyOf);
        rowsVersion++;
        selection = model.keep(selection, rowKeys);
        cutSet = model.cutNames(buffer, path);
        layoutBox();
        setScroll(0);
        drawnFrom = drawnTo = 0;
        drawRows(true);
        decorate();
        paint();
        fillMore();
    }

    /** The next part of the listing came: its rows are added after the others. */
    function append(before: number): void {
        for (let i = before; i < entries.length; i++) {
            const e = entries[i]!;
            if (!showHidden && e.hidden) continue;
            rows.push(e);
            rowKeys.push(keyOf(e));
        }
        // `rowsVersion` stays: what is selected was in the rows already, a page adds none of it
        layoutBox();
        drawRows();
        decorate();
        paint();
        fillMore();
    }

    /** The marks of selection and of the keyboard on the rows in the page. */
    function decorate(): void {
        cutSet = model.cutNames(buffer, path);
        let i = drawnFrom;
        for (let row = slab.firstElementChild; row; row = row.nextElementSibling) mark(row as HTMLElement, i++);
        markFocus();
        paintButtons();
        counts();
    }

    /** What is selected, in the order of the rows: worked out once for a selection and a list. */
    let chosenMemo: { selection: model.Selection; version: number; entries: BrowseEntry[] } | undefined;
    const chosenEntries = (): BrowseEntry[] => {
        if (chosenMemo?.selection !== selection || chosenMemo.version !== rowsVersion) {
            chosenMemo = { selection, version: rowsVersion, entries: selection.keys.size === 0 ? [] : rows.filter(e => selection.keys.has(keyOf(e))) };
        }
        return chosenMemo.entries;
    };

    /** The buttons of the downloads and of the changes follow what is selected. */
    function paintButtons(): void {
        downloadButton.disabled = fetching || path === null || !chosenEntries().some(e => model.canFetch(e.kind) && model.usable(e));
        paintChange();
    }

    /** The buttons that change the machine: each is on when what it needs is there, and no change is on its way. */
    function paintChange(): void {
        changeTools.hidden = !modify;
        if (!modify) return;
        const idle = path !== null && !changing();
        const chosen = chosenEntries().filter(model.changeable);
        renameButton.disabled = !idle || chosen.length !== 1;
        deleteButton.disabled = !idle || chosen.length === 0;
        cutButton.disabled = copyButton.disabled = path === null || chosen.length === 0;
        pasteButton.disabled = !idle || buffer === undefined;
        changeTools.setAttribute("aria-busy", String(changing()));
    }

    /** The first line of the foot: how many rows, how many selected. */
    function counts(): void {
        const n = selection.keys.size;
        let size = "";
        if (n > 0 && !compact) {
            let bytes = 0;
            for (const e of chosenEntries()) if (e.kind === EntryKind.FILE) bytes += e.size;
            if (bytes > 0) size = " · " + model.sizeText(bytes);
        }
        count.textContent = host.many("panelItems", rows.length, { n: rows.length }) + (more ? "+" : "") + (n > 0 ? " · " + fill(t.panelSelected, { n }) + size : "");
    }

    /** The parts that follow the state: the buttons, the path, the notes in the list, the spinner. */
    function paint(): void {
        const loading = listing();
        spinner.hidden = !loading;
        list.setAttribute("aria-busy", String(loading));
        backButton.disabled = at <= 0;
        upButton.disabled = path === null;
        newButton.disabled = uploadButton.disabled = folderButton.disabled = path === null;
        paintButtons();
        paintPath();
        tail?.remove();
        tail = undefined;
        if (failure !== "") {
            const note = el("div", "rdp-note rdp-bad", failure);
            const retry = el("button", "", t.panelRetry);
            retry.type = "button";
            retry.addEventListener("click", () => go(path, "keep"));
            note.append(el("br"), retry);
            rows = [];
            rowKeys = [];
            rowsVersion++;
            layoutBox();
            drawRows(true);
            tail = note;
        } else if (rows.length === 0 && loading) {
            tail = el("div", "rdp-note", t.panelLoading);
        } else if (rows.length === 0 && loaded) {
            tail = el("div", "rdp-note", t.panelEmpty);
        } else if (more) {
            tail = el("div", "rdp-more", failedPaging ? pagingError : loading ? t.panelLoadingMore : "");
            if (failedPaging) {
                const retry = el("button", "", t.panelRetry);
                retry.type = "button";
                retry.addEventListener("click", () => { failedPaging = false; loadMore(); });
                tail.append(" ", retry);
            }
        }
        // in the compact view the list is a strip that scrolls aside: a note under it would be out of sight
        if (tail) (compact ? body : list).append(tail);
        counts();
    }

    function paintPath(): void {
        if (pathBar.querySelector("input")) return; // being edited
        pathBar.replaceChildren();
        const step = (name: string, to: string | null, last: boolean) => {
            const b = el("button", last ? "rdp-here" : "", plain(name));
            b.type = "button";
            if (to !== null) b.dataset["to"] = to; // a drag of rows can end here
            b.addEventListener("click", e => { e.stopPropagation(); go(to); list.focus(); });
            pathBar.append(b);
        };
        const div = () => pathBar.append(el("span", "rdp-div", "›"));
        step(t.panelRoots, null, path === null);
        if (path === null) return void pathBar.append(el("span", "rdp-spacer"));
        const parts = model.crumbs(path);
        parts.forEach((c, i) => {
            div();
            step(c.name, c.path, i === parts.length - 1);
        });
        pathBar.append(el("span", "rdp-spacer"));
        pathBar.scrollLeft = pathBar.scrollWidth;
    }

    /** The path is typed: Enter goes there, Esc leaves it as it was. */
    function editPath(): void {
        if (pathBar.querySelector("input")) return;
        const input = el("input");
        input.type = "text";
        input.value = path ?? "";
        input.spellcheck = false;
        input.setAttribute("aria-label", t.panelEditPath);
        pathBar.replaceChildren(input);
        input.focus();
        input.select();
        let over = false;
        const done = (go1: boolean) => {
            if (over) return; // taking the input out of the page blurs it: once
            over = true;
            const text = input.value;
            input.remove();
            paintPath();
            list.focus();
            if (!go1) return;
            if (text.trim() === "") return go(null);
            const clean = model.normalize(text);
            if (clean === undefined) return host.notice(t.panelBadPath);
            go(clean);
        };
        input.addEventListener("keydown", e => {
            if (e.key === "Enter") { e.preventDefault(); done(true); }
            else if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); done(false); }
        });
        input.addEventListener("blur", () => done(false));
    }
    pathBar.addEventListener("click", e => { if (e.target === pathBar || (e.target as Element).classList.contains("rdp-spacer")) editPath(); });

    /** Scrolls the list the least that shows the row `i`. */
    function scrollTo(i: number): void {
        if (i < 0 || i >= rows.length) return;
        if (compact) {
            // a column is `COL_W` wide: the one with the row is shown whole, when it can be
            const left = Math.floor(i / perCol) * COL_W, width = list.clientWidth;
            if (left < list.scrollLeft) list.scrollLeft = left;
            else if (left + COL_W > list.scrollLeft + width) list.scrollLeft = width >= COL_W ? left + COL_W - width : left;
            if (windowed) drawRows(); // the scroll event comes later: the row is there now
            return;
        }
        if (windowed) {
            const top = i * rowH(), height = list.clientHeight;
            if (top < list.scrollTop) list.scrollTop = top;
            else if (top + rowH() > list.scrollTop + height) list.scrollTop = top + rowH() - height;
            drawRows(); // the scroll event comes later: the row is there now
            return;
        }
        slab.children[i - drawnFrom]?.scrollIntoView({ block: "nearest" });
    }

    /** More rows are asked when the list is near its end, or does not fill the panel. */
    function fillMore(): void {
        if (!more || failedPaging) return;
        const left = compact ? list.scrollWidth - list.scrollLeft - list.clientWidth < 2 * COL_W : list.scrollHeight - list.scrollTop - list.clientHeight < 240;
        if (left) loadMore();
    }
    list.addEventListener("scroll", () => {
        if (windowed) drawRows();
        fillMore();
    }, { passive: true });
    // the wheel turns down in the compact view, and the list goes aside
    list.addEventListener("wheel", e => {
        if (!compact || e.ctrlKey || Math.abs(e.deltaY) <= Math.abs(e.deltaX)) return;
        e.preventDefault();
        list.scrollLeft += e.deltaY * (e.deltaMode === 1 ? 40 : e.deltaMode === 2 ? list.clientWidth : 1);
    }, { passive: false });

    // ── what is done with a row ──

    const rowAt = (target: EventTarget | null): { row: HTMLElement; entry: BrowseEntry; i: number } | undefined => {
        const row = (target instanceof Element ? target.closest(".rdp-row") : null) as HTMLElement | null;
        if (!row || row.dataset["i"] === undefined) return undefined;
        const i = Number(row.dataset["i"]);
        const entry = rows[i];
        return entry ? { row, entry, i } : undefined;
    };

    function openEntry(e: BrowseEntry): void {
        if (!model.usable(e)) return;
        if (e.kind === EntryKind.LINK) return host.notice(t.panelLink);
        if (e.kind === EntryKind.FILE) return void download([e]);
        const to = path === null ? model.rootPath(e) : model.join(path, e.name);
        if (to === undefined) return host.notice(t.panelBadPath);
        go(to);
        list.focus();
    }

    function up(): void {
        if (path !== null) go(model.parent(path));
    }

    function back(): void {
        if (at <= 0) return;
        at--;
        go(history[at] ?? null, "keep");
    }

    list.addEventListener("click", e => {
        const hit = rowAt(e.target);
        if (!hit) {
            if (e.target === list || e.target === frame || e.target === slab) { selection = model.none(); decorate(); }
            return;
        }
        selection = model.press(selection, rowKeys, hit.i, e.ctrlKey || e.metaKey, e.shiftKey);
        decorate();
    });
    list.addEventListener("dblclick", e => {
        if (e.target instanceof HTMLInputElement) return; // a name being typed
        const hit = rowAt(e.target);
        if (!hit) return;
        selection = model.press(model.none(), rowKeys, hit.i, false, false);
        decorate();
        openEntry(hit.entry);
    });

    let typed = "", typedAt = 0;
    list.addEventListener("keydown", e => {
        if (e.target !== list) return;
        const ctrl = e.ctrlKey || e.metaKey;
        const moveTo = (to: number) => {
            selection = ctrl && !e.shiftKey ? model.focusAt(selection, rowKeys, to) : model.move(selection, rowKeys, to, e.shiftKey);
            decorate();
            scrollTo(selection.focus);
            fillMore();
        };
        const f = Math.max(0, selection.focus);
        const last = rows.length - 1;
        // a column to the side, as the File Explorer goes: the same row, or the last one when the next column is shorter
        const aside = (step: number) => {
            const to = f + step * perCol;
            if (to >= 0 && to <= last) return to;
            return step > 0 && Math.floor(f / perCol) < Math.floor(last / perCol) ? last : f;
        };
        const screen = compact ? perCol * Math.max(1, Math.floor(list.clientWidth / COL_W)) : Math.max(1, Math.floor(list.clientHeight / rowH()) - 1);
        switch (e.key) {
            case "ArrowDown": e.preventDefault(); return moveTo(selection.focus < 0 ? 0 : f + 1);
            case "ArrowUp":
                e.preventDefault();
                if (e.altKey) return up();
                return moveTo(f - 1);
            case "ArrowLeft":
                if (e.altKey) { e.preventDefault(); back(); }
                else if (compact) { e.preventDefault(); moveTo(aside(-1)); }
                return;
            case "ArrowRight":
                if (compact && !e.altKey) { e.preventDefault(); moveTo(selection.focus < 0 ? 0 : aside(1)); }
                return;
            case "Home": e.preventDefault(); return moveTo(0);
            case "End": e.preventDefault(); return moveTo(rows.length - 1);
            case "PageDown": e.preventDefault(); return moveTo(f + screen);
            case "PageUp": e.preventDefault(); return moveTo(f - screen);
            case "Enter": {
                e.preventDefault();
                const one = rows[selection.focus] ?? chosenEntries()[0];
                if (one) openEntry(one);
                return;
            }
            case "Backspace": e.preventDefault(); return up();
            case "l": case "L":
                if (!ctrl) break;
                e.preventDefault();
                return editPath();
            case "F5": e.preventDefault(); return go(path, "keep");
            case "F2": e.preventDefault(); return renameChosen();
            case "Delete": e.preventDefault(); return askDelete();
            case "x": case "X":
                if (!ctrl) break;
                e.preventDefault();
                return cutChosen(false);
            case "c": case "C":
                if (!ctrl) break;
                e.preventDefault();
                return cutChosen(true);
            case "v": case "V":
                if (!ctrl) break;
                e.preventDefault();
                return pasteBuffer();
            case " ":
                e.preventDefault();
                if (selection.focus >= 0) { selection = model.press(selection, rowKeys, selection.focus, true, false); decorate(); }
                return;
            case "a": case "A":
                if (!ctrl) break;
                e.preventDefault();
                selection = model.selectAll(rowKeys);
                decorate();
                return;
        }
        // a letter: the first row that begins with what was typed
        if (e.key.length === 1 && !ctrl && !e.altKey) {
            const now = performance.now();
            typed = now - typedAt > 800 ? e.key.toLowerCase() : typed + e.key.toLowerCase();
            typedAt = now;
            const start = typed.length === 1 ? f + 1 : f;
            const label = (x: BrowseEntry) => (model.isRoot(x.kind) ? model.rootName(x) : x.name).toLowerCase();
            let hit: number | undefined;
            for (let k = 0; k < rows.length && hit === undefined; k++) {
                const i = (k + start) % rows.length;
                if (label(rows[i]!).startsWith(typed)) hit = i;
            }
            if (hit !== undefined) { selection = model.move(selection, rowKeys, hit, false); decorate(); scrollTo(hit); }
        }
    });

    // ── the buttons ──

    closeButton.addEventListener("click", () => close());
    // the keys stay with the list after a button: Backspace, the arrows
    backButton.addEventListener("click", () => { back(); list.focus(); });
    upButton.addEventListener("click", () => { up(); list.focus(); });
    refreshButton.addEventListener("click", () => { go(path, "keep"); list.focus(); });
    hiddenButton.addEventListener("click", () => {
        showHidden = !showHidden;
        host.store.set("panel.hidden", showHidden ? "1" : undefined);
        paintView();
        rebuild();
        fillMore();
        list.focus();
    });
    compactButton.addEventListener("click", () => setView(true));
    tableButton.addEventListener("click", () => setView(false));
    /** The list in the view the user chose: the compact one has the names only. */
    function setView(toCompact: boolean): void {
        if (toCompact === compact) return;
        const first = firstVisible(); // the row first in view stays there
        compact = toCompact;
        host.store.set("panel.view", compact ? undefined : "table");
        paintView();
        if (loaded) {
            layoutBox();
            setScroll(first);
            drawnFrom = drawnTo = 0;
            drawRows(true);
            decorate();
            paint(); // a note is in another place
        }
        list.focus();
    }
    /** The marks of the view on the buttons and the list. */
    function paintView(): void {
        list.classList.toggle("rdp-compact", compact);
        list.setAttribute("aria-orientation", compact ? "horizontal" : "vertical");
        cols.hidden = compact;
        compactButton.setAttribute("aria-pressed", String(compact));
        tableButton.setAttribute("aria-pressed", String(!compact));
        hiddenButton.setAttribute("aria-pressed", String(showHidden));
        hiddenButton.innerHTML = svg(showHidden ? "eye" : "eyeoff");
        hiddenButton.title = hiddenButton.getAttribute("aria-label") ?? "";
    }

    function closeMake(): void {
        makeForm.hidden = true;
        makeInput.value = "";
        makeError.textContent = "";
    }
    newButton.addEventListener("click", () => {
        if (path === null) return;
        makeForm.hidden = !makeForm.hidden;
        makeError.textContent = "";
        if (!makeForm.hidden) makeInput.focus();
    });
    makeCancel.addEventListener("click", () => { closeMake(); list.focus(); });
    makeForm.addEventListener("submit", e => {
        e.preventDefault();
        if (path === null) return;
        const name = model.folderName(makeInput.value);
        if (name === undefined) {
            makeError.textContent = t.panelBadName;
            return;
        }
        makeError.textContent = "";
        const where = path;
        ask("make", id => host.post({ t: W.MAKE_FOLDER, id, path: where, name }), name);
        paint();
    });
    makeInput.addEventListener("keydown", e => {
        if (e.key !== "Escape") return;
        e.preventDefault();
        e.stopPropagation();
        closeMake();
        list.focus();
    });

    // ── changes of the machine: a new name, the trash, cut and copy and paste, rows dragged ──

    const chosenChangeable = () => chosenEntries().filter(model.changeable);
    const nameWord = (error: model.NameError): string => {
        switch (error) {
            case "empty": return t.nameEmpty;
            case "dots": return t.nameDots;
            case "chars": return t.nameChars;
            case "long": return t.nameLong;
            case "windows": return t.nameWindows;
            case "ending": return t.nameEnding;
            case "reserved": return t.nameReserved;
        }
    };

    /** A change goes to the machine, when none is on its way: one at a time. */
    function send(change: Change, make: (id: number) => void): void {
        if (!modify || path === null) return;
        if (changing()) return host.notice(t.changeWait);
        ask("change", make, "", 0, change);
        paint();
    }

    /** What the user reads when a change ended: what was done; or how many, and the first that failed with the reason. */
    function changeNotice(c: Change, result: BrowseResult, done: number, failed: number, failedName: string): string {
        if (result === BrowseResult.OK) {
            const one = c.n === 1, name = plain(c.name), to = plain(c.to);
            switch (c.op) {
                case "rename": return fill(t.changeRenamed, { name });
                case "delete": return one ? fill(t.changeDeleted1, { name }) : fill(t.changeDeleted, { n: c.n });
                case "move": return one ? fill(t.changeMoved1, { name, to }) : fill(t.changeMoved, { n: c.n, to });
                case "copy": return one ? fill(t.changeCopied1, { name, to }) : fill(t.changeCopied, { n: c.n, to });
            }
        }
        failedName = plain(failedName);
        const tail = result === BrowseResult.EXISTS && failedName !== "" ? fill(t.changeExists, { name: failedName })
            : (failedName !== "" ? failedName + ": " : "") + why(result, true);
        if (c.n <= 1 && done === 0) return tail;
        return (done > 0 ? fill(t.changePartial, { done, failed }) : fill(t.changeAllFailed, { failed })) + ": " + tail;
    }

    /** The machine answered a change: the notice, the buffer spent when a cut was done, the list asked again. */
    function changed(id: number, result: BrowseResult, done: number, failed: number, failedName: string): void {
        const r = requests.get(id);
        if (!r || r.kind !== "change" || !r.change) return;
        clearTimeout(r.timer);
        requests.delete(id);
        const c = r.change;
        host.notice(changeNotice(c, result, done, failed, failedName));
        if (c.cut && done > 0) buffer = undefined;
        if (done > 0 || result === BrowseResult.OK) selectAfter = c.select;
        if (enabled && open) go(path, "keep");
        else paint();
    }

    // a new name, typed in the row

    let editing: { cancel(): void } | undefined;
    const cancelEdit = () => editing?.cancel();

    function renameChosen(): void {
        if (!modify || path === null || editing) return;
        if (changing()) return host.notice(t.changeWait);
        const chosen = chosenChangeable();
        if (chosen.length === 0) return host.notice(t.panelNothingSelected);
        if (chosen.length > 1) return host.notice(t.panelPickOne);
        const entry = chosen[0]!;
        const index = rows.indexOf(entry);
        scrollTo(index); // the row is in the page
        const row = slab.children[index - drawnFrom] as HTMLElement | undefined;
        const label = row?.querySelector(".rdp-name")?.lastElementChild;
        const from = model.join(path, entry.name);
        if (!row || !label || from === undefined) return;
        const windows = model.windowsPath(path);
        const input = el("input", "rdp-edit");
        input.type = "text";
        input.value = entry.name;
        input.spellcheck = false;
        input.autocomplete = "off";
        input.setAttribute("aria-label", t.panelRenameName);
        row.draggable = false;
        label.replaceWith(input);
        input.focus();
        input.setSelectionRange(0, model.stemLength(entry.name, entry.kind === EntryKind.FOLDER));
        let over = false;
        const me = { cancel: () => end(false) };
        editing = me;
        /** The edit is over; `back` - the keys go back to the list. */
        function end(back: boolean): void {
            if (over) return; // taking the input out of the page blurs it: once
            over = true;
            if (editing === me) editing = undefined;
            row!.draggable = draggable(entry);
            if (input.isConnected) input.replaceWith(label!);
            if (back) list.focus({ preventScroll: true });
        }
        const bad = (why1: string) => {
            input.classList.add("rdp-badname");
            input.setAttribute("aria-invalid", "true");
            input.title = why1;
            host.notice(why1);
        };
        input.addEventListener("input", () => {
            input.classList.remove("rdp-badname");
            input.removeAttribute("aria-invalid");
            input.title = "";
        });
        input.addEventListener("keydown", e => {
            if (e.isComposing) return; // a character being composed: its Enter is the composing's
            if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); return end(true); }
            if (e.key !== "Enter") return;
            e.preventDefault();
            const got = model.itemName(input.value, windows);
            if (got.error !== undefined) return bad(nameWord(got.error));
            const name = got.name;
            if (name === entry.name) return end(true);
            const same = (a: string, b: string) => a === b || (windows && a.toLowerCase() === b.toLowerCase());
            // a name that is another item's: told at once; a name that differs in case only is the item itself, on Windows
            if (entries.some(x => x !== entry && same(x.name, name))) return bad(fill(t.changeExists, { name }));
            end(true);
            send({ op: "rename", n: 1, name, to: "", cut: false, select: [name] }, id => host.post({ t: W.RENAME, id, path: from, name }));
        });
        input.addEventListener("blur", () => end(false));
    }

    // the trash: asked first, in a window of the page

    let asking: { paths: string[]; names: string[] } | undefined;
    /** What the question covers: it is not reached while the question is there. */
    const covered = () => [head, nav, actions, pathBar, makeForm, cols, body, foot];

    function askDelete(): void {
        if (!modify || path === null) return;
        if (changing()) return host.notice(t.changeWait);
        const chosen = chosenChangeable();
        const got = model.pathsOf(path, chosen);
        if (got.paths.length === 0) return host.notice(t.panelNothingSelected);
        if (got.skipped > 0 && chosen.length > model.MAX_ITEMS) host.notice(fill(t.changeTooMany, { limit: model.MAX_ITEMS }));
        asking = got;
        const shown = model.firstNames(got.names);
        const names = el("ul");
        for (const n of shown.shown) names.append(el("li", "", plain(n)));
        if (shown.more > 0) names.append(el("li", "rdp-quiet", fill(t.deleteMore, { n: shown.more })));
        dialogBody.replaceChildren(el("p", "", host.many("deleteCount", got.names.length, { n: got.names.length })), names, el("p", "", t.deleteNote));
        modal.hidden = false;
        for (const c of covered()) c.setAttribute("inert", "");
        dialogCancel.focus(); // the default is to keep the files
    }

    function closeDelete(back = true): void {
        asking = undefined;
        modal.hidden = true;
        for (const c of covered()) c.removeAttribute("inert");
        if (back && enabled && open) list.focus({ preventScroll: true });
    }
    dialogCancel.addEventListener("click", () => closeDelete());
    dialogGo.addEventListener("click", () => {
        const todo = asking;
        closeDelete();
        if (!todo) return;
        send({ op: "delete", n: todo.paths.length, name: todo.names[0] ?? "", to: "", cut: false, select: [] }, id => host.post({ t: W.DELETE, id, paths: todo.paths }));
    });
    // the keys stay between the two buttons
    modal.addEventListener("keydown", e => {
        if (e.key !== "Tab") return;
        if (e.shiftKey && doc.activeElement === dialogCancel) { e.preventDefault(); dialogGo.focus(); }
        else if (!e.shiftKey && doc.activeElement === dialogGo) { e.preventDefault(); dialogCancel.focus(); }
    });

    // cut, copy, paste: the buffer is the page's

    function cutChosen(copy: boolean): void {
        if (!modify || path === null) return;
        const chosen = chosenChangeable();
        const got = model.toBuffer(copy, path, chosen);
        if (!got) return host.notice(t.panelNothingSelected);
        buffer = got;
        host.notice(chosen.length > model.MAX_ITEMS ? fill(t.changeTooMany, { limit: model.MAX_ITEMS }) : host.many(copy ? "changeCopyDone" : "changeCutDone", got.paths.length, { n: got.paths.length }));
        decorate();
    }

    /** `paths` go into the folder `to` ( `toName` for the words ), or are copied there. `spent` - they are the buffer: a cut is spent. */
    function moveItems(paths: string[], to: string, toName: string, copy: boolean, spent: boolean): void {
        if (path === null) return;
        const got = model.moveTargets(paths, to, copy);
        if (got.into > 0) return host.notice(t.changeIntoSelf);
        if (got.paths.length === 0) return host.notice(t.changeSame);
        const names = got.paths.map(model.leaf);
        send({ op: copy ? "copy" : "move", n: got.paths.length, name: names[0] ?? "", to: toName, cut: spent && !copy, select: model.samePath(to, path) ? names : [] },
            id => host.post({ t: W.MOVE, id, paths: got.paths, to, copy }));
    }

    /** Paste: into the folder selected, when exactly one folder is; else into the open one. */
    function pasteBuffer(): void {
        if (!modify || path === null || !buffer) return;
        if (changing()) return host.notice(t.changeWait);
        const chosen = chosenEntries();
        const one = chosen.length === 1 && chosen[0]!.kind === EntryKind.FOLDER && model.usable(chosen[0]!) ? chosen[0] : undefined;
        const to = one ? model.join(path, one.name) : path;
        if (to === undefined) return host.notice(t.panelBadPath);
        moveItems(buffer.paths, to, one ? one.name : model.leaf(path), buffer.copy, true);
    }

    // rows dragged onto a folder row or a step of the path: they move there; with Ctrl they are copied

    /** A row is dragged to move it inside the machine (with the right to change) or to take it out of the window (to download). */
    const draggable = (e: BrowseEntry): boolean => (modify && model.changeable(e)) || (model.canFetch(e.kind) && model.usable(e));

    const isRows = (e: DragEvent) => !!e.dataTransfer?.types.includes(ROWS_TYPE);
    const copying = (e: DragEvent) => e.ctrlKey || e.metaKey;

    list.addEventListener("dragstart", e => {
        const hit = rowAt(e.target);
        if (!hit || !e.dataTransfer || path === null || editing || !draggable(hit.entry)) return void e.preventDefault();
        const key = keyOf(hit.entry);
        if (!selection.keys.has(key)) {
            selection = model.press(model.none(), rowKeys, hit.i, false, false);
            decorate();
        }
        const keys = new Set(model.dragged(selection.keys, key, rowKeys));
        const chosen = rows.filter(x => keys.has(keyOf(x)));
        const got = modify && !changing() ? model.pathsOf(path, chosen) : { paths: [], names: [] };
        dragOut = chosen.filter(x => model.canFetch(x.kind) && model.usable(x));
        if (got.paths.length === 0 && dragOut.length === 0) return void e.preventDefault();
        dragRow = hit.row;
        dragRows = got.paths.length > 0 ? got : undefined;
        e.dataTransfer.effectAllowed = "copyMove";
        e.dataTransfer.setData(got.paths.length > 0 ? ROWS_TYPE : OUT_TYPE, String(chosen.length));
        if (chosen.length > 1) {
            const ghost = el("div", "rdp-ghost", host.many("panelItems", chosen.length, { n: chosen.length }));
            panel.append(ghost);
            e.dataTransfer.setDragImage(ghost, 12, 12);
            setTimeout(() => ghost.remove(), 0);
        }
    });
    /** The drop ended outside the window of the page: the pointer is out of it, in screen points. */
    const droppedOutside = (e: DragEvent): boolean => {
        const view = list.ownerDocument.defaultView;
        if (!view || (e.screenX === 0 && e.screenY === 0)) return false; // no place known
        const x = e.screenX - view.screenX, y = e.screenY - view.screenY;
        return x < 0 || y < 0 || x > view.outerWidth || y > view.outerHeight;
    };
    list.addEventListener("dragend", e => {
        const out = dragOut;
        dragOut = [];
        dragRows = undefined;
        dragRow = undefined;
        hold.replaceChildren();
        unmark();
        // rows let go on the computer, outside the page, are asked for as by the press of Download
        if (out.length > 0 && droppedOutside(e)) void download(out, true);
    });

    /** Where the rows dragged would go if dropped now; none for the open folder, for a row that is dragged itself, for a folder inside a
     *  folder dragged. */
    function rowsTarget(e: DragEvent): { path: string; name: string; at: HTMLElement } | undefined {
        if (!modify || !dragRows || path === null) return undefined;
        const crumb = e.target instanceof Element ? e.target.closest<HTMLElement>("button[data-to]") : null;
        let to: string | undefined, name = "", at: HTMLElement | undefined;
        if (crumb && pathBar.contains(crumb)) {
            to = crumb.dataset["to"];
            name = to === undefined ? "" : model.leaf(to);
            at = crumb;
        } else {
            const hit = rowAt(e.target);
            if (hit && hit.entry.kind === EntryKind.FOLDER && model.usable(hit.entry)) {
                to = model.join(path, hit.entry.name);
                name = hit.entry.name;
                at = hit.row;
            }
        }
        if (to === undefined || !at || model.samePath(to, path)) return undefined;
        const got = model.moveTargets(dragRows.paths, to, copying(e));
        return got.into > 0 || got.paths.length === 0 ? undefined : { path: to, name, at };
    }

    function rowsOver(e: DragEvent): void {
        const to = rowsTarget(e);
        if (!to || !dragRows) {
            if (e.dataTransfer) e.dataTransfer.dropEffect = "none";
            marked?.classList.remove("rdp-target");
            marked = undefined;
            hint.hidden = true;
            return;
        }
        e.preventDefault();
        e.stopPropagation();
        const copy = copying(e);
        if (e.dataTransfer) e.dataTransfer.dropEffect = copy ? "copy" : "move";
        if (to.at !== marked) {
            marked?.classList.remove("rdp-target");
            to.at.classList.add("rdp-target");
            marked = to.at;
        }
        hint.hidden = false;
        hint.textContent = host.many(copy ? "panelCopyHere" : "panelMoveHere", dragRows.paths.length, { n: dragRows.paths.length, name: to.name });
    }

    function rowsDrop(e: DragEvent): void {
        const to = rowsTarget(e);
        const mine = dragRows;
        const copy = copying(e);
        unmark();
        if (!to || !mine) return;
        e.preventDefault();
        moveItems(mine.paths, to.path, to.name, copy, false);
    }

    // ── files into the folder: dropped on a folder, on the list, or picked ──

    /** The folder the files go into, and its name for the words; `undefined` - none: the roots are open and no folder is under the hand. */
    type Target = { path: string; name: string };
    const targetOf = (e: Event): Target | undefined => {
        const hit = rowAt(e.target);
        if (hit && model.isFolder(hit.entry.kind) && model.usable(hit.entry)) {
            const to = path === null ? model.rootPath(hit.entry) : model.join(path, hit.entry.name);
            return to === undefined ? undefined : { path: to, name: path === null ? model.rootName(hit.entry) : hit.entry.name };
        }
        return path === null ? undefined : { path, name: model.leaf(path) };
    };

    /** The folders named to the machine, waiting for its answer, in the order they were named: each answer is for the first. */
    const leases: { name: string; done: (accepted: boolean) => void; timer: ReturnType<typeof setTimeout> }[] = [];
    /** A transfer the panel began: when it ends, the list is asked again. */
    let uploading: Target | undefined;
    let refreshTimer: ReturnType<typeof setTimeout> | undefined;
    /** A transfer goes on, as the worker told. */
    let busy = false;
    /** A press of Download waits for the receive folder. */
    let preparing = false;
    /** The files asked from the machine are on their way: no file goes the other way meanwhile. */
    let fetching = false;

    /** The folder for the files that follow is named to the machine; `true` - it takes them there, `false` - it does not, or did not answer. */
    function lease(to: Target): Promise<boolean> {
        host.post({ t: W.DROP_INTO, path: to.path });
        return new Promise(resolve => {
            const timer = setTimeout(() => {
                leases.splice(leases.indexOf(me), 1);
                host.notice(t.browseTimeout);
                resolve(false);
            }, WAIT_MS);
            const me = { name: to.name, done: resolve, timer };
            leases.push(me);
        });
    }

    const failed = (error: unknown) => {
        console.warn("the files dropped are not sent:", error);
        host.notice(error instanceof TooManyFiles ? fill(t.dropTooMany, { limit: error.limit }) : fill(t.dropFailed, { error: String((error as Error)?.message ?? error) }));
    };

    /** Files and folders dropped: the folder is named first, at once, then the files are read - a folder may hold many. They go when the
     *  machine says it takes them there: else they would land in its Downloads folder. */
    function upload(taken: Taken, to: Target): void {
        if (fetching || busy) return host.notice(t.fileWait); // the folder named for these files must not change under the ones on their way
        const taking = lease(to);
        gather(taken).then(async files => {
            if (files.length === 0) return host.notice(t.dropNothing);
            if (!await taking) return;
            uploading = to;
            host.post({ t: W.FILES, files });
        }).catch(failed);
    }

    /** Files picked: the same, the files are read already. */
    function sendPicked(files: PastedFile[], to: Target): void {
        if (files.length === 0) return;
        if (fetching || busy) return host.notice(t.fileWait);
        void lease(to).then(accepted => {
            if (!accepted) return;
            uploading = to;
            host.post({ t: W.FILES, files });
        });
    }

    let marked: HTMLElement | undefined;
    const unmark = () => {
        marked?.classList.remove("rdp-target");
        list.classList.remove("rdp-target");
        marked = undefined;
        hint.hidden = true;
    };
    const hasFiles = (e: DragEvent) => !!e.dataTransfer?.types.includes("Files");

    // a drag over the panel is the panel's: it never reaches the desk
    panel.addEventListener("dragenter", e => { if (hasFiles(e) || (isRows(e) && modify)) { e.preventDefault(); e.stopPropagation(); } });
    panel.addEventListener("dragover", e => {
        if (isRows(e)) return rowsOver(e);
        if (!hasFiles(e)) return;
        e.preventDefault(); // else the browser opens the file
        e.stopPropagation();
        const to = targetOf(e);
        if (e.dataTransfer) e.dataTransfer.dropEffect = to ? "copy" : "none";
        const hit = rowAt(e.target);
        const row = to && hit && model.isFolder(hit.entry.kind) && model.usable(hit.entry) ? hit.row : undefined;
        if (row !== marked) {
            marked?.classList.remove("rdp-target");
            row?.classList.add("rdp-target");
            marked = row;
        }
        list.classList.toggle("rdp-target", !!to && !row);
        hint.hidden = false;
        hint.textContent = to ? fill(t.panelCopyTo, { name: to.name }) : t.panelOpenFirst;
    });
    panel.addEventListener("dragleave", e => {
        const to = e.relatedTarget as Node | null;
        if (to && panel.contains(to)) return;
        unmark();
    });
    panel.addEventListener("drop", e => {
        e.stopPropagation();
        if (isRows(e)) return rowsDrop(e);
        if (!hasFiles(e)) return;
        e.preventDefault();
        const to = targetOf(e);
        const taken = take(e.dataTransfer); // now: it cannot be read after this event
        unmark();
        if (!to) return host.notice(t.panelOpenFirst);
        if (taken.entries.length === 0 && taken.files.length === 0) return;
        upload(taken, to);
    });

    uploadButton.addEventListener("click", () => pickFiles.click());
    folderButton.addEventListener("click", () => pickFolder.click());
    const picked = (input: HTMLInputElement) => () => {
        const to = path === null ? undefined : { path, name: model.leaf(path) };
        const files = [...(input.files ?? [])].map(file => ({ file, path: file.webkitRelativePath || file.name }));
        input.value = "";
        if (to) sendPicked(files, to);
    };
    pickFiles.addEventListener("change", picked(pickFiles));
    pickFolder.addEventListener("change", picked(pickFolder));

    // ── files of the machine: asked by a press, they come as the transfers do ──

    async function download(which: BrowseEntry[] = chosenEntries(), dropped = false): Promise<void> {
        const fetchable = which.filter(e => model.canFetch(e.kind) && model.usable(e));
        if (path === null || fetchable.length === 0) return host.notice(t.panelNothingSelected);
        if (busy || preparing || fetching) return host.notice(t.fileWait);
        const items: { path: string; folder: boolean }[] = [];
        for (const e of fetchable) {
            const to = model.join(path, e.name);
            if (to !== undefined) items.push({ path: to, folder: e.kind === EntryKind.FOLDER });
        }
        if (items.length === 0) return;
        // a drop is not a press: the browser may refuse to ask for the folder; then the press of Download does it
        const active = (list.ownerDocument.defaultView?.navigator as { userActivation?: { isActive: boolean } } | undefined)?.userActivation?.isActive;
        if (dropped && active === false && host.willAsk()) return host.notice(t.panelDroppedOut);
        preparing = true; // the receive folder is asked: a second press waits
        try {
            await host.prepareDownload(); // the first thing in the press: the browser asks the user only in the event of it
        } catch (error) {
            console.warn("the receive folder is not ready:", error);
            return host.notice(t.browseFailed); // not a rejection nobody handles
        } finally {
            preparing = false;
        }
        host.post({ t: W.FETCH, items });
    }
    downloadButton.addEventListener("click", () => { void download(); list.focus(); });
    cancelButton.addEventListener("click", () => host.post({ t: W.FILE_CANCEL }));
    renameButton.addEventListener("click", () => renameChosen());
    deleteButton.addEventListener("click", () => askDelete());
    cutButton.addEventListener("click", () => { cutChosen(false); list.focus(); });
    copyButton.addEventListener("click", () => { cutChosen(true); list.focus(); });
    pasteButton.addEventListener("click", () => { pasteBuffer(); list.focus(); });

    // ── the panel itself ──

    function show(on: boolean): void {
        open = on;
        const was = panel.classList.contains("rdp-open");
        const now = on && enabled;
        panel.classList.toggle("rdp-open", now);
        if (now) panel.removeAttribute("inert");
        else panel.setAttribute("inert", "");
        if (now && !was) {
            if (!loaded && ![...requests.values()].some(r => r.kind === "list")) go(path, "replace");
            list.focus({ preventScroll: true });
        }
    }

    function close(): void {
        show(false);
        host.closed();
    }

    // Esc closes the panel: first what is open inside it
    panel.addEventListener("keydown", e => {
        e.stopPropagation(); // the keys of the panel are not the machine's
        if (e.key !== "Escape" || e.defaultPrevented) return;
        e.preventDefault();
        if (!modal.hidden) { closeDelete(); return; }
        if (!makeForm.hidden) { closeMake(); list.focus(); return; }
        close();
    });
    // nothing a pointer does here reaches the screen under it
    for (const type of ["pointerdown", "pointerup", "mousedown", "mouseup", "wheel", "contextmenu", "touchstart", "touchend"]) {
        panel.addEventListener(type, e => e.stopPropagation(), { passive: true });
    }

    const take1: Panel["take"] = (m, text) => {
        switch (m.t) {
            case M.BROWSED: answered(m.id, m.result, m); return true;
            case M.MADE_FOLDER: answered(m.id, m.result); return true;
            case M.CHANGED: changed(m.id, m.result, m.done, m.failed, m.failedName); return true;
            case M.FETCHING:
                fetching = m.on;
                downloadButton.disabled = m.on || path === null || !chosenEntries().some(e => model.canFetch(e.kind));
                return true;
            case M.DROP_TARGET: {
                const mine = leases.shift();
                if (!mine) return false;
                clearTimeout(mine.timer);
                if (m.kind === DropKind.NONE) host.notice(fill(t.panelDropRefused, { name: mine.name }));
                mine.done(m.kind !== DropKind.NONE);
                return true;
            }
            case M.FILE_STATUS: {
                busy = m.busy;
                // a file that went into a folder chosen here: the line says which
                transfer.textContent = uploading && m.line === FileLine.SAVED ? fill(t.panelSaved, { file: m.name, name: uploading.name }) : text ?? "";
                cancelButton.hidden = !m.busy;
                if (refreshTimer !== undefined) clearTimeout(refreshTimer);
                refreshTimer = undefined;
                if (!m.busy && uploading) {
                    const done = uploading;
                    refreshTimer = setTimeout(() => {
                        refreshTimer = undefined;
                        if (busy) return;
                        if (uploading === done) uploading = undefined;
                        if (enabled && open && path === done.path) go(path, "keep");
                    }, REFRESH_MS);
                }
                return false; // the bar shows it, too
            }
            default: return false;
        }
    };

    const self: Panel = {
        element: panel,
        show,
        shown: () => panel.classList.contains("rdp-open"),
        enable(on, modifyOn = false, isPhone = false) {
            const wanted = on && modifyOn;
            const moved = wanted !== modify || isPhone !== phone;
            modify = wanted;
            phone = isPhone;
            if (moved) {
                if (!wanted) {
                    closeDelete(false);
                    cancelEdit();
                    buffer = undefined;
                }
                if (loaded) rebuild();
                else paintChange();
            }
            if (on === enabled) return;
            enabled = on;
            if (!on) {
                forget();
                closeDelete(false);
                cancelEdit();
                buffer = undefined;
                loaded = false;
                for (const l of leases.splice(0)) {
                    clearTimeout(l.timer);
                    l.done(false);
                }
                uploading = undefined;
                fetching = false;
                busy = false;
                paint();
            }
            show(open);
        },
        focused: () => panel.contains(doc.activeElement),
        focus: () => list.focus({ preventScroll: true }),
        top(px) {
            panel.style.top = px + "px";
        },
        take: take1,
        reset() {
            forget();
            closeDelete(false);
            cancelEdit();
            buffer = undefined;
            loaded = false;
            if (enabled && open) go(path, "replace");
        },
        stop() {
            forget();
            sizes?.disconnect();
            if (refreshTimer !== undefined) clearTimeout(refreshTimer);
            for (const l of leases.splice(0)) clearTimeout(l.timer);
            panel.remove();
        },
    };
    paintView();
    paint();
    return self;
}

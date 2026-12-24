// The desk of AdHoc RemoteDesk: the bar with its buttons and the screen of a machine, built into any element of any page, and the session
// it shows. The session itself - the WebSocket under Noise XX to the machine, the login by the token, the packs, the video decoded and
// drawn - runs in a worker ( ./worker/session.ts, built apart and embedded here as text: a page opened from disk cannot start a worker
// from a file; ../worker-plugin.mjs builds it, for this project and for one that imports this module ). The page keeps the rest: what
// it keeps on the device ( a `Store` the page gives ), the input, the clipboard, the sound devices, the files picked and saved; it talks
// to the worker by the messages of ./messages.ts.
//
// The viewer page ( ./app.ts ) puts its login form before it; another page can open it over its own. A page may hold any number of desks at
// once, each with its own worker, connection, token, sound and keys: nothing of a desk is kept outside it, no element is found by an id.
// The keys and the clipboard go to the desk in use ( the focus is in it ); a desk hidden ( `show( false )` ) takes no video, as a page
// not seen. Its style is scoped by the class prefix `rd-` and injected once a page; the page may set the `--rd-*` colours on `.rd-desk`.
//
// Several viewers may watch one machine at once: each sees the screen, one controls it. The bar tells how many watch and who controls;
// a desk that does not control sends no input, fit, microphone, clipboard or files to the machine - its button takes the control.

/// <reference path="./session-worker.d.ts" />
import sessionCode from "session-worker";
import { relay, relayDatagrams, offer, card, type Offer } from "./direct";
import { testing as lossyTest } from "./lossytest";
import { M, W, Admin, Decoder, Elevation, FileLine, FileWhy, DropKind, Refusal, Privacy, Restart, type Allowed, type FileFailure, type ToMain, type ToWorker } from "./messages";
import { take, gather, TooManyFiles } from "./gather";
import { cleanPath, plain, taken, unique } from "./names";
import * as receiving from "./folder";
import * as screen from "./screen";
import * as input from "./input";
import * as clipboard from "./clipboard";
import * as files from "./files";
import * as audio from "./audio";
import * as marks from "./marks";
import * as keypad from "./keypad";
import * as panels from "./panel";
import * as wake from "./wake";
import { Banned, codecsFor } from "./decoding";
import { Dialer, Tries, delay } from "./retry";
import { Hint, Quality, netOf, rate, tighter } from "./health";
import { isMac } from "./mackeys";
import { en, fill, LOCALES, choose, language, plural, textsOf, type PluralKey, type Texts } from "./i18n";

/** What the desk keeps on the device: the secret key of Noise of this page ( "secret" ), the key each machine proved ( "host.<address>" ), the most frames a second ( "fps" ), the most the video may take ( "kbps" ). */
export interface Store {
    get(name: string): string | undefined;
    /** `undefined` - drop it. */
    set(name: string, value: string | undefined): void;
}

/** The words of the desk, in the language of the page; `{name}` in one is replaced by its value ( ./i18n ). A page may give its own. */
export const english = en;
export type { Texts };
export { fill };


/** The words of an error of the network, as the user knows the address: the `ws://` of the page, and its closing slash, out. */
const bare = (error: string): string => error.replace(/\bws:\/\/([^\s/]+)\/?/g, "$1");

export interface Options {
    /** `ws://…` or `wss://…`: where the machine listens; with `channel` - only what the bar names. */
    address: string;
    /** Way 4, direct: the data channel the page and the machine met on ( ./direct.ts ) - the session goes over it, given to the
     *  worker. Lost, it is not dialed again: a new one takes a new exchange of the lines. */
    channel?: RTCDataChannel | undefined;
    /** The channel of datagrams made with `channel` ( ./lossy.ts ): the pointer and the sound go on it while it is up. */
    datagrams?: RTCDataChannel | undefined;
    /** What the line of the machine carries of its key, after its token: the key the machine proves must fit it. */
    check?: string | undefined;
    token: string;
    /** The name the machine shows its user: who connects. */
    name: string;
    /** What the bar names before the machine tells its own name: the address when not given. */
    title?: string | undefined;
    store: Store;
    /** The language of the words: the code of ./i18n/locales.ts; not given - the language of the page now. */
    lang?: string | undefined;
    /** Words of the page that replace those of the language. */
    texts?: Partial<Texts> | undefined;
    /** How the connection goes: `bad` - it failed, or is lost. */
    onStatus?: ((text: string, bad: boolean) => void) | undefined;
    /** The key the machine proved, in words; `other` - not the key kept for the address: `forgetKey` lets the next login keep the new one. */
    onKey?: ((text: string, other: boolean) => void) | undefined;
    /** The machine let the page in ( `on` ): `host` - its name, "" - not told; or the session broke and is dialed again. */
    onLive?: ((on: boolean, host: string) => void) | undefined;
    /** The desk is closed, its element gone: `bad` - not left by the user; `wrongToken` - the machine took the token for a wrong one. */
    onEnded?: ((text: string, bad: boolean, wrongToken: boolean) => void) | undefined;
    /** Where the connection is: what a page draws of it. */
    onStage?: ((stage: Stage) => void) | undefined;
    /** Way 3: the session goes through the relay; once in, the page tries the direct way past it, and moves there when the two meet. */
    upgrade?: boolean | undefined;
    /** The machine let the page in, and told its network card: its MAC and network - to wake it later through another one of the
     *  same network; undefined - not told. `autostart` - it comes back by itself after a restart. */
    onWelcome?: ((lan: Lan | undefined, autostart: boolean) => void) | undefined;
}

/** A network card of a machine: its MAC, 48 bits; its network with the host bits zero, and the bits of its mask. */
export interface Lan { mac: number; network: number; bits: number }

/**
 * Where the connection is, step by step: `dialing` - the page reaches for the machine; `reached` - the machine answered, the
 * handshake goes; `proved` - its key is proved, the token goes; `otherKey` - the machine answers with a key not kept for it;
 * `live` - the machine let the page in; `unreachable` - nobody answered at the address; `refused` - the machine did not take
 * the token, or has no room; `closed` - it closed while the page logged in; `failed` - the connection failed under way; `lost` - a
 * live session broke, dialed again; `lostDirect` - the direct one broke; `noAnswer` - dialed again, in vain; `left` - the user left;
 * `notTheLine` - the key the machine proved does not fit the check in its line: not the machine of the line, the token not sent.
 */
export type Stage = "dialing" | "reached" | "proved" | "otherKey" | "live" | "unreachable" | "refused" | "closed" | "failed" | "lost"
    | "lostDirect" | "noAnswer" | "left" | "notTheLine";

export interface Desk {
    /** The element of the desk, in the container. */
    readonly root: HTMLElement;
    /** Leaves the machine: the desk closes. */
    leave(): void;
    /** Shows the desk, or hides it: a hidden one takes no video; a shown one takes the keys. */
    show(on: boolean): void;
    /** `root` went into another window ( or back ): the screen, the keys and the clipboard follow it there. */
    moved(): void;
    /** The network of the machine, as it told: undefined - not in, or not told. */
    lan(): Lan | undefined;
    /** The machine wakes the computer of `mac` in its network: false - this viewer does not control it. */
    wake(mac: number): boolean;
}

/**
 * The line a machine prints for its viewer - `<address>:<port>/<token>`, or `<the line of a relay whose address changes>/<token>` -:
 * where to meet and the token; `undefined` - not such a line. The line of the relay comes as `readLine` makes it.
 * A program of before printed # in place of /: WeChat takes # for a tag and copies the line cut, so it is / now, and # is taken too.
 * The line is found in what was pasted as it came: a messenger puts marks no one sees around an address, non-breaking spaces, words
 * of the message around it; a keyboard of Chinese or Japanese types ＃ and ： of full width; a copy from the console takes its
 * frame. NFKC makes the wide ones plain; the rest is left aside.
 */
export function splitLine(line: string): { address: string; token: string } | undefined {
    const text = keyboard(line.normalize("NFKC").replace(/\p{Cf}/gu, "").replace(/ /g, " "));
    const read = /(@\s*[a-z0-9]{16}>[^\s:@=,!?>/#]+:\d{1,5}(?:\s*@\s*[a-z0-9]{16}>[^\s:@=,!?>/#]+:\d{1,5})*\s*@\d{1,5}>?)[/#](\S+)/i.exec(text);
    if (read !== null) {
        const address = readLine(read[1]!);
        return address === undefined ? undefined : { address, token: read[2]! };
    }
    const m = /((?:wss?:\/\/)?(?:\[[0-9a-f:.]+\]|[a-z0-9.-]+)(?::\d{1,5})?)[/#](\S+)/i.exec(text);
    return m === null ? undefined : { address: m[1]!, token: m[2]! };
}

/** 👉 and 🌐 as the signs of the keyboard, > and @: the colour of skin of a 👉, and the sign that makes an emoji coloured, out. */
const keyboard = (text: string) => text.replace(/[️\u{1F3FB}-\u{1F3FF}]/gu, "").replace(/👉/gu, ">").replace(/🌐/gu, "@");

const isPort = (text: string) => /^[1-9]\d{0,4}$/.test(text) && Number(text) <= 65535;

/**
 * The line of a relay whose address changes, as a machine gives it to its viewers - `🌐<read key>👉<keeper>:<its port>[🌐…]🌐<port of
 * meeting>👉`, with 👉 and 🌐 or > and @, the last 👉 or not ( `docs/client-lines.tsv` of AdHoc Relay ) -: whole, in the signs of the
 * keyboard; `undefined` - not such a line. The page reads the address of the relay at the keepers at each connect.
 */
export function readLine(text: string): string | undefined {
    const parts = keyboard(text).trim().split("@").map(part => part.trim());
    const meeting = parts[parts.length - 1]!.replace(/>$/, "");
    if (parts.length < 3 || parts[0] !== "" || !isPort(meeting)) return undefined;
    let line = "";
    for (const part of parts.slice(1, -1)) {
        const read = /^([a-z0-9]{16})>([^\s:@=,!?>/#]+):(\d+)$/i.exec(part);
        if (read === null || !isPort(read[3]!)) return undefined;
        line += `@${read[1]}>${read[2]}:${read[3]}`;
    }
    return `${line}@${meeting}>`;
}

/** Where the desk meets its machine, as the user knows it: the line of a relay with its emoji, an address without the `ws://` of the page. */
export const meetsAt = (address: string): string =>
    address.startsWith("@") ? address.replace(/@/g, "🌐").replace(/>/g, "👉") : address.replace(/^ws:\/\//, "");

/**
 * Where to dial by the line of a relay whose address changes - `ws://<address>:<port of meeting>` -: the address read at its keepers in
 * turn, over HTTP - a page sends no UDP ( README of AdHoc Relay, "A read from a browser" ) -: the freshest answer, the first one of
 * 2 minutes or less at once. `undefined` - no keeper answered with what the read key signed: it is out of reach, or does not read over
 * HTTP - its owner turns that on.
 */
async function readRelay(line: string): Promise<string | undefined> {
    const parts = line.split("@"); // as `readLine` made it: "", the reads, the port of meeting and its >
    let best: { address: string; minutes: number } | undefined;
    for (const part of parts.slice(1, -1)) {
        const [key, keeper] = part.split(">") as [string, string];
        const got = await readAt(keeper, key).catch(() => undefined);
        if (got !== undefined && (best === undefined || got.minutes < best.minutes)) best = got;
        if (best !== undefined && best.minutes <= 2) break;
    }
    return best === undefined ? undefined : `ws://${best.address}:${parts[parts.length - 1]!.slice(0, -1)}`;
}

/** One read at `keeper`, `<name or address>:<port>`, by the read key `key`: the address of the relay and the minutes since it wrote it. */
async function readAt(keeper: string, key: string): Promise<{ address: string; minutes: number } | undefined> {
    const words = new TextEncoder(), k = words.encode(key);
    const kid = new Uint8Array(await crypto.subtle.digest("SHA-256", join(words.encode("AdHoc Relay id"), k))).subarray(0, 8);
    const nonce = crypto.getRandomValues(new Uint8Array(8));
    // a simple GET, no header of its own: no preflight; the keeper closes once it answered
    const answer = await fetch(`http://${keeper}/${hex(kid)}${hex(nonce)}`, { signal: AbortSignal.timeout(3000) });
    const got = new Uint8Array(await answer.arrayBuffer());
    if (got.length !== 13) return undefined;
    const hmac = await crypto.subtle.importKey("raw", k, { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
    const said = new Uint8Array(await crypto.subtle.sign("HMAC", hmac, join(words.encode("read"), nonce, got.subarray(0, 5)))).subarray(0, 8);
    return hex(said) === hex(got.subarray(5)) ? { address: got.subarray(0, 4).join("."), minutes: got[4]! } : undefined;
}

const join = (...parts: Uint8Array[]): Uint8Array<ArrayBuffer> => {
    const all = new Uint8Array(parts.reduce((n, part) => n + part.length, 0));
    let at = 0;
    for (const part of parts) { all.set(part, at); at += part.length; }
    return all;
};

/** Forgets the key kept for `address`: the next login keeps the one the machine shows then. */
export function forgetKey(store: Store, address: string): void {
    store.set("host." + address.trim(), undefined);
}

const hex = (bytes: Uint8Array) => Array.from(bytes, b => b.toString(16).padStart(2, "0")).join("");
const unhex = (text: string) => Uint8Array.from({ length: text.length / 2 }, (_, i) => parseInt(text.slice(i * 2, i * 2 + 2), 16));
const fingerprint = (key: Uint8Array) => hex(key).replace(/(.{4})(?!$)/g, "$1 ");

// ── the icons of the bar: strokes of 24 × 24, the colour of the text ──

const ICONS: Record<string, string> = {
    back: '<path d="m12 19-7-7 7-7"/><path d="M19 12H5"/>',
    home: '<circle cx="12" cy="12" r="8"/>',
    recents: '<rect x="5" y="5" width="14" height="14" rx="2"/>',
    draw: '<path d="M21.17 6.81a2.83 2.83 0 0 0-4-4L3.84 16.17a2 2 0 0 0-.5.83l-1.32 4.35a.5.5 0 0 0 .62.62l4.35-1.32a2 2 0 0 0 .83-.5z"/>',
    arrow: '<path d="M7 7h10v10"/><path d="M7 17 17 7"/>',
    sound: '<path d="M11 4.7a.7.7 0 0 0-1.2-.5L6.4 7.6A1.4 1.4 0 0 1 5.4 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.4a1.4 1.4 0 0 1 1 .4l3.4 3.4a.7.7 0 0 0 1.2-.5z"/><path class="rd-on-only" d="M16 9a5 5 0 0 1 0 6"/><path class="rd-on-only" d="M19.4 18.4a9 9 0 0 0 0-12.8"/><path class="rd-off-only" d="m22 9-6 6"/><path class="rd-off-only" d="m16 9 6 6"/>',
    mic: '<path d="M12 2a3 3 0 0 0-3 3v7a3 3 0 0 0 6 0V5a3 3 0 0 0-3-3Z"/><path d="M19 10v2a7 7 0 0 1-14 0v-2"/><path d="M12 19v3"/><path class="rd-off-only" d="M2 2l20 20"/>',
    keyboard: '<rect x="2" y="5" width="20" height="14" rx="2"/><path d="M6 9h1M10 9h1M14 9h1M18 9h1M6 13h1M18 13h1M10 13h4M7 16h10"/>',
    keys: '<path d="M15 6v12a3 3 0 1 0 3-3H6a3 3 0 1 0 3 3V6a3 3 0 1 0-3 3h12a3 3 0 1 0-3-3"/>',
    files: '<path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.7-.9l-.8-1.2A2 2 0 0 0 7.9 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/>',
    send: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m17 8-5-5-5 5"/><path d="M12 3v12"/>',
    get: '<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m7 10 5 5 5-5"/><path d="M12 15V3"/>',
    full: '<path d="M8 3H5a2 2 0 0 0-2 2v3"/><path d="M21 8V5a2 2 0 0 0-2-2h-3"/><path d="M3 16v3a2 2 0 0 0 2 2h3"/><path d="M16 21h3a2 2 0 0 0 2-2v-3"/>',
    more: '<circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/>',
    leaf: '<path d="M11 20A7 7 0 0 1 9.8 6.1C15.5 5 17 4.5 19 2c1 2 2 4.2 2 8 0 5.5-4.8 10-10 10Z"/><path d="M2 21c0-3 1.9-5.4 5.1-6 2.9-.5 4.9-2.1 6.4-4.5"/>',
    leave: '<path d="m19 5 3-3"/><path d="m2 22 3-3"/><path d="M6.3 20.3a2.4 2.4 0 0 0 3.4 0L12 18l-6-6-2.3 2.3a2.4 2.4 0 0 0 0 3.4Z"/><path d="M7.5 13.5 10 11"/><path d="M10.5 16.5 13 14"/><path d="m12 6 6 6 2.3-2.3a2.4 2.4 0 0 0 0-3.4l-2.6-2.6a2.4 2.4 0 0 0-3.4 0Z"/>',
};

/** The SVG of an icon of `ICONS`. */
const svg = (name: string) =>
    `<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${ICONS[name] ?? ""}</svg>`;

// ── the style, once a page ──

const STYLE = `
.rd-desk{--rd-bg:#f6f7f9;--rd-fg:#1d2330;--rd-muted:#5b6475;--rd-line:#d5d9e0;--rd-accent:#2f6fde;--rd-bad:#c4352b;--rd-good:#2a9d4b;--rd-wait:#c98a00;--rd-panel:#ffffff;--rd-hover:#e9ecf1;position:relative;display:flex;flex-direction:column;height:100%;min-height:0;box-sizing:border-box;background:var(--rd-bg);color:var(--rd-fg);font:14px/1.45 system-ui,sans-serif}
@media (prefers-color-scheme:dark){.rd-desk{--rd-bg:#15181e;--rd-fg:#e4e7ec;--rd-muted:#98a0ae;--rd-line:#2c323c;--rd-accent:#6b9bf2;--rd-bad:#ef6a5f;--rd-good:#3fb950;--rd-wait:#d8a32a;--rd-panel:#111317;--rd-hover:#262b33}}
.rd-desk *{box-sizing:border-box}
.rd-desk{container-type:inline-size}
.rd-narrow{display:none!important}
@container (max-width:560px){.rd-who,.rd-audience,.rd-sep,.rd-wide{display:none!important}.rd-narrow:not([hidden]){display:block!important}}
.rd-drawer{position:absolute;left:0;right:0;top:0;z-index:5;transition:transform .18s ease}
.rd-drawer.rd-dragging{transition:none}
.rd-bar{display:flex;align-items:center;gap:2px;height:40px;padding:0 8px;background:var(--rd-panel);border-bottom:1px solid var(--rd-line);color:var(--rd-muted);white-space:nowrap;overflow-x:auto;scrollbar-width:none}
.rd-bar::-webkit-scrollbar{display:none}
.rd-bar button,.rd-menu button{margin:0;padding:0 8px;height:30px;border:0;border-radius:8px;background:transparent;color:var(--rd-accent);font:inherit;cursor:pointer;white-space:nowrap;flex:none}
.rd-bar button:hover:not(:disabled),.rd-menu button:hover:not(:disabled){background:var(--rd-hover)}
.rd-bar button:disabled,.rd-menu button:disabled{color:var(--rd-muted);cursor:default}
.rd-ib{width:32px;padding:0!important;display:inline-flex;align-items:center;justify-content:center;color:var(--rd-fg)!important}
.rd-ib[aria-pressed="true"]{background:var(--rd-accent)!important;color:#fff!important}
.rd-ib.rd-leave{color:var(--rd-bad)!important}
.rd-ib[data-on="false"] .rd-on-only,.rd-ib[data-on="true"] .rd-off-only,.rd-ib:not([data-on]) .rd-off-only{display:none}
.rd-ib[data-on="false"]{color:var(--rd-muted)!important}
.rd-sep{flex:none;width:1px;height:18px;margin:0 6px;background:var(--rd-line)}
.rd-dot{flex:none;width:9px;height:9px;margin:0 8px 0 4px;border-radius:50%;background:var(--rd-wait)}
.rd-desk.rd-on .rd-dot{background:var(--rd-good)}
.rd-desk.rd-on.rd-watching .rd-dot{background:var(--rd-accent)}
.rd-who{color:var(--rd-fg);font-weight:600;overflow:hidden;text-overflow:ellipsis;max-width:28ch}
.rd-audience{margin-left:8px}
.rd-net{flex:none;width:7px;height:7px;margin:0 2px 0 6px;border-radius:50%;background:var(--rd-good);cursor:help}
.rd-net.rd-net-fair{background:var(--rd-wait)}
.rd-net.rd-net-poor{background:var(--rd-bad)}
.rd-handle .rd-net{position:absolute;right:6px;top:4px;margin:0;width:5px;height:5px}
.rd-handle{position:relative}
.rd-swatch{width:14px;height:14px;border-radius:50%;background:currentColor}
.rd-view{font:12px ui-monospace,monospace!important;color:var(--rd-fg)!important}
.rd-handle{display:flex;align-items:center;justify-content:center;width:64px;height:16px;margin:0 auto;background:var(--rd-panel);border:1px solid var(--rd-line);border-top:0;border-radius:0 0 10px 10px;cursor:grab;touch-action:none}
.rd-handle:active{cursor:grabbing}
.rd-grip{width:26px;height:7px;background:repeating-linear-gradient(to bottom,var(--rd-muted) 0 1.5px,transparent 1.5px 3px)}
.rd-desk:not(.rd-on) .rd-handle{display:none}
.rd-menu{position:absolute;right:8px;top:44px;z-index:6;display:flex;flex-direction:column;align-items:stretch;min-width:220px;max-width:min(320px,calc(100% - 16px));padding:6px;border:1px solid var(--rd-line);border-radius:10px;background:var(--rd-panel);color:var(--rd-muted)}
.rd-menu[hidden]{display:none}
.rd-menu button{text-align:left}
.rd-menu select{margin:4px 8px;padding:2px 6px;border:1px solid var(--rd-line);border-radius:6px;background:transparent;color:var(--rd-fg);font:inherit}
.rd-menu .rd-stats{padding:4px 8px 6px;border-bottom:1px solid var(--rd-line);margin-bottom:4px;white-space:normal}
.rd-grow{flex:1}
.rd-stats{min-width:0;font:12px ui-monospace,monospace;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.rd-notice{color:var(--rd-bad)}
.rd-transfer{max-width:40ch;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;margin:0 8px}
.rd-audience{max-width:40ch;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.rd-noinput{color:var(--rd-bad);font-weight:600;white-space:nowrap}
.rd-path{margin-left:8px;padding:0 7px;border:1px solid currentColor;border-radius:9px;font-size:12px;white-space:nowrap;color:var(--rd-good);cursor:help}
.rd-path.rd-relayed{color:var(--rd-wait)}
.rd-saving{display:inline-flex;align-items:center;margin-left:4px;color:var(--rd-good);cursor:help}
.rd-screen{flex:1;min-height:0;display:flex;align-items:center;justify-content:center;background:#000;position:relative;overflow:hidden}
.rd-draw{position:absolute;inset:0;display:none;z-index:3;cursor:crosshair;touch-action:none}
.rd-draw.rd-drawing{display:block}
.rd-screen.rd-drop{outline:3px dashed var(--rd-accent);outline-offset:-3px}
.rd-droplabel{position:fixed;z-index:5;pointer-events:none;padding:3px 9px;border:1px solid var(--rd-accent);border-radius:6px;background:var(--rd-panel);color:var(--rd-fg);font-size:13px;white-space:nowrap;max-width:calc(100% - 16px);overflow:hidden;text-overflow:ellipsis}
.rd-droplabel[hidden]{display:none}
.rd-screen canvas{max-width:100%;max-height:100%;outline:none}
.rd-screen.rd-one{display:block;position:relative;overflow:hidden}
.rd-screen.rd-one canvas{max-width:none;max-height:none;position:absolute;left:0;top:0}
.rd-state{flex:1;display:flex;flex-direction:column;align-items:center;justify-content:center;gap:8px;padding:64px 24px 24px;text-align:center}
.rd-state .rd-bad{color:var(--rd-bad)}
.rd-key{max-width:60ch;color:var(--rd-muted);font:12px/1.4 ui-monospace,monospace;word-break:break-all}
.rd-desk:not(.rd-on) .rd-s,.rd-desk:not(.rd-on) .rd-screen,.rd-desk.rd-on .rd-state{display:none}
.rd-bar [hidden],.rd-menu [hidden]{display:none!important}
.rd-keys{display:flex;align-items:center;gap:4px;height:40px;padding:0 6px;background:var(--rd-panel);border-bottom:1px solid var(--rd-line);overflow-x:auto;scrollbar-width:none;white-space:nowrap}
.rd-keys::-webkit-scrollbar{display:none}
.rd-keys[hidden]{display:none}
.rd-keys button{flex:none;min-width:40px;height:30px;margin:0;padding:0 8px;border:1px solid var(--rd-line);border-radius:8px;background:transparent;color:var(--rd-fg);font:inherit;cursor:pointer}
.rd-keys button[aria-pressed="true"]{background:var(--rd-accent);border-color:var(--rd-accent);color:#fff}
`;

/** The style of the desks, once a page: the page itself tells whether it has it. */
function style(): void {
    if (document.head.querySelector("style[data-rd]")) return;
    const element = document.createElement("style");
    element.dataset["rd"] = "";
    element.textContent = STYLE + panels.PANEL_STYLE;
    document.head.appendChild(element);
}

const RETRIES = 10;
/** Tries after a restart the viewer asked: 10 seconds apart, 10 minutes long. */
const RESTART_RETRIES = 60;
/** Tries of the direct way past the relay, for one desk: one at each login through the relay, up to these. */
const DIRECT_TRIES = 3;
/** The limits of the video a choice goes through, kilobits a second; 0 - none. Kept on the device. */
const DATA_LIMITS = [0, 8000, 4000, 2000, 1000];
/** `VideoControl.max_kbps` without a limit: the top of its range. */
const NO_LIMIT_KBPS = 200000;

/** The refresh rate of the screen measured, rounded to what the machine is asked: 60, 90 or 120. Never less than 60: a page behind
 *  another window gets fewer animation frames than its screen shows, and 30 is the choice of the user. */
const roundRate = (hz: number) => hz < 75 ? 60 : hz < 105 ? 90 : 120;

/** The refresh rate of this screen by the animation frames over a few tenths of a second; 60 while it cannot be told - a page not
 *  seen gets no frames. A measured one is kept. */
let measured: Promise<number> | undefined;
function refreshRate(): Promise<number> {
    if (measured) return measured;
    if (typeof requestAnimationFrame !== "function" || document.hidden) return Promise.resolve(60);
    const run = new Promise<number>(done => {
        let first = -1, last = 0, count = 0;
        const give = setTimeout(() => { measured = undefined; done(60); }, 3000);
        const tick = (now: number) => {
            if (first < 0) first = now;
            last = now;
            count++;
            if (now - first < 400 || count < 10) return void requestAnimationFrame(tick);
            clearTimeout(give);
            done(roundRate(1000 * (count - 1) / (last - first)));
        };
        requestAnimationFrame(tick);
    });
    return measured = run;
}

/** Builds the desk into `container` and connects to the machine `options.address`. */
export function open(container: HTMLElement, options: Options): Desk {
    style();
    // the language is fixed for the desk: its words are set into the elements as they are built, a new language comes with the next desk
    const lang = options.lang ?? language();
    const base = textsOf(lang);
    const t: Texts = options.texts === undefined ? base : { ...base, ...options.texts };
    const count = (key: PluralKey, n: number, vars: Record<string, string | number> = {}) => plural(t, lang, key, n, vars);
    const store = options.store;
    const address = options.address.trim(), token = options.token;

    // ── the elements ──

    const element = <K extends keyof HTMLElementTagNameMap>(tag: K, className: string, text = "", title = ""): HTMLElementTagNameMap[K] => {
        const e = document.createElement(tag);
        e.className = className;
        if (text) e.textContent = text;
        if (title) e.title = title;
        return e;
    };
    const button = (className: string, text: string, title = "") => {
        const b = element("button", className, text, title);
        b.type = "button";
        return b;
    };

    const root = element("div", "rd-desk");

    // ── the worker of the session: one a desk ──

    const workerUrl = URL.createObjectURL(new Blob([sessionCode, "\n//# sourceURL=viewer-session.js"], { type: "text/javascript" }));
    const worker = new Worker(workerUrl);
    const post = (message: ToWorker, transfer?: Transferable[]) => {
        if (transfer === undefined) worker.postMessage(message);
        else worker.postMessage(message, transfer);
    };
    /** The tests of the channel of datagrams ask for it with `lossytest=1` in the address; else none. */
    const testing = lossyTest(m => post(m));
    /** A button of the bar showing an icon of `ICONS`: what it does in its title. */
    const iconButton = (className: string, icon: string, title: string) => {
        const b = button("rd-s rd-ib " + className, "", title);
        b.innerHTML = svg(icon);
        b.setAttribute("aria-label", title);
        b.dataset["help"] = title;
        return b;
    };
    const separator = () => element("span", "rd-s rd-sep");
    const bar = element("div", "rd-bar");
    const dot = element("span", "rd-dot");
    const who = element("span", "rd-who", options.title || meetsAt(address));
    const audienceLine = element("span", "rd-s rd-audience");
    /** The way the session goes now: straight to the computer, or through the relay. */
    const pathLine = element("span", "rd-s rd-path");
    // how the video link is doing, from the stats of each second: green, amber, red; once more on the handle, seen with the bar up
    const netDot = element("span", "rd-s rd-net", "", t.netGood);
    const handleDot = element("span", "rd-net", "", t.netGood);
    // the phone saves its battery: its picture is slower ( told with each key frame ); a leaf, as a phone shows it
    const savingLine = element("span", "rd-s rd-saving", "", t.savingTitle);
    savingLine.innerHTML = svg("leaf");
    savingLine.setAttribute("aria-label", t.savingTitle);
    savingLine.hidden = true;
    // the machine takes no input: a phone whose user has not let AdHoc RemoteDesk control it
    const noInputLine = element("span", "rd-s rd-noinput", t.noInput, t.noInputTitle);
    noInputLine.hidden = true;
    const takeButton = button("rd-s", t.takeControl, t.takeControlTitle);
    takeButton.hidden = true;
    const displaySelect = element("select", "rd-s", "", t.displayTitle);
    displaySelect.hidden = true;
    const stats = element("div", "rd-stats");
    const transfer = element("span", "rd-s rd-transfer");
    const cancelButton = button("rd-s", t.cancel, t.cancelTitle);
    cancelButton.hidden = true;
    const notice = element("span", "rd-s rd-notice");
    // the hint of a weak link offers the limit of the data: its button is by the notice
    const weakButton = button("rd-s", "", "");
    weakButton.hidden = true;
    const soundButton = iconButton("", "sound", t.soundTitle);
    const micButton = iconButton("", "mic", t.micTitle);
    // a device of touch: its keyboard on the screen comes when asked, not at each touch ( ./input.ts )
    const keyboardButton = iconButton("", "keyboard", t.keyboardTitle);
    const touchDevice = matchMedia("(pointer: coarse)").matches;
    keyboardButton.hidden = !touchDevice;
    // the keys a phone has not, in a row under the bar: for a machine that is a computer
    const keysButton = iconButton("", "keys", t.keysTitle);
    keysButton.hidden = true;
    keysButton.setAttribute("aria-pressed", "false");
    const pad = keypad.start(post, () => typing?.focus(), {
        modifier: name => fill(t.modifierTitle, { key: name }),
        ctrlAltDel: t.ctrlAltDel,
        ctrlAltDelTitle: t.ctrlAltDelTitle,
    });
    const sendButton = iconButton("rd-wide", "send", t.send + ": " + t.sendTitle);
    const getButton = iconButton("rd-wide", "get", t.get + ": " + t.getTitle);
    // the file panel: a drawer over the left of the screen with the disks and folders of the machine
    const filesButton = iconButton("rd-wide", "files", t.files + ": " + t.filesTitle);
    filesButton.hidden = true;
    filesButton.setAttribute("aria-pressed", "false");
    const receiveButton = button("rd-s", "", t.receiveTitle);
    const receiveOffButton = button("rd-s", t.receiveOff, t.receiveOffTitle);
    receiveButton.hidden = receiveOffButton.hidden = true;
    // the files selected in the file manager of the machine: a press takes them here
    const grabButton = button("rd-s", t.grab, t.grabTitle);
    grabButton.hidden = true;
    const catchButton = button("rd-s", t.catchOn, t.catchTitle);
    catchButton.hidden = true;
    const pick = element("input", "");
    pick.type = "file";
    pick.multiple = true;
    pick.hidden = true;
    const adminButton = button("rd-s", t.adminAsk, t.adminAskTitle);
    const fitButton = button("rd-s", "", t.fitTitle);
    const viewButton = button("rd-s rd-view", "", t.viewTitle);
    const fpsButton = button("rd-s", "", t.fpsTitle);
    const dataButton = button("rd-s", "", t.dataTitle);
    // a Mac keyboard on a machine that is not one: Cmd is the Ctrl of its shortcuts
    const swapButton = button("rd-s", "", t.swapKeysTitle);
    swapButton.hidden = !isMac();
    const lockButton = button("rd-s", t.lock, t.lockTitle);
    const privacyButton = button("rd-s", t.privacyOff, t.privacyTitle);
    privacyButton.hidden = true;
    const restartButton = button("rd-s", t.restart, t.restartTitle);
    restartButton.hidden = true;
    // the keyboard of this device cannot send it: the system takes it
    const ctrlAltDelButton = button("rd-s", t.ctrlAltDel, t.ctrlAltDelTitle);
    // files copied on the machine: a press saves them here
    const clipSaveButton = button("rd-s", t.clipFilesSave, t.clipFilesSaveTitle);
    clipSaveButton.hidden = true;
    const drawButton = iconButton("", "draw", t.drawTitle);
    // the buttons of a phone: Back, Home, Recents - the keys of the consumer page it takes for them
    const backButton = iconButton("", "back", t.backTitle);
    const homeButton = iconButton("", "home", t.homeTitle);
    const recentsButton = iconButton("", "recents", t.recentsTitle);
    const phoneSeparator = separator();
    for (const b of [backButton, homeButton, recentsButton, phoneSeparator]) b.hidden = true;
    const arrowButton = iconButton("", "arrow", t.arrowTitle);
    arrowButton.hidden = true;
    const colorButton = button("rd-s rd-ib", "", t.colorTitle);
    colorButton.append(element("span", "rd-swatch"));
    colorButton.hidden = true;
    const fullButton = iconButton("rd-wide", "full", t.full + ": " + t.fullTitle);
    const moreButton = iconButton("", "more", t.moreTitle);
    const leaveButton = iconButton("rd-leave", "leave", t.leave);
    leaveButton.classList.remove("rd-s"); // shown before the machine lets the page in, too
    // ── the bar: who and how, the buttons by what they are for; what is rare in the menu of ⋯ ──
    bar.append(dot, who, pathLine, netDot, savingLine, audienceLine, noInputLine, takeButton, transfer, cancelButton, notice, weakButton, clipSaveButton, element("span", "rd-grow"),
        backButton, homeButton, recentsButton, phoneSeparator,
        drawButton, arrowButton, colorButton, keyboardButton, keysButton, soundButton, micButton, separator(),
        sendButton, getButton, filesButton, pick, separator(),
        viewButton, fullButton, moreButton, separator(), leaveButton);
    // the language of the page, named in itself; it changes the page at once, a desk that is open - when it connects again
    const langSelect = element("select", "", "", t.language);
    langSelect.setAttribute("aria-label", t.language);
    for (const l of LOCALES) {
        const o = element("option", "", l.name);
        o.value = l.code;
        o.lang = l.tag;
        langSelect.append(o);
    }
    langSelect.value = lang;
    langSelect.addEventListener("change", () => {
        choose(langSelect.value, store);
        notice.textContent = textsOf(langSelect.value).langNextDesk;
        closeMenu();
    });
    const menu = element("div", "rd-menu");
    menu.hidden = true;
    // on a narrow screen ( a phone ) the files and the full screen are in the menu: the bar has no room for them
    const inMenu = (of: HTMLButtonElement, text: string) => {
        const b = button("rd-narrow", text, of.dataset["help"] ?? "");
        b.addEventListener("click", () => of.click());
        return b;
    };
    const sendInMenu = inMenu(sendButton, t.send), getInMenu = inMenu(getButton, t.get), filesInMenu = inMenu(filesButton, t.files);
    filesInMenu.hidden = true;
    menu.append(stats, displaySelect, sendInMenu, getInMenu, filesInMenu, grabButton, catchButton, receiveButton, receiveOffButton, inMenu(fullButton, t.full), fitButton, fpsButton, dataButton, swapButton, lockButton, adminButton, ctrlAltDelButton, privacyButton, restartButton, langSelect);
    // the drawer: the bar over the top of the screen, pulled down by its handle and pushed up again
    const drawer = element("div", "rd-drawer");
    const handle = element("div", "rd-handle", "", t.handleTitle);
    handle.append(element("span", "rd-grip"), handleDot);
    drawer.append(bar, pad.element, handle, menu);
    const screenHost = element("div", "rd-screen");
    /** Near the pointer, while files are dragged over the screen: where they would go. */
    const dropLabel = element("div", "rd-droplabel");
    dropLabel.hidden = true;
    root.append(dropLabel); // not in the screen: the screen is rebuilt with each connection
    const state = element("div", "rd-state");
    const stateLine = element("div", "");
    const keyLine = element("div", "rd-key");
    state.append(stateLine, keyLine);
    root.append(screenHost, state, drawer);
    container.appendChild(root);
    /** The file panel is wanted open: kept while the session goes on, and over a new one. */
    let panelWanted = false;
    const panel = panels.start(root, {
        post, t, fill, many: count, store, notice: text => { notice.textContent = text; },
        prepareDownload: () => prepareDownload(),
        willAsk: () => allowed.files && receiving.canPick(win()) && !receive?.ready && (!!receive || !askedForFolder),
        closed: () => { panelWanted = false; panelLabel(); typing?.focus(); },
    });

    // ── how it goes ──

    let bad = false;
    const status = (text: string, isBad: boolean) => {
        if (ended) return; // why it ended stays: what the closing connection tells after it does not cover it
        bad = isBad;
        stateLine.textContent = text;
        stateLine.className = isBad ? "rd-bad" : "";
        options.onStatus?.(text, isBad);
    };

    const stage = (s: Stage) => { if (!ended) options.onStage?.(s); };

    const showKey = (text: string, other: boolean) => {
        keyLine.textContent = text;
        options.onKey?.(text, other);
    };

    /** The static key of Noise of this page: made once, kept on the device. */
    const secret = (): Uint8Array => {
        const kept = store.get("secret");
        if (kept && kept.length === 64) return unhex(kept);
        const fresh = crypto.getRandomValues(new Uint8Array(32));
        store.set("secret", hex(fresh));
        return fresh;
    };

    /**
     * The key the machine proved by the handshake: the first one seen at an address is kept, a later one must be the same - else
     * someone else answers at that address, and the page does not go on. The worker compared it with the kept one it was given.
     */
    const proved = (key: Uint8Array, accepted: boolean, checked: boolean) => {
        // direct: the machine is the one whose line came by hand - no address to keep its key for
        stage(accepted ? "proved" : "otherKey");
        if (direct !== undefined && !upgraded) return showKey(fill(t.keyIs, { key: fingerprint(key) }), false);
        // checked by the line: it is the machine - its key is kept, a new one too; not it - nothing more goes there
        if (checked) {
            if (!accepted) {
                stage("notTheLine");
                return end(t.notTheLine, true, false);
            }
            store.set("host." + address, hex(key));
            return showKey(fill(t.keyIs, { key: fingerprint(key) }), false);
        }
        const kept = store.get("host." + address);
        if (kept === undefined && accepted) {
            store.set("host." + address, hex(key));
            showKey(fill(t.keyKept, { key: fingerprint(key) }), false);
        } else if (accepted) showKey(fill(t.keyIs, { key: fingerprint(key) }), false);
        else showKey(fill(t.keyOther, { key: fingerprint(key), kept: fingerprint(unhex(kept ?? "")) }), true);
    };

    // ── the session ──

    let ended = false;
    let live = false;
    /** The desk is shown on the page: else it takes no video. */
    let seen = true;
    // the screen of a phone or a tablet stays awake while the session is live and the desk is seen: a canvas does not keep it, a video would
    const awake = wake.start(() => root.ownerDocument);
    /** The resolution of the machine follows the size of the screen of the desk: kept over reconnections. */
    let fitting = false;
    /** The canvas of the connection dialed: its control went to the worker with the connect. */
    let nextCanvas: HTMLCanvasElement | undefined;
    let shown: screen.Screen | undefined;
    let typing: input.Input | undefined;
    let marking: marks.Marking | undefined;
    let copying: clipboard.Clipboard | undefined;
    let moving: files.Files | undefined;
    let hearing: audio.Audio | undefined;
    /** This viewer controls the machine: the input, the clipboard, the fit, the microphone and the files to the machine are its. */
    let controlling = false;
    /** The rights of an administrator on the machine, as it told. */
    let rights = Admin.ASK;

    const screenWords: screen.Words = {
        display: (d, inUse) => `${plain(d.name) || fill(t.display, { n: d.screen + 1 })} · ${d.width}×${d.height}${inUse ? " · " + t.inUse : ""}`,
        stats: m => fill(t.stats, { w: m.w, h: m.h, fps: m.fps.toFixed(0), mbps: m.mbps.toFixed(1), capture: m.capture, encode: m.encode })
            + (m.latency < 0 ? "" : fill(t.latency, { ms: m.latency })) + (m.decode < 0 ? "" : fill(t.statsDecode, { ms: Math.round(m.decode) }))
            + (m.datagrams === 2 ? t.statsDatagrams : m.datagrams === 1 ? t.statsStreamed : ""),
    };
    const audioWords: audio.Words = {
        sound: on => on ? t.soundOn : t.soundOff,
        mic: on => on ? t.micOn : t.micOff,
        noSound: error => fill(t.noSound, { error }),
        micNotAllowed: t.micNotAllowed,
        micError: error => fill(t.micError, { error }),
        micFailed: t.micFailed,
    };
    const whys: Record<FileWhy, string> = {
        [FileWhy.CANCELLED]: t.whyCancelled,
        [FileWhy.PROTOCOL]: t.whyProtocol,
        [FileWhy.PERMISSION]: t.whyPermission,
        [FileWhy.DISK]: t.whyDisk,
        [FileWhy.IO]: t.whyIo,
        [FileWhy.OTHER]: t.whyOther,
        [FileWhy.CLOSED]: t.whyClosed,
        [FileWhy.ENDED]: t.whyEnded,
    };

    /** How the transfer goes: when it began and what it had then, when it last moved - for the speed, the wait and a stall. */
    let pace: { t0: number; done0: number; done: number; n: number; at: number; moved: number } | undefined;
    let paceTimer: ReturnType<typeof setInterval> | undefined;
    let lastFile: Extract<ToMain, { t: M.FILE_STATUS }> | undefined;
    const SPEED_AFTER_MS = 2000, STALL_MS = 10_000;

    /** 75 → 1:15, 5 → 0:05, 3725 → 1:02:05. */
    const clock = (seconds: number): string => {
        const s = Math.max(0, Math.round(seconds));
        const h = Math.floor(s / 3600), m = Math.floor(s % 3600 / 60), r = s % 60;
        const two = (n: number) => String(n).padStart(2, "0");
        return h > 0 ? `${h}:${two(m)}:${two(r)}` : `${m}:${two(r)}`;
    };

    /** The files that failed, as the end of a group lists them: the first few, each with its reason. */
    const failureList = (list: readonly FileFailure[]): string => {
        const shown = list.slice(0, 3).map(f => `${plain(f.name) || t.aFile}: ${whys[f.why]}`);
        return shown.join("; ") + (list.length > shown.length ? "…" : "");
    };

    /** The line of a transfer of a file, in the words of the page. */
    const fileLine = (m: Extract<ToMain, { t: M.FILE_STATUS }>, now = Date.now()): string => {
        const name = plain(m.name) || t.aFile;
        const group = m.of > 1;
        const saved = (): string => m.failed > 0
            ? count("fileSummaryFailed", m.saved, { saved: m.saved, failed: m.failed, list: failureList(m.list) })
            : count("fileSummary", m.saved, { saved: m.saved });
        let text: string;
        switch (m.line) {
            case FileLine.PROGRESS: {
                text = group ? fill(t.fileGroup, { at: m.at, of: m.of, name, n: m.n }) : fill(t.fileProgress, { name, n: m.n });
                if (group && m.bytes > 0) text += fill(t.fileGroupSize, { size: bytes(m.bytes) });
                if (group && m.failed > 0) text += fill(t.fileGroupFailed, { failed: m.failed });
                if (pace && m.busy && m.bytes > 0 && m.done > pace.done0 && now - pace.t0 >= SPEED_AFTER_MS) {
                    const speed = (m.done - pace.done0) / ((now - pace.t0) / 1000);
                    text += fill(t.fileSpeed, { speed: bytes(Math.round(speed)), eta: clock((m.bytes - m.done) / speed) });
                }
                if (pace && m.busy && now - pace.moved >= STALL_MS) text += fill(t.fileStalled, { n: Math.floor((now - pace.moved) / 1000) });
                break;
            }
            case FileLine.SAVED: text = fill(t.fileSaved, { name }); break;
            case FileLine.RECEIVED: text = fill(t.fileReceived, { name, n: m.n }); break;
            case FileLine.FAILED: text = fill(t.fileFailed, { name, why: whys[m.why] }) + (m.code < 0 ? "" : fill(t.fileCode, { code: m.code })); break;
            case FileLine.WAIT: text = t.fileWait; break;
            case FileLine.PICKING: text = t.filePicking; break;
            case FileLine.CANCELLED: text = group && m.saved + m.failed > 0 ? t.fileCancelled + " " + saved() : t.fileCancelled; break;
            case FileLine.SUMMARY: text = saved(); break;
        }
        return m.more > 0 ? text + fill(t.fileMore, { n: m.more }) : text;
    };

    /** The page shows the line of the transfer, and keeps the pace of it: a line with no news for a while says so. */
    const showFile = (m: Extract<ToMain, { t: M.FILE_STATUS }>): void => {
        const now = Date.now();
        lastFile = m;
        if (!m.busy) {
            pace = undefined;
            if (paceTimer !== undefined) clearInterval(paceTimer);
            paceTimer = undefined;
        } else if (!pace) {
            pace = { t0: now, done0: m.done, done: m.done, n: m.n, at: m.at, moved: now };
        } else if (m.done !== pace.done || m.n !== pace.n || m.at !== pace.at) {
            pace.done = m.done;
            pace.n = m.n;
            pace.at = m.at;
            pace.moved = now;
        }
        if (m.busy && paceTimer === undefined) {
            paceTimer = setInterval(() => {
                if (!lastFile || !pace || lastFile.line !== FileLine.PROGRESS) return;
                const line = fileLine(lastFile);
                moving?.show(line, lastFile.busy);
                panel.take(lastFile, line);
            }, 1000);
        }
        const line = fileLine(m, now);
        moving?.show(line, m.busy);
        panel.take(m, line);
    };

    const refusal = (m: Extract<ToMain, { t: M.DENIED }>): string => {
        const why = m.reason === Refusal.UNEXPECTED ? t.refusedUnexpected : m.reason === Refusal.WRONG_TOKEN ? t.refusedToken
            : m.reason === Refusal.OVERLOAD ? t.refusedOverload : m.reason === Refusal.FULL ? t.refusedFull : fill(t.refusedOther, { code: m.code });
        return m.left < 0 ? why : why + fill(t.attemptsLeft, { n: m.left });
    };

    function stopSession(): void {
        hearing?.stop();
        hearing = undefined;
        moving?.stop();
        moving = undefined;
        if (paceTimer !== undefined) clearInterval(paceTimer);
        paceTimer = undefined;
        pace = undefined;
        copying?.stop();
        copying = undefined;
        typing?.stop();
        typing = undefined;
        marking?.stop();
        marking = undefined;
        shown?.stop();
        shown = undefined;
        controlling = false;
        going.reset(); // what was going on is gone with the session, and nothing tells the end of it
        savingLine.hidden = true;
        panel.enable(false);
        grabButton.hidden = catchButton.hidden = true;
        if (catching) post({ t: W.CATCHER, on: false });
        catching = false;
        catchLabel();
        stopDrag();
        audienceLine.textContent = "";
        takeButton.hidden = true;
        if (root.ownerDocument.fullscreenElement === root) void root.ownerDocument.exitFullscreen();
    }

    const setLive = (on: boolean, host = "") => {
        live = on;
        root.classList.toggle("rd-on", on);
        placeDrawer();
        awake.set(live && seen);
        options.onLive?.(on, host);
    };

    /** The desk closes: nothing more is dialed, the connection is let go. */
    const end = (text: string, isBad: boolean, wrongToken: boolean) => {
        if (ended) return;
        ended = true;
        stopRetrying();
        netWatch.stop();
        awake.stop();
        stopSession();
        panel.stop();
        post({ t: W.LEAVE });
        setTimeout(() => { worker.terminate(); URL.revokeObjectURL(workerUrl); }, 1000); // its connection closes first
        nextCanvas = undefined;
        root.remove();
        options.onEnded?.(text, isBad, wrongToken);
    };

    // ── the direct way, past the relay ( way 3 ): once in through the relay, the page and the machine trade their lines of WebRTC in the
    // session itself - way 4 with no one to carry them -, and once the two meet, the page logs in again over the data channel and
    // leaves the relay. They do not meet: the session stays on the relay, as it is ──

    /** The data channel the session goes over: way 4's, or the direct way's past the relay; undefined - the WebSocket. */
    let direct: RTCDataChannel | undefined = options.channel;
    /** The channel of datagrams of the same meeting. */
    let datagrams: RTCDataChannel | undefined = options.datagrams;
    /** `direct` is the way past the relay: lost, the page goes back to the relay. */
    let upgraded = false;
    /** The line of the page given to the machine, waiting for its answer; the tries of the direct way, at most `DIRECT_TRIES`. */
    let offering: Offer | undefined;
    let directTries = 0;

    /** In through the relay: the line of the page goes to the machine, in the session. */
    async function tryDirect(): Promise<void> {
        if (!options.upgrade || direct !== undefined || offering !== undefined || directTries >= DIRECT_TRIES) return;
        directTries++;
        try {
            const o = await offer();
            if (!live || ended || direct !== undefined) return o.close();
            offering = o;
            post({ t: W.DIRECT_OFFER, line: o.line });
        } catch (e) {
            console.info("no direct way:", (e as Error).message);
        }
    }

    /** The answer of the machine: the two meet, and the session moves to the data channel; else it stays on the relay. */
    async function directAnswer(line: string): Promise<void> {
        const o = offering;
        offering = undefined;
        if (o === undefined) return;
        const answer = line === "" ? undefined : card(line, true);
        if (answer === undefined) return o.close();
        try {
            const channel = await o.finish(answer);
            if (ended) return channel.close();
            direct = channel;
            datagrams = o.datagrams;
            upgraded = true;
            connect(); // the worker leaves the session of the relay for the one over the channel
        } catch (e) {
            o.close();
            console.info("no direct way:", (e as Error).message);
        }
    }

    // ── reconnection: a session that broke is dialed again, a few times, further apart each time ──

    const tries = new Tries();
    // the try waits its time; at once when the network comes back; not while the page is hidden - it is made when the page is shown
    const dialer = new Dialer(() => connect(), () => root.ownerDocument.hidden);

    function stopRetrying(): void {
        tries.reset();
        dialer.cancel();
    }

    /** `floor` - the seconds before the try at the least: a decoder that hung again and again does not make the machine redial at once. */
    const retryLater = (floor = 0) => {
        if (direct !== undefined && !upgraded) { stage("lostDirect"); return end(t.directLost, true, false); }
        // the direct way past the relay broke: the relay again, and the direct way tried once more when it is in
        if (upgraded) {
            direct = undefined;
            datagrams = undefined;
            upgraded = false;
        }
        // a machine that restarts takes minutes to come back: every 10 seconds, 10 minutes long
        const most = restarting ? RESTART_RETRIES : RETRIES;
        if (tries.n >= most) { stage("noAnswer"); return end(t.noAnswer, true, false); }
        const retry = tries.next();
        const seconds = Math.max(floor, delay(retry, restarting));
        stage("lost");
        status(fill(t.lost, { seconds: Math.max(1, Math.round(seconds)), attempt: retry, of: most }), true);
        dialer.schedule(seconds);
    };

    /** The network of the page came back, or the page is shown: a try that waits is made. */
    const netWatch = (() => {
        let on: Window | undefined, doc: Document | undefined;
        const online = () => dialer.now();
        const shown = () => { if (!root.ownerDocument.hidden) dialer.visible(); };
        const stop = () => {
            on?.removeEventListener("online", online);
            doc?.removeEventListener("visibilitychange", shown);
            on = doc = undefined;
        };
        return {
            /** In the window the desk is in now. */
            start() {
                stop();
                on = root.ownerDocument.defaultView ?? window;
                doc = root.ownerDocument;
                on.addEventListener("online", online);
                doc.addEventListener("visibilitychange", shown);
            },
            stop,
        };
    })();

    // ── the decoder of the video gave up: H.265 does not play here, or it hangs or fails again and again ──

    /** The machines H.265 did not play on: asked for H.264 only, for the visit. */
    const banned = new Banned((() => { try { return sessionStorage; } catch { return undefined; } })());
    /** What the next welcome tells, once the bar is cleared. */
    let pendingNote = "";
    /** The decoder gave up and the session was dialed again, lately: the more often, the longer before the next. */
    let strikes = 0, lastStrike = 0;

    function decoderGaveUp(why: Decoder): void {
        if (!live || ended) return;
        if (why === Decoder.H265) {
            banned.add(address);
            pendingNote = t.noH265Note;
            strikes = 0;
        } else {
            const now = Date.now();
            strikes = now - lastStrike > 120_000 ? 0 : strikes + 1;
            lastStrike = now;
            pendingNote = t.decoderResetNote;
        }
        post({ t: W.LEAVE });
        tries.broke();
        stopSession();
        setLive(false);
        retryLater(strikes === 0 ? 0 : Math.min(30, 2 ** strikes));
    }

    function connect(): void {
        if (ended) return;
        const channel = direct;
        const read = channel === undefined && address.startsWith("@");
        if (channel === undefined && !read && !/^wss?:\/\//.test(address)) return end(t.badAddress, true, false);
        if (token === "") return end(t.noToken, true, false);
        showKey("", false);
        stage("dialing");
        if (!read) return dial(address, channel);
        // a relay whose address changes: read where it is now, at each connect - the key of the machine is kept for its line, that stays
        if (globalThis.location?.protocol === "https:") { stage("unreachable"); return end(t.readHttps, true, false); }
        status(t.reading, false);
        void readRelay(address).then(at => {
            if (ended) return;
            if (at !== undefined) return dial(at, undefined);
            stage("unreachable");
            status(t.readFailed, true);
            if (tries.n > 0) return retryLater();
            return end(t.readFailed, true, false);
        });
    }

    /** Dials the machine at `to`, `ws://…`; or over `channel`, direct. */
    function dial(to: string, channel: RTCDataChannel | undefined): void {
        status(t.connecting, false);
        const kept = channel === undefined ? store.get("host." + address) : undefined;
        const next = screen.canvasFor();
        nextCanvas = next.canvas;
        // direct: the data channel stays here, the worker gets its bytes over a port
        let port: MessagePort | undefined;
        let lossy: MessagePort | undefined;
        if (channel !== undefined) {
            const pair = new MessageChannel();
            relay(channel, pair.port1);
            port = pair.port2;
            // the channel of datagrams of the same meeting: its own port - the pointer and the sound of the session go on it
            if (datagrams !== undefined && datagrams.readyState !== "closed") {
                const other = new MessageChannel();
                relayDatagrams(datagrams, other.port1);
                lossy = other.port2;
                testing?.channel(datagrams);
            }
        }
        post({
            t: W.CONNECT, address: to, token, check: channel === undefined || upgraded ? options.check : undefined, codecs: codecsFor(banned.has(address)), name: options.name.trim() || navigator.platform || "a browser",
            secret: secret(), kept: kept === undefined ? undefined : unhex(kept), origin: performance.timeOrigin, canvas: next.offscreen, port, datagrams: lossy, traced: testing !== undefined,
        }, [next.offscreen, ...(port === undefined ? [] : [port]), ...(lossy === undefined ? [] : [lossy])]);
    }

    /** The machine is a phone: its buttons, and the characters typed go as text. */
    let phone = false;

    /** What the user of the machine lets the viewers do; the machine comes back by itself after a restart; its network card. */
    let allowed: Allowed = { input: true, clipboard: true, files: true, sound: true, microphone: true, privacy: true, restart: true, browse: false, modify: false };
    let autostart = false;
    let lan: Lan | undefined;
    /** The machine restarts: the page waits longer for it to come back. */
    let restarting = false;
    let privacy = Privacy.OFF;
    /** The folder the files copied on the machine are saved in, as they come; and the host's name for the questions. */
    let clipFolder: FileSystemDirectoryHandle | undefined;
    let clipSaved = 0;
    let hostName = "";
    /** The catcher box of the machine is shown; a transfer of a file goes on; the files of a drop wait for it to end. */
    let catching = false;
    const going = new files.Going();

    function welcome(m: Extract<ToMain, { t: M.WELCOME }>): void {
        const { host, administrator } = m;
        phone = m.phone;
        allowed = m.allowed;
        autostart = m.autostart;
        lan = m.mac >= 0 && m.network >= 0 && m.bits >= 0 ? { mac: m.mac, network: m.network, bits: m.bits } : undefined;
        hostName = plain(host ?? t.machine); // shown in the question of the restart: the name is the machine's
        restarting = false;
        options.onWelcome?.(lan, autostart);
        for (const b of [backButton, homeButton, recentsButton, phoneSeparator]) b.hidden = !phone;
        keysButton.hidden = phone || !touchDevice || !allowed.input; // a phone takes text, not keys; a device with a keyboard has them
        if (keysButton.hidden) showKeys(false);
        adminButton.hidden = phone; // a phone has no administrator to become
        ctrlAltDelButton.hidden = phone;
        // what the user of the machine does not let the viewers do is not offered
        soundButton.hidden = !allowed.sound;
        micButton.hidden = !allowed.microphone;
        sendButton.hidden = getButton.hidden = sendInMenu.hidden = getInMenu.hidden = !allowed.files;
        filesButton.hidden = filesInMenu.hidden = !(allowed.browse && allowed.files);
        panel.reset();
        privacyButton.hidden = !allowed.privacy || phone;
        restartButton.hidden = !allowed.restart || phone;
        clipSaveButton.hidden = true;
        void settleReceive();
        who.textContent = plain(host ?? t.machine) + " · " + meetsAt(address); // the scheme is the page's, not the user's
        stopSession();
        stage("live");
        setLive(true, host ?? ""); // seen before the screen measures itself
        const canvas = nextCanvas ?? document.createElement("canvas"); // the worker draws on the one it was given
        nextCanvas = undefined;
        shown = screen.start(canvas, screenHost, root, displaySelect, stats, screenWords, () => seen, post, viewLabel);
        if (oneToOne) shown.oneToOne(true);
        marking = marks.start(screenHost, () => shown?.canvas, post, () => markColor, () => markArrow);
        marking.on(drawing);
        moving = files.start(transfer, cancelButton);
        notice.textContent = pendingNote;
        if (pendingNote !== "") { // a word of what happened before the connect: it does not stay for ever
            const said = pendingNote;
            setTimeout(() => { if (notice.textContent === said) notice.textContent = ""; }, 12_000);
        }
        pendingNote = "";
        weakButton.hidden = true;
        weak.reset();
        showQuality(Quality.GOOD);
        const relayed = options.upgrade === true && !upgraded;
        pathLine.textContent = relayed ? t.pathRelay : t.pathDirect;
        pathLine.title = relayed ? t.pathRelayTitle : t.pathDirectTitle;
        pathLine.classList.toggle("rd-relayed", relayed);
        hearing = audio.start(soundButton, micButton, text => { notice.textContent = text; }, audioWords, post);
        post({ t: W.FPS, fps: framerate() });
        if (dataLimit !== 0) post({ t: W.MAX_KBPS, kbps: dataLimit });
        dialer.cancel();
        tries.welcomed(); // the tries begin anew only when this session has lived a while: see `Tries`
        admin(administrator ? Admin.YES : Admin.ASK);
        control(false); // until the machine tells who controls: `Audience` follows the welcome
        void tryDirect(); // way 3: past the relay, when the two can
    }

    // ── the control: every viewer sees, one controls ──

    /** This viewer controls the machine, or only watches: the input and the clipboard are taken, or let go; the buttons of what only
     *  the one that controls does are on, or off. */
    function control(on: boolean): void {
        controlling = on;
        root.classList.toggle("rd-watching", !on);
        takeButton.hidden = on;
        for (const b of [sendButton, fitButton, lockButton, keysButton, privacyButton, restartButton, filesButton]) b.disabled = !on;
        panel.enable(on && live && allowed.browse && allowed.files, allowed.modify && allowed.browse && allowed.files, phone);
        panelLabel();
        grabButton.hidden = !on || !allowed.files;
        catchButton.hidden = !on || !allowed.files || !allowed.clipboard;
        if (!on) catching = false;
        catchLabel();
        ctrlAltDelButton.disabled = lockButton.disabled = !on || !allowed.input;
        if (!on) showKeys(false);
        admin(rights);
        hearing?.control(on);
        if (on && !allowed.input) notice.textContent = t.watchOnly;
        const v = shown;
        if (on && v && !typing && allowed.input) {
            const before = root.ownerDocument.activeElement as HTMLElement | null;
            typing = input.start(v.canvas, root, () => v.frameWidth(), post, (phase, ratio, x, y) => v.pinch(phase, ratio, x, y), () => v.zoomed(), phone);
            keyboardButton.dataset["on"] = "false";
            typing.modifiers = pad;
            typing.swapCtrlCmd = swapKeys;
            typing.keyboardChanged = on => {
                keyboardButton.dataset["on"] = String(on);
                if (!on) v.keep(undefined);
            };
            // the keys stay where they were - another desk, a field of the page - unless they were in this desk, or nowhere
            if (!seen) root.querySelector("textarea")?.blur(); // a hidden desk does not take the keys
            else if (before && before !== root.ownerDocument.body && !root.contains(before)) before.focus({ preventScroll: true });
            copying = allowed.clipboard ? clipboard.start(v.canvas, () => root.contains(root.ownerDocument.activeElement), post) : undefined;
            typing.pasteFiles = allowed.clipboard && allowed.files; // files pasted here go to the clipboard of the machine
            typing.tooMany = limit => { notice.textContent = fill(t.dropTooMany, { limit }); };
            if (fitting) v.fit(true);
            if (panel.shown()) panel.focus(); // the panel was open: it keeps the keys
        } else if (!on && typing) {
            typing.stop();
            typing = undefined;
            copying?.stop();
            copying = undefined;
            if (fitting) v?.fit(false); // the worker drops it: the machine keeps the fit until the one that made it leaves
        }
    }

    const audience = (watchers: number, yours: boolean, controller: string, noInput: boolean) => {
        audienceLine.textContent = fill(t.watching, { n: watchers }) + " · " + (yours ? t.youControl : fill(t.controls, { name: plain(controller) || t.aViewer }));
        noInputLine.hidden = !noInput;
        dot.title = audienceLine.textContent ?? "";
        control(yours);
    };

    takeButton.addEventListener("click", () => { if (shown) post({ t: W.TAKE_CONTROL }); });

    // ── the rights of an administrator on the machine: asked by the operator, confirmed by the user of the machine ──

    function admin(told: Admin): void {
        rights = told;
        if (told === Admin.NOT_NEEDED) {
            adminButton.textContent = t.adminNotNeeded;
            adminButton.title = t.adminNotNeededTitle;
            adminButton.disabled = true;
            return;
        }
        const yes = told === Admin.YES;
        adminButton.textContent = yes ? t.adminYes : t.adminAsk;
        adminButton.disabled = yes || !controlling;
        adminButton.title = yes ? t.adminYesTitle : t.adminAskTitle;
    }

    const elevations: Record<Elevation, string> = {
        [Elevation.NONE]: "",
        [Elevation.ASKING]: t.elevationAsking,
        [Elevation.CONFIRMED]: t.elevationConfirmed,
        [Elevation.DECLINED]: t.elevationDeclined,
        [Elevation.FAILED]: t.elevationFailed,
    };

    // ── the buttons ──

    adminButton.addEventListener("click", () => post({ t: W.ELEVATE }));
    lockButton.addEventListener("click", () => typing?.lockPointer());
    const press = (usb: number) => () => {
        if (!controlling) return;
        post({ t: W.KEY, usb, pressed: true });
        post({ t: W.KEY, usb, pressed: false });
        typing?.focus();
    };

    // ── the file panel: its button opens it and closes it; while it has the focus, the keys are its, not the machine's ──

    function panelLabel(): void {
        const on = panelWanted && panel.shown();
        filesButton.setAttribute("aria-pressed", String(on));
        filesInMenu.textContent = t.files + (on ? " ✓" : "");
    }
    filesButton.addEventListener("click", () => {
        if (!controlling) return;
        panelWanted = !panelWanted;
        panel.show(panelWanted);
        panelLabel();
        closeMenu();
        if (!panelWanted) typing?.focus();
    });
    backButton.addEventListener("click", press(0x0c0224));
    homeButton.addEventListener("click", press(0x0c0223));
    recentsButton.addEventListener("click", press(0x0c01a2));

    // ── the drawer of the bar: down by its handle, a press, or a pull; up the same way - the screen of the machine under it ──

    let barOpen = store.get("bar.open") !== "0";
    /** How far the drawer goes up when it closes: the bar, and the row of keys under it when it is shown. */
    const barHeight = () => (bar.offsetHeight || 40) + (pad.shown ? pad.element.offsetHeight : 0);
    /** The drawer where it is to be, or `offset` pixels down from closed while it is pulled. */
    const placeDrawer = (offset?: number) => {
        const height = barHeight();
        if (offset !== undefined) drawer.style.transform = `translateY(${offset}px)`;
        else drawer.style.transform = barOpen || !live ? "" : `translateY(${-height}px)`;
        if (!barOpen && live) closeMenu();
        if (offset === undefined) panel.top(barOpen || !live ? barHeight() : 0);
    };
    let pull: { y: number; from: number; moved: boolean } | undefined;
    const pulled = (e: PointerEvent) => Math.min(0, Math.max(-barHeight(), pull!.from + e.clientY - pull!.y));
    handle.addEventListener("pointerdown", e => {
        handle.setPointerCapture(e.pointerId);
        pull = { y: e.clientY, from: barOpen ? 0 : -barHeight(), moved: false };
        drawer.classList.add("rd-dragging");
    });
    handle.addEventListener("pointermove", e => {
        if (!pull) return;
        if (Math.abs(e.clientY - pull.y) > 4) pull.moved = true;
        if (pull.moved) placeDrawer(pulled(e));
    });
    const letGo = (e: PointerEvent) => {
        if (!pull) return;
        barOpen = pull.moved ? pulled(e) > -barHeight() / 2 : !barOpen; // a press: the other way
        pull = undefined;
        drawer.classList.remove("rd-dragging");
        store.set("bar.open", barOpen ? "1" : "0");
        placeDrawer();
    };
    handle.addEventListener("pointerup", letGo);
    handle.addEventListener("pointercancel", letGo);

    // the menu of ⋯: what is set once in a while
    const closeMenu = () => {
        menu.hidden = true;
        moreButton.setAttribute("aria-pressed", "false");
    };
    moreButton.addEventListener("click", () => {
        menu.hidden = !menu.hidden;
        moreButton.setAttribute("aria-pressed", String(!menu.hidden));
    });
    root.addEventListener("pointerdown", e => {
        const at = e.target as Node;
        if (!menu.hidden && !menu.contains(at) && !moreButton.contains(at)) closeMenu();
    }, true);

    // ── marks over the screen of the machine: any viewer draws ──

    const MARK_COLORS = ["#f03e3e", "#ffc41a", "#2ec25a", "#3b82f6"];
    let drawing = false, markArrow = false;
    let markColor = Math.min(3, Math.max(0, Number(store.get("mark.color") ?? 0) | 0));
    const markLabels = () => {
        drawButton.title = drawing ? t.drawOn : t.drawTitle;
        drawButton.setAttribute("aria-pressed", String(drawing));
        arrowButton.hidden = colorButton.hidden = !drawing;
        arrowButton.setAttribute("aria-pressed", String(markArrow));
        colorButton.style.color = MARK_COLORS[markColor];
    };
    markLabels();
    // ── the privacy mode, the restart, the files copied on the machine ──

    privacyButton.addEventListener("click", () => post({ t: W.PRIVACY, on: privacy !== Privacy.ON }));
    ctrlAltDelButton.addEventListener("click", () => {
        const [ctrl, alt, del] = [0x0700e0, 0x0700e2, 0x07004c];
        for (const usb of [ctrl, alt, del]) post({ t: W.KEY, usb, pressed: true });
        for (const usb of [del, alt, ctrl]) post({ t: W.KEY, usb, pressed: false });
        closeMenu();
    });
    restartButton.addEventListener("click", () => {
        const ask = fill(t.restartAsk, { host: hostName }) + (autostart ? t.restartBack : t.restartNotBack);
        if ((root.ownerDocument.defaultView ?? window).confirm(ask)) post({ t: W.RESTART });
    });

    /** A press saves the files copied on the machine: in the receive folder; else in a folder the user picks, where the browser has it;
     *  else as downloads. */
    clipSaveButton.addEventListener("click", async () => {
        clipFolder = undefined;
        if (!receive?.ready && receiving.canPick(win())) {
            clipFolder = await receiving.pick(win());
            if (!clipFolder) return; // the user closed the dialog
        }
        clipSaveButton.hidden = true;
        clipSaved = 0;
        post({ t: W.CLIP_FILES_GET });
    });

    // ── the receive folder: the files of the machine are written in it, piece by piece, by the worker ──

    const win = (): Window => root.ownerDocument.defaultView ?? window;
    /** The folder the user chose, kept on the device; `ready` - the browser lets the page write in it: the worker has it. */
    let receive: { handle: FileSystemDirectoryHandle; ready: boolean } | undefined;
    let waitingForGesture = false;

    function receiveLabel(): void {
        const can = allowed.files && receiving.canPick(win());
        receiveButton.hidden = !can;
        receiveOffButton.hidden = !can || !receive;
        receiveButton.textContent = !receive ? t.receiveNone : fill(receive.ready ? t.receiveFolder : t.receiveAllow, { name: receive.handle.name });
        receiveButton.title = receive && !receive.ready ? t.receiveAllowTitle : t.receiveTitle;
    }

    /** The worker writes in the folder, or no more. */
    function useReceive(on: boolean): void {
        if (receive) receive.ready = on;
        post({ t: W.RECEIVE_FOLDER, folder: receive && on ? receive.handle : undefined });
        receiveLabel();
    }

    /** The first press or key in the desk allows the writing: the browser asks the user only in such an event. */
    const gesture = async (e: Event): Promise<void> => {
        const at = e.target as Node;
        if (receiveButton.contains(at) || receiveOffButton.contains(at)) return; // those have their own
        root.removeEventListener("click", gesture, true);
        root.removeEventListener("keydown", gesture, true);
        waitingForGesture = false;
        if (receive && !receive.ready && await receiving.allow(receive.handle)) useReceive(true);
    };

    /** A session begins: the folder kept is looked up, and the browser is asked if the page may still write in it. */
    async function settleReceive(): Promise<void> {
        receiveLabel();
        if (!allowed.files || !receiving.canPick(win())) return;
        const handle = receive?.handle ?? await receiving.kept();
        if (!handle) return;
        receive = { handle, ready: false };
        if (await receiving.granted(handle)) return useReceive(true);
        receiveLabel();
        if (!waitingForGesture) {
            waitingForGesture = true;
            root.addEventListener("click", gesture, true);
            root.addEventListener("keydown", gesture, true);
        }
    }

    receiveButton.addEventListener("click", async () => {
        if (receive && !receive.ready) {
            if (await receiving.allow(receive.handle)) useReceive(true);
            return;
        }
        const handle = await receiving.pick(win());
        if (!handle) return;
        await receiving.keep(handle);
        receive = { handle, ready: true };
        useReceive(true);
    });
    receiveOffButton.addEventListener("click", async () => {
        await receiving.keep(undefined);
        receive = undefined;
        useReceive(false);
    });

    /**
     * Before the page asks the machine for files: the files go into the receive folder, as they come. The folder kept is allowed again
     * when the browser asks; none kept - the user picks one, once; no folder - the browser saves the files as downloads.
     * Called first in the press of Download: the browser asks the user only in the event of a press.
     */
    let askedForFolder = false;
    async function prepareDownload(): Promise<void> {
        if (!allowed.files || !receiving.canPick(win()) || receive?.ready) return;
        if (receive) {
            if (await receiving.allow(receive.handle)) useReceive(true);
            return;
        }
        if (askedForFolder) return; // asked once: the user said no, or the browser cannot
        askedForFolder = true;
        const handle = await receiving.pick(win());
        if (!handle) return;
        await receiving.keep(handle);
        receive = { handle, ready: true };
        useReceive(true);
    }

    let savingCopied: Promise<void> = Promise.resolve();
    /** A file copied on the machine came: into the folder picked, at its path; or downloaded, its folders in its name. */
    function saveCopied(blob: Blob, path: string, last: boolean): void {
        // one after another: two files of one name each find the name free only when the file before is made
        savingCopied = savingCopied.then(async () => {
            try {
                const parts = cleanPath(path); // the name is the machine's, whatever the worker did with it
                if (!parts) throw new Error("the path is refused: " + path);
                if (clipFolder) await writeInto(clipFolder, parts, blob);
                else moving?.save(blob, parts.join("_"));
                clipSaved++;
            } catch (e) {
                console.warn("a file copied on the machine is not saved:", e);
            }
            if (last) {
                notice.textContent = count("clipFilesSaved", clipSaved, { count: clipSaved });
                clipFolder = undefined;
            }
        });
    }

    /** A file copied on the machine was written in the receive folder by the worker. */
    function savedCopied(last: boolean, ok: boolean): void {
        if (ok) clipSaved++;
        if (last) notice.textContent = count("clipFilesSaved", clipSaved, { count: clipSaved });
    }

    /** The row of keys under the bar shown, or hidden: its modifiers go up when it hides. */
    function showKeys(on: boolean): void {
        pad.show(on);
        keysButton.setAttribute("aria-pressed", String(on));
        placeDrawer();
    }
    keysButton.addEventListener("pointerdown", e => e.preventDefault());
    keysButton.addEventListener("click", () => showKeys(!pad.shown));
    // the button takes no focus: the field keeps it, and its keyboard does not start to close as the button is touched
    keyboardButton.addEventListener("pointerdown", e => e.preventDefault());
    keyboardButton.addEventListener("click", () => {
        if (!typing) return;
        const on = typing.keyboard();
        keyboardButton.dataset["on"] = String(on);
        // the field touched before stays in view above the keyboard
        shown?.keep(on ? typing.touchedAt() : undefined);
    });
    drawButton.addEventListener("click", () => {
        drawing = !drawing;
        marking?.on(drawing);
        markLabels();
    });
    arrowButton.addEventListener("click", () => {
        markArrow = !markArrow;
        markLabels();
    });
    colorButton.addEventListener("click", () => {
        markColor = (markColor + 1) % MARK_COLORS.length;
        store.set("mark.color", String(markColor));
        markLabels();
    });

    /** 1:1 or the whole screen: kept on the device, for every machine; a zoom of a pinch is not kept. */
    let oneToOne = store.get("view") === "1:1";
    /** The view as the screen tells it: the button says it; pressed, a zoom or 1:1 goes back to the whole screen, the whole to 1:1. */
    let view: screen.View = { kind: oneToOne ? "one" : "whole" };
    function viewLabel(now: screen.View = view): void {
        view = now;
        viewButton.textContent = now.kind === "one" ? t.viewOne : now.kind === "zoom" ? fill(t.viewZoom, { percent: now.percent }) : t.viewWhole;
    }
    viewButton.addEventListener("click", () => {
        oneToOne = view.kind === "whole";
        store.set("view", oneToOne ? "1:1" : undefined);
        viewLabel({ kind: oneToOne ? "one" : "whole" });
        shown?.oneToOne(oneToOne);
    });
    viewLabel();

    const fitLabel = () => { fitButton.textContent = fitting ? t.fitOn : t.fitOff; };
    fitButton.addEventListener("click", () => {
        fitting = !fitting;
        fitLabel();
        shown?.fit(fitting);
    });
    fitLabel();

    /** The frames a second asked: 30 or 60 as the user chose, else - auto - what the refresh rate of this screen is, to 120. */
    let fixedRate = store.get("fps") === "60" ? 60 : store.get("fps") === "30" ? 30 : 0;
    let screenRate = 60;
    const framerate = () => fixedRate || screenRate;
    const fpsLabel = () => { fpsButton.textContent = fill(fixedRate ? t.fps : t.fpsAuto, { n: framerate() }); };
    fpsButton.addEventListener("click", () => {
        fixedRate = fixedRate === 0 ? 30 : fixedRate === 30 ? 60 : 0;
        store.set("fps", fixedRate === 0 ? undefined : String(fixedRate));
        fpsLabel();
        if (shown) post({ t: W.FPS, fps: framerate() });
    });
    fpsLabel();
    void refreshRate().then(hz => {
        screenRate = hz;
        fpsLabel();
        if (shown && !fixedRate) post({ t: W.FPS, fps: framerate() });
    });

    let dataLimit = DATA_LIMITS.includes(Number(store.get("kbps"))) ? Number(store.get("kbps")) : 0;
    /** Ctrl and Cmd of a Mac keyboard swapped for the machine; kept on the device. */
    let swapKeys = store.get("swap") === "1";
    const swapLabel = () => {
        swapButton.textContent = t.swapKeys + (swapKeys ? " ✓" : "");
        swapButton.setAttribute("aria-pressed", String(swapKeys));
    };
    const dataLabel = () => { dataButton.textContent = dataLimit === 0 ? t.data : fill(t.dataLimit, { n: dataLimit / 1000 }); };
    dataButton.addEventListener("click", () => limitData(DATA_LIMITS[(DATA_LIMITS.indexOf(dataLimit) + 1) % DATA_LIMITS.length]!));
    dataLabel();

    /** The limit of the data, as the button's choice makes it: kept, shown, told to the machine. */
    const limitData = (kbps: number) => {
        dataLimit = kbps;
        store.set("kbps", dataLimit === 0 ? undefined : String(dataLimit));
        dataLabel();
        if (shown) post({ t: W.MAX_KBPS, kbps: dataLimit === 0 ? NO_LIMIT_KBPS : dataLimit });
    };

    // ── how the video link is doing: the dot of the bar, and a hint of a weak link, once a session ──

    const netWords = [t.netGood, t.netFair, t.netPoor];
    const netClasses = ["rd-s rd-net", "rd-s rd-net rd-net-fair", "rd-s rd-net rd-net-poor"];
    let shownQuality = -1;
    const showQuality = (q: Quality) => {
        if (q === shownQuality) return;
        shownQuality = q;
        netDot.className = netClasses[q]!;
        handleDot.className = netClasses[q]!.replace("rd-s ", "");
        netDot.title = handleDot.title = netWords[q]!;
    };
    const weak = new Hint();
    let weakTimer: ReturnType<typeof setTimeout> | undefined;
    const weakEnds = () => {
        if (weakTimer !== undefined) clearTimeout(weakTimer);
        weakTimer = undefined;
        if (!weakButton.hidden && notice.textContent === t.weakNet) notice.textContent = "";
        weakButton.hidden = true;
    };
    weakButton.addEventListener("click", () => {
        const to = tighter(DATA_LIMITS, dataLimit);
        if (to !== undefined) limitData(to);
        weakEnds();
    });
    /** A second of the stats: the dot; and, a weak link for a few seconds in a row, the hint with the way to ask for less data. Only a page
     *  that is seen: a page not seen gets no frames, and a frozen screen is not a weak link. */
    const quality = (m: Extract<ToMain, { t: M.STATS }>) => {
        if (!live || !seen || root.ownerDocument.hidden) return;
        const q = rate({ net: netOf(m.latency, m.fresh, m.capture, m.encode, m.decode), decode: m.decode, queue: m.queue });
        showQuality(q);
        if (!weak.push(q)) return;
        notice.textContent = t.weakNet;
        const to = tighter(DATA_LIMITS, dataLimit);
        if (to !== undefined) {
            weakButton.textContent = fill(t.weakLimit, { n: to / 1000 });
            weakButton.title = t.dataTitle;
            weakButton.hidden = false;
        }
        weakTimer = setTimeout(weakEnds, 15_000);
    };

    swapButton.addEventListener("click", () => {
        swapKeys = !swapKeys;
        store.set("swap", swapKeys ? "1" : undefined);
        swapLabel();
        if (typing) typing.swapCtrlCmd = swapKeys;
    });
    swapLabel();

    sendButton.addEventListener("click", () => pick.click());
    pick.addEventListener("change", () => {
        if (moving && controlling && pick.files?.length) post({ t: W.FILES, files: [...pick.files].map(file => ({ file, path: file.name })) });
        pick.value = "";
    });
    getButton.addEventListener("click", () => { if (moving) post({ t: W.FILE_REQUEST }); });
    cancelButton.addEventListener("click", () => { if (moving) post({ t: W.FILE_CANCEL }); });

    // ── files dropped on the screen go to the machine - of the viewer that controls it; folders go all the way down ──
    //
    // While they are dragged over the screen the pointer of the machine follows the hand, and the machine is asked at most 8 times a
    // second what is under it: a label near the pointer says where they would go. The answer is never waited for: the files go at once.

    /** What the machine said it is under the point, last. */
    let dropTarget: { kind: DropKind; label: string } | undefined;
    /** Where the files are dragged now: fractions of the canvas, 0 … 65535. */
    let dragAt: { x: number; y: number } | undefined;
    /** Where the files are dragged now, in the window: the label is by it. */
    let dragPoint: { x: number; y: number } | undefined;
    let dropAsked = 0;
    let dropTimer: ReturnType<typeof setTimeout> | undefined;
    /** Where the pointer was last over the screen, dragging or not: where the selection is grabbed. */
    let pointerAt: { x: number; y: number } | undefined;
    const DROP_EVERY = 125;

    /** `e` at the canvas, fractions 0 … 65535: the edge, for a point outside it. */
    const atCanvas = (e: MouseEvent): { x: number; y: number } | undefined => {
        const r = shown?.canvas.getBoundingClientRect();
        if (!r || r.width < 1 || r.height < 1) return undefined;
        const f = (v: number, size: number) => Math.round(Math.min(1, Math.max(0, v / size)) * 65535);
        return { x: f(e.clientX - r.left, r.width), y: f(e.clientY - r.top, r.height) };
    };

    const dropText = (): string => {
        if (!dropTarget) return "";
        switch (dropTarget.kind) {
            case DropKind.FOLDER:
            case DropKind.DESKTOP: return fill(t.dropFolder, { label: plain(dropTarget.label) });
            case DropKind.DOWNLOADS: return t.dropDownloads;
            case DropKind.APP: return fill(t.dropApp, { label: plain(dropTarget.label) });
            default: return "";
        }
    };

    /** The label near the pointer says where the files go; none, when the machine says nothing can be dropped there. */
    const showDropLabel = (e?: MouseEvent): void => {
        if (e) dragPoint = { x: e.clientX, y: e.clientY };
        const text = dropText();
        dropLabel.hidden = text === "" || !dragAt || !dragPoint;
        if (dropLabel.hidden || !dragPoint) return;
        dropLabel.textContent = text;
        const w = win();
        dropLabel.style.left = Math.max(4, Math.min(w.innerWidth - dropLabel.offsetWidth - 8, dragPoint.x + 16)) + "px";
        dropLabel.style.top = Math.max(4, Math.min(w.innerHeight - dropLabel.offsetHeight - 4, dragPoint.y + 20)) + "px";
    };

    const askDrop = (): void => {
        dropTimer = undefined;
        if (!dragAt) return;
        dropAsked = performance.now();
        post({ t: W.DROP_AT, x: dragAt.x, y: dragAt.y, commit: false });
    };

    /** The drag is over - dropped, left the screen, or the session ended: the label goes, nothing more is asked. */
    function stopDrag(): void {
        screenHost.classList.remove("rd-drop");
        if (dropTimer !== undefined) clearTimeout(dropTimer);
        dropTimer = undefined;
        dragAt = undefined;
        dragPoint = undefined;
        dropTarget = undefined;
        dropLabel.hidden = true;
    }

    screenHost.addEventListener("pointermove", e => { pointerAt = atCanvas(e) ?? pointerAt; }, { passive: true });
    screenHost.addEventListener("dragover", e => {
        if (!moving || !controlling || !e.dataTransfer?.types.includes("Files")) return;
        e.preventDefault();
        e.dataTransfer.dropEffect = "copy";
        screenHost.classList.add("rd-drop");
        const at = atCanvas(e);
        if (!at) return;
        pointerAt = at;
        const moved = !dragAt || dragAt.x !== at.x || dragAt.y !== at.y;
        dragAt = at;
        // the pointer of the machine follows the hand
        if (moved && allowed.input) post({ t: W.POINTER, moved: true, x: at.x, y: at.y, dx: 0, dy: 0, wx: 0, wy: 0 });
        const wait = DROP_EVERY - (performance.now() - dropAsked);
        if (wait <= 0) askDrop();
        else if (moved && dropTimer === undefined) dropTimer = setTimeout(askDrop, wait);
        showDropLabel(e);
    });
    screenHost.addEventListener("dragleave", e => {
        const to = e.relatedTarget as Node | null;
        if (to && screenHost.contains(to)) return; // from one element of the screen to another
        stopDrag();
    });
    screenHost.addEventListener("drop", e => {
        const at = atCanvas(e);
        stopDrag();
        if (!moving || !controlling) return;
        // taken now: what the drop holds cannot be read once this event is over
        const taken = take(e.dataTransfer);
        if (taken.entries.length === 0 && taken.files.length === 0) return;
        e.preventDefault();
        // files are on their way: the place named for them stays; a new drop would change it under them
        if (going.busy) { notice.textContent = t.fileWait; return; }
        // where they are dropped first, then the files: a machine that does not know it takes them in its Downloads folder
        if (at) {
            if (allowed.input) post({ t: W.POINTER, moved: true, x: at.x, y: at.y, dx: 0, dy: 0, wx: 0, wy: 0 });
            post({ t: W.DROP_AT, x: at.x, y: at.y, commit: true });
        }
        gather(taken).then(files => {
            if (files.length === 0) notice.textContent = t.dropNothing;
            else post({ t: W.FILES, files });
        }).catch(error => {
            console.warn("the files dropped are not sent:", error);
            notice.textContent = error instanceof TooManyFiles ? fill(t.dropTooMany, { limit: error.limit }) : fill(t.dropFailed, { error: String(error?.message ?? error) });
        });
    });

    // the box of the machine, "the catcher": files dragged onto it there are put on its clipboard; they are asked for at once, so each
    // drop comes here, and the box stays for more
    const catchLabel = () => { catchButton.textContent = catching ? t.catchOff : t.catchOn; };
    let hinted = false;
    catchButton.addEventListener("click", () => {
        if (!moving || !controlling) return;
        catching = !catching;
        post({ t: W.CATCHER, on: catching });
        catchLabel();
        if (catching && !hinted) {
            hinted = true;
            notice.textContent = t.catchHint;
        }
        closeMenu();
    });
    /** The files a drop onto the box brought: asked for at once, or when the transfer going on is over. */
    const catchFiles = (): void => {
        if (going.brought()) post({ t: W.CLIP_FILES_GET });
    };

    // the files selected in the file manager of the machine: it puts them on its clipboard, they come as the files copied there
    let grabbing: ReturnType<typeof setTimeout> | undefined;
    grabButton.addEventListener("click", () => {
        if (!moving || !controlling) return;
        const at = pointerAt ?? { x: 32768, y: 32768 };
        if (grabbing !== undefined) clearTimeout(grabbing);
        grabbing = setTimeout(() => { grabbing = undefined; }, 5000); // an answer that comes later is not for this press
        post({ t: W.GRAB, x: at.x, y: at.y });
        closeMenu();
    });

    fullButton.addEventListener("click", async () => {
        if (root.ownerDocument.fullscreenElement === root) return void root.ownerDocument.exitFullscreen();
        await root.requestFullscreen().catch(() => undefined);
        // in full screen the keys of the system - Alt+Tab, the Windows key - go to the machine too
        await (navigator as Navigator & { keyboard?: { lock?: () => Promise<void> } }).keyboard?.lock?.().catch(() => undefined);
    });

    const leave = () => { stage("left"); end(t.left, false, false); };
    leaveButton.addEventListener("click", leave);

    // ── what the worker tells ──

    const me = {
        failed(error: string) { status(fill(t.sessionFailed, { error }), true); },
        take(m: ToMain) {
            switch (m.t) {
                case M.PROVED: return proved(m.key, m.accepted, m.checked);
                case M.STATUS: stage("failed"); return status(fill(t.linkFailed, { error: bare(m.error) }), true);
                case M.DIALED:
                    if (m.ok) { stage("reached"); return status(t.loggingIn, false); }
                    stage("unreachable");
                    if (m.error) status(fill(t.dialFailed, { error: bare(m.error) }), true);
                    if (!bad) status(fill(t.cannotConnect, { address: meetsAt(address) }), true);
                    if (tries.n > 0) return retryLater();
                    return end(stateLine.textContent ?? "", true, false);
                case M.WELCOME: return welcome(m);
                case M.DENIED: stage("refused"); return end(refusal(m), true, m.forget);
                case M.AUDIENCE: return audience(m.watchers, m.yours, m.controller, m.noInput);
                case M.CLOSED:
                    if (live) {
                        tries.broke();
                        stopSession();
                        setLive(false);
                    } else if (tries.n === 0) { stage("closed"); return end(t.closed, true, false); } // closed while logging in
                    status(t.closed, true);
                    return retryLater();
                case M.NOTICE: notice.textContent = elevations[m.elevation]; return;
                case M.ADMIN: return admin(m.admin);
                case M.SIZE:
                case M.SCREEN:
                case M.DISPLAYS:
                case M.CURSOR:
                case M.HOST_AT:
                case M.STATS:
                    if (m.t === M.STATS) {
                        savingLine.hidden = !m.saving;
                        quality(m);
                    }
                    return shown?.take(m);
                case M.DECODER: return decoderGaveUp(m.why);
                case M.CLIPBOARD: return copying?.set(m.text);
                case M.PICTURE: return copying?.setPicture(m.png);
                case M.FILE_STATUS: {
                    const ended = going.told(m.busy);
                    showFile(m);
                    if (ended && catching) post({ t: W.CLIP_FILES_GET });
                    return;
                }
                case M.BROWSED:
                case M.MADE_FOLDER:
                case M.CHANGED:
                case M.FETCHING: panel.take(m); return;
                // files of a folder come with their paths: the browser saves a file by one name
                case M.DOWNLOAD: return m.clipboard ? void saveCopied(m.blob, m.name, m.last) : moving?.save(m.blob, m.name.split("/").join("_"));
                case M.SAVED: return m.clipboard ? savedCopied(m.last, !m.failed) : undefined;
                case M.DROP_TARGET:
                    if (panel.take(m)) return; // the answer to the folder the panel named
                    if (!dragAt) return; // the drag is over: the answer is late
                    dropTarget = { kind: m.kind, label: m.label };
                    return showDropLabel();
                case M.MIC_ERROR: return hearing?.micFailed();
                case M.PRIVACY:
                    privacy = m.state;
                    if (m.state === Privacy.NOT_SUPPORTED) privacyButton.hidden = true;
                    if (m.state === Privacy.FAILED) notice.textContent = t.privacyFailed;
                    privacyButton.textContent = m.state === Privacy.ON ? t.privacyOn : t.privacyOff;
                    privacyButton.setAttribute("aria-pressed", String(m.state === Privacy.ON));
                    return;
                case M.RESTART:
                    if (m.state === Restart.STARTED) {
                        restarting = true;
                        notice.textContent = t.restarting;
                    } else notice.textContent = m.state === Restart.NOT_ALLOWED ? t.restartNotAllowed : t.restartFailed;
                    return;
                case M.CLIP_FILES:
                    if (grabbing !== undefined) {
                        // the answer to the grab: nothing selected there, or the files come, as the user had pressed Save here
                        clearTimeout(grabbing);
                        grabbing = undefined;
                        clipSaveButton.hidden = true;
                        if (m.count === 0) {
                            notice.textContent = t.nothingSelected;
                            return;
                        }
                        notice.textContent = count("clipFiles", m.count, { count: m.count, size: bytes(m.bytes) });
                        clipFolder = undefined;
                        clipSaved = 0;
                        post({ t: W.CLIP_FILES_GET });
                        return;
                    }
                    if (catching && m.count > 0) {
                        // a drop onto the box: the files come as the user had pressed Save here
                        clipSaveButton.hidden = true;
                        notice.textContent = count("clipFiles", m.count, { count: m.count, size: bytes(m.bytes) });
                        clipFolder = undefined;
                        clipSaved = 0;
                        return catchFiles();
                    }
                    clipSaveButton.hidden = m.count === 0;
                    notice.textContent = count("clipFiles", m.count, { count: m.count, size: bytes(m.bytes) });
                    return;
                case M.CLIP_PASTED: return typing?.filesPasted();
                case M.DIRECT_ANSWER: return void directAnswer(m.line);
                case M.TRACE: return testing?.traced(m);
            }
        },
    };
    worker.onmessage = (e: MessageEvent<ToMain>) => me.take(e.data);
    worker.addEventListener("error", e => {
        console.error("the worker of the session failed:", e.message);
        me.failed(e.message);
    });
    netWatch.start();
    connect();
    return {
        root,
        leave,
        show(on) {
            if (ended || on === seen) return;
            seen = on;
            root.style.display = on ? "" : "none";
            awake.set(live && seen);
            shown?.visibility();
            if (on) {
                if (!panel.focused()) typing?.focus();
                copying?.sync();
            } else if (root.ownerDocument.fullscreenElement === root) void root.ownerDocument.exitFullscreen();
        },
        moved() {
            netWatch.start();
            awake.moved();
            shown?.moved();
            typing?.moved();
            copying?.moved();
            if (seen && !panel.focused()) typing?.focus();
        },
        lan: () => (live ? lan : undefined),
        wake(mac) {
            if (!live || !controlling) return false;
            post({ t: W.WAKE, mac });
            return true;
        },
    };
}

/** Bytes as people read them: 512 bytes, 3.4 MB, 1.2 GB. */
function bytes(n: number): string {
    if (n < 1000) return n + " bytes";
    const units = ["KB", "MB", "GB", "TB"];
    let v = n / 1000, i = 0;
    while (v >= 1000 && i < units.length - 1) { v /= 1000; i++; }
    return v.toFixed(v < 10 ? 1 : 0) + " " + units[i];
}

/** The file at `parts` - already cleaned - under `folder`, the folders made, with `blob` in it: under a name no file there has yet. */
async function writeInto(folder: FileSystemDirectoryHandle, parts: string[], blob: Blob): Promise<void> {
    let dir = folder;
    for (const part of parts.slice(0, -1)) dir = await dir.getDirectoryHandle(part, { create: true });
    const name = await unique(parts[parts.length - 1]!, taken(dir));
    if (name === undefined) throw new Error("no free name");
    const file = await dir.getFileHandle(name, { create: true });
    const writable = await file.createWritable();
    await writable.write(blob);
    await writable.close();
}

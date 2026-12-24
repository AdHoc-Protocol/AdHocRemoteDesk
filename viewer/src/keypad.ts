// The keys a phone or a tablet has not, in a row under the bar: Ctrl, Alt, Shift, Win, Esc, Tab, the arrows, F1-F12 and the like,
// for a machine that is a computer. Ctrl, Alt, Shift and Win stay down till the next key - of this row, or a character of the keyboard
// on the screen ( ./input.ts sends it as its key then: Ctrl, then c is Ctrl+C ). Each key goes as the keyboard's would: its USB HID
// usage, down and up.

import { W, type ToWorker } from "./messages";

type Post = (message: ToWorker, transfer?: Transferable[]) => void;

/** USB HID usages of the keyboard page ( 0x07 ). */
const HID = 0x07_0000;
const CTRL = HID | 0xe0, SHIFT = HID | 0xe1, ALT = HID | 0xe2, WIN = HID | 0xe3, DELETE = HID | 0x4c;

/** The modifiers, in the order the row shows them. */
const MODIFIERS: [string, number][] = [["Ctrl", CTRL], ["Alt", ALT], ["Shift", SHIFT], ["Win", WIN]];

/** The other keys: what the button says, its usage. */
const KEYS: [string, number][] = [
    ["Esc", HID | 0x29], ["Tab", HID | 0x2b], ["Del", DELETE],
    ["←", HID | 0x50], ["↑", HID | 0x52], ["↓", HID | 0x51], ["→", HID | 0x4f],
    ["Home", HID | 0x4a], ["End", HID | 0x4d], ["PgUp", HID | 0x4b], ["PgDn", HID | 0x4e],
    ...Array.from({ length: 12 }, (_, i): [string, number] => ["F" + (i + 1), HID | (0x3a + i)]),
    ["PrtSc", HID | 0x46],
];

/** The usage of a character the keyboard on the screen typed, when a modifier is down: a letter, a digit, a space. */
export function usbOfChar(c: string): number | undefined {
    if (c.length !== 1) return undefined;
    const code = c.toLowerCase().charCodeAt(0);
    if (code >= 0x61 && code <= 0x7a) return HID | (0x04 + code - 0x61); // a … z
    if (code >= 0x31 && code <= 0x39) return HID | (0x1e + code - 0x31); // 1 … 9
    if (code === 0x30) return HID | 0x27; // 0
    if (code === 0x20) return HID | 0x2c; // space
    return undefined;
}

export interface Words {
    /** The title of a modifier: it stays down for the next key. */
    modifier(name: string): string;
    ctrlAltDel: string;
    ctrlAltDelTitle: string;
}

export interface Keypad {
    /** The row: the bar puts it under itself. */
    readonly element: HTMLElement;
    /** A modifier of the row is down: a character typed goes as its key. */
    held(): boolean;
    /** A key went: the modifiers of the row go up. */
    typed(): void;
    /** Shown or hidden; the modifiers go up when it hides. */
    show(on: boolean): void;
    readonly shown: boolean;
}

/** `focus` - the keys go back to the desk after a press: the keyboard on the screen stays up. */
export function start(post: Post, focus: () => void, words: Words): Keypad {
    const row = document.createElement("div");
    row.className = "rd-keys";
    row.hidden = true;
    const down = new Map<number, HTMLButtonElement>();

    const key = (usb: number, pressed: boolean) => post({ t: W.KEY, usb, pressed });
    const make = (text: string, title: string, click: () => void) => {
        const b = document.createElement("button");
        b.type = "button";
        b.textContent = text;
        if (title) b.title = title;
        // the button takes no focus: the field keeps it, and the keyboard on the screen stays up
        b.addEventListener("pointerdown", e => e.preventDefault());
        b.addEventListener("click", () => { click(); focus(); });
        row.append(b);
        return b;
    };

    const release = () => {
        for (const [usb, b] of [...down].reverse()) {
            key(usb, false);
            b.setAttribute("aria-pressed", "false");
        }
        down.clear();
    };

    for (const [name, usb] of MODIFIERS) {
        const b = make(name, words.modifier(name), () => {
            if (down.delete(usb)) {
                key(usb, false);
                b.setAttribute("aria-pressed", "false");
            } else {
                down.set(usb, b);
                key(usb, true);
                b.setAttribute("aria-pressed", "true");
            }
        });
        b.setAttribute("aria-pressed", "false");
    }
    make(words.ctrlAltDel, words.ctrlAltDelTitle, () => {
        release();
        for (const usb of [CTRL, ALT, DELETE]) key(usb, true);
        for (const usb of [DELETE, ALT, CTRL]) key(usb, false);
    });
    for (const [name, usb] of KEYS) make(name, "", () => {
        key(usb, true);
        key(usb, false);
        release();
    });

    return {
        element: row,
        held: () => down.size > 0,
        typed: release,
        show(on: boolean) {
            row.hidden = !on;
            if (!on) release();
        },
        get shown() { return !row.hidden; },
    };
}

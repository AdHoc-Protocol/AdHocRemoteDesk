// The type of a language: every key of the English words, each a text. A language that lacks a key does not compile.

import type { en } from "./en";

export type Texts = Record<keyof typeof en, string>;
export type Key = keyof Texts;
/** The keys of a count: `panelItems` has `panelItems_one` and `panelItems_other`. */
export type PluralKey = { [K in Key]: K extends `${infer B}_other` ? B : never }[Key];

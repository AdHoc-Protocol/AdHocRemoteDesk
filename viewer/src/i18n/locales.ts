// The languages of the page: the one list the selector, the detection, the tests and <html lang> read. A language is added by its file
// ( ./xx.ts, typed `Texts` ) and one line here; see ./README.md.

import { en } from "./en";
import { zhCN } from "./zh-CN";
import { zhTW } from "./zh-TW";
import { ja } from "./ja";
import { ko } from "./ko";
import { de } from "./de";
import { fr } from "./fr";
import { es } from "./es";
import { pt } from "./pt";
import { it } from "./it";
import type { Texts } from "./types";

export interface Locale {
    /** What the page keeps as the choice, and what the code of the language is called: `zh-CN`. */
    code: string;
    /** The name of the language in itself: the selector shows it. */
    name: string;
    /** The BCP 47 tag of <html lang>: it makes the browser pick the fonts and the rules of the language. */
    tag: string;
    texts: Texts;
}

export const LOCALES: readonly Locale[] = [
    { code: "en", name: "English", tag: "en", texts: en },
    { code: "zh-CN", name: "简体中文", tag: "zh-Hans", texts: zhCN },
    { code: "zh-TW", name: "繁體中文", tag: "zh-Hant", texts: zhTW },
    { code: "ja", name: "日本語", tag: "ja", texts: ja },
    { code: "ko", name: "한국어", tag: "ko", texts: ko },
    { code: "de", name: "Deutsch", tag: "de", texts: de },
    { code: "fr", name: "Français", tag: "fr", texts: fr },
    { code: "es", name: "Español", tag: "es", texts: es },
    { code: "pt", name: "Português", tag: "pt", texts: pt },
    { code: "it", name: "Italiano", tag: "it", texts: it },
];

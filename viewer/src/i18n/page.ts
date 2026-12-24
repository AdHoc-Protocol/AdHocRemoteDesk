// The static words of viewer.html, and the selector of the language. An element says what it shows by `data-i18n="key"` ( its text ),
// `data-i18n-title`, `data-i18n-placeholder` and `data-i18n-aria` ( those attributes ): the page sets them again when the language changes.

import { htmlLang, LOCALES, language, texts, type Key } from "./index";

const ATTRIBUTES: [string, string][] = [["data-i18n-title", "title"], ["data-i18n-placeholder", "placeholder"], ["data-i18n-aria", "aria-label"]];

/** Puts the words of the language now into everything of `root` that has a key, and into <html lang>. */
export function applyPage(root: ParentNode = document): void {
    const t = texts();
    document.documentElement.lang = htmlLang(language());
    for (const e of root.querySelectorAll<HTMLElement>("[data-i18n]")) e.textContent = t[e.dataset["i18n"] as Key];
    for (const [from, to] of ATTRIBUTES)
        for (const e of root.querySelectorAll<HTMLElement>(`[${from}]`)) e.setAttribute(to, t[e.getAttribute(from) as Key]);
}

/** The options of a selector of the language: each named in itself; the one in use is selected. */
export function fillSelect(select: HTMLSelectElement): void {
    select.replaceChildren(...LOCALES.map(l => {
        const o = document.createElement("option");
        o.value = l.code;
        o.textContent = l.name;
        o.lang = l.tag;
        return o;
    }));
    select.value = language();
}

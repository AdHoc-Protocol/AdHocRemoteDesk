// The words of the page, in the language chosen. All languages are in the page ( it is one file ): each is a few KB. The choice is the
// last one kept ( key `lang` of the store of the page ), else the best of `navigator.languages`, else English. A text that a language
// lacks or leaves empty is the English one: the page never shows a hole. Remote text ( names, notices of the machine ) is data - it
// goes through no dictionary.

import { en } from "./en";
import { LOCALES, type Locale } from "./locales";
import type { Key, PluralKey, Texts } from "./types";

export { en, LOCALES };
export type { Key, Locale, PluralKey, Texts };

/** `template` with `{name}` replaced by `vars.name`; a name not given stays as it is. */
export const fill = (template: string, vars: Record<string, string | number>): string =>
    template.replace(/\{(\w+)\}/g, (all, name: string) => name in vars ? String(vars[name]) : all);

const byCode = (code: string): Locale | undefined => LOCALES.find(l => l.code === code);

/**
 * The language for what the browser prefers, first to last: the first that the page has. Chinese: Traditional for TW, HK, MO and
 * Hant, else Simplified; a page with one of the two only gives that one - it reads better than English. `available` is for the tests.
 */
export function pick(preferred: readonly string[], available: readonly string[] = LOCALES.map(l => l.code)): string {
    for (const raw of preferred) {
        const [language = "", ...rest] = raw.toLowerCase().split(/[-_]/);
        const order = language !== "zh" ? [language]
            : rest.some(p => p === "tw" || p === "hk" || p === "mo" || p === "hant") ? ["zh-tw", "zh-cn"] : ["zh-cn", "zh-tw"];
        for (const want of order) {
            const found = available.find(a => a.toLowerCase() === want);
            if (found !== undefined) return found;
        }
    }
    return "en";
}

const merged = new Map<string, Texts>();
/** The words of `code`, the English ones where it has none. */
export function textsOf(code: string): Texts {
    let all = merged.get(code);
    if (all === undefined) {
        all = { ...en };
        const own = byCode(code)?.texts as Partial<Record<Key, string>> | undefined;
        if (own !== undefined) for (const k of Object.keys(en) as Key[]) if (typeof own[k] === "string" && own[k] !== "") all[k] = own[k]!;
        merged.set(code, all);
    }
    return all;
}

/** `<html lang>` of `code`. */
export const htmlLang = (code: string): string => byCode(code)?.tag ?? "en";

const rules = new Map<string, Intl.PluralRules | null>();
/** The form of a count in `code`: the rules of the language by Intl; `one` and `other` are the two the words have. */
export function pluralForm(code: string, n: number): "one" | "other" {
    let r = rules.get(code);
    if (r === undefined) {
        try { r = new Intl.PluralRules(htmlLang(code)); } catch { r = null; }
        rules.set(code, r);
    }
    return (r === null ? n === 1 : r.select(n) === "one") ? "one" : "other";
}

/** The text `base` of the count `n` in `code`, filled: `vars` - the values, `n` or the name the text asks is among them. */
export const plural = (texts: Texts, code: string, base: PluralKey, n: number, vars: Record<string, string | number> = {}): string =>
    fill(texts[`${base}_${pluralForm(code, n)}` as Key], vars);

// ── the language now ──

const listeners = new Set<(code: string) => void>();
let now = pick(typeof navigator === "undefined" ? [] : navigator.languages ?? []);

/** What the page keeps on the device: the same `Store` of the desk ( ./desk.ts ). */
export interface Kept {
    get(name: string): string | undefined;
    set(name: string, value: string | undefined): void;
}

export const language = (): string => now;
export const texts = (): Texts => textsOf(now);
/** The text now, filled. */
export const say = (key: Key, vars: Record<string, string | number> = {}): string => fill(texts()[key], vars);
/** The count `n` now, filled. */
export const count = (base: PluralKey, n: number, vars: Record<string, string | number> = {}): string => plural(texts(), now, base, n, vars);

/** The language the user chose before, else the browser's: call it once, when the page starts. */
export function start(store: Kept): string {
    const saved = store.get("lang");
    if (saved !== undefined && byCode(saved) !== undefined) now = saved;
    return now;
}

/** Changes the language and keeps the choice; the listeners redraw what they own. */
export function choose(code: string, store?: Kept): void {
    if (byCode(code) === undefined) return;
    store?.set("lang", code); // kept even when it is the one in use: the user chose it, the browser's preference may change
    if (code === now) return;
    now = code;
    for (const f of listeners) f(code);
}

/** `f` is called when the language changes; the call to undo it. */
export function onChange(f: (code: string) => void): () => void {
    listeners.add(f);
    return () => { listeners.delete(f); };
}

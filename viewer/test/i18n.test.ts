// The words of the page: every language has the keys of English and its {names}, the counts have both forms, the detection picks the
// language the browser prefers, and the selector, the registry and <html lang> agree. Run by `npm test` ( ./run.mjs ).

import { test } from "node:test";
import assert from "node:assert/strict";
import { en } from "../src/i18n/en";
import { LOCALES, choose, fill, htmlLang, language, onChange, pick, pluralForm, plural, say, textsOf, texts, type Key } from "../src/i18n";
import { applyPage, fillSelect } from "../src/i18n/page";

const keys = Object.keys(en) as Key[];
const names = (text: string) => [...text.matchAll(/\{(\w+)\}/g)].map(m => m[1]!).sort();

test("the registry: English first, codes and tags are valid and not repeated", () => {
    assert.equal(LOCALES[0]!.code, "en");
    assert.equal(new Set(LOCALES.map(l => l.code)).size, LOCALES.length);
    assert.equal(new Set(LOCALES.map(l => l.name)).size, LOCALES.length);
    for (const l of LOCALES) {
        assert.ok(l.name.trim() !== "", l.code);
        assert.equal(Intl.getCanonicalLocales(l.tag).length, 1, l.tag);
        assert.equal(Intl.getCanonicalLocales(l.code).length, 1, l.code);
    }
});

for (const l of LOCALES) {
    test(`${l.code}: the keys of English, none empty`, () => {
        assert.deepEqual(Object.keys(l.texts).sort(), [...keys].sort());
        for (const k of keys) assert.ok(typeof l.texts[k] === "string" && l.texts[k].trim() !== "", `${l.code}.${k}`);
    });

    test(`${l.code}: the same {names} as English`, () => {
        for (const k of keys) assert.deepEqual(names(l.texts[k]), names(en[k]), `${l.code}.${k}`);
    });

    test(`${l.code}: a count has both forms`, () => {
        for (const k of keys) if (k.endsWith("_one")) assert.ok(k.slice(0, -4) + "_other" in en);
        for (const k of keys) if (k.endsWith("_other")) assert.ok(k.slice(0, -6) + "_one" in en);
    });
}

test("textsOf: a language that is not there, or leaves a key empty, shows English", () => {
    assert.deepEqual(textsOf("xx"), en);
    assert.equal(textsOf("zh-CN").connecting, LOCALES.find(l => l.code === "zh-CN")!.texts.connecting);
});

test("fill: {names}; one not given stays", () => {
    assert.equal(fill("{a} and {b}", { a: 1, b: "x" }), "1 and x");
    assert.equal(fill("{a} and {b}", { a: 1 }), "1 and {b}");
});

test("plural forms", () => {
    for (const n of [0, 1, 2, 5, 11, 21, 22, 25, 100]) assert.equal(pluralForm("zh-CN", n), "other");
    assert.equal(pluralForm("en", 1), "one");
    for (const n of [0, 2, 5, 11, 21]) assert.equal(pluralForm("en", n), "other");
    assert.equal(plural(textsOf("en"), "en", "panelItems", 1, { n: 1 }), "1 item");
    assert.equal(plural(textsOf("en"), "en", "panelItems", 3, { n: 3 }), "3 items");
    assert.equal(plural(textsOf("zh-CN"), "zh-CN", "panelItems", 1, { n: 1 }), "1 项");
    // the languages the page may get: by the rules of Intl, where they are registered
    const have = (c: string) => LOCALES.some(l => l.code === c);
    for (const c of ["ja", "ko", "zh-TW"]) if (have(c)) for (const n of [0, 1, 2]) assert.equal(pluralForm(c, n), "other", c);
    for (const c of ["de", "es", "pt", "it"]) if (have(c)) { assert.equal(pluralForm(c, 1), "one", c); assert.equal(pluralForm(c, 2), "other", c); }
    if (have("fr")) { assert.equal(pluralForm("fr", 0), "one"); assert.equal(pluralForm("fr", 1), "one"); assert.equal(pluralForm("fr", 2), "other"); }
});

test("pick: the language the browser prefers", () => {
    const all = ["en", "zh-CN", "zh-TW", "ja", "ko", "de", "fr", "es", "pt", "it"];
    const cases: [string[], string][] = [
        [["en-US"], "en"], [["zh-CN"], "zh-CN"], [["zh"], "zh-CN"], [["zh-Hans-CN"], "zh-CN"], [["zh-SG"], "zh-CN"],
        [["zh-TW"], "zh-TW"], [["zh-HK"], "zh-TW"], [["zh-MO"], "zh-TW"], [["zh-Hant"], "zh-TW"], [["zh-Hant-CN"], "zh-TW"],
        [["ja-JP"], "ja"], [["ko-KR"], "ko"], [["de-AT"], "de"], [["fr-CA"], "fr"], [["es-MX"], "es"], [["pt-BR"], "pt"], [["pt-PT"], "pt"], [["it-IT"], "it"],
        [["ru-RU"], "en"], [["ru", "de"], "de"], [["ru", "en-GB", "de"], "en"], [[], "en"], [["xx-YY"], "en"], [["ZH_tw"], "zh-TW"],
    ];
    for (const [preferred, want] of cases) assert.equal(pick(preferred, all), want, preferred.join());
    // a page with one Chinese only: it reads better than English
    assert.equal(pick(["zh-TW"], ["en", "zh-CN"]), "zh-CN");
    assert.equal(pick(["zh-CN"], ["en", "zh-TW"]), "zh-TW");
    assert.equal(pick(["ja"], ["en", "zh-CN"]), "en");
    // the registry as it is
    assert.equal(pick(["en"]), "en");
    for (const l of LOCALES) assert.equal(pick([l.code]), l.code);
});

test("the selector, the registry and <html lang> agree", () => {
    const select = document.getElementById("lang") as HTMLSelectElement;
    assert.ok(select, "viewer.html has the selector #lang");
    const seen: string[] = [];
    const off = onChange(c => seen.push(c));
    for (const l of LOCALES) {
        choose(l.code);
        fillSelect(select);
        applyPage();
        assert.equal(language(), l.code);
        assert.equal(select.value, l.code);
        assert.equal(document.documentElement.lang, l.tag);
        assert.equal(htmlLang(l.code), l.tag);
        assert.equal(select.title, l.texts.language);
    }
    off();
    assert.deepEqual([...select.options].map(o => o.value), LOCALES.map(l => l.code));
    assert.deepEqual([...select.options].map(o => o.textContent), LOCALES.map(l => l.name));
    assert.deepEqual([...select.options].map(o => o.lang), LOCALES.map(l => l.tag));
    assert.ok(seen.length >= LOCALES.length - 1);
    choose("en");
    assert.equal(say("language"), "Language");
    assert.equal(texts().language, "Language");
    // a code that is not registered changes nothing
    choose("xx");
    assert.equal(language(), "en");
});

test("viewer.html: every key it names is a word", () => {
    for (const attribute of ["data-i18n", "data-i18n-title", "data-i18n-placeholder", "data-i18n-aria"])
        for (const e of document.querySelectorAll(`[${attribute}]`)) assert.ok(e.getAttribute(attribute)! in en, `${attribute}="${e.getAttribute(attribute)}"`);
    assert.ok(document.querySelectorAll("[data-i18n]").length > 20);
});

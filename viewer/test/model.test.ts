// Unit tests of the logic of the page that needs no page: the paths of the file panel, its listing, selection and names ( src/browse.ts,
// src/names.ts ). Run by `npm test`: ./run.mjs bundles this file and runs it with node:test.

import { test } from "node:test";
import assert from "node:assert/strict";
import * as m from "../src/browse";
import { EntryKind, type BrowseEntry } from "../src/messages";
import { cleanPath, numbered, plain, unique } from "../src/names";

const entry = (name: string, kind = EntryKind.FILE, extra: Partial<BrowseEntry> = {}): BrowseEntry =>
    ({ name, kind, size: 1, modified: 0, hidden: false, free: 0, total: 0, label: "", ...extra });

test("normalize: the paths of the machine", () => {
    assert.equal(m.normalize("c:\\Users\\x\\"), "C:/Users/x");
    assert.equal(m.normalize("C:"), "C:/");
    assert.equal(m.normalize("/a//b/"), "/a/b");
    assert.equal(m.normalize("/"), "/");
    assert.equal(m.normalize("a/b"), undefined);
    assert.equal(m.normalize("/a/../b"), undefined);
    assert.equal(m.normalize("//share/x"), undefined);
    assert.equal(m.normalize("C:/a?b"), undefined);
    assert.equal(m.normalize("/a\u0000b"), undefined);
    assert.equal(m.normalize("/" + "a/".repeat(65)), undefined);
});

test("join, parent, leaf, crumbs", () => {
    assert.equal(m.join("C:/", "x"), "C:/x");
    assert.equal(m.join("/a", "x"), "/a/x");
    assert.equal(m.join("/a", "x/y"), undefined);
    assert.equal(m.join("/a", ".."), undefined);
    assert.equal(m.parent("C:/a/b"), "C:/a");
    assert.equal(m.parent("C:/a"), "C:/");
    assert.equal(m.parent("C:/"), null);
    assert.equal(m.parent("/a"), "/");
    assert.equal(m.parent("/"), null);
    assert.equal(m.leaf("C:/a/b"), "b");
    assert.equal(m.leaf("C:/"), "C:/");
    assert.deepEqual(m.crumbs("C:/Users/x").map(c => c.path), ["C:/", "C:/Users", "C:/Users/x"]);
    assert.deepEqual(m.crumbs("/a/b").map(c => c.name), ["/", "a", "b"]);
});

test("pages: the next one is added, a repeated or late one is not, a name twice is kept once", () => {
    const have = [entry("a"), entry("b")];
    const known = new Set(["a", "b"]);
    assert.equal(m.addPage(have, known, [entry("c")], 1), false);
    assert.equal(m.addPage(have, known, [entry("b"), entry("c")], 2), true);
    assert.deepEqual(have.map(e => e.name), ["a", "b", "c"]);
    assert.equal(m.addPage(have, known, [entry("d")], 2), false);
    assert.equal(m.mergePage(have, [entry("d")], 3)?.length, 4);
    assert.equal(have.length, 3, "mergePage does not change what it is given");
    assert.equal(m.mergePage(have, [entry("d")], 0), undefined);
});

test("roots: the shortcuts first, the disks by kind", () => {
    const sorted = m.orderRoots([entry("D:/", EntryKind.REMOVABLE), entry("C:/", EntryKind.DRIVE), entry("~", EntryKind.HOME, { label: "/home/u" })]);
    assert.deepEqual(sorted.map(e => e.name), ["~", "C:/", "D:/"]);
    assert.equal(m.rootPath(sorted[0]!), "/home/u");
    assert.equal(m.rootPath(entry("c:", EntryKind.DRIVE)), "C:/");
});

test("selection: press, ranges, move, keep", () => {
    const keys = ["a", "b", "c", "d", "e"];
    let s = m.press(m.none(), keys, 1, false, false);
    assert.deepEqual([...s.keys], ["b"]);
    s = m.press(s, keys, 3, false, true);
    assert.deepEqual([...s.keys], ["b", "c", "d"]);
    s = m.press(s, keys, 0, true, false);
    assert.deepEqual([...s.keys].sort(), ["a", "b", "c", "d"]);
    s = m.press(s, keys, 0, true, false);
    assert.equal(s.keys.has("a"), false);
    s = m.move(m.none(), keys, 10, false);
    assert.equal(s.focus, 4);
    s = m.move(s, keys, -5, true);
    assert.deepEqual([...s.keys].sort(), ["a", "b", "c", "d", "e"]);
    assert.equal(m.selectAll([]).focus, -1);
    const kept = m.keep(m.selectAll(keys), ["b", "x"]);
    assert.deepEqual([...kept.keys], ["b"]);
    assert.equal(m.keep(m.none(), keys).focus, -1);
    assert.deepEqual(m.dragged(new Set(["b", "d"]), "b", keys), ["b", "d"]);
    assert.deepEqual(m.dragged(new Set(["b", "d"]), "e", keys), ["e"]);
});

test("words for numbers", () => {
    assert.equal(m.sizeText(999), "999 B");
    assert.equal(m.sizeText(1500), "1.5 KB");
    assert.equal(m.sizeText(25_000_000), "25 MB");
    assert.equal(m.sizeText(-1), "");
    assert.equal(m.dateText(0), "");
    const at = (y: number, mo: number, d: number, h = 0, mi = 0) => new Date(y, mo, d, h, mi).getTime();
    const now = at(2026, 11, 24, 15, 30);
    assert.equal(m.dateText(at(2026, 11, 24, 10, 8), "en-GB", now), "10:08");
    assert.equal(m.dateText(at(2026, 11, 23, 10, 8), "en-GB", now), "23 Dec");
    assert.equal(m.dateText(at(2026, 0, 5), "en-GB", now), "5 Jan");
    assert.equal(m.dateText(at(2025, 11, 24), "en-GB", now), "24/12/25");
    assert.equal(m.dateText(at(2025, 11, 24), "de-DE", now), "24.12.25");
    assert.equal(m.dateText(Number.NaN, "en-GB", now), "");
    assert.match(m.dateTitle(at(2025, 11, 24, 10, 8), "en-GB"), /24 Dec 2025.*10:08:00/);
    assert.equal(m.dateTitle(0), "");
    assert.equal(m.usedPart(entry("C:/", EntryKind.DRIVE, { free: 25, total: 100 })), 0.75);
    assert.equal(m.usedPart(entry("x")), -1);
});

test("the name of an item: the rules of the machine", () => {
    assert.equal(m.itemName("", false).error, "empty");
    assert.equal(m.itemName("..", false).error, "dots");
    assert.equal(m.itemName("a/b", false).error, "chars");
    assert.equal(m.itemName("a\u202eb", false).error, "chars");
    assert.equal(m.itemName("a:b", false).name, "a:b");
    assert.equal(m.itemName("a:b", true).error, "windows");
    assert.equal(m.itemName("a.", true).error, "ending");
    assert.equal(m.itemName("nul.txt", true).error, "reserved");
    assert.equal(m.itemName("x".repeat(256), false).error, "long");
    assert.equal(m.stemLength("a.tar.gz", false), 5);
    assert.equal(m.stemLength(".git", false), 4);
    assert.equal(m.stemLength("dir.d", true), 5);
    assert.equal(m.folderName(" new "), "new");
    assert.equal(m.folderName("a\\b"), undefined);
});

test("moves: into itself, into the same folder, the case of a disk of Windows", () => {
    assert.equal(m.within("C:/a", "C:/a/b/c"), true);
    assert.equal(m.within("C:/a", "C:/ab"), false);
    assert.equal(m.within("C:/A", "c:/a/b"), true);
    assert.equal(m.within("/A", "/a/b"), false);
    assert.deepEqual(m.moveTargets(["C:/a/x", "C:/b/y"], "C:/a", false), { paths: ["C:/b/y"], into: 0, same: 1 });
    assert.deepEqual(m.moveTargets(["C:/a"], "C:/a/sub", false), { paths: [], into: 1, same: 0 });
    assert.deepEqual(m.moveTargets(["C:/a/x"], "C:/a", true), { paths: ["C:/a/x"], into: 0, same: 0 });
    const got = m.pathsOf("C:/a", [entry("f"), entry("bad\uFFFD"), entry("C:/", EntryKind.DRIVE)]);
    assert.deepEqual(got, { paths: ["C:/a/f"], names: ["f"], skipped: 2 });
});

test("cleanPath: what the machine sends is cleaned before a file is written", () => {
    assert.deepEqual(cleanPath("a/b/c.txt"), ["a", "b", "c.txt"]);
    assert.deepEqual(cleanPath("a\\b:c/\u202ed.txt"), ["abc", "d.txt"]);
    assert.equal(cleanPath("a/../b"), undefined);
    assert.equal(cleanPath("./a"), undefined);
    assert.deepEqual(cleanPath("///"), ["file"]);
    assert.equal(cleanPath("a/".repeat(40) + "b"), undefined);
    assert.equal(cleanPath("x".repeat(500))![0]!.length, 240);
    // the marks that turn a name around or hide in it are not written: the left-to-right and right-to-left marks, the Arabic one, no width
    assert.deepEqual(cleanPath("a\u200Eb\u200Fc\u061Cd\u200Be\u2060f\uFEFFg.txt"), ["abcdefg.txt"]);
    assert.deepEqual(cleanPath("\u200E/\u200Fx"), ["x"], "a part with nothing left of it is dropped");
    assert.deepEqual(cleanPath("a\u200Db\u200Cc"), ["a\u200Db\u200Cc"], "the joiners of emoji and of scripts stay");
    assert.equal(numbered("a.txt", 2), "a (2).txt");
    assert.equal(numbered(".git", 2), ".git (2)");
});

test("unique: the first name that is free", async () => {
    const taken = new Set(["a.txt", "a (2).txt"]);
    assert.equal(await unique("a.txt", async n => taken.has(n)), "a (3).txt");
    assert.equal(await unique("b.txt", async n => taken.has(n)), "b.txt");
    assert.equal(await unique("a.txt", async () => true, 5), undefined);
});

test("plain: what is shown of a name of the machine", () => {
    assert.equal(plain("report\u202Egnp.exe"), "report\uFFFDgnp.exe");
    assert.equal(plain("a\u200Bb\u0007c"), "a\uFFFDb\uFFFDc");
    assert.equal(plain("plain name"), "plain name");
    assert.equal(plain("\u{1F468}\u200D\u{1F469}"), "\u{1F468}\u200D\u{1F469}", "the joiner of emoji and of scripts stays");
    assert.equal(plain(plain("a\u202Eb")), "a\uFFFDb");
});

test("moreAfter: a page that brought nothing new ends the listing, though the machine says more", () => {
    assert.equal(m.moreAfter(true, 0, 500), true);
    assert.equal(m.moreAfter(true, 500, 1000), true);
    assert.equal(m.moreAfter(true, 0, 0), false, "an empty first page");
    assert.equal(m.moreAfter(true, 500, 500), false, "a page of names that were there");
    assert.equal(m.moreAfter(false, 0, 500), false);
    const have: BrowseEntry[] = [{ name: "a" } as BrowseEntry], known = new Set(["a"]);
    assert.equal(m.addPage(have, known, [{ name: "a" } as BrowseEntry], 1), true);
    assert.equal(m.moreAfter(true, 1, have.length), false);
});

// Makes the generated parts of THIRD_PARTY_NOTICES.md and the file third-party/rust-crates-licenses.txt:
//   - the Rust crates that the program of a computer and the library of the app are built from, from `cargo metadata` of host/Cargo.lock;
//   - the npm packages that the page bundles, from viewer/package-lock.json.
// What stands between the lines <!-- name:begin --> and <!-- name:end --> of THIRD_PARTY_NOTICES.md is replaced; the rest of the file
// is written by hand.
//
// Run, from the root of the repository, after a change of Cargo.lock or package-lock.json:
//   cargo fetch --locked --manifest-path host/Cargo.toml   ( the sources of the crates of every system, for their license files )
//   npm ci --prefix viewer                                 ( the files of the packages, for their addresses )
//   node packaging/notices.mjs
// `--check` writes nothing and exits with 1 when a file is not what the lock files give: for a test of the repository.

import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const check = process.argv.includes("--check");
const notices = join(root, "THIRD_PARTY_NOTICES.md");
const texts = join(root, "third-party", "rust-crates-licenses.txt");

/** The packages the page bundles into viewer.js: the imports of viewer/src; the lock gives the packages they need. */
const BUNDLED = ["dockview", "roughjs", "jsqr"];

// ── the Rust crates ──
const meta = JSON.parse(execFileSync("cargo", ["metadata", "--locked", "--format-version", "1", "--manifest-path", join(root, "host", "Cargo.toml")], { maxBuffer: 1 << 28, encoding: "utf8" }));
const byId = new Map(meta.packages.map(p => [p.id, p]));
const nodes = new Map(meta.resolve.nodes.map(n => [n.id, n]));
// the crates of the normal dependencies of every system: what a build links. The crates of the build scripts and of the tests are not in it.
const reached = new Set();
const walk = id => {
    if (reached.has(id)) return;
    reached.add(id);
    for (const dep of nodes.get(id).deps) if (dep.dep_kinds.some(k => k.kind === null)) walk(dep.pkg);
};
walk(meta.resolve.root);
const crates = [...reached].map(id => byId.get(id)).filter(p => p.id !== meta.resolve.root).sort((a, b) => a.name.localeCompare(b.name) || a.version.localeCompare(b.version));
for (const p of crates) if (p.source !== "registry+https://github.com/rust-lang/crates.io-index") throw new Error(`${p.name} ${p.version} is not from crates.io: ${p.source}`);

const spdx = p => (p.license ?? (p.license_file ? `see ${p.license_file}` : "UNKNOWN")).replace(/\s+/g, " ").replace(/\//g, " OR ").trim();
const url = p => (p.repository || p.homepage || `https://crates.io/crates/${p.name}`).replace(/\.git$/, "");

const groups = new Map();
for (const p of crates) {
    const key = spdx(p);
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(p);
}
// the groups that matter first: the most crates; the same expression is one group
const order = [...groups.entries()].sort((a, b) => b[1].length - a[1].length || a[0].localeCompare(b[0]));

// the texts of the licenses, as the crates carry them: the same text once, with the crates that share it
const wanted = /^(licen[cs]e|copying|notice|unlicense|patents)([-_. ].*)?$/i;
const textsOf = dir => {
    const found = [];
    for (const entry of readdirSync(dir, { withFileTypes: true })) {
        if (entry.isFile() && wanted.test(entry.name)) found.push(join(dir, entry.name));
        else if (entry.isDirectory() && /^(licen[cs]es?|upstream)$/i.test(entry.name)) for (const inner of readdirSync(join(dir, entry.name), { withFileTypes: true })) if (inner.isFile() && wanted.test(inner.name)) found.push(join(dir, entry.name, inner.name));
    }
    return found.sort();
};
const bodies = new Map(); // the text -> { crates, files }
const noText = [];
for (const p of crates) {
    const dir = dirname(p.manifest_path);
    let files = existsSync(dir) ? textsOf(dir) : [];
    if (files.length === 0 && p.license_file && existsSync(join(dir, p.license_file))) files = [join(dir, p.license_file)];
    if (files.length === 0) { noText.push(p); continue; }
    for (const file of files) {
        const text = readFileSync(file, "utf8").replace(/\r\n/g, "\n").replace(/[ \t]+$/gm, "").trim() + "\n";
        const key = createHash("sha256").update(text).digest("hex");
        if (!bodies.has(key)) bodies.set(key, { text, crates: [] });
        const entry = bodies.get(key);
        const label = `${p.name} ${p.version}`;
        if (!entry.crates.includes(label)) entry.crates.push(label);
    }
}
let rust = `${crates.length} crates, in the groups of their license. A crate with \`OR\` lets the user choose a license. The choice here is a permissive one (MIT, Apache-2.0, BSD, Zlib, ISC, Unlicense).\n`;
for (const [license, list] of order) {
    rust += `\n### ${license} (${list.length})\n\n| Crate | Version | Upstream |\n|:--|:--|:--|\n`;
    for (const p of list) rust += `| ${p.name} | ${p.version} | ${url(p)} |\n`;
}

let licenses = `The license files of the Rust crates that AdHoc RemoteDesk is built from, as the crates carry them. A text that many crates share is written once,\nwith the crates under it. The crates and their licenses are listed in THIRD_PARTY_NOTICES.md. Made by packaging/notices.mjs.\n`;
for (const { text, crates: names } of [...bodies.values()].sort((a, b) => b.crates.length - a.crates.length || a.text.localeCompare(b.text))) {
    licenses += `\n${"=".repeat(78)}\nUsed by: ${names.join(", ")}\n${"=".repeat(78)}\n\n${text}`;
}
if (noText.length !== 0) {
    licenses += `\n${"=".repeat(78)}\nCrates that carry no license file; they are under the license in their manifest (see THIRD_PARTY_NOTICES.md):\n${"=".repeat(78)}\n\n${noText.map(p => `${p.name} ${p.version}: ${spdx(p)}`).join("\n")}\n`;
}

if (noText.length !== 0) {
    rust += `\n### Crates that carry no license file (${noText.length})\n\nThe package of each of these has no license file. Each is under the license of its manifest, which is named in the group above; the text and the copyright notice are in its upstream repository.\n\n| Crate | Version | License | Upstream |\n|:--|:--|:--|:--|\n`;
    for (const p of noText) rust += `| ${p.name} | ${p.version} | ${spdx(p)} | ${url(p)} |\n`;
}

// ── the npm packages ──
const lock = JSON.parse(readFileSync(join(root, "viewer", "package-lock.json"), "utf8"));
const lockPackages = lock.packages;
const npmReached = new Set();
const npmWalk = (name, from) => {
    // the package of the nearest node_modules, as npm resolves it
    let base = from;
    for (;;) {
        const key = `${base}node_modules/${name}`;
        if (lockPackages[key]) { if (!npmReached.has(key)) { npmReached.add(key); const entry = lockPackages[key]; for (const dep of Object.keys(entry.dependencies ?? {})) npmWalk(dep, `${key}/`); } return; }
        if (base === "") throw new Error(`${name} is not in the lock`);
        base = base.replace(/node_modules\/(@[^/]+\/)?[^/]+\/$/, "");
    }
};
for (const name of BUNDLED) npmWalk(name, "");
let npm = "| Package | Version | License | Upstream |\n|:--|:--|:--|:--|\n";
for (const key of [...npmReached].sort()) {
    const entry = lockPackages[key], name = key.replace(/^.*node_modules\//, "");
    const folder = join(root, "viewer", key);
    let upstream = `https://www.npmjs.com/package/${name}`;
    if (existsSync(join(folder, "package.json"))) {
        const manifest = JSON.parse(readFileSync(join(folder, "package.json"), "utf8"));
        const repository = typeof manifest.repository === "string" ? manifest.repository : manifest.repository?.url;
        const home = (repository ?? manifest.homepage ?? "").replace(/^git\+/, "").replace(/\.git$/, "").replace(/^git:\/\//, "https://");
        if (/^https?:\/\//.test(home)) upstream = home;
    }
    npm += `| ${name} | ${entry.version} | ${entry.license ?? "UNKNOWN"} | ${upstream} |\n`;
}

// ── the files ──
const replace = (doc, name, body) => {
    const begin = `<!-- ${name}:begin -->`, end = `<!-- ${name}:end -->`;
    const a = doc.indexOf(begin), b = doc.indexOf(end);
    if (a < 0 || b < a) throw new Error(`THIRD_PARTY_NOTICES.md has no ${begin} ... ${end}`);
    return doc.slice(0, a + begin.length) + "\n\n" + body.trimEnd() + "\n\n" + doc.slice(b);
};
let doc = readFileSync(notices, "utf8");
doc = replace(doc, "rust-crates", rust);
doc = replace(doc, "npm-packages", npm);

let dirty = false;
const put = (file, content) => {
    const was = existsSync(file) ? readFileSync(file, "utf8") : null;
    if (was === content) return;
    dirty = true;
    if (check) { console.error(`${file} is not what the lock files give: run node packaging/notices.mjs`); return; }
    mkdirSync(dirname(file), { recursive: true });
    writeFileSync(file, content);
    console.log(`written: ${file}`);
};
put(notices, doc);
put(texts, licenses);
console.log(`${crates.length} crates in ${groups.size} groups, ${bodies.size} distinct license texts, ${noText.length} crates without a license file, ${npmReached.size} npm packages`);
if (noText.length !== 0) console.log("without a license file: " + noText.map(p => `${p.name} ${p.version}`).join(", "));
process.exit(check && dirty ? 1 : 0);

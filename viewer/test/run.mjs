// `npm test`: bundles the tests with esbuild, as the page is - the sources are TypeScript with enums - and runs them with node:test.
// The page of the tests of the words ( test/i18n.test.ts ) is viewer.html in jsdom: `document` is given before the bundle runs.
import * as esbuild from "esbuild";
import { readFileSync } from "node:fs";
import { JSDOM } from "jsdom";

globalThis.document = new JSDOM(readFileSync("viewer.html", "utf8")).window.document;

for (const entry of ["test/model.test.ts", "test/queue.test.ts", "test/robust.test.ts", "test/files.test.ts", "test/i18n.test.ts", "test/lossy.test.ts"]) {
    const bundle = await esbuild.build({
        entryPoints: [entry], bundle: true, write: false, format: "esm", platform: "node", target: "node20", logLevel: "warning",
    });
    await import("data:text/javascript;base64," + Buffer.from(bundle.outputFiles[0].text).toString("base64"));
}

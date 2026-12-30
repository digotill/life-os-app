import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { HOLDS, wordsOf } from "../src/lib/shell/holds.ts";

const files = fs.readdirSync("src", { recursive: true }).map((f) => path.join("src", String(f))).filter((f) => /\.(css|svelte)$/.test(f));
const styles = files.map((f) => [f, f.endsWith(".css") ? fs.readFileSync(f, "utf8") : [...fs.readFileSync(f, "utf8").matchAll(/<style[^>]*>([^]*?)<\/style>/g)].map((m) => m[1]).join("\n")]);

test("no rule asks with :has() of a part that holds the whole page what stands in it, to style something else", () => {
  // `.shell:has(.hero) .subs` makes each part that comes or goes style hundreds of others again. `main:has(.hall) { … }`, about itself, is cheap.
  const bad = [];
  for (const [f, css] of styles) for (const [, rule] of css.replace(/\/\*[^]*?\*\//g, "").matchAll(/([^{};]+)\{/g)) {
    if (!rule.includes(":has(") || rule.trim().startsWith("@")) continue;
    let flat = rule; // what stands in brackets goes, so that only the steps of the rule are left
    while (/\([^()]*\)/.test(flat.replace(/:global\(/g, ""))) { const next = flat.replace(/:has\([^()]*\)/g, "§").replace(/:(?!global)[\w-]+\([^()]*\)/g, ""); if (next === flat) break; flat = next; }
    flat = flat.replace(/:global\(|\)/g, "");
    for (const one of flat.split(",")) if (/(^|[\s>+~])(html|body|main|:root|\.(shell|room|stage|main|page|duo))[^\s>+~]*§[^\s>+~]*[\s>+~]+\S/.test(` ${one.trim()}`)) bad.push(`${f}: ${rule.trim()}`);
  }
  assert.deepEqual(bad, []);
});
test("each word that a style asks for is told", () => {
  const asked = new Set(styles.flatMap(([, css]) => [...css.matchAll(/data-holds~="([^"]+)"/g)].map((m) => m[1])));
  assert.ok(asked.size > 5);
  for (const w of asked) assert.ok(HOLDS[w], w);
});
test("the words of what stands there", () => {
  const part = (...yes) => ({ matches: (s) => yes.includes(s) });
  assert.equal(wordsOf([]), "");
  assert.equal(wordsOf([part(".hall"), part(".duo")]), "hall duo");
});

// The Health book page went. Its file stays on the disk in _health, and nothing in the app may open it: not Claude, not Search, not a
// page. This test reads the code for every place that could, and for every place that asks Claude, so a new one has to be looked at.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const files = (dir, kind) => fs.readdirSync(new URL(`../${dir}`, import.meta.url), { recursive: true }).map((f) => f.replaceAll("\\", "/")).filter((f) => kind.test(f)).map((f) => [f, fs.readFileSync(new URL(`../${dir}/${f}`, import.meta.url), "utf8")]);
const code = ([f, text]) => [f, text.split(/#\[cfg\(test\)\]\s*mod /)[0]]; // without the tests in the file
const rust = files("src-tauri/src", /\.rs$/).map(code), ui = files("src", /\.(ts|svelte)$/);
const where = (list, what) => list.filter(([, text]) => what.test(text)).map(([f]) => f).sort();

test("only known places ask Claude", () => {
  const outside = rust.filter(([f]) => !f.startsWith("claude/"));
  // the tutor, the clean-up of spoken words, For you, Jarvis and his two buttons, the two questions of Shopping, Make (the words typed there and the tool), and the news (no tools, public text)
  assert.deepEqual(where(outside, /\bAsk::new\(/), ["capture.rs", "code.rs", "dictation/mod.rs", "foryou.rs", "jarvis.rs", "jarvis_more.rs", "make/write.rs", "shopping/advice.rs", "updates/editor.rs"]);
  assert.deepEqual(where(outside, /api\.anthropic\.com/), ["code.rs"], "only to see if there is internet");
  assert.deepEqual(where(rust, /Command::new\([^)]*claude|"claude\.(exe|cmd)"\)/i), [], "the program is not used any more");
});

test("Shopping sends words from its own list, one word on money, and a picture only when it was pasted", () => {
  const all = rust.find(([f]) => f === "shopping/advice.rs")[1], live = all.slice(0, all.indexOf("#[cfg(test)]"));
  const goes = live.slice(live.indexOf("// ---- What leaves the laptop ----"), live.indexOf("// ---- Will I regret it? ----"));
  assert.ok(goes.length > 500 && live.includes("sends(SWITCH)"));
  // The link gives the name of its shop and nothing else; the file of a photo and the amount that is left have no way out.
  assert.deepEqual([...goes.matchAll(/\w+\([^()]*\blink\b/g)].map((m) => m[0]), ["host(&t.link"]);
  assert.doesNotMatch(goes, /photo|\bleft\(|money::|\bread\(/);
  assert.equal(live.match(/Ask::new\(/g).length, 2);
  assert.doesNotMatch(live, /\.tools\(|web_search|write_atomic|std::fs/);
  assert.deepEqual([...live.matchAll(/dir\.join\("([^"]+)"\)/g)].map((m) => m[1]).sort(), ["closet.md", "money"]);
});

test("nothing in the app knows the file of the old Health book", () => {
  assert.deepEqual(where(rust, /_health|health\.md|health_book|healthbook/), []);
  assert.deepEqual(where(ui, /_health|health\.md|health_book|Health book/), []);
});

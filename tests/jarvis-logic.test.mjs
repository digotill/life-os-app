import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { catchUp, comings, fileName, GONE, headOf, lines, neat, numbered, siteOf, take, waiting, wordsOf } from "../src/lib/mind/jarvis-logic.ts";

test("an answer becomes lines, never HTML", () => {
  const l = lines("## Gifts\n\n- **Mum**: a scarf\n- see [Gift ideas](notes/Gift%20ideas.md)\n---\n<img src=x>");
  assert.deepEqual(l.map((x) => [x.head, x.dot]), [[true, false], [false, true], [false, true], [false, false]]);
  assert.equal(l[1].parts[0].k, "b");
  assert.deepEqual(l[2].parts, [{ k: "t", s: "see Gift ideas" }]);
  assert.deepEqual(l[3].parts, [{ k: "t", s: "<img src=x>" }]);
});

test("a link to the web stays one, a bare address too, and any other kind is its words", () => {
  const of = (t) => lines(t)[0].parts;
  assert.deepEqual(of("See [Tate **Modern**](https://www.tate.org.uk/visit), open."), [{ k: "t", s: "See " }, { k: "a", s: "Tate Modern", url: "https://www.tate.org.uk/visit" }, { k: "t", s: ", open." }]);
  assert.deepEqual(of("(https://a.example/b)."), [{ k: "t", s: "(" }, { k: "a", s: "https://a.example/b", url: "https://a.example/b" }, { k: "t", s: ")." }]);
  assert.equal(of("https://en.wikipedia.org/wiki/Tea_(drink).")[0].url, "https://en.wikipedia.org/wiki/Tea_(drink)");
  assert.deepEqual(of("**[A](http://a.example)**"), [{ k: "b", kids: [{ k: "a", s: "A", url: "http://a.example" }] }]);
  for (const no of ["javascript:alert(1)", "file:///C:/x", "notes/My plan.md"]) assert.ok(of(`[here](${no})`).every((p) => p.k === "t"), no);
  assert.deepEqual(of("`https://a.example`"), [{ k: "c", s: "https://a.example" }]);
  assert.deepEqual(of("See [Tate](https://www.ta"), [{ k: "t", s: "See Tate" }], "one that is still being written");
  assert.equal(siteOf("https://www.tate.org.uk/visit"), "tate.org.uk");
});

test("a block of code stays as it was written", () => {
  const code = "# a remark\n\ndef f(x):\n    return x  # **no** bold\n- 1";
  const l = lines(`Here:\n\n\`\`\`python\n${code}\n\`\`\`\nDone.`);
  assert.deepEqual(l.map((x) => x.code), [undefined, code, undefined]);
  assert.equal(lines("```js\nlet a;\n\n  b")[0].code, "let a;\n\n  b", "one that is still being written");
  assert.equal(lines("- so:\n  ```\n  a\n    b\n  ```")[1].code, "a\n  b", "in a list");
  assert.equal(lines("~~~\n```\n~~~")[0].code, "```");
  assert.deepEqual([numbered(l).count, numbered(l).lines.map((x) => x.first)], [3, [0, 1, 2]]);
});

test("the page knows the words for a chat that is gone", () => {
  assert.ok(fs.readFileSync(new URL("../src-tauri/src/jarvis.rs", import.meta.url), "utf8").includes(`const GONE: &str = "${GONE}";`));
});

test("a word keeps its number while more is written", () => {
  const of = (a) => { const seen = [], walk = (b) => (b.words.forEach((w) => w.n >= 0 && seen.push([w.n, w.s])), b.kids.forEach(walk)), all = numbered(lines(a)); all.lines.forEach((l) => l.bits.forEach(walk)); return [seen, all.count, all.lines.map((l) => l.first)]; };
  assert.deepEqual(of("Your **Gift ideas** say:\n- `a b` tea"), [[[0, "Your"], [1, "Gift"], [2, "ideas"], [3, "say:"], [4, "a b"], [5, "tea"]], 6, [0, 4]]);
  assert.deepEqual(of("Your **Gift ide")[0].map((w) => w[0]), [0, 1, 2]);
  assert.deepEqual(of(""), [[], 0, []]);
});

test("a card that asked says what was done", () => assert.deepEqual(["asks", "done", "undone"].map((s) => headOf("Change Soup?", s)), ["Change Soup?", "Changed Soup", "Change Soup"]));
test("a card shows words, not marks", () => assert.equal(neat("## Other\n- [ ] oat milk\n- [x] tea\n- 1 onion [Produce]"), "Other\noat milk\ntea\n1 onion"));

test("a file by its name", () => assert.equal(fileName("notes/Gift ideas.md"), "Gift ideas"));

test("an event on its way when the answer ended does not open it again", () => {
  const t = (a, done) => ({ a, done });
  const chat = { id: "1", turns: [t("old", true), t("half", false)] };
  take(chat, { id: "1", n: 1, turn: t("more", false) });
  assert.equal(chat.turns[1].a, "more");
  take(chat, { id: "1", n: 1, turn: t("stopped", true) });
  take(chat, { id: "1", n: 1, turn: t("late", false) });
  assert.equal(chat.turns[1].a, "stopped");
  take(chat, { id: "1", n: 5, turn: t("far", false) });
  assert.equal(chat.turns.length, 2);
});

test("an event that came before its chat is not lost, and an older one changes nothing", () => {
  const t = (a, done) => ({ a, done });
  const chat = { id: "1", turns: [t("one", true), t("", false)] };
  catchUp(chat, { id: "1", n: 0, turn: t("older", true) });
  catchUp(chat, { id: "2", n: 1, turn: t("another chat", true) });
  assert.deepEqual(chat.turns, [t("one", true), t("", false)]);
  catchUp(chat, { id: "1", n: 1, turn: t("not signed in", true) });
  assert.equal(chat.turns[1].a, "not signed in");
  catchUp(chat, { id: "1", n: 1, turn: t("again", true) });
  assert.equal(chat.turns[1].a, "not signed in", "what is done stays");
});

test("a slow answer says for how long, and what helps", () => {
  assert.equal(waiting("Thinks", 3, 3, true), "Thinks");
  assert.equal(waiting("Thinks", 14, 2, true), "Thinks, 14 s");
  assert.equal(waiting("", 14, 0, true), "Writes");
  assert.match(waiting("Thinks", 60, 50, true), /50 s: wait, or press Stop/);
  assert.match(waiting("Thinks", 3, 3, false), /No internet/);
});

test("the words of an answer come in one after the other, also when they come fast", () => {
  const all = [];
  for (let k = 0; k < 40; k++) all.push(...comings(k * 90, all.at(-1), 9)); // 100 words a second
  assert.ok(all.every((t, i) => !i || t >= all[i - 1]));
  assert.ok(all.at(-1) <= 39 * 90 + 330.001);
  assert.deepEqual(comings(500, 100, 2), [524, 548]);
  assert.deepEqual(comings(500, 100, 0), []);
});

test("a copied answer is its words, without the marks around them", () => {
  assert.equal(wordsOf("## Plan\n**Milk** and `x`\n\n- see [the site](https://a.org/b)\n- https://a.org\n```\na  b\n\n**c**\n```"), "Plan\nMilk and x\n- see the site (https://a.org/b)\n- https://a.org\na  b\n\n**c**");
  assert.equal(wordsOf(""), "");
});

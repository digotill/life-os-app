// Typed text and a file that changed elsewhere: put together, with no letter of either lost.
import test from "node:test";
import assert from "node:assert/strict";
import { merge3, merge1, caretAfter } from "../src/lib/mind/merge.ts";

const both = (b, m, t) => merge3(b, m, t);

test("only one side changed: that side", () => {
  assert.deepEqual(both("a\nb", "a\nb c", "a\nb"), { text: "a\nb c", both: false });
  assert.deepEqual(both("a\nb", "a\nb", "a\nb\nnew"), { text: "a\nb\nnew", both: false });
  assert.deepEqual(both("a", "b", "b"), { text: "b", both: false });
});

test("changes at different places both go in", () => {
  assert.deepEqual(both("Mum: scarf\nDad: book", "Mum: scarf\nDad: book on sailing", "Mum: scarf, tea\nDad: book"), { text: "Mum: scarf, tea\nDad: book on sailing", both: false });
  // Jarvis adds a line while the last line is being typed.
  assert.deepEqual(both("I went out", "I went out for a walk", "I went out\nCalled Sam"), { text: "I went out for a walk\nCalled Sam", both: false });
  // One long line, changed at its start and at its end.
  assert.deepEqual(both("A slow day with tea", "A slow day with tea and cake", "A very slow day with tea"), { text: "A very slow day with tea and cake", both: false });
});

test("new lines at the same place stand one after the other, the typed ones last", () => {
  assert.deepEqual(both("a", "a\nmine", "a\ntheirs"), { text: "a\ntheirs\nmine", both: false });
});

test("a space or an empty line just typed stays behind the last typed word", () => {
  assert.equal(both("abc", "abc ", "0\nabc").text, "0\nabc ");
  assert.equal(both("abc", "abc ", "abc\nJarvis").text, "abc \nJarvis");
  assert.equal(both("abc", "abc\n", "abc\nJarvis").text, "abc\n\nJarvis");
  assert.equal(caretAfter("abc\n", "abc\n\nJarvis", 4), 4);
  assert.equal(both("book", "book ", "book about trains").text, "book  about trains");
  assert.equal(both("", "\n", "Jarvis").text, "Jarvis\n");
});

test("the same words changed twice: both versions stay", () => {
  assert.deepEqual(both("Dad: book", "Dad: book on sailing", "Dad: book about trains"), { text: "Dad: book about trains\nDad: book on sailing", both: true });
  assert.deepEqual(both("", "Hello world", "Good morning"), { text: "Good morning\nHello world", both: true });
  // One side deleted what the other changed: the change stays.
  assert.equal(both("a\nold line\nz", "a\nz", "a\nold line, longer\nz").text, "a\nold line, longer\nz");
  // What is already in the longer one is not doubled.
  assert.deepEqual(both("", "Hello world, today", "Hello world"), { text: "Hello world, today", both: false });
});

test("a word that is only a part of another word is not held by it", () => {
  assert.deepEqual(both("", "Buy a teapot", "Buy a tea"), { text: "Buy a tea\nBuy a teapot", both: true });
  assert.equal(both("Colour: tbc", "Colour: coat", "Colour: oat").both, true);
  assert.equal(merge1("", "teapot", "tea"), "tea, teapot");
  assert.equal(merge1("", "Zoë’s book", "Zo"), "Zo, Zoë’s book");
  assert.equal(merge1("tea", "", "teapot"), "teapot");
});

test("no word of either side is ever lost", () => {
  let seed = 7;
  const r = (n) => (seed = (seed * 1103515245 + 12345) % 2147483648) % n;
  for (let round = 0; round < 3000; round++) {
    const base = Array.from({ length: r(7) }, (_, i) => Array.from({ length: r(4) }, (_, k) => `b${i}${k}`).join(" "));
    let n = 0;
    const change = (who) => {
      const v = [...base];
      for (let k = 0; k <= r(3); k++) {
        const at = r(v.length + 1), what = `${who}${round}x${n++}`;
        if (r(3) === 0 || !v.length || at === v.length) v.splice(at, 0, what);
        else v[at] = r(2) ? `${v[at]} ${what}` : `${what} ${v[at]}`;
      }
      return v.join("\n");
    };
    const mine = change("m"), theirs = change("t"), got = merge3(base.join("\n"), mine, theirs).text;
    for (const w of (mine + "\n" + theirs).split(/\s+/).filter((x) => /^[mt]\d/.test(x))) assert.ok(got.split(/\s+/).includes(w), `${w} lost\n${JSON.stringify({ base, mine, theirs, got })}`);
  }
});

test("a very long note is put together at once", () => {
  const base = Array.from({ length: 20000 }, (_, i) => `line ${i}`).join("\n");
  const at = performance.now();
  const got = merge3(base, base.replace("line 5\n", "line five\n"), `${base}\nend`).text;
  assert.ok(got.includes("line five\n") && got.endsWith("\nend"));
  const other = merge3(base, base.replaceAll("line", "mine"), base.replaceAll("line", "yours")).text; // every line on both sides
  assert.ok(other.includes("mine 19999") && other.includes("yours 19999"));
  assert.ok(performance.now() - at < 1500, `${performance.now() - at} ms`);
});

test("a short field keeps the side that changed, or both", () => {
  assert.equal(merge1("a", "a", "b"), "b");
  assert.equal(merge1("a", "b", "a"), "b");
  assert.equal(merge1("", "tea", "cake"), "cake, tea");
  assert.equal(merge1("", "tea time", "tea"), "tea time");
});

test("the cursor stays by the word it was at", () => {
  assert.equal(caretAfter("ab", "ab\nnew", 2), 2);
  assert.equal(caretAfter("ab", "new\nab", 2), 6);
  assert.equal(caretAfter("one\ntwo\nsix", "0\none\ntwo\nfive\nsix", 7), 9);
  assert.equal(caretAfter("abc", "", 3), 0);
});

test("an empty line filled here and the line under it changed elsewhere never run into one word", () => {
  const m = merge3("Monday\n\nbuy bread", "Monday\ntea\nbuy bread", "Monday\nmilk today");
  assert.equal(m.both, true);
  for (const w of ["tea", "milk", "today"]) assert.ok(m.text.split(/\s+/).includes(w), m.text);
});

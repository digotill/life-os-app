import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const { fixWord, fixAt, fixTyped, offer, wordAt } = await import("../src/lib/typing/autocorrect.ts");

/** What a text becomes when it is typed one letter at a time, the way watch.ts asks. */
const typed = (s, own) => {
  let t = "", at = 0;
  for (const c of s) {
    t = t.slice(0, at) + c + t.slice(at); at++;
    const hit = fixTyped(t, at, own);
    if (hit) { t = t.slice(0, hit.from) + hit.fix + t.slice(hit.from + hit.word.length); at += hit.fix.length - hit.word.length; }
  }
  return t;
};
const stays = (...all) => { for (const s of all) assert.equal(typed(s), s); };

test("fixes the common slips and keeps the capital", () => {
  for (const [slip, to] of [["i", "I"], ["dont", "don't"], ["Dont", "Don't"], ["im", "I'm"], ["youtube", "YouTube"], ["Youtube", "YouTube"], ["teh", "the"]]) assert.equal(fixWord(slip), to, slip);
});

test("every short form he named, at each sign that ends a word", () => {
  const forms = { dont: "don't", doesnt: "doesn't", didnt: "didn't", cant: "can't", wont: "won't", isnt: "isn't", im: "I'm", ive: "I've", youre: "you're", theyre: "they're", thats: "that's", whats: "what's" };
  for (const [slip, to] of Object.entries(forms)) {
    for (const end of [" ", ".", ",", "?", "!", ";", ":", ")", "\n", "…"]) assert.equal(typed(`so ${slip}${end}`), `so ${to}${end}`);
    assert.equal(typed(`${slip[0].toUpperCase()}${slip.slice(1)} `), `${to[0].toUpperCase()}${to.slice(1)} `);
  }
});

test("a lone i, but not the one that begins a short form, a link or a line of a list", () => {
  assert.equal(typed("so i, and i? i\ni "), "so I, and I? I\nI ");
  assert.equal(typed("me and i. then"), "me and I. then");
  stays("i.e. this", "see i.imgur.com now", "i. first\nii. second", "i) first", "x_i = 2", "-i flag", "i/o is slow");
  assert.equal(typed("i'm in"), "I'm in");
});

test("id, ill and lets change only where the words beside them make it clear", () => {
  for (const [s, to] of [
    ["id like to go", "I'd like to go"], ["Id love that", "I'd love that"], ["but id rather not", "but I'd rather not"], ["yes, id say so", "yes, I'd say so"],
    ["ill go now", "I'll go now"], ["and ill call you", "and I'll call you"], ["if it rains, ill stay.", "if it rains, I'll stay."], ["what ill do is", "what I'll do is"],
    ["lets go", "let's go"], ["Lets see.", "Let's see."], ["ok, lets start", "ok, let's start"], ["done. lets eat", "done. let's eat"], ["- lets try", "- let's try"],
  ]) assert.equal(typed(s + " "), to + " ");
  stays("my id is new ", "the id like that ", "no id like this ", "id 5 ", "name and id like this ", "he was ill so we left ", "she is ill go figure ", "I feel ill, be quick ", "ill health ",
    "he lets go of it ", "it lets see through ", "he waits, lets go ", "this lets you do more ", "ID like this ", "ILL go ", "LETS go ");
});

test("never changes a word that is right as typed, or Portuguese, or odd casing", () => {
  for (const w of ["its", "well", "were", "ill", "id", "lets", "wed", "hell", "shell", "may", "march", "I", "I'm", "YouTube", "DONT", "youTube", "Demo", "Ines",
    "de", "que", "um", "com", "para", "por", "se", "os", "as", "em", "e", "eu", "ja", "nao", "sim", "mas", "como", "tem", "ela", "ele", "bem", "vou", "ser", "natal", "casa",
    "isso", "esta", "ali", "la", "ai", "ha", "vai", "ir", "ido", "ontem", "hoje", "amanha", "tudo", "nada", "sem", "sou", "dia", "mes", "ano", "fui", "ter", "tia", "avo", "abril", "junho", "ingles"]) assert.equal(fixWord(w), null, w);
});

test("his own pairs win", () => {
  assert.equal(fixWord("bc", new Map([["bc", "because"]])), "because");
  assert.equal(typed("bc id ", new Map([["bc", "because"], ["id", "identity"]])), "because identity ");
});

test("finds the word that just ended, and leaves code and links alone", () => {
  const at = (s) => fixAt(s, s.length);
  assert.deepEqual(at("so i"), { from: 3, word: "i", fix: "I" });
  assert.deepEqual(at('he said "dont.'), { from: 9, word: "dont", fix: "don't" });
  assert.equal(at("`dont"), null);
  assert.equal(at("```\nif i"), null);
  assert.deepEqual(at("`x` and i"), { from: 8, word: "i", fix: "I" });
  for (const s of ["youtube.com", "see www.youtube", "me@youtube", "c:/youtube", "#youtube", "[youtube", "i2", "dont "]) assert.equal(at(s), null, s);
  stays("see youtube.com, ", "https://github.com/i/dont ", "mail im@youtube.com ", "C:\\im\\dont ", "/im/dont ", "github:im ", "dont_care ");
  assert.equal(typed("i like youtube. it is"), "I like YouTube. it is");
});

test("one stray ` does not turn it off for the rest of the text", () => {
  assert.equal(typed("a ` here\ni dont "), "a ` here\nI don't ");
  assert.equal(typed("```\ni dont \n```\ni dont "), "```\ni dont \n```\nI don't ");
});

test("the menu knows the word under the pointer, and what it can become", () => {
  const s = "so dont, go to a.b/dont";
  for (const at of [3, 5, 7]) assert.deepEqual(wordAt(s, at), { from: 3, word: "dont" }); // its first letter, inside, its end
  assert.deepEqual(wordAt(s, 3, 7), { from: 3, word: "dont" });
  assert.deepEqual(wordAt(s, 2, 7), { from: 3, word: "dont" }); // picked with its space
  for (const [a, b] of [[8, 8], [0, 7], [21, 21], [16, 16]]) assert.equal(wordAt(s, a, b)?.word === "dont", false, `${a}-${b}`);
  assert.equal(wordAt("", 0), null);
  assert.equal(wordAt("a  b", 2), null);
  assert.deepEqual([offer("ill"), offer("Lets"), offer("dont"), offer("go"), offer("DONT")], ["I'll", "Let's", "don't", null, null]);
});

test("one stray Backspace never turns a correction off, only Ctrl+Z does", () => {
  const watch = readFileSync(new URL("../src/lib/typing/watch.ts", import.meta.url), "utf8");
  assert.doesNotMatch(watch, /"Backspace"/);
  assert.match(watch, /historyUndo/);
});

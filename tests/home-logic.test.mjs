// Run: npm test.
process.env.TZ = "Europe/London";

import { test } from "node:test";
import assert from "node:assert/strict";
import { nextDue, isDue, doneThisWeek, nextText, nextSays, byDue, rackTabs, fitIn, keysOf, dust, dustWord, shopOf, isLink, wearKind } from "../src/lib/home/home-logic.ts";

const t = "2026-12-19";

test("a job is due on last plus its days", () => {
  assert.equal(nextDue({ last: "2026-12-18", days: 2 }), "2026-12-20");
  assert.equal(isDue({ last: "2026-12-18", days: 2 }, t), false);
  assert.equal(isDue({ last: "2026-12-17", days: 2 }, t), true, "due today counts");
  assert.equal(isDue({ last: "2026-12-01", days: 14 }, t), true);
  assert.equal(isDue({ last: null, days: 7 }, t), true, "never done is due");
  assert.equal(nextDue({ last: "2026-12-30", days: 7 }), "2027-01-06");
  assert.equal(nextDue({ last: "2026-03-27", days: 2 }), "2026-03-29", "over the clock change");
});

test("due text and order", () => {
  assert.equal(nextText({ last: "2026-12-18", days: 2 }, t), "next 20 Dec");
  assert.equal(nextText({ last: "2026-12-30", days: 7 }, t), "next 6 Jan"); // the year only when the day alone could mean this one
  assert.equal(nextText({ last: "2026-12-18", days: 365 }, t), "next 18 Dec 2027");
  assert.equal(nextText({ last: null, days: 7 }, t), "due now");
  const jobs = [{ last: "2026-12-17", days: 3 }, { last: null, days: 1 }, { last: "2026-12-01", days: 2 }];
  assert.deepEqual(jobs.sort(byDue).map((j) => j.last), [null, "2026-12-01", "2026-12-17"]);
});

test("done this week counts Monday to today", () => {
  const jobs = [{ last: "2026-12-14", days: 7 }, { last: "2026-12-13", days: 7 }, { last: "2026-12-19", days: 7 }, { last: null, days: 7 }, { last: "2026-12-20", days: 7 }];
  assert.equal(doneThisWeek(jobs, t), 2);
});

test("rack tabs keep the five and add other categories", () => {
  assert.deepEqual(rackTabs([]), ["Tops", "Bottoms", "Outerwear", "Shoes", "Accessories"]);
  assert.deepEqual(rackTabs([{ category: "Tops" }, { category: "Dresses" }, { category: "" }, { category: "Dresses" }]), ["Tops", "Bottoms", "Outerwear", "Shoes", "Accessories", "Dresses", "Other"]);
});

test("a large photo gets smaller and keeps its shape", () => {
  assert.deepEqual(fitIn(4000, 3000, 1600), { w: 1600, h: 1200 });
  assert.deepEqual(fitIn(3000, 4000, 1600), { w: 1200, h: 1600 });
  assert.deepEqual(fitIn(800, 600, 1600), { w: 800, h: 600 }, "a small one keeps its size");
  assert.deepEqual(fitIn(20000, 3, 1600), { w: 1600, h: 1 }, "never no pixels at all");
});

test("a card keeps its key when a line above it goes, and two equal lines have two", () => {
  const a = { line: 4, raw: "- Hat" }, b = { line: 5, raw: "- Hat" }, c = { line: 6, raw: "- Coat" };
  const k = keysOf([a, b, c]);
  assert.equal(new Set(k.values()).size, 3);
  const later = { line: 5, raw: "- Coat" };
  assert.equal(keysOf([{ line: 4, raw: "- Hat" }, later]).get(later), k.get(c));
});

test("a room goes from fresh to dusty, and has no late", () => {
  const word = (...jobs) => dustWord(dust(jobs.map(([last, days]) => ({ last, days })), t));
  assert.deepEqual([word(["2026-12-19", 7]), word(["2026-12-16", 7]), word(["2026-12-12", 7], ["2026-12-19", 7]), word(["2026-12-12", 7]), word([null, 7])], ["fresh", "fine", "a bit dusty", "dusty", "dusty"]);
  assert.equal(dust([{ last: "2025-01-01", days: 7 }], t), dust([{ last: "2026-12-12", days: 7 }], t), "long over the time is the same as due");
  assert.equal(dust([{ last: "2026-12-30", days: 7 }], t), 0, "a day ahead of the clock");
  assert.equal(dust([], t), 0);
});

test("a link is told from a name, and names its shop", () => {
  assert.deepEqual(["https://www.shop.com/a dress", "https://shop.com/dress?x=1", "www.shop.co.uk", "shop.com/dress", "Dr. Martens", "Linen dress", "T.shirt", "http://"].map(isLink), [false, true, true, true, false, false, false, false]);
  assert.deepEqual([shopOf("https://www.shop.com/x"), shopOf("shop")], ["shop.com", ""]);
});

test("a piece without a picture gets the paper cover of its kind", () => {
  assert.deepEqual([["Linen dress", ""], ["Wool coat", "Tops"], ["Air Max", "Shoes"], ["Dark jeans", ""], ["Leather tote", ""], ["Cream knit", "Tops"], ["Silk scarf", "Accessories"], ["Shirt dress", ""]].map((x) => wearKind(...x)),
    ["dress", "coat", "shoe", "bottom", "bag", "knit", "any", "dress"]);
});

test("the next job keeps the letters of a day and of a name in capitals", () => {
  assert.deepEqual([nextSays("Wipe benches", "Tomorrow"), nextSays("BBQ grill", "Tue 29 Dec"), nextSays("Água", "Today")], ["Next is wipe benches, tomorrow", "Next is BBQ grill, Tue 29 Dec", "Next is água, today"]);
});

// Run: npm test.
process.env.TZ = "Europe/London";

import { test } from "node:test";
import assert from "node:assert/strict";
import { nextDue, isDue, nextText, signOf, byDue, fitIn, shopOf, isLink, wearKind } from "../src/lib/home/home-logic.ts";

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

test("a large photo gets smaller and keeps its shape", () => {
  assert.deepEqual(fitIn(4000, 3000, 1600), { w: 1600, h: 1200 });
  assert.deepEqual(fitIn(3000, 4000, 1600), { w: 1200, h: 1600 });
  assert.deepEqual(fitIn(800, 600, 1600), { w: 800, h: 600 }, "a small one keeps its size");
  assert.deepEqual(fitIn(20000, 3, 1600), { w: 1600, h: 1 }, "never no pixels at all");
});

test("a link is told from a name, and names its shop", () => {
  assert.deepEqual(["https://www.shop.com/a dress", "https://shop.com/dress?x=1", "www.shop.co.uk", "shop.com/dress", "Dr. Martens", "Linen dress", "T.shirt", "http://"].map(isLink), [false, true, true, true, false, false, false, false]);
  assert.deepEqual([shopOf("https://www.shop.com/x"), shopOf("shop")], ["shop.com", ""]);
});

test("a piece without a picture gets the paper cover of its kind", () => {
  assert.deepEqual(["Linen dress", "Wool coat", "Running shoes", "Dark jeans", "Leather tote", "Cream knit", "Silk scarf", "Shirt dress"].map(wearKind),
    ["dress", "coat", "shoe", "bottom", "bag", "knit", "any", "dress"]);
});

test("a thing gathers dust slowly, and the words stay kind", () => {
  const of = (last, days) => { const s = signOf({ last, days }, t); return [s.state, +s.part.toFixed(2), s.says]; };
  assert.deepEqual(of("2026-12-19", 7), ["fresh", 0, "next 26 Dec"]);
  assert.deepEqual(of("2026-12-13", 7), ["soon", 0.86, "next 20 Dec"]);
  assert.deepEqual(of("2026-12-18", 2), ["fresh", 0.5, "next 20 Dec"], "a thing of two days is never soon");
  assert.deepEqual(of("2026-12-12", 7), ["due", 1, "time for it again"]);
  assert.deepEqual([of("2026-12-08", 7)[2], of("2026-11-01", 7)[2], of(null, 7)[2]], ["a little dusty", "quite dusty", "not done yet"]);
  assert.deepEqual(of("2026-12-25", 7), ["fresh", 0, "next 1 Jan"], "a day that is still to come");
});

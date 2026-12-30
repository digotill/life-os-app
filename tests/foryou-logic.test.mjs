import { test } from "node:test";
import assert from "node:assert/strict";
import { small, steamId, planAs, linkWord, same, ended, kindWord, planKey, planKeys } from "../src/lib/media/foryou-logic.ts";

const p = (date, why = "") => ({ title: "T", kind: "game", why, date, link: "" });

test("the small line says when a title comes out, also over New Year, else why it is here", () => {
  assert.equal(small(p("2027-01-02", "Sad story"), "2026-12-29"), "2 January");
  assert.equal(small(p("2027-01-01"), "2026-12-31"), "Out tomorrow");
  assert.equal(small(p("2026-12-31", "x"), "2026-12-31"), "Out today");
  assert.equal(small(p("2027-09-10"), "2026-12-31"), "September 2027");
  assert.equal(small(p("2026-12-18", "Very positive"), "2026-12-22"), "Very positive");
  assert.equal(small(p("2017-02-24"), "2026-12-22"), "Out since 2017");
  assert.equal(small(p(null), "2026-12-22"), "");
});

test("a title goes to the right plan list, and its button names its link", () => {
  assert.deepEqual(planAs("series"), { file: "watch", tag: "show" });
  assert.deepEqual(planAs("anime"), { file: "watch", tag: "anime" });
  assert.deepEqual(planAs("comic"), { file: "reading", tag: "comic" });
  assert.deepEqual(planAs("game"), { file: "games", tag: "" });
  assert.deepEqual(["game", "movie", "manga"].map((kind) => linkWord({ ...p(null), kind })), ["Steam", "Trailer", "Look it up"]);
  assert.equal(steamId("https://store.steampowered.com/app/367520/"), "367520");
  assert.equal(steamId("https://store.steampowered.com/search/?term=x"), "");
});

test("the same titles are nothing new", () => {
  const l = (...t) => [{ title: "A", picks: t.map((title) => ({ title })) }];
  assert.ok(same(l("a", "b"), l("a", "b")) && !same(l("a"), l("b")) && !same(l("a"), undefined));
});

test("the end of a run says how many are new on this page, or what went wrong", () => {
  const s = (problem, n) => ({ busy: false, step: "", problem, new: n });
  assert.equal(ended(s("", [0, 4, 1]), "watch"), "Done. 4 new.");
  assert.equal(ended(s("", [0, 4, 1]), "games"), "Done. Nothing new this time.");
  assert.equal(ended(s("You are offline.", [1, 1, 1]), "games"), "You are offline.");
  assert.equal(ended(s("", null), "games"), "");
});

test("a kind has one name, whatever its file calls it", () => {
  assert.deepEqual(["movie", "show", "series", "anime", ""].map(kindWord), ["Film", "Series", "Series", "Anime", ""]);
});

test("a film and a series of one name are planned each for itself", () => {
  const plan = [{ title: "Dune", tag: "show" }].flatMap((e) => planKeys(e, "watch"));
  assert.deepEqual(["movie", "series", "anime"].map((k) => plan.includes(planKey("Dune", k))), [false, true, true]);
  assert.ok(["movie", "series"].every((k) => planKeys({ title: "Dune", tag: "" }, "watch").includes(planKey("dune", k))));
  assert.deepEqual(planKeys({ title: "Hades", tag: "PC" }, "games"), [planKey("Hades", "game")]);
});

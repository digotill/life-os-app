// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { awayAfter, NONE, unused, use } from "../src/lib/overview/unused-logic.ts";
import { AREAS } from "../src/lib/nav.ts";

const TABS = AREAS.flatMap((a) => a.subs.map((s) => s.href)), day = (i) => `d${i}`;
const month = (opens, n = 31) => { let u = NONE; for (let i = 0; i < n; i++) { u = use(u, day(i), TABS); for (const o of opens) u = use(u, day(i), TABS, o); } return u; };

test("nothing is unused before 30 days of use, and a holiday counts for nothing", () => {
  assert.deepEqual(unused(AREAS, [], month([], 30)), []);
  assert.equal(use(use(NONE, "2026-01-01", TABS), "2026-03-01", TABS).n, 2);
});
test("a name whose tabs were never opened goes whole, else its tabs one by one", () => {
  const u = month(TABS.filter((t) => !["/travel", "/games", "/games/discover", "/calendar/year"].includes(t)));
  assert.deepEqual(unused(AREAS, [], u), [{ what: "games", label: "Games" }, { what: "/travel", label: "Travel" }], "a view of the Calendar is no page of its own");
  assert.deepEqual(unused(AREAS, ["/travel"], u).map((x) => x.what), ["games"], "what is out already is not asked");
  assert.deepEqual(unused(AREAS, [], { ...u, asked: ["games", "/travel"] }), [], "asked once");
});
test("Overview and Settings always stay", () => assert.ok(!unused(AREAS, [], month([])).some((x) => ["/", "overview", "settings"].includes(x.what))));
test("a page that is new later starts its own month", () => {
  const u = month([]), old = { ...u, at: Object.fromEntries(Object.entries(u.at).filter(([k]) => k !== "/travel")) };
  assert.ok(!unused(AREAS, [], use(old, "later", TABS)).some((x) => x.what === "/travel" || x.what === "life"));
});
test("a name that is put away takes its tabs", () => assert.deepEqual(awayAfter(AREAS, ["/travel"], ["games", "/travel"]), ["/travel", "/games", "/games/discover"]));

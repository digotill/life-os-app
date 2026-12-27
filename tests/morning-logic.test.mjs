import test from "node:test";
import assert from "node:assert/strict";
import { mayOpen, takenOn, onThisDay, ticketFor } from "../src/lib/overview/morning-logic.ts";

const base = { now: new Date(2026, 11, 22, 8, 0), seen: "2026-12-21", path: "/", search: "", on: true, first: false };

test("the morning page opens once a day, in the morning, on a plain Overview", () => {
  assert.equal(mayOpen(base), true);
  assert.equal(mayOpen({ ...base, seen: null }), true);
  assert.equal(mayOpen({ ...base, seen: "2026-12-22" }), false);
  assert.equal(mayOpen({ ...base, now: new Date(2026, 11, 22, 3, 59) }), false);
  assert.equal(mayOpen({ ...base, now: new Date(2026, 11, 22, 4, 0) }), true);
  assert.equal(mayOpen({ ...base, now: new Date(2026, 11, 22, 12, 0) }), false);
  for (const no of [{ path: "/settings/start" }, { path: "/travel" }, { search: "?new=1" }, { on: false }, { first: true }]) assert.equal(mayOpen({ ...base, ...no }), false);
});

test("a photo from this day in another year, never a copy time or a private one", () => {
  const p = (name, game, path = `x/${name}.jpg`, mtime = 0) => ({ name, game, path, mtime });
  assert.equal(takenOn(p("IMG_20241222_101010", "2024-12")), "2024-12-22");
  assert.equal(takenOn(p("IMG_1", "2019-05", undefined, new Date(2025, 0, 1).getTime())), null);
  assert.equal(takenOn(p("IMG_1", "2025-01", undefined, new Date(2025, 0, 9, 14).getTime())), "2025-01-09", "the file time is in milliseconds, as library.rs gives it");
  const list = [p("IMG_20231222_1", "2023-12"), p("2024-12-22 beach", "2024-12"), p("IMG_20261222", "2026-12"), p("IMG_20251222", "2025-12", "x/_private/a.jpg"), p("IMG_20251222", "2025-12", "x/a.mp4")];
  assert.equal(onThisDay(list, "2026-12-22").year, "2024");
  assert.equal(onThisDay(list, "2026-12-21"), null);
});

test("the ticket takes the marked event, else the next trip, and counts over New Year", () => {
  const trips = [{ name: "Away now", from: "2026-12-28", to: "2027-01-03" }, { name: "Kyoto", from: "2027-01-02", to: "2027-01-09" }, { name: "No date", from: "", to: "" }];
  assert.deepEqual(ticketFor(trips, null, "2026-12-26"), { kind: "Trip", name: "Away now", from: "2026-12-28", to: "2027-01-03", days: 2 });
  assert.equal(ticketFor(trips, null, "2026-12-30").name, "Away now", "a running trip keeps the ticket");
  assert.equal(ticketFor(trips, null, "2027-01-03").name, "Away now", "until its last day");
  assert.deepEqual(ticketFor(trips.slice(1), null, "2026-12-30"), { kind: "Trip", name: "Kyoto", from: "2027-01-02", to: "2027-01-09", days: 3 });
  assert.equal(ticketFor(trips, null, "2026-12-28").days, 0);
  const marked = { id: "a", title: "Gig", date: "2027-03-01", place: "" };
  assert.equal(ticketFor(trips, marked, "2026-12-30").name, "Gig");
  assert.equal(ticketFor(trips, { ...marked, date: "2026-12-29" }, "2027-01-04").name, "Kyoto");
  assert.equal(ticketFor([], null, "2026-12-30"), null);
});

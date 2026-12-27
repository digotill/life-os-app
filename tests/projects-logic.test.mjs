// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import {
  num, money, spent, left, days, status, kindOf, withKind, areaOf, dueOf, nextDate, groupsOf, coloursOf, colourName, freshColour, keyed, soon, above, COLOURS, listsOf, badgeOf, nextUp, upNext, dueSays, rowOf, MAIN,
} from "../src/lib/projects/logic.ts";

let line = 0;
const it = (text, date = null, done = false) => ({ line: ++line, raw: `- [${done ? "x" : " "}] ${text}`, text, done, date });
const e = (title, items = [], fields = {}, folder = "projects") => ({ file: `${folder}/${title}.md`, title, fields, items });

test("numbers and money", () => {
  assert.equal(num("£3,350"), 3350);
  assert.equal(num("618"), 618);
  assert.equal(num(""), null);
  assert.equal(num("lots"), null);
  assert.equal(money(3350), "£3,350");
  assert.equal(money(12.5), "£12.50");
  assert.equal(spent(e("A", [], { budget: "£3,350", spent: "618" })), "£618 of £3,350 spent");
  assert.equal(spent(e("A", [], { budget: "100" })), "£0 of £100 spent");
  for (const fields of [{}, { spent: "20" }, { budget: "" }, { budget: "0" }, { budget: "soon" }]) assert.equal(spent(e("A", [], fields)), "", "no budget, no money line");
});

test("days left", () => {
  assert.equal(days("2026-12-19", "2027-01-02"), 14);
  assert.equal(days("2026-03-28", "2026-03-30"), 2);
  assert.equal(left("2027-01-02", "2026-12-19"), "14 days to go");
  assert.equal(left("2026-12-19", "2026-12-19"), "due today");
  assert.equal(left("2026-12-18", "2026-12-19"), "1 day late");
});

test("a kind is read from old lines and written the same way", () => {
  assert.deepEqual(kindOf("Exam: Final"), { kind: "Exam", name: "Final" });
  assert.deepEqual(kindOf("due:Essay: part two"), { kind: "Deadline", name: "Essay: part two" });
  assert.deepEqual(kindOf("DEADLINE : Q1 plan"), { kind: "Deadline", name: "Q1 plan" });
  for (const plain of ["Exam", "Exam:", "Due: ", "Example: a", "Call mum"]) assert.deepEqual(kindOf(plain), { kind: "", name: plain.trim() });
  assert.equal(withKind("Deadline", " Q1 plan "), "Due: Q1 plan");
  assert.equal(withKind("Exam", "Due: Final"), "Exam: Final", "the kind that is picked wins");
  assert.equal(withKind("", "exam: Final"), "Exam: Final", "a typed kind counts");
  assert.equal(withKind("", "Read chapter 5"), "Read chapter 5");
  for (const t of ["Exam: Final", "Due: Essay"]) assert.equal(withKind(kindOf(t).kind, kindOf(t).name), t);
});

test("projects and old Work files are one list", () => {
  const party = e("Leo's party", [it("Book hall", "2026-12-20", true), it("Send invites", "2026-12-26"), it("Cake")], { area: "Event", status: "doing", due: "2027-01-02" });
  const ux = e("UX", [it("Exam: Final", "2026-12-22")], { type: "Course", due: "ask about it" }, "work");
  const both = e("Leo's party", [], { type: "Work" }, "work");
  const g = groupsOf([party], [ux, both]);
  assert.deepEqual(g.map((x) => [x.id, x.area, x.done, x.next]), [
    ["Leo's party", "Event", 1, "2026-12-26"], ["work/Leo's party.md", "Work", 0, ""], ["UX", "Course", 0, "2026-12-22"],
  ]);
  assert.equal(new Set(g.map((x) => x.id)).size, 3);
  assert.equal(dueOf(ux), "", "a line that is no date is not a date");
  assert.equal(areaOf(e("A", [], { area: "Home", type: "Work" })), "Home");
  // A done project waits for nothing.
  assert.equal(nextDate(e("A", [it("x", "2026-12-22")], { status: "Done" })), "");
  assert.equal(status(e("D")), "Planning");
  // The id stays when the file leaves the old folder, so a fold and a colour stay too.
  const moved = groupsOf([party, { ...ux, file: "projects/UX.md" }], [both]).find((x) => x.title === "UX");
  assert.deepEqual([moved.id, moved.colour], ["UX", g[2].colour]);
});

test("every group has a colour of its own", () => {
  const list = Array.from({ length: 8 }, (_, i) => ({ id: `Group ${i}`, e: e(`Group ${i}`) }));
  const c = coloursOf(list);
  assert.equal(new Set(c.values()).size, 8);
  assert.deepEqual(coloursOf([...list].reverse()).get("Group 3"), c.get("Group 3"), "the order of the files does not matter");
  const picked = coloursOf([{ id: "New", e: e("New", [], { colour: "teal" }) }, ...list]);
  assert.equal(colourName(picked.get("New")), "Teal");
  for (const { id } of list) assert.equal(picked.get(id), c.get(id), "a group with a colour of its own changes no other");
  assert.equal(coloursOf([{ id: "a", e: e("a", [], { colour: "plaid" }) }]).size, 1);
  assert.equal(freshColour(COLOURS.slice(0, 7).map(([colour]) => ({ colour }))), COLOURS[7][1]);
  assert.equal([...coloursOf(Array.from({ length: 25 }, (_, i) => ({ id: `${i}`, e: e(`${i}`) }))).values()].every((x) => COLOURS.some(([h]) => h === x)), true);
});

test("a task keeps its key when lines move or it is ticked", () => {
  const a = [it("call"), it("mail"), it("call")];
  const keys = keyed("P", a).map((x) => x.key);
  assert.equal(new Set(keys).size, 3);
  const later = [{ ...a[0], line: 90, done: true, raw: "- [x] call" }, { ...a[1], line: 91 }, { ...a[2], line: 92 }];
  assert.deepEqual(keyed("P", later).map((x) => x.key), keys);
});

test("in one day the clock says the order, and what is on hold asks for nothing", () => {
  const today = "2026-12-24", l = listsOf([it("Zoo"), it("Bank 9:30", today), it("Cinema 18:00", today), it("Any time", today)], [], [e("Attic", [it("Paint", today), it("Rug")], { status: "On hold", due: today })], []);
  assert.deepEqual(soon(l, today).map((x) => x.name), ["Bank 9:30", "Cinema 18:00", "Any time"]);
  assert.deepEqual(upNext(l, today).map((x) => x.name), ["Bank", "Cinema", "Any time", "Zoo"]);
});

test("due in the next 7 days, over all groups", () => {
  const today = "2026-12-19";
  const g = groupsOf(
    [e("Party", [it("Invites", "2026-12-26"), it("Cake", "2026-12-27"), it("Hall", "2026-12-20", true), it("Someday")], { due: "2026-12-24" }), e("Shut", [it("x", "2026-12-20")], { status: "Done", due: "2026-12-20" })],
    [e("UX", [it("Module 4 quiz", "2026-12-22"), it("Exam: Final", "2026-12-22"), it("Due: Essay", "2026-12-17")], {}, "work")],
  );
  assert.deepEqual(soon(g, today).map((x) => [x.name, x.kind, x.from, x.n]), [
    ["Essay", "Deadline", "UX", -2], ["Final", "Exam", "UX", 3], ["Module 4 quiz", "", "UX", 3], ["Party", "", "Party", 5], ["Invites", "", "Party", 7],
  ]);
  assert.equal(soon(g, today).find((x) => x.name === "Final").key, "UX|Exam: Final|1");
  assert.deepEqual(soon([], today), []);
});

const goal = (title, steps, by = null) => ({ file: `goals/${title}.md`, title, area: "", by, steps });

test("the page has the main list first, then the projects, then the goals", () => {
  const all = listsOf([it("Call mum")], [goal("Done", [it("a", null, true)], "2026-12-20"), goal("No date", [it("b")]), goal("Run", [it("c")], "2027-02-06")], [e("Hall", [it("paint")])], [e("UX", [], {}, "work")]);
  assert.deepEqual(all.map((g) => [g.is, g.id, g.closed]), [["main", MAIN, false], ["project", "Hall", false], ["project", "UX", false], ["goal", "goals/Run.md", false], ["goal", "goals/No date.md", false], ["goal", "goals/Done.md", true]]);
  assert.equal(all[3].due, "2027-02-06");
  const two = [goal("Run", [it("c", null, true)], "2027-02-06"), goal("Sea", [it("d")], "2027-05-01")], ids = (...a) => listsOf([], two, [], [], ...a).slice(1).map((g) => g.title);
  assert.deepEqual([ids(), ids("goals/Run.md")], [["Sea", "Run"], ["Run", "Sea"]], "a goal that is reached now keeps its place");
  // By last use: what was used last has the lowest number, a goal that is done still stands last.
  const at = (...order) => (id) => order.indexOf(id), used = (place, aim) => listsOf([], [goal("Done", [it("a", null, true)]), goal("Run", [it("c")], "2027-02-06"), goal("Sea", [it("d")], "2027-05-01")], [e("Hall"), e("Attic"), e("Zoo")], [], "", place, aim).slice(1).map((g) => g.title);
  assert.deepEqual(used(at("Zoo", "Hall", "Attic"), at("goals/Done.md", "goals/Sea.md", "goals/Run.md")), ["Zoo", "Hall", "Attic", "Sea", "Run", "Done"]);
  assert.deepEqual(used(at("Zoo", "Hall", "Attic")), ["Zoo", "Hall", "Attic", "Run", "Sea", "Done"], "the goals by their date");
});

test("a goal shows the badge of what is done", () => {
  const badge = (done, of, by) => badgeOf(listsOf([], [goal("G", Array.from({ length: of }, (_, i) => it(`${i}`, null, i < done)), by)], [], [])[1], "2026-12-23");
  assert.deepEqual([badge(0, 4), badge(1, 4), badge(2, 4), badge(4, 4), badge(4, 4, "2027-01-01"), badge(4, 4, "2026-12-01"), badge(0, 0)], ["", "first-step", "half-way", "goal-done", "early", "goal-done", ""]);
});

test("the next task is the one due first, else the first of the main list, a goal, a project", () => {
  const today = "2026-12-23", next = (...a) => nextUp(listsOf(...a), today)?.key;
  assert.equal(next([it("later", "2027-03-01")], [goal("G", [it("late", "2026-12-20")])], [], []), "goals/G.md|late|1");
  assert.equal(next([it("done", null, true), it("open")], [goal("G", [it("step")])], [], []), `${MAIN}|open|1`);
  assert.equal(next([], [goal("G", [it("step")])], [e("P", [it("task")])], []), "goals/G.md|step|1");
  assert.equal(next([], [], [e("P", [it("task")])], []), "P|task|1");
  assert.equal(next([], [], [], []), undefined);
  // The whole order, as Focus shows it: by date over all lists, then the main list, goals and projects. A time stands not in the name.
  const all = upNext(listsOf([it("main"), it("Call mum 18:00", "2026-12-24"), it("ticked", null, true)], [goal("G", [it("step")])], [e("P", [it("task"), it("late", "2026-12-20")])], []), today);
  assert.deepEqual(all.map((x) => [x.name, x.from, x.date]), [["late", "P", "2026-12-20"], ["Call mum", "Main list", "2026-12-24"], ["main", "Main list", ""], ["step", "G", ""], ["task", "P", ""]]);
});

test("a row says its day and its time, not in its words", () => {
  const today = "2026-12-23"; // Wednesday
  assert.deepEqual(["2026-12-20", "2026-12-23", "2026-12-24", "2026-12-27", "2027-01-04"].map((d) => dueSays(d, today)), ["3 days late", "Today", "Tomorrow", "Sunday", "Mon, 4 Jan 2027"]);
  assert.deepEqual(rowOf(it("Call mum 18:00", "2026-12-25")), { kind: "", name: "Call mum", time: "18:00" });
  for (const t of ["15:00-15:45", "15:00 - 15:45", "15:00 – 15:45"]) assert.deepEqual(rowOf(it(`Write the essay ${t}`, "2026-12-25")), { kind: "", name: "Write the essay", time: "15:00-15:45" }, t);
  assert.deepEqual(rowOf(it("Exam: Final 9:30", "2026-12-25")), { kind: "Exam", name: "Final", time: "09:30" });
  assert.deepEqual(rowOf(it("Call mum 18:00")), { kind: "", name: "Call mum 18:00", time: "" }, "without a day the time says nothing");
});

test("where a moved task lands", () => {
  const rows = [it("a"), it("b")].map((x) => ({ it: x }));
  assert.deepEqual(above(rows, 1), [rows[1].it.line, rows[1].it.raw]);
  assert.equal(above(rows, 2), null);
  assert.equal(above([], 0), null);
});

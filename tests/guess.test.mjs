// The one field: what bare words mean, and when it only finds. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { done, guess, row } from "../src/lib/shell/guess.ts";

const now = new Date(2026, 11, 21, 10, 0); // a Monday
const known = { habits: [], ticked: [], todos: [{ text: "Call mum", done: false, date: null }], lists: [], albums: [{ name: "Tech", role: "" }], food: [{ text: "Rice", done: false }, { text: "dog biscuits", done: true }] };
const first = (q, k = known) => { const g = guess(q, k, now), r = g.list[0] && row(g.list[0], now); return [g.sure, g.list[0]?.kind, r?.name, r?.does]; };

test("food goes to the groceries, whole words alone", () => {
  assert.deepEqual(first("milk"), [true, "grocery", "Milk", "Add to groceries"]);
  assert.deepEqual(first("milk, eggs and brown bread"), [true, "grocery", "Milk, eggs, brown bread", "Add to groceries"]);
  for (const q of ["2 pints of oat milk", "some eggs", "olive oil", "tomatoes", "Dog biscuits"]) assert.deepEqual(first(q).slice(0, 2), [true, "grocery"], q);
  for (const q of ["mil", "price", "team", "chicken curry recipe", "milk bill", "fish tank", "my bread"]) assert.equal(first(q)[0], false, q);
  assert.deepEqual(first("rice"), [true, "open", "\u201crice\u201d is on the groceries already", "Open"]);
  assert.deepEqual(guess("rice and milk", known, now).list[0].items, ["milk"]);
});

test("a time makes an event, a thing to do stays a to-do", () => {
  assert.deepEqual(first("lunch with Sam Friday 13:00"), [true, "event", "Lunch with Sam, Fri 25 Dec 13:00 to 14:00".replace("Fri 25", row(guess("x Friday 13:00", known, now).list[0], now).name.includes("Fri, 25") ? "Fri, 25" : "Fri 25"), "Add to calendar"]);
  const e = guess("gym tomorrow 18:00-19:30", known, now).list[0];
  assert.deepEqual([e.title, new Date(e.start).getHours(), new Date(e.end).getMinutes(), new Date(e.start).getDate()], ["gym", 18, 30, 22]);
  assert.equal(new Date(guess("tea at 9am", known, now).list[0].start).getDate(), 22, "past today, so tomorrow");
  assert.equal(new Date(guess("tea at 9am today", known, now).list[0].start).getDate(), 21);
  assert.deepEqual(guess("lunch 13:00", known, now).list.map((a) => a.kind), ["event", "todo", "ask"]);
  assert.deepEqual(guess("call mum friday 18:00", known, now).list.slice(0, 2).map((a) => a.kind), ["todo", "event"]);
  assert.equal(first("yoga every monday 19:00")[0], false, "a repeat is not made as one event");
  assert.equal(first("dentist friday")[0], false, "a day alone is not enough");
  assert.equal(first("13:00")[0], false);
});

test("a thing to do goes to the list, once", () => {
  assert.deepEqual(first("pay the rent"), [true, "todo", "Pay the rent", "Add to your to-dos"]);
  assert.equal(guess("remember to water the plants", known, now).list[0].text, "water the plants");
  assert.deepEqual(first("call mum").slice(0, 2), [true, "open"]);
  for (const q of ["call", "book", "booking", "textures", "find a present", "change palette"]) assert.equal(first(q)[0], false, q);
});

test("a sum is spending, unless it is a wish or a day to come", () => {
  assert.deepEqual(first("coffee \u00a33.40"), [true, "money", "Coffee, \u00a33.40", "Add to spending"]);
  assert.deepEqual(first("coffee 3.40").slice(0, 2), [true, "money"]);
  const m = (q) => { const a = guess(q, known, now).list[0]; return [a.kind, a.amount, a.what, a.date]; };
  assert.deepEqual(m("spent \u00a31,200.50 on a laptop"), ["money", -1200.5, "a laptop", "2026-12-21"]);
  assert.deepEqual(m("taxi \u00a312 yesterday"), ["money", -12, "taxi", "2026-12-20"]);
  assert.deepEqual(m("got \u00a350 from grandma"), ["money", 50, "grandma", "2026-12-21"]);
  assert.deepEqual(m("paid 5 cash"), ["money", -5, "Cash", "2026-12-21"]);
  assert.deepEqual(m("coffee 3 in cash"), ["money", -3, "coffee", "2026-12-21"]);
  for (const q of ["rent \u00a3650 friday", "flights under \u00a350", "\u00a33.40", "version 3.4", "windows 11"]) assert.notEqual(first(q)[1], "money", q);
});

test("only a real question goes to Jarvis", () => {
  for (const q of ["how much did I spend this week?", "when is mum's birthday", "boiler service?", "move the run to Tuesday", "jarvis tell me a joke"]) assert.deepEqual(first(q).slice(0, 2), [true, "ask"], q);
  assert.equal(guess("jarvis, what is due", known, now).list[0].words, "what is due");
  for (const q of ["what", "how to", "island", "do it"]) assert.notEqual(guess(q, known, now).sure, true, q);
});

test("not sure: to-do, then a note, then Jarvis, and nothing is picked", () => {
  assert.deepEqual([guess("boiler", known, now).sure, guess("boiler", known, now).list.map((a) => a.kind)], [false, ["todo", "note", "ask"]]);
  assert.deepEqual(guess("headphones", known, now).list.map((a) => a.kind), ["todo", "shop", "note", "ask"]);
  assert.deepEqual(first("note: the green lamp"), [true, "note", "The green lamp", "Write a note"]);
  for (const q of ["", "a", "12", "..."]) assert.deepEqual(guess(q, known, now).list, [], q);
  assert.deepEqual(guess("milk", null, now).needs, true, "the list says whether it is there already");
});

test("a page that is off gets nothing", () => {
  const off = (h) => h === "/wellbeing/meals";
  assert.deepEqual([guess("milk", known, now, off).sure, guess("milk", known, now, off).list[0].kind], [false, "todo"]);
  assert.equal(done(guess("milk", known, now).list[0], now).title, "Milk is on the list");
});

test("the calendar by name: its hour is a clock time, however it is written", () => {
  const at = (q) => { const g = guess(q, known, now), a = g.list[0], s = new Date(a.start); return [g.sure, a.kind, a.title, s.getDate(), s.getHours(), s.getMinutes()]; };
  assert.deepEqual(at("add this into my calendar. Coffee 340"), [true, "event", "Coffee", 21, 15, 40]);
  assert.deepEqual(at("add coffee 3:40 to my calendar"), [true, "event", "coffee", 21, 15, 40]);
  assert.deepEqual(at("Put gym at 6 tomorrow in my diary"), [true, "event", "gym", 22, 18, 0]);
  assert.deepEqual(at("add to my calendar: dentist friday at 9"), [true, "event", "dentist", 25, 9, 0]);
  assert.deepEqual(at("add lunch with Sam 1315 to the calendar please"), [true, "event", "lunch with Sam", 21, 13, 15]);
  const whole = guess("add Mum's birthday friday to my calendar", known, now).list[0];
  assert.deepEqual([whole.kind, whole.allDay, whole.start, whole.end], ["event", true, "2026-12-25", "2026-12-26"]);
  assert.equal(row(whole, now).name.includes(":"), false);
  assert.equal(guess("add coffee to my calendar", known, now).list[0].kind, "ask", "no day and no hour: Jarvis asks");
  assert.equal(guess("coffee 3.40", known, now).list[0].kind, "money", "without the calendar it stays money");
});

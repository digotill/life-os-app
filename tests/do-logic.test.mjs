// Search that does things: which words are an order, what each would do, and when it asks. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { acts, needs, said, todoOf } from "../src/lib/shell/do-logic.ts";

const now = new Date(2026, 11, 21, 10, 0); // a Monday
const item = (text, done = false, date = null) => ({ text, done, date, line: 1, raw: text });
const known = {
  habits: ["Stretch", "Read 10 pages", "Read the news"], ticked: ["Read the news"],
  todos: [item("Return the library book"), item("Call mum", false, "2026-12-25"), item("Read the lease", true), item("Call the plumber")],
  lists: [{ file: "lists/Restaurants to try.md", name: "Restaurants to try" }, { file: "lists/Films.md", name: "Films" }, { file: "lists/Film music.md", name: "Film music" }],
  albums: [{ name: "Clothes", role: "clothes" }, { name: "Tech", role: "" }, { name: "Plants", role: "" }, { name: "Food", role: "groceries" }],
};
const labels = (q, k = known, ...more) => acts(said(q), k, now, ...more).list.map((a) => a.label);

test("only a verb with something after it is an order", () => {
  for (const q of ["", "add", "add ", "tick", "ticket", "address book", "start", "start up", "Start-up", "start tutorial", "focus", "to-do", "todo", "buyer", "start 0", "start 400", "start 25 days", "startled 25"]) assert.equal(said(q), null, q);
  assert.deepEqual(said("  Add  milk "), { verb: "add", rest: "milk" });
  assert.deepEqual(said("To-do: call mum"), { verb: "todo", rest: "call mum" });
  assert.deepEqual(said("remind me to call mum"), { verb: "todo", rest: "call mum" });
  for (const q of ["start 25 minutes", "start 25", "start 25m", "focus for 25 min", "Focus 25 mins"]) assert.deepEqual(said(q), { verb: "start", minutes: 25, rest: "" }, q);
  assert.deepEqual(said("start 45 minutes on the report"), { verb: "start", minutes: 45, rest: "the report" });
});

test("add: the groceries first, a day makes it a to-do", () => {
  assert.deepEqual(labels("add milk"), ["Add \u201cmilk\u201d to the groceries", "Add \u201cmilk\u201d as a to-do", "Find \u201cmilk\u201d"]);
  assert.deepEqual(acts(said("buy milk, eggs and bread"), known, now).list[0].items, ["milk", "eggs", "bread"]);
  assert.deepEqual(acts(said("buy M&Ms & tea"), known, now).list[0].items, ["M&Ms", "tea"]); // a sign inside a word is part of the name
  assert.deepEqual(labels("add milk to the shopping list"), ["Add \u201cmilk\u201d to the groceries"]);
  assert.match(labels("add call mum friday 18:00")[0], /^Add \u201ccall mum\u201d as a to-do, Fri,? 25 Dec 18:00$/);
  const [todo] = acts(said("todo call mum friday 18:00"), null, now).list;
  assert.deepEqual([todo.text, todo.date], ["call mum 18:00", "2026-12-25"]);
});

test("buy: each thing goes where it fits, and an album that is named takes them all", () => {
  const first = (q, k = known) => { const a = acts(said(q), k, now).list[0]; return [a.kind, a.items, a.things, a.label]; };
  assert.deepEqual(first("buy headphones"), ["shop", [], [{ name: "headphones", album: "Tech" }], "Add \u201cheadphones\u201d to Tech"]);
  assert.deepEqual(first("buy milk and headphones, a coat"), ["shop", ["milk"], [{ name: "headphones", album: "Tech" }, { name: "a coat", album: "Clothes" }],
    "Add \u201cmilk\u201d to the groceries and \u201cheadphones\u201d to Tech and \u201ca coat\u201d to Clothes"]);
  assert.deepEqual(first("add headphones to the shopping list")[2], [{ name: "headphones", album: "Tech" }]);
  assert.deepEqual(first("add milk to my plants")[2], [{ name: "milk", album: "Plants" }]);
  assert.deepEqual(first("add headphones to the groceries").slice(0, 2), ["grocery", ["headphones"]]);
  assert.deepEqual(first("add headphones to food").slice(0, 2), ["grocery", ["headphones"]]);
  assert.deepEqual(first("buy headphones", null)[3], "Add \u201cheadphones\u201d to Shopping"); // the albums could not be read
  assert.deepEqual(first("buy https://shop.example/x?a=1&b=2,3")[2], [{ name: "https://shop.example/x?a=1&b=2,3", album: "" }]);
});

test("add to a list by its name, and a question when two lists fit", () => {
  const one = acts(said("add Padella to restaurants"), known, now);
  assert.deepEqual([one.ask, one.list[0].file, one.list[0].text], [false, "lists/Restaurants to try.md", "Padella"]);
  assert.equal(labels("add Padella to my restaurants list")[0], "Add \u201cPadella\u201d to Restaurants to try");
  const two = acts(said("add Alien to film"), known, now);
  assert.ok(two.ask);
  assert.deepEqual(two.list.map((a) => a.kind), ["list", "list", "todo"]);
  assert.equal(labels("add reply to Sam")[0], "Add \u201creply to Sam\u201d to the groceries"); // no such list: as any other words
  assert.ok(needs(said("add milk")) && needs(said("buy milk")) && !needs(said("todo milk")) && !needs(said("start 25")));
});

test("tick: the words start words of the name, done things are out, and two that fit are a question", () => {
  const read = acts(said("tick read"), known, now);
  assert.deepEqual([read.ask, read.list.map((a) => a.name)], [false, ["Read 10 pages"]]); // not "The news" of today, not the done lease
  const call = acts(said("tick call"), known, now);
  assert.deepEqual([call.ask, call.list.length], [true, 2]);
  assert.deepEqual(labels("tick call mum"), ["Tick \u201cCall mum\u201d"]);
  assert.deepEqual(labels("tick tretch"), []);
  assert.deepEqual(acts(said("tick the news"), known, now).list.map((a) => [a.kind, a.label]), [["open", "\u201cRead the news\u201d is ticked already"]]);
  assert.deepEqual(acts(said("tick read"), { ...known, ticked: [], habits: ["Read", "Read 10 pages"] }, now).list.map((a) => a.name), ["Read"]); // the very name wins
  assert.deepEqual(acts(said("tick read"), null, now), { list: [], ask: false }); // the files are still read
  assert.equal(acts(said("tick cafe"), { ...known, habits: ["Caf\u00e9 before nine"] }, now).list.length, 1);
});

test("a hidden page is not offered, and a running timer is not ended", () => {
  assert.deepEqual(labels("add milk", known, false, (h) => h === "/shopping"), ["Add \u201cmilk\u201d as a to-do", "Find \u201cmilk\u201d"]);
  assert.equal(acts(said("start 25 minutes"), known, now, true).list[0].kind, "open");
  assert.deepEqual(labels("start 1 minute on tax"), ["Start 1 minute of focus on \u201ctax\u201d"]);
});

test("to my to-do list: a to-do with its day, and those words are off", () => {
  assert.deepEqual(labels("add call the bank to my to-do list"), ["Add \u201ccall the bank\u201d as a to-do"]);
  assert.deepEqual(labels("add buy stamps to todo"), ["Add \u201cbuy stamps\u201d as a to-do"]);
  assert.match(labels("add call mum friday to the to-dos")[0], /^Add \u201ccall mum\u201d as a to-do, Fri/);
});

test("a found line of todo.md is ticked only when it is sure which to-do it is", () => {
  const t = (line, raw) => ({ line, raw }), all = [t(2, "- [ ] Pay car tax (2026-12-30)"), t(3, "- [ ] Milk"), t(4, "- [x] Milk"), t(5, "Loose"), t(6, "* [ ] Milk run \u00b7 treat: The Bear")];
  assert.equal(todoOf("Pay car tax (2026-12-30)", 99, all), all[0]); // the file moved since: Rust compares the line once more
  assert.deepEqual([todoOf("Milk", 4, all), todoOf("Milk", 5, all), todoOf("Milk", 9, all)], [all[1], all[2], undefined]);
  assert.deepEqual([todoOf("Milk run \u00b7 treat: The Bear", 7, all), todoOf("Pay car", 3, all)], [all[4], undefined]);
});

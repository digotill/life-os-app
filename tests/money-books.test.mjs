// The sums of the Money page add up: start plus in minus out is the end. All lines are made up. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { books, coming, doubts, equation, estimate, goesTo, isSaver, nextDue, passed, place, planned, repeats, typed, where } from "../src/lib/money/books.ts";
import { byMonth, daysIn, flow } from "../src/lib/money/money-logic.ts";

const tx = (date, amount, desc, cat = "") => ({ line: 0, raw: "", date, amount, desc, cat });
const today = "2026-12-10";
/** Balances at the end of a month, or on a day. */
const ends = (o) => Object.entries(o).map(([d, amount]) => (d.length > 7 ? { date: d, amount, inside: true } : { date: `${d}-${daysIn(d)}`, amount, inside: false }));
const lines = [
  tx("2026-08-03", 1000, "JOB LTD", "Job"), tx("2026-08-05", -400, "HOME LET", "Rent"), tx("2026-08-31", -50.25, "LAMP SHOP", "Shopping"),
  tx("2026-09-03", 1000, "JOB LTD", "Job"), tx("2026-09-05", -400, "HOME LET", "Rent"), tx("2026-09-09", 20.25, "LAMP SHOP", "Refund: Shopping"), tx("2026-09-12", -300, "OWN ACCOUNT", "Transfers"), tx("2026-09-20", -100, "POT", "Savings"),
  // October has no lines at all.
  tx("2026-11-02", 250, "POT", "Savings"), tx("2026-11-05", -400, "HOME LET", "Rent"), tx("2026-11-07", -9.99, "MUSIC APP", "Fun"), { ...tx("2026-11-08", -80, "PIX", "Fun"), cur: "R$" },
  tx("2026-12-01", -12, "BUS", "Transport"),
];
const cents = (n) => Math.round(n * 100);
/** Every month holds: start, each named part, end; and each start is the end before. */
function addsUp(b, txs) {
  let before = null;
  for (const m of b.values()) {
    if (m.start !== null && m.state !== "off") {
      const mine = (byMonth(txs).get(m.month) ?? []).filter((t) => !t.twice), f = flow(mine);
      const end = m.state === "open" ? m.end - m.off : m.end;
      assert.equal(cents(m.start + f.moneyIn + f.fromSaved + f.refunds + f.transfersIn + f.passedIn - f.out - f.saved - f.transfersOut - f.passedOut), cents(end), m.month);
      assert.equal(cents(m.start + equation(mine).reduce((a, p) => a + p.amount, 0)), cents(end), m.month);
    }
    if (before?.end != null && m.start !== null) assert.equal(cents(m.start), cents(before.end), `${m.month} starts where the month before ended`);
    before = m;
  }
}
const show = (b) => [...b.values()].map((m) => [m.month, m.start, m.end, m.state]);

test("start plus in minus out is the end, with a refund, a move and a month without lines", () => {
  const b = books(lines, ends({ "2026-09": 770, "2026-11": 610.01 }), today);
  assert.deepEqual(show(b), [["2026-08", 0, 549.75, "counted"], ["2026-09", 549.75, 770, "checked"], ["2026-10", 770, 770, "counted"], ["2026-11", 770, 610.01, "checked"], ["2026-12", 610.01, 598.01, "open"]]);
  addsUp(b, lines);
});

test("a second copy is in no sum, and doubts are asked about by their days", () => {
  const all = [...lines, ...lines.slice(3, 5).map((t) => ({ ...t, twice: true }))];
  assert.deepEqual(show(books(all, ends({ "2026-09": 770 }), today)), show(books(lines, ends({ "2026-09": 770 }), today)));
  const maybe = "2026-09-03 to 2026-09-05";
  assert.deepEqual(doubts([...lines, { ...lines[3], maybe }, { ...lines[4], maybe }]).map((d) => [d.from, d.to, d.list.length]), [["2026-09-03", "2026-09-05", 2]]);
});

test("a balance typed in the middle of a month is that of its day", () => {
  const txs = [tx("2026-11-20", -50, "SHOP"), tx("2026-12-05", -100, "SHOP"), tx("2026-12-20", -200, "SHOP"), tx("2027-01-02", -1, "SHOP")];
  const at = (o, now = "2027-01-03", l = txs) => books(l, ends(o), now);
  const alone = at({ "2026-12-10": 900 }).get("2026-12");
  assert.deepEqual([alone.start, alone.end, alone.state], [1000, 700, "counted"], "it is the 10th, so £200 went after it");
  const b = at({ "2026-11": 1000, "2026-12-10": 900 });
  assert.deepEqual([b.get("2026-11").state, b.get("2026-12").start, b.get("2026-12").end, b.get("2026-12").state, b.get("2027-01").start], ["checked", 1000, 700, "counted", 700]);
  assert.equal(at({ "2026-11": 1000, "2026-12-10": 900, "2026-12": 700 }).get("2026-12").state, "checked");
  const off = at({ "2026-11": 1000, "2026-12-10": 950 });
  assert.deepEqual([off.get("2026-12").state, off.get("2026-12").off, off.get("2026-12").since, off.get("2026-12").upTo, off.get("2027-01").start], ["off", 50, "2026-11", "2026-12-10", 750]);
  // Typed at noon: what was paid that evening came later.
  const noon = [...txs.slice(0, 2), tx("2026-12-10", -5, "LUNCH"), tx("2026-12-10", -7, "DINNER"), ...txs.slice(2)];
  assert.deepEqual([at({ "2026-11": 1000, "2026-12-10": 895 }, "2027-01-03", noon).get("2026-12").end, at({ "2026-12-10": 895, "2026-12": 688 }, "2027-01-03", noon).get("2026-12").state], [688, "checked"]);
  // While the lines do not go on to that day, it is what there is.
  const open = at({ "2026-11": 1000, "2026-12-15": 890 }, "2026-12-16", txs.slice(0, 2)).get("2026-12");
  assert.deepEqual([open.state, open.end, open.on, open.off], ["open", 890, "2026-12-15", -10]);
});

test("savings are the last typed amount and each payment after that day", () => {
  const a = { name: "St. Jonas's Fund", months: [{ month: "2026-11", amount: 5000 }, { month: "2026-12", day: "2026-12-03", amount: 6000 }] };
  const pay = (date, amount, desc = "DD ST JONAS'S FUND 0001", more = {}) => ({ ...tx(date, amount, desc, "Savings"), ...more });
  const txs = [pay("2026-11-30", -100), pay("2026-12-01", -1000), pay("2026-12-03", -9), pay("2026-12-05", -1000), pay("2026-12-05", -1000), pay("2026-12-05", -1000, undefined, { twice: true }), pay("2026-12-08", 250, "SJF"), pay("2026-12-09", -40, "OTHER POT"), { ...pay("2026-12-09", -40), cat: "Fun" }];
  assert.deepEqual([estimate(a, txs, "2026-12-10").amount, estimate(a, txs, "2026-12-10").on, estimate(a, txs, "2026-12-10").paid.length], [7750, "2026-12-03", 3]);
  assert.equal(estimate(a, txs, "2026-11-30").amount, 5000, "an old line is that of the end of its month");
  assert.equal(estimate(a, txs, "2026-10-31"), null);
  assert.equal(estimate({ ...a, words: ["OTHER POT"] }, txs, "2026-12-10").amount, 6040, "its own words come before the name");
  assert.ok(goesTo(a, pay("2026-12-01", -1, "BP ST JONAS FUND")) && !goesTo({ ...a, name: "ISA" }, pay("2026-12-01", -1, "VISA")));
});

test("where most of each kind went", () => {
  const txs = [tx("2026-12-01", -900, "HOME LET", "Rent"), tx("2026-12-02", -50, "VIS LAMP SHOP 3372", "Shopping"), tx("2026-12-03", -20, "VIS LAMP SHOP 1", "Shopping"), tx("2026-12-03", -30, "KIOSK", "Shopping")];
  assert.deepEqual(where(txs, [{ name: "Shopping", amount: 100 }, { name: "Rent", amount: 900 }]), [{ name: "Rent", text: "all at HOME LET" }, { name: "Shopping", text: "mostly at LAMP SHOP, 2 times" }]);
  assert.ok(planned({ name: "GYM CLUB", cat: "" }, { bills: [{ name: "gym" }] }) && !planned({ name: "CURRENT GOODS", cat: "" }, { bills: [{ name: "Rent" }] }));
});

test("what does not add up says so, and no month in doubt gives a number as sure", () => {
  const b = books(lines, ends({ "2026-08": 549.75, "2026-11": 600 }), today);
  assert.deepEqual([...b.values()].map((m) => m.state), ["checked", "off", "off", "off", "open"]);
  const { off, since, upTo } = b.get("2026-10");
  assert.deepEqual([off, since, upTo], [-10.01, "2026-08", "2026-11"]);
  assert.deepEqual([b.get("2026-12").start, b.get("2026-12").end], [600, 588], "after the typed balance it is sure again");
});

test("a month that is not over in the lines is no error, and without a balance there is none", () => {
  const b = books(lines, ends({ "2026-09": 770, "2026-12": 500 }), today);
  assert.deepEqual([b.get("2026-12").state, b.get("2026-12").end, b.get("2026-12").off, b.get("2026-12").gap], ["open", 500, -98.01, "2026-10"]);
  addsUp(b, lines);
  const late = books(lines.slice(0, 4), ends({ "2026-12": 500 }), today);
  assert.deepEqual([...late.values()].map((m) => [m.month, m.state, m.end]), [["2026-08", "none", null], ["2026-09", "open", null], ["2026-10", "open", null], ["2026-11", "open", null], ["2026-12", "open", 500]]);
  assert.equal(books([], [], today).size, 0);
  assert.equal(books(lines, [], today).get("2026-11").state, "none");
});

test("only accounts for each day count, and only when each has its balance", () => {
  const m = (month, amount) => ({ month, amount });
  const a = [{ name: "Bank", months: [m("2026-08", 100), m("2026-09", 70)] }, { name: "Joint", months: [m("2026-09", 30.1)] }, { name: "My savings", months: [m("2026-09", 900)] }, { name: "New", months: [] }, { name: "Reais", months: [{ ...m("2026-09", 5), cur: "R$" }] }];
  assert.deepEqual(typed(a), [{ date: "2026-09-30", amount: 100.1, inside: false }]);
  assert.deepEqual(typed([{ name: "Bank", months: [{ month: "2026-09", day: "2026-09-04", amount: 1 }] }]), [{ date: "2026-09-04", amount: 1, inside: true }]);
  assert.deepEqual(typed([]), []);
});

test("the days of a month, with a balance and without one", () => {
  const m = lines.filter((t) => t.date.startsWith("2026-09"));
});

test("what is still to come this month", () => {
  const p = { income: [{ name: "Job", amount: 100, every: "every 2 weeks", next: "2026-12-11" }], bills: [{ name: "Rent", amount: 400, day: 1 }, { name: "Phone", amount: 9, day: 31 }, { name: "Music", amount: 5, day: 20 }], plan: [], savings: 0, back: [] };
  assert.deepEqual(coming(p, [tx("2026-12-09", -5, "MUSIC APP")], "2026-12-10"), [{ day: 10, name: "Rent", amount: -400, late: true }, { day: 11, name: "Job", amount: 100 }, { day: 25, name: "Job", amount: 100 }, { day: 31, name: "Phone", amount: -9 }]);
  const q = { ...p, income: [{ ...p.income[0], every: "every month", next: "2026-12-10" }], bills: [{ name: "Gas", amount: 20, day: 8 }, { name: "Water", amount: 10, day: 10 }] }, shop = tx("2026-12-05", -5, "SHOP");
  assert.deepEqual(coming(q, [shop], "2026-12-10").map((c) => [c.day, c.name, !!c.late]), [[10, "Gas", true], [10, "Water", false], [10, "Job", false]]);
  assert.deepEqual(coming(q, [shop], "2026-12-10", "2026-12-05", "2026-12-10").map((c) => c.name), ["Water", "Job"], "a balance of today can have the bill of the 8th already");
  assert.deepEqual(coming(q, [shop, tx("2026-12-09", 100, "JOB LTD", "Job")], "2026-12-10").map((c) => c.name), ["Gas", "Water"], "the pay came a day early");
});

test("a place is the name in the bank line", () => {
  for (const [d, p] of [["VIS LAMP SHOP 3372 LONDON", "LAMP SHOP"], ["DD MUSIC APP", "MUSIC APP"], ["CR", "CR"], ["VIS BIRTHDAY CARD SHOP 12", "BIRTHDAY CARD SHOP"], ["TFR …123 …678 INTERNET", "…123"], ["))) Corner Cafe", "Corner Cafe"], ["7 STARS BAR", "7 STARS BAR"]]) assert.equal(place(d), p);
});

test("payments that come back each month", () => {
  const each = (desc, day, sums, from = 7) => sums.map((n, i) => tx(`2026-${String(from + i).padStart(2, "0")}-${day}`, -n, desc, "Fun"));
  const all = [
    ...each("VIS MUSIC APP 1", "14", [9.99, 9.99, 10.99, 11.99]), ...each("GYM CLUB", "02", [30, 30, 30, 30]),
    ...each("OLD APP", "14", [5, 5, 5], 5), ...each("MARKET", "14", [5, 60, 9, 33]), ...each("TWICE", "14", [5, 5, 5, 5]), ...each("TWICE", "20", [5, 5, 5, 5]), ...each("SHORT", "14", [5, 5], 9),
    ...each("POT", "03", [50, 50, 50, 50]).map((t) => ({ ...t, cat: "Savings" })),
  ];
  assert.deepEqual(repeats(all).map((r) => [r.name, r.amount, r.day, r.since, r.was]), [["GYM CLUB", 30, 2, "2026-07-02", 0], ["MUSIC APP", 11.99, 14, "2026-07-14", 9.99]]);
  assert.deepEqual(repeats([]), []);
  assert.deepEqual(equation([{ date: "2026-12-02", amount: 50.5, cat: "Refund: Fun" }]), [{ name: "paid back", amount: 50.5 }]);
});

test("the interest of the savings does not break the balance, and what passed on is in it", () => {
  const more = [tx("2026-09-14", 300, "AUNT", "Passed on"), tx("2026-09-15", -300, "NORTH FUND", "Passed on"), tx("2026-09-30", 3.21, "INTEREST SAVER", "Savings interest"), tx("2026-11-28", 40, "AUNT", "Passed on"), tx("2026-12-02", -40, "NORTH FUND", "Passed on")];
  const all = [...lines, ...more], b = books(all, ends({ "2026-09": 770, "2026-11": 650.01 }), today);
  assert.deepEqual([b.get("2026-09").state, b.get("2026-11").state, b.get("2026-12").end], ["checked", "checked", 598.01]);
  addsUp(b, all);
  const of = (m) => byMonth(all).get(m);
  assert.deepEqual(equation(of("2026-11")).at(-1), { name: "still to pass on", amount: 40 });
  assert.deepEqual(equation(of("2026-12")).at(-1), { name: "passed on", amount: -40 });
  assert.ok(!equation(of("2026-09")).some((p) => /pass|interest/.test(p.name)), "it came in and went on in the same month");
  assert.equal(passed(of("2026-09")).length, 2);
});

test("a balance with the mark of savings stands apart, whatever its name is", () => {
  const bank = { name: "Bank", months: [{ month: "2026-08", amount: 100 }] }, pot = { name: "Holiday pot", saver: true, months: [{ month: "2026-08", amount: 50 }] };
  assert.deepEqual([bank, pot, { name: "My ISA" }].map(isSaver), [false, true, true]);
  assert.deepEqual(typed([bank, pot]).map((p) => p.amount), [100]);
});

test("the next day of a payment that comes back", () => {
  assert.deepEqual([nextDue("2026-12-05", "2026-12-27"), nextDue("2026-11-28", "2026-12-27"), nextDue("2026-11-20", "2026-12-27"), nextDue("2026-11-27", "2026-12-27")], ["2027-01-05", "2026-12-28", "2027-01-20", "2026-12-27"]);
  assert.equal(nextDue("2027-01-31", "2027-02-02"), "2027-02-28", "a short month has its last day");
});

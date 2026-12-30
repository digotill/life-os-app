// Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { flow, breakdown, sources, normal, running, usualRun, besideText, rows, targets, byMonth, refundFor, listTx, incomeText, billText, catText, paydays, summary, spentBy, billTx, addMonth, money, once, readAmount, readDayOfMonth, stepOf, catList, reais, rowKey, untilDay, perYear, TERMS } from "../src/lib/money/money-logic.ts";

const pay = { name: "My pay", amount: 2850, every: "every 2 weeks", next: "2026-12-23" };
const tx = (date, amount, desc, cat = "") => ({ line: 0, raw: "", date, amount, desc, cat });

test("paydays step by weeks both ways", () => {
  assert.deepEqual(paydays(pay, "2026-12"), ["2026-12-09", "2026-12-23"]);
  assert.deepEqual(paydays(pay, "2027-01"), ["2027-01-06", "2027-01-20"]);
  assert.deepEqual(paydays(pay, "2026-11"), ["2026-11-11", "2026-11-25"]);
  assert.equal(paydays({ ...pay, every: "every week" }, "2026-12").length, 5);
  assert.deepEqual(paydays({ ...pay, every: "every month", next: "2026-01-31" }, "2026-02"), ["2026-02-28"]);
  assert.deepEqual(paydays({ ...pay, every: "every 2 months", next: "2026-01-05" }, "2026-02"), []);
  assert.deepEqual(paydays({ ...pay, every: "soon" }, "2026-12"), []);
});

test("months", () => {
  assert.equal(addMonth("2026-12", 1), "2027-01");
  assert.equal(addMonth("2026-01", -1), "2025-12");
});

test("bills are paid by name in description or category and are not spending", () => {
  const bills = [{ name: "Rent", amount: 1650, day: 1, group: "Home" }, { name: "Phone", amount: 20, day: 5, group: "" }];
  const txs = [tx("2026-12-01", -1650, "J SMITH", "Rent"), tx("2026-12-03", -30, "Basketto", "Groceries"), tx("2026-12-04", -5, "Cafe")];
  assert.ok(billTx(bills[0], txs));
  assert.equal(billTx(bills[1], txs), undefined);
  const m = spentBy(txs, bills);
  assert.equal(m.get("Groceries"), 30);
  assert.equal(m.get("Uncategorised"), 5);
  assert.equal(m.has("Rent"), false);
});

test("what is left to spend leaves out bills and savings, from the plan or from the sheet", () => {
  const p = { income: [pay], bills: [{ name: "Rent", amount: 1650, day: 1, group: "" }], plan: [{ name: "Groceries", amount: 300 }], savings: 600, back: [] };
  const txs = [tx("2026-12-01", -1650, "Rent"), tx("2026-12-03", -30, "Basketto", "Groceries"), tx("2026-12-03", 10, "Refund"), tx("2026-12-04", 5, "Basketto", "Refund: Groceries"), tx("2026-12-05", -400, "Pot", "Savings")];
  assert.deepEqual(summary(p, txs), { bills: 1650, paid: 1650, plan: 300, kinds: 300, spent: 25, left: 275 });
  const sheet = { kinds: [{ name: "Groceries", target: 200, months: [] }, { name: "Rent", target: 1650, months: [] }, { name: "Savings", target: 90, months: [] }, { name: "Fun", target: null, months: [] }], sources: [], months: [] };
  assert.equal(summary({ ...p, plan: [] }, txs, sheet).left, 175);
  assert.equal(summary(p, txs, sheet).left, 275, "what is typed stands above the sheet");
  // A month may cost a twelfth of the year's income. The rent comes off it, a twelfth of what comes once a year, and what went into savings.
  const club = { name: "Club", amount: 120, day: 28, group: "", every: "every year", next: "2027-09-28" }, year = { ...p, bills: [...p.bills, club] };
  assert.deepEqual([summary(year, txs, sheet, 2000, "2026-12"), summary(year, txs, sheet, 2000, "2026-09").bills], [{ bills: 1650, paid: 1650, plan: -60, kinds: 300, spent: 25, left: -85 }, 1770]);
  assert.equal(summary(p, txs, null, 1000).left, -1075);
  assert.deepEqual(targets(p, { ...sheet, kinds: [sheet.kinds[3]] }), [{ name: "Groceries", amount: 300 }], "a sheet with no target leaves the plan");
});

test("money formatting", () => {
  assert.equal(money(1650), "£1,650");
  assert.equal(money(12.5), "£12.50");
  assert.equal(money(-3), "-£3");
});

test("plan line text", () => {
  assert.equal(incomeText(" My pay ", 2850, "every 2 weeks", "2026-12-23"), "My pay · £2850 · every 2 weeks · next 2026-12-23");
  assert.equal(incomeText("Gift", 50, "", ""), "Gift · £50");
  assert.equal(billText("Rent", 1650, 40, ""), "Rent · £1650 · day 31");
  assert.equal(billText("Phone", 20, 0, "Home"), "Phone · £20 · day 1 · Home");
  assert.equal(billText("Gym", 300, 1, "", { every: "every year", next: "2027-09-28", words: "CLUB 9" }), "Gym · £300 · every year, next 2027-09-28 · as CLUB 9");
  assert.equal(catText("Fun ", 0), "Fun · £0");
  assert.equal(catText("A · B", 5), "A - B · £5");
  assert.equal(billText("A · B", 5, 2, ""), "A - B · £5 · day 2");
});

const made = [
  tx("2026-10-30", 1000, "CR Example Works Ltd Salary Sam", "Income"),
  tx("2026-11-02", -1000, "SO SAM A EXAMPLE*OBS TEST MONEY", "Transfers"),
  tx("2026-11-07", 1000, "TFR 000000 00000000 INTERNET TRANSFER", "Transfers"),
  tx("2026-11-07", -1000, "DD ACORN FUND", "Savings"),
  tx("2026-11-03", -24.6, "VIS Burger Barn", "Fast food and takeaway"),
  tx("2026-11-05", -12.4, "LARDERLY", "Groceries"),
  tx("2026-11-09", -9.99, "Mystery shop"),
  tx("2026-11-30", 1000, "CR Example Works Ltd Salary Sam", "Income"),
  tx("2026-11-15", 5, "Refund", "Shopping"),
];

test("flow: transfers count as nothing, savings are saved, not spent", () => {
  assert.deepEqual(flow(made.filter((t) => t.date.startsWith("2026-11"))), { moneyIn: 1005, out: 46.99, refunds: 0, saved: 1000, fromSaved: 0, transfersIn: 1000, transfersOut: 1000, passedIn: 0, passedOut: 0, interest: 0, left: -41.99 });
  assert.deepEqual(flow([]), { moneyIn: 0, out: 0, refunds: 0, saved: 0, fromSaved: 0, transfersIn: 0, transfersOut: 0, passedIn: 0, passedOut: 0, interest: 0, left: 0 });
});

test("refunds: not money in, they lower the category they pay back", () => {
  assert.equal(refundFor("Refund: Transport"), "Transport");
  assert.equal(refundFor("refunds:Eating out "), "Eating out");
  assert.equal(refundFor("Transport"), "");
  const m = [
    tx("2026-12-02", -40, "TRAMLINE TRAVEL", "Transport"), tx("2026-12-03", -20, "RAILHOPPER", "Transport"), tx("2026-12-04", -10, "LARDERLY", "Groceries"),
    tx("2026-12-05", 45, "FROM MUM", "Refund: Transport"), tx("2026-12-06", 72, "PAYROLL", "Income"), tx("2026-12-07", -300, "TO SAVER", "Transfers"),
  ];
  const f = flow(m);
  assert.deepEqual(f, { moneyIn: 72, out: 70, refunds: 45, saved: 0, fromSaved: 0, transfersIn: 0, transfersOut: 300, passedIn: 0, passedOut: 0, interest: 0, left: 47 });
  assert.deepEqual(breakdown(m).map((c) => [c.cat, c.amount]), [["Transport", 15], ["Groceries", 10]]);
  assert.equal(spentBy(m, []).get("Transport"), 15);
  const p = { income: [], bills: [], plan: [{ line: 0, raw: "", name: "Transport", amount: 50 }], savings: 0, back: [] };
  assert.equal(summary(p, m).spent, 25);
  // a refund bigger than the spending leaves the category out of the breakdown
  assert.deepEqual(breakdown([tx("2026-12-02", -5, "BUS", "Transport"), tx("2026-12-05", 9, "MUM", "Refund: Transport")]), []);
});

test("breakdown: biggest first, savings and transfers left out", () => {
  const b = breakdown(made);
  assert.deepEqual(b.map((c) => c.cat), ["Fast food and takeaway", "Groceries", "Uncategorised"]);
  assert.equal(b[0].amount, 24.6);
  assert.deepEqual(breakdown([]), []);
});

test("spending plan sums skip savings and transfers", () => {
  const m = spentBy(made, []);
  assert.equal(m.has("Savings") || m.has("Transfers"), false);
});

test("money from savings is a source of its own, and no income", () => {
  const m = [tx("2026-12-01", 900, "JOB LTD", "Job"), tx("2026-12-02", 250, "POT", "Savings"), tx("2026-12-03", -100, "POT", "savings"), tx("2026-12-04", 40, "OWN", "Transfers"), tx("2026-12-05", 12, "SHOP", "Refund: Fun"), tx("2026-12-06", 3, "?"), tx("2026-12-07", 100, "JOB LTD", "job")];
  assert.deepEqual(sources(m), [{ cat: "Job", amount: 1000 }, { cat: "From savings", amount: 250 }, { cat: "Not sorted", amount: 3 }]);
  const f = flow(m);
  assert.deepEqual([f.moneyIn, f.fromSaved, f.saved, f.refunds, f.transfersIn], [1003, 250, 100, 12, 40]);
});

test("a normal month needs two whole months before this one", () => {
  const m = (month, n) => [tx(`${month}-02`, -n, "Shop", "Groceries"), tx(`${month}-20`, -10, "Bus", "Transport")];
  const by = byMonth([tx("2026-07-20", -500, "Shop", "Groceries"), ...m("2026-08", 100), ...m("2026-09", 200), ...m("2026-10", 300), ...m("2026-12", 9)]);
  assert.equal(normal(by, "2026-09"), null, "July starts in its last days, so only August is there");
  assert.deepEqual([...normal(by, "2026-12").of], [["groceries", 200], ["transport", 10]]);
  assert.equal(normal(by, "2026-10").months, 2);
});

test("a row for each kind: target, normal month, and the sheet only for a month it names", () => {
  const p = { income: [], bills: [], plan: [{ name: "Fun", amount: 20 }], savings: 0, back: [] }, txs = [tx("2026-09-02", -30, "Shop", "groceries"), tx("2026-09-03", -4, "Kiosk")];
  const sheet = { kinds: [{ name: "Groceries", target: 300, months: [28, 31] }, { name: "Bus", target: null, months: [null, null] }], sources: [], months: ["2026-08", "09"] };
  assert.deepEqual(rows(txs, "2026-09", p, sheet, new Map([["groceries", 25]])), [
    { name: "groceries", amount: 30, target: 300, normal: 25, sheet: 31 }, { name: "Uncategorised", amount: 4, target: null, normal: null, sheet: null }, { name: "Bus", amount: 0, target: null, normal: 0, sheet: null }, { name: "Fun", amount: 0, target: 20, normal: 0, sheet: null }], "a kind typed in the plan is there beside those of the sheet");
  assert.equal(rows(txs, "2026-09", p, { ...sheet, months: ["", ""] }, null)[0].sheet, null);
  assert.deepEqual(rows(txs, "2026-09", p, null, null).at(-1), { name: "Fun", amount: 0, target: 20, normal: null, sheet: null });
});

test("listTx: newest first, searches description and category, Uncategorised filter", () => {
  assert.equal(listTx(made, "", "")[0].date, "2026-11-30");
  assert.deepEqual(listTx(made, "larderly", "").map((t) => t.desc), ["LARDERLY"]);
  assert.deepEqual(listTx(made, "groceries", "").length, 1);
  assert.deepEqual(listTx(made, "", "Uncategorised").map((t) => t.desc), ["Mystery shop"]);
  assert.equal(listTx(made, "nothing like this", "").length, 0);
});

test("a bill is paid by whole words and about its sum", () => {
  const bill = (name, amount) => ({ name, amount, day: 1, group: "" });
  assert.equal(billTx(bill("Rent", 900), [tx("2026-12-02", -12.5, "CURRENT GOODS LTD")]), undefined);
  assert.equal(billTx(bill("Gym", 30), [tx("2026-12-02", -3, "GYM CAFE")]), undefined);
  assert.ok(billTx(bill("Gym", 30), [tx("2026-12-02", -34, "GYM CLUB")]) && billTx(bill("Gym", 30), [tx("2026-12-02", -3, "CLUB", "Gym")]));
  assert.deepEqual([...spentBy([tx("2026-12-02", -12.5, "CURRENT GOODS LTD", "Shopping")], [bill("Rent", 900)])], [["Shopping", 12.5]]);
});

test("how often pay comes, in the words people use", () => {
  for (const [w, n] of [["every week", 1], ["weekly", 1], ["every 2 weeks", 2], ["every second week", 2], ["every other week", 2], ["every fortnight", 2], ["fortnightly", 2], ["biweekly", 2], ["every four weeks", 4], ["4-weekly", 4], ["every 4th week", 4]]) assert.deepEqual(stepOf(w), { n, months: false }, w);
  for (const [w, n] of [["every month", 1], ["monthly", 1], ["every 2 months", 2], ["every quarter", 3], ["yearly", 12]]) assert.deepEqual(stepOf(w), { n, months: true }, w);
  for (const w of ["soon", "twice a month", ""]) assert.equal(stepOf(w), null, w);
  assert.deepEqual([paydays({ ...pay, every: "once" }, "2026-12"), paydays({ ...pay, every: "" }, "2027-01")], [["2026-12-23"], []]);
  assert.equal(incomeText("My pay", 2850, "", "2026-12-30"), "My pay · £2850 · once · next 2026-12-30");
});

test("a day of the month is read, or refused", () => {
  assert.deepEqual(["15", "15th", "the 15th", " 1st "].map(readDayOfMonth), [15, 15, 15, 1]);
  for (const t of ["", "45", "0", "soon", "1.5", "15 Dec"]) assert.equal(readDayOfMonth(t), null, t);
});

test("search needs no accents, and what came in has no payment and no refund", () => {
  const l = [tx("2026-12-01", -5, "Café Sol"), tx("2026-12-02", 250, "POT", "Savings"), tx("2026-12-03", -400, "POT", "Savings"), tx("2026-12-04", 9, "POT", "Refund: Savings")];
  assert.deepEqual([listTx(l, "cafe", "").length, listTx([tx("2026-12-01", -5, "CAFE SOL")], "café", "").length], [1, 1]);
  assert.deepEqual(listTx(l, "", "Savings", true).map((t) => t.amount), [250]);
});

test("a typed amount: comma or point, and nothing that could mean two things", () => {
  for (const [t, n] of [["12,50", 12.5], ["12.5", 12.5], ["1,650", 1650], ["£1,234.56", 1234.56], ["1.234,56", 1234.56], ["-£3", -3], ["£-3", -3], ["1 234", 1234], ["1,234,567", 1234567], ["0", 0], ["\u221212", -12]]) assert.equal(readAmount(t), n, t);
  for (const t of ["", "abc", "1.234", "12,345,6", "1.2.3", "R$ 50", "12-", "1e3"]) assert.ok(Number.isNaN(readAmount(t)), t);
  for (const [t, n] of [["R$ 1.234,56", 1234.56], ["1.234", 1234], ["-R$5", -5], ["12,5", 12.5]]) assert.equal(readAmount(t, "R$"), n, t);
});

test("reais are listed, and no sum in pounds has them", () => {
  const txs = [tx("2026-12-01", -20, "Basketto", "Groceries"), { ...tx("2026-12-02", -350, "Pix", "Groceries"), cur: "R$" }, { ...tx("2026-12-03", 100, "Pix"), cur: "R$" }];
  assert.deepEqual([flow(txs).out, flow(txs).moneyIn, breakdown(txs)[0].amount, spentBy(txs, []).get("Groceries")], [20, 0, 20, 20]);
  assert.deepEqual(reais(txs), { moneyIn: 100, out: 350 });
  assert.equal(reais(txs.slice(0, 1)), null);
  assert.equal(listTx(txs, "", "").length, 3);
  assert.equal(money(-350, "R$"), "-R$350");
});

test("a category's lines have its refunds, and capitals do not split it", () => {
  const txs = [tx("2026-12-01", -60, "Tramline", "Transport"), tx("2026-12-02", -5, "Bus", "transport"), tx("2026-12-03", 40, "Mum", "Refund: Transport"), tx("2026-12-04", -100, "DD ACORN FUND", "savings"), tx("2026-12-05", -9, "Shop")];
  assert.deepEqual(breakdown(txs).map((c) => [c.cat, c.amount]), [["Transport", 25], ["Uncategorised", 9]]);
  assert.equal(listTx(txs, "", "Transport").reduce((a, t) => a - t.amount, 0), 25);
  assert.deepEqual([flow(txs).saved, flow(txs).out], [100, 74]);
  assert.deepEqual(catList(txs), ["Refund: Transport", "savings", "Transport", "Uncategorised"]);
});

test("money that is passed on is neither in nor out nor saved, and the interest of the savings stands alone", () => {
  const m = [tx("2026-12-01", 500, "JOB", "Income"), tx("2026-12-02", 300, "PAYER", "Passed on"), tx("2026-12-03", -300, "NORTH FUND", "passed on"), tx("2026-12-04", -20, "BUS", "Transport"), tx("2026-12-05", -50, "POT", "Savings"), tx("2026-12-31", 3.21, "INTEREST SAVER", "Savings interest")];
  assert.deepEqual(flow(m), { moneyIn: 500, out: 20, refunds: 0, saved: 50, fromSaved: 0, transfersIn: 0, transfersOut: 0, passedIn: 300, passedOut: 300, interest: 3.21, left: 430 });
  assert.deepEqual([sources(m).map((c) => c.cat), breakdown(m).map((c) => c.cat)], [["Income"], ["Transport"]]);
  const p = { income: [], bills: [], plan: [{ line: 0, raw: "", name: "Transport", amount: 50 }, { line: 1, raw: "", name: "Passed on", amount: 300 }], savings: 0, back: [] };
  assert.deepEqual([summary(p, m).plan, summary(p, m).spent], [50, 20]);
});

test("a month that is not whole says until which day", () => {
  const n = (d) => untilDay("2026-11", d);
  assert.deepEqual([n("2026-11-16"), n("2026-11-01"), n("2026-11-22"), n("2026-11-03"), n("2026-11-12")], ["until the 16th", "until the 1st", "until the 22nd", "until the 3rd", "until the 12th"]);
  assert.deepEqual([n("2026-11-30"), n("2026-12-02"), n("2026-10-31"), n("")], ["", "", "", ""]);
});

test("the curve of a month ends at what is spent, bills apart, and money back lowers it", () => {
  const bills = [{ name: "Rent", amount: 650, day: 1 }], m = [tx("2026-12-01", -650, "HOME LET", "Rent"), tx("2026-12-02", -20, "SHOP", "Groceries"), tx("2026-12-04", 5, "SHOP", "Refund: Groceries"), tx("2026-12-04", -100, "POT", "Savings")];
  assert.deepEqual(running(m, bills, 5), [0, 20, 20, 15, 15]);
  assert.equal(running(m, bills, 31).at(-1), summary({ income: [], bills, plan: [], savings: 0, back: [] }, m).spent);
  const by = byMonth([...m, ...["2026-09", "2026-10", "2026-11"].map((x, i) => tx(`${x}-01`, -10 * (i + 1), "SHOP", "Groceries"))]);
  assert.deepEqual([usualRun(by, "2026-12", bills).length, usualRun(by, "2026-12", bills)[30], usualRun(by, "2026-10", bills)], [31, 20, null]);
});

test("what stands under a kind: its plan first, then a normal month", () => {
  const k = (amount, target, normal, name = "Fun") => besideText({ name, amount, target, normal, sheet: null }, false);
  assert.deepEqual([k(70.1, 60, 20), k(60, 60, null), k(30, 60, 50), k(30, null, 31), k(9, null, null, "Uncategorised")], ["£10.10 over your plan", "As planned", "£30 left, £20 less than normal so far", "", "Say what it is"]);
});

test("bills in the sum of a kind are said, and the sums add up", () => {
  const k = (amount, bills, target) => besideText({ name: "Eating out", amount, target, normal: 20, sheet: null, bills }, false);
  assert.equal(k(70.1, 46, 120), "£46 of it is for bills, £95.90 left of £120"); // 70.10 - 46 + 95.90 = 120
  assert.equal(k(70.1, 46, 20), "£46 of it is for bills, £4.10 over your plan of £20");
  assert.equal(k(66, 46, 20), "£46 of it is for bills, the rest is as planned");
  assert.equal(k(10, -5, 20), "£5 came back from a bill, £5 left of £20");
  assert.equal(k(46, 46, 20), "All of it is for bills, £20 left of £20");
  assert.equal(k(70, 46, null), "£50 more than normal");
});

test("a kind that is just at its target is not over it", () => {
  const t = (amount) => ({ line: 0, raw: "", date: "2026-12-02", amount, desc: "SHOP", cat: "Fun" });
  assert.equal(spentBy([t(-0.1), t(-0.2)], []).get("Fun"), 0.3);
});

test("an open form keeps its own line when others move, also with two equal lines", () => {
  const l = (line, raw) => ({ line, raw }), was = [l(8, "- Rent"), l(9, "- Phone"), l(10, "- Phone")], now = was.map((r) => l(r.line - 1, r.raw)), k = (all) => all.map((r) => rowKey("bills", r, all));
  assert.deepEqual(k(was), k(now));
  assert.equal(new Set(k(was)).size, 3);
});

test("a kind that stands twice in the plan is one card with both sums", () => {
  const plan = { income: [], bills: [], savings: 0, back: [], plan: [["Books", 20], ["books", 30.1]].map(([name, amount]) => ({ name, amount })) };
  assert.deepEqual(rows([], "2026-12", plan, null, null).map((k) => [k.name, k.target]), [["Books", 50.1]]);
  assert.deepEqual(once(["Savings", "Fun", "savings"]), ["Savings", "Fun"]);
});

test("how many times a year, and a payment of each term has only its next day", () => {
  assert.deepEqual(["every month", "every 2 weeks", "every year", "every 3 months", TERMS, "once", ""].map(perYear), [12, 26, 1, 4, 3, 0, 0]);
  const i = { every: TERMS, next: "2027-01-11" };
  assert.deepEqual([paydays(i, "2027-01"), paydays(i, "2027-05")], [["2027-01-11"], []]);
});

test("what goes into savings makes the limit of the month smaller, and nothing makes it larger", () => {
  const p = { income: [], bills: [], plan: [], savings: 0, back: [] }, t = (amount) => ({ line: 0, raw: "", date: "2026-12-02", amount, desc: "Pot", cat: "Savings" });
  assert.deepEqual([[t(-100)], [t(-100), t(30)], [t(500)]].map((l) => summary(p, l, null, 1000).left), [900, 930, 1000]);
});

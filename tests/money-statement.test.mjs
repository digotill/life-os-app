// A bank statement as a PDF becomes the lines of Money. The statements in tests/statements are made up from start to end.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { LOCKED, words } from "../src/lib/money/pdf.ts";
import { already, isInterestLine, seen, statement } from "../src/lib/money/statement.ts";

const file = (name) => new Uint8Array(fs.readFileSync(new URL(`./statements/${name}.pdf`, import.meta.url)));
const read = async (name) => statement(await words(file(name)));
const show = (s) => s.lines.map((l) => [l.date, l.amount, l.desc]);
const tx = (date, amount, desc, more = {}) => ({ line: 0, raw: "", date, amount, desc, cat: "", ...more });

test("payments over two lines with a code before each, on two pages, with one balance a day", async () => {
  const s = await read("coded");
  assert.deepEqual(show(s), [
    ["2026-11-04", -38.2, "VIS BASKETTO STORES 0001 SAMPLETON"], ["2026-11-04", -22, "DD PHONE CO"], ["2026-11-06", 1450, "CR ACME LTD PAYROLL"],
    ["2026-11-06", -2.8, "))) TRAMLINE TRAVEL CHARGE"], ["2026-11-06", -2.8, "))) TRAMLINE TRAVEL CHARGE"], ["2026-11-16", -1650, "BP HOME LET LTD REF 12 @ 1.25"],
    ["2026-12-01", -300, "SO NORTH FUND MONTHLY"], ["2026-12-03", 18.5, "CR LAMP SHOP REFUND"],
  ]);
  assert.deepEqual([s.from, s.to, s.off, s.saver], ["2026-11-04", "2026-12-03", 0, false]);
  // The balance after the newest payment, whichever way the paper goes.
  assert.equal(s.end, 652.7);
  assert.equal((await read("card")).end, null);
});

test("days without a year go over the end of one, and a name can start with a number", async () => {
  const s = await read("plain");
  assert.deepEqual(show(s), [["2026-12-21", -12.5, "BASKETTO STORES Card ending 0001"], ["2026-12-31", -4.1, "12 MONKEYS CAFÉ"], ["2027-01-02", 1000, "Ana Example 21 MARKET STREET"], ["2027-01-18", -29, "GYMWHALE"]]);
  assert.equal(s.off, 0);
});

test("the newest first with a minus, and a card where CR is money back", async () => {
  const b = await read("browser");
  assert.deepEqual([show(b), b.off], [[["2026-12-05", -9.4, "SPOONDASH Oakby"], ["2026-12-03", -5, "Office of fine figures"], ["2026-12-01", 90, "Bo Stores"]], 0]);
  const c = await read("card");
  assert.deepEqual([show(c), c.off], [[["2026-11-28", -11, "FILMWORLD SAMPLETON"], ["2026-12-01", -64.99, "CLOTHBARN"], ["2026-12-05", 64.99, "CLOTHBARN"]], null], "no balance on it, so nothing to check with");
});

test("a statement locked against changes opens, one with a password and a picture say so", async () => {
  const s = await read("saver");
  assert.deepEqual([show(s), s.saver, s.off], [[["2026-12-10", 400, "FROM ANA EXAMPLE"], ["2026-12-31", 3.21, "GROSS INTEREST"]], true, 0]);
  assert.deepEqual(s.lines.map(isInterestLine), [false, true]);
  for (const how of ["rc4-40", "rc4-128", "aes-128", "aes-256-r5", "aes-256"]) assert.deepEqual(show(await read(`locked-${how}`)), show(s), how);
  await assert.rejects(read("password"), (e) => e === LOCKED);
  await assert.rejects(read("scan"), (e) => /picture of a page/.test(e));
  await assert.rejects(words(new TextEncoder().encode("hello")), (e) => /not a PDF/.test(e));
});

/** A page of text as newer programs write it: the objects stand packed inside another one. */
async function packed(lines) {
  const enc = new TextEncoder(), zip = async (t) => new Uint8Array(await new Response(new Blob([t]).stream().pipeThrough(new CompressionStream("deflate"))).arrayBuffer());
  const parts = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Resources << /Font << /F1 4 0 R >> >> >>", "<< /Type /Page /Parent 2 0 R /Contents [5 0 R] >>", "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"];
  let at = 0;
  const heads = parts.map((p, i) => { const h = `${i + 1} ${at}`; at += p.length + 1; return h; }).join(" ") + " ";
  const objects = await zip(heads + parts.join("\n")), page = await zip(`BT /F1 9 Tf ${lines.map(([x, y, t]) => `1 0 0 1 ${x} ${y} Tm [${t}] TJ`).join(" ")} ET`);
  const out = [enc.encode("%PDF-1.7\n5 0 obj\n<< /Filter /FlateDecode /Length 7 0 R >>\nstream\n"), page, enc.encode(`\nendstream\nendobj\n6 0 obj\n<< /Type /ObjStm /N 4 /First ${heads.length} /Filter /FlateDecode /Length ${objects.length} >>\nstream\n`), objects, enc.encode(`\nendstream\nendobj\n7 0 obj\n${page.length}\nendobj\n`)];
  return new Uint8Array(await new Blob(out).arrayBuffer());
}

test("packed objects, words made of pieces, and a sum far from the heads", async () => {
  const head = [[50, 700, "(Date)"], [110, 700, "(De) 20 (tails)"], [360, 700, "(Paid) -300 (out)"], [440, 700, "(Paid in)"]];
  const s = statement(await words(await packed([[50, 760, "(Statement for November 2026)"], ...head, [50, 680, "(4 Nov)"], [110, 680, "(CAFE \\(2\\) \\100 9.99)"], [370, 680, "(12) 10 (.50)"], [50, 660, "(5 Nov)"], [110, 660, "(Shop)"], [445, 660, "(7.00)"]])));
  assert.deepEqual(show(s), [["2026-11-04", -12.5, "CAFE (2) @ 9.99"], ["2026-11-05", 7, "Shop"]]);
  assert.throws(() => statement([{ page: 0, x: 0, x2: 9, y: 0, size: 9, text: "Hello" }]), (e) => /no list of payments/.test(e));
});

test("lines that do not lead to the printed balance are said to be off", async () => {
  const w = await words(file("coded"));
  assert.equal(statement(w.map((x) => (x.text === "22.00" ? { ...x, text: "25.00" } : x))).off, 3);
});

test("a payment that stands in Money already is found, and each one there stands for one payment", () => {
  const lines = [tx("2026-11-04", -38.2, "VIS BASKETTO STORES 0001 SAMPLETON"), tx("2026-11-06", -2.8, "TRAMLINE TRAVEL"), tx("2026-11-06", -2.8, "TRAMLINE TRAVEL"), tx("2026-11-09", -9, "GYMWHALE"), tx("2026-11-20", -5, "KIOSK"), tx("2026-11-21", -5, "Coffee corner")];
  const have = [tx("2026-11-04", -38.2, "Basketto"), tx("2026-11-06", -2.8, "Bus"), tx("2026-11-07", -9, "GYMWHALE LTD"), tx("2026-11-22", -5, "KIOSK"), tx("2026-11-20", -5, "PIX", { cur: "R$" }), tx("2026-11-19", -5, "Other place")];
  assert.deepEqual(already(lines, have).map((t) => (t ? [have.indexOf(t.tx), t.how] : null)), [[0, "sure"], [1, "likely"], null, [2, "likely"], [3, "perhaps"], null]);
  assert.deepEqual(already(lines, lines).map((t) => t !== null), lines.map(() => true), "the same statement again has nothing new");
  assert.deepEqual(seen([lines[0], tx("2026-12-01", 1, "x")], have), { "2026-11": 6, "2026-12": 0 });
});

test("a fare of Monday and one of Tuesday keep their ticks when the papers meet there", () => {
  const bus = (from, to) => Array.from({ length: to - from + 1 }, (_, i) => tx(`2026-12-${String(from + i).padStart(2, "0")}`, -2.8, "TRAMLINE TRAVEL"));
  assert.deepEqual(already(bus(12, 14), bus(7, 11)).map((x) => x?.how), ["perhaps", "perhaps", undefined]);
  assert.deepEqual(already(bus(10, 13), bus(7, 11)).map((x) => x?.how), ["sure", "sure", "perhaps", undefined]);
});

test("the year comes from the days at the top, however they stand", () => {
  const row = (y, ...cells) => cells.map(([x, text]) => ({ page: 0, x, x2: x + text.length * 5, y, size: 9, text }));
  const of = (...top) => statement([...top.flatMap((t, i) => row(800 - i * 20, [50, t])), ...row(700, [50, "Date"], [110, "Details"], [360, "Paid out"], [440, "Paid in"]), ...row(680, [50, "20 Nov"], [110, "SHOP"], [370, "5.00"])]).lines[0].date;
  for (const top of [["1 Nov - 30 Nov 2026"], ["1 Nov-30 Nov 2026"], ["26 Oct - 25 Nov 2026"], ["1 November 2026 to 30 November 2026"], ["1 Nov – 30 Nov 2026"], ["From 1 November 2026", "To 30 November 2026"], ["Start date 01/11/2026", "End date 30/11/2026"]]) assert.equal(of(...top), "2026-11-20", top.join());
  assert.equal(of("16-Dec-26"), "2026-11-20");
});

// Bank files that were downloaded: a CSV becomes lines, and only what Money lacks is offered. Everything here is made up.
import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { csv } from "../src/lib/money/csv.ts";
import { words } from "../src/lib/money/pdf.ts";
import { statement } from "../src/lib/money/statement.ts";
import { decide } from "../src/lib/money/waiting.ts";

const show = (s) => s.lines.map((l) => [l.date, l.amount, l.desc]);
const tx = (l) => ({ line: 0, raw: "", cat: "", ...l });

test("a list without names over it: day, words, sum", () => {
  const s = csv('\ufeff16/12/2026,"BASKETTO, ""THE"" SHOP",-1,238.20\r\n'.replace("-1,238.20", '"-1,238.20"') + "05/12/2026,ACME LTD,1450\r\n\r\n");
  assert.deepEqual(show(s), [["2026-12-16", -1238.2, 'BASKETTO, "THE" SHOP'], ["2026-12-05", 1450, "ACME LTD"]]);
  assert.deepEqual([s.from, s.to, s.off, s.account], ["2026-12-05", "2026-12-16", null, ""]);
});

test("a list with names, money out and in, and a balance that adds up", () => {
  const s = csv("My account\nDate;Description;Paid out;Paid in;Balance\n2026-12-01;TRAM;2.80;;97.20\n2026-12-02;ANA;;10.5;107.70\nTotal;;2.80;10.50;\n");
  assert.deepEqual([show(s), s.off], [[["2026-12-01", -2.8, "TRAM"], ["2026-12-02", 10.5, "ANA"]], 0]);
});

test("a file that is no list of payments says so", () => {
  for (const t of ["", "Name,Phone\nAna,020 1234", "16/12/2026,only words,here"]) assert.throws(() => csv(t), (e) => /^Life OS finds no/.test(e));
});

test("the statement says which account it is of", async () => {
  const s = statement(await words(new Uint8Array(fs.readFileSync(new URL("./statements/saver.pdf", import.meta.url)))));
  assert.equal(typeof s.account, "string");
});

const L = (n, month = "11") => Array.from({ length: n }, (_, i) => ({ date: `2026-${month}-${String(i + 1).padStart(2, "0")}`, amount: -(i + 1), desc: `SHOP ${"ABCDEFGHIJ"[i]}ODD` }));
const paper = (account, lines, saver = false) => ({ lines, account, saver, from: lines[0].date, to: lines.at(-1).date, off: 0 });
const have = L(8).map(tx);

test("the first look offers no old files of accounts he keeps out of Money", () => {
  const files = [{ id: "a", got: paper("Everyday", L(8)) }, { id: "b", got: paper("Student", L(3, "10")) }, { id: "c", got: paper("Everyday", L(4, "12")) }];
  const { offer, said } = decide(files, have, {}, true);
  assert.deepEqual(offer.map((o) => [o.id, o.many]), [["c", 4]]);
  assert.deepEqual(said, { a: { account: "Everyday", state: "in" }, b: { account: "Student", state: "out" } });
});

test("later a new file is offered once, not that of an account left out, and nothing that is there", () => {
  const looks = { a: { account: "Everyday", state: "in" }, b: { account: "Student", state: "out" } }, day = paper("Everyday", L(4, "12"));
  const files = [{ id: "c", got: day }, { id: "copy", got: day }, { id: "d", got: paper("Student", L(2, "12")) }, { id: "e", got: paper("", L(8)) }, { id: "f", got: paper("Holiday", L(2, "09")) }];
  const { offer, said } = decide(files, have, looks, false);
  assert.deepEqual(offer.map((o) => o.id), ["c", "f"]);
  assert.deepEqual(Object.entries(said).map(([k, v]) => [k, v.state]), [["copy", "in"], ["d", "out"], ["e", "in"]]);
});

test("with an empty Money the first file is offered, and of savings only its interest counts", () => {
  const save = [{ date: "2026-12-01", amount: 400, desc: "FROM ANA" }, { date: "2026-12-31", amount: 3.21, desc: "GROSS INTEREST" }];
  assert.deepEqual(decide([{ id: "s", got: paper("Saver", save, true) }], [], {}, true).offer.map((o) => o.many), [1]);
});

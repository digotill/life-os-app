// The payments of a list that a bank gives as a CSV, with or without a line of names over it. Harbour Bank UK writes none: day, words, sum.
// No Tauri or $lib imports, so node can test it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { p2 } from "./money-logic.ts";
// @ts-expect-error the same
import { dayAt, HEADS, iso, sum, type Statement } from "./statement.ts";

/** The cells of each line. A cell in quotes can hold commas, quotes (written twice) and line ends. */
function cells(text: string): string[][] {
  const out: string[][] = [[]], sep = [",", ";", "\t"].map((s) => ({ s, n: text.split("\n", 5).join("\n").split(s).length })).sort((a, b) => b.n - a.n)[0].s;
  let cell = "", quoted = false;
  const end = () => { out.at(-1)!.push(cell.trim()); cell = ""; };
  for (let i = 0; i < text.length; i++) {
    const c = text[i];
    if (quoted) { if (c !== '"') cell += c; else if (text[i + 1] === '"') { cell += c; i++; } else quoted = false; }
    else if (c === '"' && !cell.trim()) [cell, quoted] = ["", true];
    else if (c === sep) end();
    else if (c === "\n") { end(); out.push([]); }
    else if (c !== "\r") cell += c;
  }
  end();
  return out.filter((r) => r.some(Boolean));
}

/** `-1,234.5`, `12`, `(12)`, `12 DR` and `£3.00` as a number, null for anything else. */
function value(text = ""): number | null {
  const s = sum(text.replace(/\s/g, "").replace(/^([^\d.]*)([\d,]*)(?:\.(\d{0,2}))?(?=\D*$)/, (all, before, whole, pence) => (whole || pence ? `${before}${whole || 0}.${(pence ?? "").padEnd(2, "0")}` : all)));
  return s && (s.sign < 0 ? -s.n : s.n);
}
function day(text = ""): string {
  const d = dayAt(text);
  return d?.y ? iso(d.y, d.m, d.d) : "";
}

/** Throws one line for the page when it is no list of payments. */
export function csv(text: string): Statement {
  const rows = cells(text.replace(/^\ufeff/, "")), names = (r: string[]) => r.map((c) => HEADS.find(([, re]) => re.test(c.toLowerCase().replace(/gbp|[^a-z ]/g, " ").replace(/\s+/g, " ").trim()))?.[0]);
  const top = rows.findIndex((r) => { const n = names(r); return n.includes("date") && (n.includes("amount") || (n.includes("out") && n.includes("in"))); });
  const at = { date: 0, text: [1], amount: -1, out: -1, in: -1, balance: -1 };
  if (top >= 0) {
    const n = names(rows[top]);
    Object.assign(at, { date: n.indexOf("date"), text: n.flatMap((x, i) => (x === "text" ? [i] : [])), amount: n.indexOf("amount"), out: n.indexOf("out"), in: n.indexOf("in"), balance: n.indexOf("balance") });
  } else {
    // The first line whose sums are clear: a shop can be called "1234".
    const of = (r: string[]) => r.flatMap((c, i) => (i && value(c) !== null ? [i] : [])), r = rows.find((r) => { const n = of(r); return day(r[0]) && n.length && n.length < 3 && n[0] > 1; }), nums = r ? of(r) : [];
    if (!r) throw "Life OS finds no list of payments in this file.";
    [at.amount, at.balance] = [nums[0], nums[1] ?? -1];
    at.text = r.map((_, i) => i).slice(1, nums[0]);
  }
  const lines: Statement["lines"] = [], balances: (number | null)[] = [], list = rows.slice(top + 1), most = Math.max(at.amount, at.out, at.in);
  const cur = top < 0 ? -1 : rows[top].findIndex((c) => /^(currency( code)?|ccy)$/i.test(c));
  // A file that was cut halfway can end in "-1" of "-12.50": all other sums have their pence.
  const pence = (r: string[]) => /\.\d\d\D*$/.test(r[most] ?? ""), end = list.at(-1), cut = !/\n\s*$/.test(text) && list.length > 2 && end?.length === most + 1 && !!end[most] && !pence(end) && list.slice(0, -1).every(pence);
  let lost = 0, foreign = 0;
  for (const r of list) {
    const date = day(r[at.date]), out = value(r[at.out]), into = value(r[at.in]);
    const amount = at.amount >= 0 ? value(r[at.amount]) : p2(Math.abs(into ?? 0) - Math.abs(out ?? 0));
    if (cur >= 0 && r[cur] && !/^(gbp|£)$/i.test(r[cur])) { foreign++; continue; }
    // A line with a day and a sum that is none is said. One without a sum, such as "Opening balance", is no payment.
    const sums = [at.amount, at.out, at.in].filter((i) => i >= 0), odd = sums.some((i) => r[i] && value(r[i]) === null) || r.length <= Math.min(...sums);
    if ((cut && r === end) || (/\d/.test(r[at.date] ?? "") && (odd || (!date && amount)))) { lost++; continue; }
    if (!date || !amount) continue;
    lines.push({ date, amount, desc: at.text.map((i) => r[i]).filter(Boolean).join(" ").replace(/\s+/g, " ").trim() || "No name in the list" });
    balances.push(value(r[at.balance]));
  }
  if (!lines.length) throw "Life OS finds no payments in this file.";
  // Do the lines lead from one balance to the next, the oldest first or the newest first?
  const off = (l: typeof lines, b: typeof balances) => p2(l.reduce((a, x, i) => (i ? a + Math.abs(b[i]! - b[i - 1]! - x.amount) : a), 0));
  const whole = balances.length > 1 && balances.every((b) => b !== null), days = lines.map((l) => l.date).sort();
  const last = lines.length > 1 && (lines[0].date > lines.at(-1)!.date || (whole && off(lines.toReversed(), balances.toReversed()) < off(lines, balances))) ? 0 : -1;
  return { lines, from: days[0], to: days.at(-1)!, end: balances.at(last)!, off: whole ? Math.min(off(lines, balances), off(lines.toReversed(), balances.toReversed())) : null, saver: false, account: "", ...(lost && { lost }), ...(foreign && { foreign }) };
}

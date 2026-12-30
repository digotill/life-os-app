// What comes back, in one list: the bills of the plan, and what the bank lines show by themselves. No Tauri or $lib imports, so node can test it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { nextDue, until as newest, type Repeat } from "./books.ts";
// @ts-expect-error the same
import { addMonth, dueOn, eachMonth, low, monthOf, names, p2, pays, rowKey, utc, type Bill, type Plan, type Tx } from "./money-logic.ts";

/** `on`: the day it comes next. `last`: when it was paid last, "" when no line has it. `bill`: its line in the plan. `raw`: its name in the bank lines.
    `again`: paid after the user said it is gone. `missed`: the user said that it is still there, and its last day brought no payment. */
export type Coming = { key: string; name: string; raw: string; amount: number; every: string; on: string; last: string; was: number; since: string; bill?: Bill; again?: true; missed?: true };

/** "VIEWTUBE EXTRA" as people write it. A name with small letters stays. */
export const nice = (name: string) => (/\p{Ll}/u.test(name) ? name : name.toLowerCase().replace(/(^|[\s*/&.-])(\p{L})/gu, (_, a: string, b: string) => a + b.toUpperCase()).replaceAll("*", " ").replace(/\s+/g, " ").trim());
const LATE = 6 * 86400000;

/** The day after this one on which a bill comes. */
function next(b: Bill, today: string, last: string): string {
  if (b.every) { for (let m = monthOf(today), i = 0; i < 25; i++, m = addMonth(m, 1)) { const d = dueOn(b, m); if (d && d >= today) return d; } return b.next ?? ""; }
  const here = dueOn(b, monthOf(today))!, paid = monthOf(last) === monthOf(today);
  return here >= today && !paid ? here : dueOn(b, addMonth(monthOf(today), 1))!;
}

/** `list`: what comes, the next one first. `gone`: what did not come any more, or what he took off. `month`: what all of it takes from a month.
    `bills`: the list as bills, so every sum of the page counts the found ones too. comes.rs is the same for Overview. */
export function comes(p: Plan, found: Repeat[], txs: Tx[], today: string): { list: Coming[]; gone: Coming[]; month: number; bills: Bill[] } {
  const list: Coming[] = [], gone: Coming[] = [], until = newest(txs, today), out = txs.filter((t) => t.amount < 0 && !t.cur && t.date <= today);
  const said = new Map(p.back.filter((b) => b.what !== "trial").map((b) => [low(b.name), b])), taken = new Set<Repeat>();
  for (const b of p.bills) {
    const r = found.find((r) => !taken.has(r) && (names(r.name, b.name) || names(r.name, b.words ?? "") || names(r.cat, b.name)));
    if (r) taken.add(r);
    const last = out.reduce((a, t) => (t.date > a && pays(b, t) ? t.date : a), ""), word = said.get(low(r?.name ?? b.name));
    const missed = !b.every && !!last && utc(until) - utc(nextDue(last, last)) > LATE, still = word?.what === "keep" && word.date > last;
    const it: Coming = { key: rowKey("bill", b, p.bills), name: b.name, raw: r?.name ?? "", amount: b.amount, every: b.every || "every month", on: next(b, today, last), last, was: 0, since: r?.since ?? "", bill: b, ...(missed && still ? { missed: true } : {}) };
    (missed && !still ? gone : list).push(it);
  }
  for (const r of found) {
    if (taken.has(r)) continue;
    const word = said.get(low(r.name)), still = word?.what === "keep" && word.date > r.last, off = word?.what === "stop";
    const year = r.every === "every year", on = year ? `${Number(r.last.slice(0, 4)) + 1}${r.last.slice(4)}` : nextDue(r.last, today);
    const it: Coming = { key: `line:${r.name}:${r.since}`, name: nice(r.name), raw: r.name, amount: r.amount, every: r.every, on, last: r.last, was: r.was, since: r.since, ...(off && r.last > word.date ? { again: true } : {}), ...(r.gone && still ? { missed: true } : {}) };
    (off ? !it.again : r.gone && !still ? true : false) ? gone.push(it) : list.push(it);
  }
  const bills = [...list.flatMap((c) => c.bill ?? []), ...list.filter((c) => !c.bill).map((c): Bill => ({ line: -1, raw: "", name: c.name, amount: c.amount, day: Number(c.on.slice(8)), group: "", words: c.raw, ...(c.every === "every month" ? {} : { every: c.every, next: c.on }) }))];
  return { list: list.sort((a, b) => (a.on < b.on ? -1 : 1)), gone: gone.sort((a, b) => (a.last < b.last ? 1 : -1)), month: p2(bills.reduce((a, b) => a + eachMonth(b), 0)), bills };
}

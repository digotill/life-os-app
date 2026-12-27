// The months as a bank book: what was there at the start, what the lines did to it, and what was there at the end. And what the
// lines show by themselves: the money day by day, and payments that come back. No Tauri or $lib imports, so node can test it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { addMonth, billTx, byMonth, daysIn, flow, isInterest, isPassed, isSaving, isTransfer, low, monthOf, names, NONE, notSpent, p2, paydays, refundFor, utc, type Plan, type Tx } from "./money-logic.ts";

type Balance = { month: string; /** missing: it is that of the end of the month */ day?: string; amount: number; cur?: string };
type Typed = { name: string; months: Balance[]; words?: string[] };
/** An account that holds savings: its balance stands apart from the money for each day. The words are those of SAVERS in money.rs. */
export const isSaver = (name: string) => /saving|saver|\bisa\b|invest|premium bond|jonas|pension|\bsjp\b/i.test(name);
export const lastDay = (month: string) => `${month}-${daysIn(month)}`;

/** A balance at the end of `date`. `inside`: it was typed in the middle of that day, so some lines of the day can be later. */
export type Point = { date: string; amount: number; inside: boolean };
/** The balances of the accounts of each day, all of them together: only months for which each one has its balance. As `points` in twice.rs. */
export function typed(accounts: Typed[]): Point[] {
  const day = accounts.filter((a) => a.months.length && !isSaver(a.name) && !a.months.some((m) => m.cur));
  return (day[0]?.months ?? []).flatMap(({ month }) => {
    const each = day.map((a) => a.months.find((m) => m.month === month)).filter((b) => b !== undefined);
    if (each.length < day.length) return [];
    const date = each.map((b) => b.day ?? lastDay(month)).sort().at(-1)!;
    return [{ date, amount: p2(each.reduce((a, b) => a + b.amount, 0)), inside: each.some((b) => b.day) }];
  }).sort((a, b) => (a.date < b.date ? -1 : 1));
}

/** `checked`: a typed balance of its last day and the lines say the same. `counted`: from a typed balance, with the lines. `open`: the
    month is not over in the lines, so `off` is what they do not have yet. `off`: the lines and the typed balances differ by `off`,
    somewhere after the day `since` and up to `upTo`. `none`: no balance was ever typed that can tell. `on`: the day of `end`. */
export type Book = { month: string; start: number | null; end: number | null; on: string; state: "checked" | "counted" | "open" | "off" | "none"; off: number; since: string; upTo: string; gap: string };

const same = (a: number, b: number) => Math.abs(a - b) < 0.005;
/** What the lines did to the account of each day. The interest of the savings went into another one. */
const sum = (txs: Tx[]) => txs.reduce((a, t) => a + (t.cur || isInterest(t) ? 0 : t.amount), 0);

/** Every month from the first line or balance to the last. Start plus the lines of the month is its end, or the month says so.
    A second copy of a line (`twice`, from twice.rs) is in no sum. */
export function books(txs: Tx[], points: Point[], today: string): Map<string, Book> {
  const by = new Map<string, Book>(), all = txs.filter((t) => !t.twice).sort((a, b) => (a.date < b.date ? -1 : a.date > b.date ? 1 : 0)), lines = byMonth(all);
  const last = until(all, today), over = (m: string) => lastDay(m) <= last; // the lines go on to its last day or past it
  const ms = [...lines.keys(), ...points.map((p) => monthOf(p.date))].sort();
  if (!ms.length) return by;
  /** How many lines there are before a day. */
  const before = (d: string) => { const i = all.findIndex((t) => t.date >= d); return i < 0 ? all.length : i; };
  const next = (d: string) => `${d}~`; // comes after the day itself and before the next one
  // Only a balance of a day that the lines go on to can prove them. All lines of its day came before it, or fewer when it was typed at noon.
  const cuts = (p: Point) => { const hi = before(next(p.date)), lo = p.inside ? before(p.date) : hi; return Array.from({ length: hi - lo + 1 }, (_, i) => hi - i); };
  const known = points.filter((p) => p.date <= last).map((p) => ({ ...p, cuts: cuts(p), at: 0 })), wrong: { since: Point; upTo: Point; off: number }[] = [];
  known.forEach((p) => { p.at = p.cuts[0]; });
  known.slice(1).forEach((b, k) => {
    const a = known[k], need = b.amount - a.amount, from = k ? [a.at] : a.cuts;
    const fit = b.cuts.flatMap((y) => from.map((x) => [x, y])).find(([x, y]) => same(sum(all.slice(x, y)), need));
    if (fit) [a.at, b.at] = fit; else wrong.push({ since: a, upTo: b, off: p2(need - sum(all.slice(a.at, b.at))) });
  });
  /** What there was before a day: on from the last balance that came earlier, else back from the first. */
  const at = (d: string) => {
    const p = known.findLast((p) => p.date < d) ?? known[0], i = before(d);
    return p2(p.amount + (i >= p.at ? sum(all.slice(p.at, i)) : -sum(all.slice(i, p.at))));
  };
  const said = (p: Point) => (p.inside ? p.date : monthOf(p.date)), end = known.at(-1) && monthOf(known.at(-1)!.date);
  let value: number | null = null, gap = "", reach = last;
  for (let m = ms[0]; m <= ms.at(-1)!; m = addMonth(m, 1)) {
    const day = lastDay(m), b: Book = { month: m, start: value, end: null, on: over(m) ? day : reach, state: "open", off: 0, since: "", upTo: "", gap: "" };
    if (end && m <= end) {
      const bad = wrong.find((w) => w.since.date < day && w.upTo.date >= `${m}-01`);
      [b.start, b.end] = [at(`${m}-01`), at(next(day))];
      if (bad) Object.assign(b, { state: "off", off: bad.off, since: said(bad.since), upTo: said(bad.upTo) });
      else if (over(m)) b.state = known.some((p) => p.date === day) ? "checked" : "counted";
    } else {
      if (!lines.has(m) && over(m)) gap ||= m;
      b.gap = gap;
      b.end = value === null ? null : p2(value + sum(lines.get(m) ?? []));
      if (over(m)) b.state = value === null ? "none" : "counted";
      const p = points.find((p) => monthOf(p.date) === m); // newer than the lines, so it proves nothing, and it is what there is
      if (p) { if (b.end !== null) b.off = p2(p.amount - b.end); [b.end, b.on, reach] = [p.amount, p.date, p.date]; }
    }
    value = b.end;
    by.set(m, b);
  }
  return by;
}

/** Does this line move money into this account of savings, or out of it? Its own words tell, or else the name as a bank writes it:
    "St. Jonas's Fund" is "ST JONAS FUND" or "SJF". */
export function goesTo(a: Typed, t: Tx): boolean {
  if (t.cur || !isSaving(t)) return false;
  if (a.words?.length) return a.words.some((w) => names(t.desc, w));
  const plain = (s: string) => s.replace(/['’]s\b|['’.]/gi, ""), own = plain(a.name).split(/\s+/).filter(Boolean);
  return names(plain(t.desc), own.slice(0, 2).join(" ")) || (own.length > 2 && names(t.desc, own.map((w) => w[0]).join("")));
}
/** What is in an account of savings at the end of a day: the last typed balance, and each payment after its day. Null with none typed. */
export function estimate(a: Typed, txs: Tx[], day: string): { amount: number; from: Balance; on: string; paid: Tx[] } | null {
  const on = (b: Balance) => b.day ?? lastDay(b.month), from = a.months.findLast((b) => (b.day ?? b.month) <= day);
  if (!from) return null;
  const paid = from.cur ? [] : txs.filter((t) => !t.twice && t.date > on(from) && t.date <= day && goesTo(a, t));
  return { amount: p2(from.amount - paid.reduce((s, t) => s + t.amount, 0)), from, on: on(from), paid };
}

/** Lines that look like a second copy, by the days they stand on. The user is asked about each. */
export const doubts = (txs: Tx[]) => [...Map.groupBy(txs.filter((t) => t.maybe), (t) => t.maybe!)].map(([days, list]) => ({ from: days.slice(0, 10), to: days.slice(-10), list }));

export type Step = { day: number; value: number; tx: Tx | null };
/** The money at the end of each day of a month up to `last`, with the largest line of the day. With no known start it is what is
    left over, from 0: then savings and own accounts do not count, as in the large number. */
export function dayLine(txs: Tx[], start: number | null, last: number): Step[] {
  const mine = txs.filter((t) => !t.cur && !isInterest(t) && (start !== null || !notSpent(t) || refundFor(t.cat)));
  const day = Map.groupBy(mine, (t) => Number(t.date.slice(8)));
  let value = start ?? 0;
  return Array.from({ length: last }, (_, i) => {
    const l = day.get(i + 1) ?? [];
    value = p2(value + sum(l));
    return { day: i + 1, value, tx: l.reduce<Tx | null>((a, t) => (!a || Math.abs(t.amount) > Math.abs(a.amount) ? t : a), null) };
  });
}

export type Due = { day: number; name: string; amount: number; /** its day has passed, and no line paid it */ late?: true };
/** What the plan still expects this month: bills that no line has paid yet and pay that is not there, in order of their day. What is
    late comes today. `lines`: the day the lines go on to. `value`: the day of the balance that the line starts from; a bill of a day
    between the two may be in that balance already, so it is left out. */
export function coming(p: Plan, txs: Tx[], today: string, lines = until(txs, today), value = lines): Due[] {
  const month = monthOf(today), now = Number(today.slice(8)), end = daysIn(month), of = (day: number) => `${month}-${String(day).padStart(2, "0")}`;
  const open = (d: string) => d >= today || d > value || d <= lines;
  const bills = p.bills.flatMap((b): Due[] => {
    const day = Math.min(b.day, end);
    return billTx(b, txs) || !open(of(day)) ? [] : [{ day: Math.max(day, now), name: b.name, amount: -b.amount, ...(day < now ? { late: true } : {}) }];
  });
  // Pay of a day that the lines have is there, or it did not come: only a day after them is still open.
  const came = (d: string, amount: number) => txs.some((t) => !t.cur && !notSpent(t) && Math.abs(utc(t.date) - utc(d)) <= 3 * 86400000 && t.amount >= amount * 0.5 && t.amount <= amount * 2);
  const pay = p.income.flatMap((i) => paydays(i, month).filter((d) => (d >= today || (d > value && d > lines)) && !came(d, i.amount)).map((d): Due => ({ day: Math.max(Number(d.slice(8)), now), name: i.name, amount: i.amount, ...(d < today ? { late: true } : {}) })));
  return [...bills, ...pay].sort((a, b) => a.day - b.day);
}

/** Is a payment that comes back one of the bills? */
export const planned = (r: Repeat, p: Plan) => p.bills.some((b) => names(r.name, b.name) || names(r.cat, b.name));

/** The place in a bank line: "VIS BASKETTO STORES 3372 LONDON" is "BASKETTO STORES". */
export function place(desc: string): string {
  const words = desc.trim().split(/\s+/).filter((w, i, all) => !(i < all.length - 1 && /^(vis|cr|bp|dd|so|obp|atm|tfr|int'l|card|\)\)\))$/i.test(w)));
  const n = words.findIndex((w, i) => i > 0 && /[\d…]/.test(w));
  return words.slice(0, n < 0 ? 4 : Math.min(n, 4)).join(" ") || desc.trim();
}

export type Repeat = { name: string; amount: number; day: number; since: string; last: string; cat: string; was: number };
/** Payments that come back each month: the same place in three months in a row or more, one line in each, about the same day and
    sum, and the last no longer ago than a month and a half. `was` is the first sum when it was another. */
export function repeats(txs: Tx[]): Repeat[] {
  const until = txs.reduce((a, t) => (t.date > a ? t.date : a), "");
  const by = Map.groupBy(txs.filter((t) => !t.cur && t.amount < 0 && !notSpent(t)), (t) => low(place(t.desc)));
  return [...by.values()].flatMap((all) => {
    const l = all.toSorted((a, b) => (a.date < b.date ? -1 : 1)), last = l.at(-1)!;
    let i = l.length - 1; // back over the months in which it came as it does now
    while (i > 0) {
      const gap = (utc(l[i].date) - utc(l[i - 1].date)) / 86400000, ratio = l[i - 1].amount / l[i].amount;
      if (gap < 24 || gap > 38 || ratio < 0.7 || ratio > 1.3) break;
      i--;
    }
    const run = l.slice(i);
    if (run.length < 3 || run.length < all.filter((t) => t.date >= run[0].date).length || (utc(until) - utc(last.date)) / 86400000 > 45) return [];
    const was = -run[0].amount, amount = -last.amount;
    return [{ name: place(last.desc), amount, day: Number(last.date.slice(8)), since: run[0].date, last: last.date, cat: last.cat, was: same(was, amount) ? 0 : was }];
  }).sort((a, b) => b.amount - a.amount);
}

/** For each of the kinds that took the most, up to four, where that was: "Groceries: mostly BASKETTO STORES". */
export function where(txs: Tx[], kinds: { name: string; amount: number }[]): { name: string; text: string }[] {
  const out = txs.filter((t) => !t.cur && t.amount < 0 && !notSpent(t));
  return kinds.filter((k) => k.amount > 0 && k.name !== NONE).sort((a, b) => b.amount - a.amount).slice(0, 4).flatMap((k) => {
    const mine = out.filter((t) => low(t.cat) === low(k.name));
    if (!mine.length) return [];
    const [name, most] = [...Map.groupBy(mine, (t) => place(t.desc))].sort(([, a], [, b]) => sum(a) - sum(b))[0], times = most.length > 1 ? `, ${most.length} times` : "";
    return [{ name: k.name, text: most.length === mine.length ? `all at ${name}${times}` : `${sum(most) * 2 <= sum(mine) ? "mostly" : "the most"} at ${name}${times}` }];
  });
}

/** The sum of a month in words that add up: start, what each thing did, end. Parts of 0 are left out. */
export function equation(txs: Tx[]): { name: string; amount: number }[] {
  const f = flow(txs);
  return [
    { name: "came in", amount: f.moneyIn }, { name: "from savings", amount: f.fromSaved }, { name: "spent", amount: p2(f.refunds - f.out) },
    { name: "to savings", amount: -f.saved }, { name: "moved", amount: p2(f.transfersIn - f.transfersOut) }, { name: f.passedIn > f.passedOut ? "still to pass on" : "passed on", amount: p2(f.passedIn - f.passedOut) },
  ].filter((p) => p.amount);
}
export const moves = (txs: Tx[]) => txs.filter(isTransfer).sort((a, b) => (a.date < b.date ? 1 : -1));
export const passed = (txs: Tx[]) => txs.filter(isPassed).sort((a, b) => (a.date < b.date ? 1 : -1));
export const daysLeft = (d: string, today: string) => Math.round((utc(d) - utc(today)) / 86400000);
export const until = (txs: Tx[], today: string) => txs.reduce((a, t) => (t.date > a && t.date <= today ? t.date : a), "");

// The months as a bank book: what was there at the start, what the lines did to it, and what was there at the end. And what the
// lines show by themselves: the money day by day, and payments that come back. No Tauri or $lib imports, so node can test it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { addMonth, billTx, byMonth, dueOn, daysIn, eachMonth, flow, isInterest, isPassed, isSaving, isTransfer, low, monthOf, names, NONE, notSpent, p2, paydays, pays, perYear, refundFor, setAside, spending, utc, type Bill, type Earn, type Tx } from "./money-logic.ts";

type Balance = { month: string; /** missing: it is that of the end of the month */ day?: string; amount: number; cur?: string };
type Typed = { name: string; months: Balance[]; words?: string[]; /** its file says so, whatever its name is */ saver?: boolean };
/** An account that holds savings: its balance stands apart from the money for each day. The words are those of `saver` in twice.rs. */
export const isSaver = (a: { name: string; saver?: boolean }) => !!a.saver || /saving|saver|\bisa\b|invest|premium bond|jonas|pension|\bsjp\b/i.test(a.name);
export const lastDay = (month: string) => `${month}-${daysIn(month)}`;

/** A balance at the end of `date`. `inside`: it was typed in the middle of that day, so some lines of the day can be later. */
export type Point = { date: string; amount: number; inside: boolean };
/** The balances of the accounts of each day, all of them together: only months for which each one has its balance. As `points` in twice.rs. */
export function typed(accounts: Typed[]): Point[] {
  const day = accounts.filter((a) => a.months.length && !isSaver(a) && !a.months.some((m) => m.cur));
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
  const by = new Map<string, Book>(), all = txs.filter((t) => !t.twice && !t.cash).sort((a, b) => (a.date < b.date ? -1 : a.date > b.date ? 1 : 0)), lines = byMonth(all);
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

/** The words by which a bank line names this account, "" when it does not. Its own words tell, or else the name as a bank writes it:
    "St. Jonas's Fund" is "ST JONAS FUND" or "SJF". */
function named(a: Typed, desc: string): string {
  if (a.words?.length) return a.words.find((w) => names(desc, w)) ?? "";
  const plain = (s: string) => s.replace(/['’]s\b|['’.]/gi, ""), own = plain(a.name).split(/\s+/).filter(Boolean), two = own.slice(0, 2).join(" "), first = own.map((w) => w[0]).join("");
  return names(plain(desc), two) ? two : own.length > 2 && names(desc, first) ? first : "";
}
/** Does this line move money into this account of savings, or out of it? */
export const goesTo = (a: Typed, t: Tx) => !t.cur && isSaving(t) && !!named(a, t.desc);
/** Money that went into this account of savings and is marked as somebody else's: with one yes it is his. */
export function notHis(a: Typed, txs: Tx[]): { line: Tx; words: string; total: number } | null {
  const l = txs.filter((t) => t.amount < 0 && !t.cur && !t.twice && isPassed(t) && named(a, t.desc));
  return l.length ? { line: l[0], words: named(a, l[0].desc), total: p2(-sum(l)) } : null;
}
/** Pay that comes each month and is marked as a move or as passed on: the user is asked once whether it is income. */
export function maybePay(txs: Tx[], said: string[], today: string): { line: Tx; words: string; name: string; amount: number } | null {
  const now = monthOf(until(txs, today)), last = [0, 1, 2, 3].map((n) => addMonth(now, -n));
  const by = Map.groupBy(txs.filter((t) => t.amount > 0 && !t.cur && !t.twice && (isTransfer(t) || isPassed(t)) && /\b(salary|wages|payroll)\b/i.test(t.desc)), (t) => low(brand(t.desc)));
  for (const l of by.values()) {
    const line = l.reduce((a, t) => (t.date > a.date ? t : a)), words = brand(line.desc);
    if (last.filter((m) => l.some((t) => monthOf(t.date) === m)).length >= 3 && !said.some((s) => low(s) === low(words))) return { line, words, name: words.replace(/\s*\b(salary|wages|payroll)\b.*$/i, "") || words, amount: line.amount };
  }
  return null;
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

export type Due = { day: number; name: string; amount: number; /** its day has passed, and no line paid it */ late?: true };
/** What the plan still expects this month: bills that no line has paid yet and pay that is not there, in order of their day. What is
    late comes today. `lines`: the day the lines go on to. `value`: the day of the balance that the line starts from; a bill of a day
    between the two may be in that balance already, so it is left out. */
export function coming(p: { bills: Bill[]; income: { name: string; amount: number; every: string; next: string }[] }, txs: Tx[], today: string, lines = until(txs, today), value = lines): Due[] {
  const month = monthOf(today), now = Number(today.slice(8)), end = daysIn(month), of = (day: number) => `${month}-${String(day).padStart(2, "0")}`;
  const open = (d: string) => d >= today || d > value || d <= lines;
  const bills = p.bills.flatMap((b): Due[] => {
    const on = dueOn(b, month);
    if (!on) return [];
    const day = Math.min(Number(on.slice(8)), end);
    return billTx(b, txs) || !open(of(day)) ? [] : [{ day: Math.max(day, now), name: b.name, amount: -b.amount, ...(day < now ? { late: true } : {}) }];
  });
  // Pay of a day that the lines have is there, or it did not come: only a day after them is still open.
  const came = (d: string, amount: number) => txs.some((t) => !t.cur && !notSpent(t) && Math.abs(utc(t.date) - utc(d)) <= 3 * 86400000 && t.amount >= amount * 0.5 && t.amount <= amount * 2);
  const pay = p.income.flatMap((i) => paydays(i, month).filter((d) => (d >= today || (d > value && d > lines)) && !came(d, i.amount)).map((d): Due => ({ day: Math.max(Number(d.slice(8)), now), name: i.name, amount: i.amount, ...(d < today ? { late: true } : {}) })));
  return [...bills, ...pay].sort((a, b) => a.day - b.day);
}

/** The place in a bank line: "VIS BASKETTO STORES 3372 LONDON" is "BASKETTO STORES". */
export function place(desc: string): string {
  // Only the codes before it go: without the "CARD" of "BIRTHDAY CARD SHOP" a rule for the place would fit no line.
  const all = desc.trim().split(/\s+/), from = all.findIndex((w, i) => i === all.length - 1 || !/^(vis|cr|bp|dd|so|obp|atm|tfr|int'l|card|\)\)\))$/i.test(w)), words = all.slice(from);
  const n = words.findIndex((w, i) => i > 0 && /[\d…]/.test(w));
  return words.slice(0, n < 0 ? 4 : Math.min(n, 4)).join(" ") || desc.trim();
}

/** `was`: the first sum when it was another. `every`: "every month" or "every year". `gone`: its day has passed in the lines and it did not come. */
export type Repeat = { name: string; amount: number; day: number; since: string; last: string; cat: string; was: number; every: string; gone: boolean };
/** The place of a payment that comes back, without what is new in it each time: "INT'L 0012345678 BRAINY* HELPER" and "Prime*2K4RT7". */
export function brand(desc: string): string {
  const words = desc.replace(/(\S)\*\S.*$/, "$1").trim().split(/\s+/), from = words.findIndex((w) => !/^(vis|cr|bp|dd|so|obp|atm|tfr|int'l|card|\)\)\)|…?\d{3,})$/i.test(w));
  return place(words.slice(Math.max(0, from)).join(" ")) || place(desc);
}
const DAY = 86400000, apart = (a: Tx, b: Tx) => (utc(a.date) - utc(b.date)) / DAY, like = (a: Tx, b: Tx) => b.amount / a.amount >= 0.7 && b.amount / a.amount <= 1.3;
/** A bank can take a payment some days late: after this many days without it, it is gone. */
const LATE = 6, FORGET = 75;
/** Payments that come back: the same place in three months in a row or more, one line in each, about the same day and sum. Two are enough for
    a kind that says so itself, "Subscriptions", and there other payments to that place do no harm. Or once a year, two years in a row.
    One that stopped stays for some weeks as `gone`, and so does one whose last payment came back. */
export function repeats(all: Tx[]): Repeat[] {
  const txs = all.filter((t) => !t.cash);
  const until = txs.reduce((a, t) => (t.date > a ? t.date : a), "");
  const by = Map.groupBy(txs.filter((t) => !t.cur && t.amount < 0 && !notSpent(t)), (t) => low(brand(t.desc)));
  const repaid = (p: Tx) => txs.some((t) => !t.cur && t.date >= p.date && t.amount >= -p.amount * 0.5 && t.amount <= -p.amount + 0.005 && names(t.desc, brand(p.desc)));
  const say = (run: Tx[], every: string): Repeat[] => { // the newest first
    const last = run[0], first = run.at(-1)!, due = every === "every year" ? `${Number(last.date.slice(0, 4)) + 1}${last.date.slice(4)}` : nextDue(last.date, last.date), late = (utc(until) - utc(due)) / DAY;
    return late > FORGET - 30 ? [] : [{ name: brand(last.desc), amount: -last.amount, day: Number(last.date.slice(8)), since: first.date, last: last.date, cat: last.cat, was: same(first.amount, last.amount) ? 0 : -first.amount, every, gone: late > LATE || repaid(last) }];
  };
  return [...by.values()].flatMap((all) => {
    const l = all.toSorted((a, b) => (a.date < b.date ? 1 : -1));
    if (l.length > 1 && l.every((t, i) => !i || (Math.abs(apart(l[i - 1], t) - 365) < 16 && like(l[i - 1], t)))) return say(l, "every year");
    if (/subscri|membership/i.test(l[0].cat)) {
      const used = new Set<Tx>();
      return l.flatMap((t) => {
        if (used.has(t)) return [];
        const run = [t];
        for (let next: Tx | undefined = t; next; ) {
          const at = run.at(-1)!;
          next = l.filter((x) => !used.has(x) && apart(at, x) >= 24 && apart(at, x) <= 38 && like(at, x)).sort((a, b) => Math.abs(a.amount - at.amount) - Math.abs(b.amount - at.amount) || Math.abs(apart(at, a) - 30) - Math.abs(apart(at, b) - 30))[0];
          if (next) run.push(next);
        }
        if (run.length < 2) return [];
        for (const x of run) used.add(x);
        return say(run, "every month");
      });
    }
    let i = 0; // back over the months in which it came as it does now
    while (i + 1 < l.length && apart(l[i], l[i + 1]) >= 24 && apart(l[i], l[i + 1]) <= 38 && like(l[i], l[i + 1])) i++;
    const run = l.slice(0, i + 1);
    return run.length < 3 || run.length < l.filter((t) => t.date >= run.at(-1)!.date).length ? [] : say(run, "every month");
  }).sort((a, b) => b.amount - a.amount);
}

/** The day a payment comes next: a month after the last one, or the first such day from today on. The 31st is the last day of a short month. */
export function nextDue(last: string, today: string): string {
  const day = Number(last.slice(8));
  for (let m = addMonth(monthOf(last), 1); ; m = addMonth(m, 1)) {
    const d = `${m}-${String(Math.min(day, daysIn(m))).padStart(2, "0")}`;
    if (d >= today) return d;
  }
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
    { name: "came in", amount: f.moneyIn }, { name: "from savings", amount: f.fromSaved }, { name: f.refunds > f.out ? "paid back" : "spent", amount: p2(f.refunds - f.out) },
    { name: "to savings", amount: -f.saved }, { name: "moved", amount: p2(f.transfersIn - f.transfersOut) }, { name: f.passedIn > f.passedOut ? "still to pass on" : "passed on", amount: p2(f.passedIn - f.passedOut) },
  ].filter((p) => p.amount);
}
export const moves = (txs: Tx[]) => txs.filter(isTransfer).sort((a, b) => (a.date < b.date ? 1 : -1));
export const passed = (txs: Tx[]) => txs.filter(isPassed).sort((a, b) => (a.date < b.date ? 1 : -1));
export const daysLeft = (d: string, today: string) => Math.round((utc(d) - utc(today)) / 86400000);
export const until = (txs: Tx[], today: string) => txs.reduce((a, t) => (t.date > a && t.date <= today && !t.cash ? t.date : a), "");

/** Until when the money of each day is enough. The speed is that of the last 30 days in the lines, with the bills as they take from a month, what goes into savings in
    a month (of the last 90 days), and pay that comes each month or more often. `end`: "" when it does not run out within a year. `next`: the next student
    payment, "" when nobody knows. `less`: so much less a day would reach it. Null when the lines are too few or too old to tell. */
export function lasting(txs: Tx[], bills: Bill[], income: Earn[], held: number, on: string, today: string): { end: string; next: string; less: number } | null {
  const last = until(txs, today), plus = (d: string, n: number) => new Date(utc(d) + n * DAY).toISOString().slice(0, 10), from = plus(last || today, -29);
  if (!last || held <= 0 || daysLeft(today, last) > 45 || !txs.some((t) => t.date <= from)) return null;
  const recent = txs.filter((t) => t.date >= from && t.date <= today && !t.twice), back = recent.filter((t) => !t.cur && refundFor(t.cat) && !bills.some((b) => pays(b, t)));
  const span = Math.min(90, daysLeft(last, txs.reduce((a, t) => (t.date < a ? t.date : a), last)) + 1), near = txs.filter((t) => t.date >= plus(last, 1 - span) && t.date <= today && !t.twice);
  const cost = (-sum(spending(recent, bills)) - sum(back)) / 30 + bills.reduce((a, b) => a + eachMonth(b), 0) * 12 / 365 + setAside(near, bills) / span;
  const pay = income.reduce((a, i) => a + (perYear(i.every) >= 12 ? i.amount * perYear(i.every) : 0), 0) / 365, speed = cost - pay;
  const days = speed > 0 ? Math.floor(held / speed) : Infinity, end = days > 365 ? "" : plus(on, days);
  const next = income.filter((i) => perYear(i.every) === 3 && i.next > today).map((i) => i.next).sort()[0] ?? "";
  return { end: end && end < today ? today : end, next, less: end && next && end < next ? Math.ceil(speed - held / daysLeft(next, on)) : 0 };
}

/** What is in all accounts of savings on this day, as far as he typed what was in them. */
export const savedIn = (accounts: Typed[], txs: Tx[], day: string) => p2(accounts.filter(isSaver).reduce((n, a) => { const e = estimate(a, txs, day); return n + (e && !e.from.cur ? e.amount : 0); }, 0));

/** What he put into an account of savings: each month, the newest first, what came back taken off, and all of it. */
export function putIn(a: Typed, txs: Tx[]): { total: number; since: string; months: { month: string; amount: number }[] } {
  const mine = txs.filter((t) => !t.twice && goesTo(a, t)), by = byMonth(mine);
  const months = [...by].map(([month, l]) => ({ month, amount: p2(-sum(l)) })).sort((x, y) => (x.month < y.month ? 1 : -1));
  return { total: p2(-sum(mine)), since: months.at(-1)?.month ?? "", months };
}

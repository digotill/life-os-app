// Pure money maths for the Money page. No Tauri or $lib imports, so node can test it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fmtNum } from "../fmt.ts";

/** `cur` is "R$" for a line in reais. Such a line is listed, but no sum has it: there is no rate for that day. */
/** `guess`: nobody said this label. `own`: the label is for this line alone, not for its place. `twice`: a second copy, in no sum.
    `maybe`: it looks like one, and these are the days of all that do (twice.rs). */
export type Tx = { line: number; raw: string; date: string; amount: number; desc: string; cat: string; cur?: string; guess?: boolean; own?: boolean; twice?: boolean; maybe?: string; /** no account and no statement has it */ cash?: boolean };
export type Income = { line: number; raw: string; name: string; amount: number; every: string; next: string };
export type Bill = { line: number; raw: string; name: string; amount: number; day: number; group: string;
  /** how often, when that is not each month, and a day on which it comes */ every?: string; next?: string; /** the bank writes it like this */ words?: string };
export type Cat = { line: number; raw: string; name: string; amount: number };
/** What the user said about a payment that comes back, on `date`. For a trial that is its last day. */
export type Back = { line: number; raw: string; name: string; what: string; date: string };
/** What comes in, from year.rs: typed in the plan, or `found` in the lines. `last`: when it came last. */
export type Earn = { name: string; amount: number; every: string; next: string; year: number; found: boolean; last: string };
export type Year = { list: Earn[]; total: number; /** a twelfth: the most a month may cost */ month: number };
export type Plan = { income: Income[]; bills: Bill[]; plan: Cat[]; savings: number; back: Back[] };
/** the user's own Cashflow.xlsx. `months` says which month stands in which column: `2026-09`, `09` without a year, "" when the sheet does not say. */
export type Sheet = { kinds: { name: string; target: number | null; months: (number | null)[] }[]; sources: string[]; months: string[] };

/** The text of a money.md plan line, as the page adds and edits it. A typed dot would split a field, so it becomes a dash. */
const dash = (s: string) => s.replace(/\s*·\s*/g, " - ").trim();
export const incomeText = (name: string, amount: number, every: string, next: string) => [dash(name), `£${amount}`, dash(every) || (next && "once"), next && `next ${next}`].filter(Boolean).join(" · ");
/** `more`: a bill that does not come each month has a day it comes next, and `words` is how the bank writes its name. */
export const billText = (name: string, amount: number, day: number, group: string, more: { every?: string; next?: string; words?: string } = {}) => {
  const when = more.every && more.next ? `${dash(more.every)}, next ${more.next}` : `day ${Math.min(31, Math.max(1, Math.round(day) || 1))}`;
  return [dash(name), `£${amount}`, when, dash(group), more.words && `as ${dash(more.words)}`].filter(Boolean).join(" · ");
};
export const catText = (name: string, amount: number) => `${dash(name)} · £${amount}`;

/** Names a line of money.md for a form that stands open: what it says, and which one it is of those that say the same. */
export const rowKey = (kind: string, r: { line: number; raw: string }, all: { line: number; raw: string }[]) => `${kind}:${r.raw}:${all.filter((x) => x.raw === r.raw && x.line < r.line).length}`;

export const monthOf = (d: string) => d.slice(0, 7);
export const addMonth = (m: string, n: number) => {
  const t = Number(m.slice(0, 4)) * 12 + Number(m.slice(5, 7)) - 1 + n;
  return `${Math.floor(t / 12)}-${String((t % 12) + 1).padStart(2, "0")}`;
};
export const daysIn = (m: string) => new Date(Date.UTC(Number(m.slice(0, 4)), Number(m.slice(5, 7)), 0)).getUTCDate();
const iso = (t: number) => new Date(t).toISOString().slice(0, 10);
export const utc = (d: string) => Date.parse(d + "T00:00:00Z");

/** "15", "15th" or "the 15th". Null for all else. */
export function readDayOfMonth(text: string): number | null {
  const n = Number(/^(?:the )?(\d{1,2})(?:st|nd|rd|th)?$/i.exec(text.trim())?.[1] ?? 0);
  return n >= 1 && n <= 31 ? n : null;
}

/** The choices for how often pay comes. The file can say it in other words, see `stepOf`. */
export const EVERY = ["every week", "every 2 weeks", "every 4 weeks", "every month", "once"];
const COUNT: Record<string, number> = { other: 2, second: 2, two: 2, bi: 2, third: 3, three: 3, fourth: 4, four: 4, five: 5, six: 6, twelve: 12 };
/** "every 2 weeks", "every other week", "4-weekly" or "biweekly" as a number of weeks or months. Null when it says neither. */
export function stepOf(every: string): { n: number; months: boolean } | null {
  const m = /(?:\b(\d+)(?:st|nd|rd|th)?|\b(other|second|two|bi|third|three|fourth|four|five|six|twelve))?[\s-]*(fortnight|week|month|quarter|year|annual)/i.exec(every);
  if (!m || /\b(twice|\d+ times)\b/i.test(every)) return null; // twice a month is on no day that it says
  const unit = m[3].toLowerCase(), n = (m[1] ? Number(m[1]) : m[2] ? COUNT[m[2].toLowerCase()] : 1) || 1;
  return { n: n * ({ fortnight: 2, quarter: 3, year: 12, annual: 12 }[unit] ?? 1), months: !/week|fortnight/.test(unit) };
}

/** Student finance comes at the start of each term, so its months are not even: only the next one is known. */
export const TERMS = "3 times a year";
/** How many times a year: `every 2 weeks` is 26, `3 times a year` 3, and 0 for `once`. As `per_year` in year.rs. */
export function perYear(every: string): number {
  const times = /(\d+) times a (year|month|week)/i.exec(every), step = stepOf(every);
  if (times) return Number(times[1]) * { year: 1, month: 12, week: 52 }[times[2].toLowerCase() as "year"];
  return step ? (step.months ? 12 : 52) / step.n : 0;
}

/** The paydays of one month. `every 2 weeks` steps in days from `next`; `every month` keeps the day of month; `once` is that day alone. */
export function paydays(i: { every: string; next: string }, month: string): string[] {
  if (!/^\d{4}-\d{2}-\d{2}$/.test(i.next)) return [];
  if (/^(once)?$|\btimes\b/i.test(i.every.trim())) return monthOf(i.next) === month ? [i.next] : [];
  const step = stepOf(i.every);
  if (!step) return [];
  const { n, months } = step;
  if (!months) {
    const step = n * 7 * 86400000, first = utc(month + "-01"), last = utc(`${month}-${String(daysIn(month)).padStart(2, "0")}`);
    let t = utc(i.next);
    if (t < first) t += Math.ceil((first - t) / step) * step;
    else t -= Math.floor((t - first) / step) * step;
    const out: string[] = [];
    for (; t <= last; t += step) out.push(iso(t));
    return out;
  }
  // Months: every n months from the month of `next`, on the same day (short months use their last day).
  const gap = Number(month.slice(0, 4)) * 12 + Number(month.slice(5, 7)) - (Number(i.next.slice(0, 4)) * 12 + Number(i.next.slice(5, 7)));
  if (gap % n !== 0) return [];
  return [`${month}-${String(Math.min(Number(i.next.slice(8, 10)), daysIn(month))).padStart(2, "0")}`];
}

/** A typed amount: "12,50" and "1.234,56" as well as "1,650" and "£1,234.56". NaN for all else, also for "1.234": it could
    mean 1234 or 1.23. An amount in reais is one only where `cur` asks for them. The files are read by money.rs in the same way. */
export function readAmount(text: string, cur = ""): number {
  let t = text.replace(/\u2212/g, "-").replace(/\s/g, "").replace(cur === "R$" ? /^(-?)R\$/i : /^(-?)£/, "$1");
  const sign = t.startsWith("-") ? -1 : 1;
  t = t.replace(/^[-+]/, "");
  const m = /^(\d+|\d{1,3}(?:,\d{3})+)(?:\.(\d{1,2}))?$/.exec(t) ?? /^(\d+|\d{1,3}(?:\.\d{3})+)(?:,(\d{1,2}))?$/.exec(t);
  if (!m || (!cur && /^\d{1,3}\.\d{3}$/.test(t))) return NaN;
  return sign * Number(`${m[1].replace(/[.,]/g, "")}.${m[2] ?? 0}`);
}

/** Small letters without accents. */
export const plain = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
/** Are these words in the text, whole and one after the other? "Rent" is not in "Current Goods". As `names` in money.rs. */
export function names(text: string, words: string): boolean {
  const of = (s: string) => ` ${plain(s).split(/[^\p{L}\p{N}]+/u).filter(Boolean).join(" ")} `;
  return of(words).trim() !== "" && of(text).includes(of(words));
}
/** Does this line pay the bill? Its kind has the name of the bill, or its words have it and the sum is about that of the bill: £3 at
    "Gym cafe" does not pay the gym. As `pays` in money.rs. */
export const pays = (b: Bill, t: Tx) => names(refundFor(t.cat) || t.cat, b.name) || ((names(t.desc, b.name) || names(t.desc, b.words ?? "")) && Math.abs(t.amount) >= b.amount * 0.5 && Math.abs(t.amount) <= b.amount * 2);
/** The money-out line of these that paid a bill. */
export const billTx = (b: Bill, txs: Tx[]) => txs.find((t) => t.amount < 0 && pays(b, t));
/** The day of this month on which a bill comes, null when it does not: one that comes once a year. */
export function dueOn(b: Bill, month: string): string | null {
  if (b.every && b.next) return paydays({ every: b.every, next: b.next }, month)[0] ?? null;
  return `${month}-${String(Math.min(b.day, daysIn(month))).padStart(2, "0")}`;
}
/** What it takes from each month: a yearly one a twelfth. */
export const eachMonth = (b: Bill) => (b.every ? (b.amount * perYear(b.every)) / 12 : b.amount);
const isBill = (t: Tx, bills: Bill[]) => bills.some((b) => pays(b, t));

/** Savings (St. Jonas's Fund) and moves between the user's own accounts: money out of the account, never spending. rules.md gives the lines these names. */
export const low = (s: string) => s.trim().toLowerCase();
export const isSaving = (t: Tx) => low(t.cat) === "savings", isTransfer = (t: Tx) => low(t.cat) === "transfers";
/** `Passed on`: it came in and went on to an account outside that rules.md names. `Savings interest` stays in the savings account:
    it never was in the account of each day. */
export const isPassed = (t: Tx) => low(t.cat) === "passed on", isInterest = (t: Tx) => low(t.cat) === "savings interest";
/** The labels that are neither money earned nor money spent. */
export const ASIDE = ["savings", "transfers", "passed on", "savings interest"];
export const notSpent = (t: Tx) => ASIDE.includes(low(t.cat)) || !!refundFor(t.cat);
export const NONE = "Uncategorised";
/** Each name once, however it is spelled. His plan can have a kind two times, or one called Savings, which is a choice of its own too. */
export const once = (names: string[]) => names.filter((n, i) => names.findIndex((x) => low(x) === low(n)) === i);
/** Sums by category. "transport" and "Transport" are one, with the spelling that came first. */
class Sums {
  private at = new Map<string, string>();
  all = new Map<string, number>();
  add(cat: string, n: number) {
    const k = low(cat);
    if (!this.at.has(k)) this.at.set(k, cat.trim());
    const name = this.at.get(k)!;
    this.all.set(name, (this.all.get(name) ?? 0) + n);
  }
}
const inPounds = (txs: Tx[]) => txs.filter((t) => !t.cur);
/** A refund rule in rules.md (`- Mum → Refund: Transport`) gives a line the category `Refund: Transport`: money given back for
    Transport. It is not money in; it lowers what Transport cost. Returns the category it pays back, "" for any other line. */
export const refundFor = (cat: string) => /^refunds?\s*:\s*(.+)$/i.exec(cat)?.[1].trim() ?? "";
const refunds = (txs: Tx[], bills: Bill[]) => txs.filter((t) => !t.cur && refundFor(t.cat) && !isBill(t, bills));

/** Money out that is not a bill: this is what the spending plan covers. */
export const spending = (txs: Tx[], bills: Bill[]) => txs.filter((t) => !t.cur && t.amount < 0 && !notSpent(t) && !isBill(t, bills));

export const p2 = (n: number) => Math.round(n * 100) / 100;
/** What the statement lines say, with no plan needed: money in, money out, refunds (money back that lowers what was spent), money
    paid into savings and money that came back from there, and what is left. Moves between the user's own accounts and money that was
    passed on are counted on their own, and so is the interest of the savings, which is in no other sum.
    moneyIn + refunds + fromSaved + transfersIn + passedIn - out - saved - transfersOut - passedOut is all other lines together, always. */
export function flow(txs: Tx[]) {
  let moneyIn = 0, out = 0, saved = 0, fromSaved = 0, back = 0, tIn = 0, tOut = 0, pIn = 0, pOut = 0, interest = 0;
  for (const t of inPounds(txs)) {
    if (isInterest(t)) interest += t.amount;
    else if (isPassed(t)) { if (t.amount > 0) pIn += t.amount; else pOut -= t.amount; }
    else if (isTransfer(t)) { if (t.amount > 0) tIn += t.amount; else tOut -= t.amount; }
    else if (refundFor(t.cat)) back += t.amount;
    else if (isSaving(t)) { if (t.amount > 0) fromSaved += t.amount; else saved -= t.amount; }
    else if (t.amount > 0) moneyIn += t.amount;
    else out -= t.amount;
  }
  return { moneyIn: p2(moneyIn), out: p2(out), refunds: p2(back), saved: p2(saved), fromSaved: p2(fromSaved), transfersIn: p2(tIn), transfersOut: p2(tOut), passedIn: p2(pIn), passedOut: p2(pOut), interest: p2(interest), left: p2(moneyIn - out + back - saved + fromSaved) };
}

/** Money in by where it came from, largest first. Money back from savings is a source of its own, and a refund is none. */
export function sources(txs: Tx[]): { cat: string; amount: number }[] {
  const m = new Sums();
  for (const t of inPounds(txs)) if (t.amount > 0 && (isSaving(t) || !notSpent(t))) m.add(isSaving(t) ? "From savings" : t.cat || "Not sorted", t.amount);
  return [...m.all].map(([cat, a]) => ({ cat, amount: p2(a) })).sort((a, b) => b.amount - a.amount);
}

/** Money out by category after its refunds, biggest first. Savings and transfers are left out, and so is a category its refunds
    cover in full. */
export function breakdown(txs: Tx[]): { cat: string; amount: number }[] {
  const m = new Sums();
  for (const t of inPounds(txs)) {
    const r = refundFor(t.cat);
    if (r) m.add(r, -t.amount);
    else if (t.amount < 0 && !notSpent(t)) m.add(t.cat || NONE, -t.amount);
  }
  return [...m.all].map(([cat, a]) => ({ cat, amount: p2(a) })).filter((c) => c.amount > 0).sort((a, b) => b.amount - a.amount);
}

export const byMonth = (txs: Tx[]) => Map.groupBy(txs, (t) => monthOf(t.date));

/** The last three months with lines before `month`, two at least. The first month of all counts only when its lines start at its start. */
function lately(by: Map<string, Tx[]>, month: string): string[] | null {
  const ms = [...by.keys()].sort();
  if (ms.length && by.get(ms[0])!.every((t) => Number(t.date.slice(8)) > 7)) ms.shift();
  const last = ms.filter((m) => m < month).slice(-3);
  return last.length < 2 ? null : last;
}
/** The normal month: what each kind cost on average in those months, by its name in lower case. */
export function normal(by: Map<string, Tx[]>, month: string): { of: Map<string, number>; months: number } | null {
  const last = lately(by, month), of = new Map<string, number>();
  if (!last) return null;
  for (const m of last) for (const c of breakdown(by.get(m)!)) of.set(low(c.cat), (of.get(low(c.cat)) ?? 0) + c.amount / last.length);
  return { of, months: last.length };
}
/** What was spent by the end of each day from the 1st to `days`, bills apart: its last one is `spent` of summary(). */
export function running(txs: Tx[], bills: Bill[], days: number): number[] {
  const each = Array<number>(days).fill(0);
  for (const t of [...spending(txs, bills), ...refunds(txs, bills)]) each[Math.min(days, Number(t.date.slice(8))) - 1] -= t.amount;
  let sum = 0;
  return each.map((n) => p2(sum += n));
}
/** The same for a normal month: the average of each day. A shorter month stays at its end. */
export function usualRun(by: Map<string, Tx[]>, month: string, bills: Bill[]): number[] | null {
  const last = lately(by, month)?.map((m) => running(by.get(m)!, bills, daysIn(m)));
  return last ? Array.from({ length: daysIn(month) }, (_, i) => p2(last.reduce((a, l) => a + (l[i] ?? l.at(-1)!), 0) / last.length)) : null;
}

/** What may be spent on each kind: typed in the plan, else from the user's sheet. As left_in in money.rs. */
export function targets(p: Plan, sheet: Sheet | null): { name: string; amount: number }[] {
  const mine = new Set(p.plan.map((c) => low(c.name)));
  return [...(sheet?.kinds ?? []).flatMap((k) => (k.target === null || mine.has(low(k.name)) ? [] : [{ name: k.name, amount: k.target }])), ...p.plan.map((c) => ({ name: c.name, amount: c.amount }))];
}

export type Row = { name: string; amount: number; target: number | null; normal: number | null; sheet: number | null; /** so much of it paid bills, which its plan is without */ bills?: number };
/** One row for each kind: what it cost, its target, its normal month and what the sheet says about this month. Kinds of the
    sheet or the plan with nothing spent come last, so none of them is lost. */
export function rows(txs: Tx[], month: string, p: Plan, sheet: Sheet | null, usual: Map<string, number> | null): Row[] {
  const goal = new Map<string, number>();
  for (const t of targets(p, sheet)) goal.set(low(t.name), p2((goal.get(low(t.name)) ?? 0) + t.amount)); // a kind that stands twice has both, as in summary()
  const col = sheet ? sheet.months.findIndex((m) => m === month || m === month.slice(5)) : -1;
  const said = new Map((sheet?.kinds ?? []).map((k) => [low(k.name), col < 0 ? null : k.months[col]]));
  const spent = breakdown(txs), seen = new Set(spent.map((c) => low(c.cat)));
  const rest = once([...(sheet?.kinds ?? []), ...p.plan].map((k) => k.name)).filter((n) => !seen.has(low(n)) && !ASIDE.includes(low(n)));
  return [...spent, ...rest.map((cat) => ({ cat, amount: 0 }))].map(({ cat, amount }) => ({
    name: cat, amount, target: goal.get(low(cat)) ?? null, normal: usual && cat !== NONE ? p2(usual.get(low(cat)) ?? 0) : null, sheet: said.get(low(cat)) ?? null }));
}

/** What stands under the sum of a kind: how it is beside its plan, then beside a normal month when that says more. `over`: the month is over. */
export function besideText(k: Row, over: boolean): string {
  if (k.name === NONE) return "Say what it is";
  const bills = k.target === null ? 0 : k.bills ?? 0, left = k.target === null ? null : p2(k.target - k.amount + bills), d = k.normal === null ? 0 : Math.round(k.amount - k.normal);
  // With bills in the sum, the words say how it comes to what is left.
  if (bills) return `${bills < 0 ? `${money(-bills)} came back from a bill` : `${bills === k.amount ? "All" : money(bills)} of it is for bills`}, ${left! < 0 ? `${money(-left!)} over your plan of ${money(k.target!)}` : left ? `${money(left)} left of ${money(k.target!)}` : "the rest is as planned"}`;
  if (left !== null && left < 0) return `${money(-left)} over your plan`;
  const usual = Math.abs(d) < Math.max(3, (k.normal ?? 0) * 0.05) ? "" : d > 0 ? `${money(d)} more than normal` : `${money(-d)} less than normal${over ? "" : " so far"}`;
  return [left === null ? "" : left ? `${money(left)} left` : "As planned", usual].filter(Boolean).join(", ");
}

/** Everyday words for the kinds, as nobody searches for "Transport" who means the bus. */
const WORDS: [RegExp, string][] = [
  [/grocer/, "supermarket food shop shopping"], [/eat|takeaway|fast food|drink/, "restaurant cafe coffee food lunch dinner meal pub"], [/transport|travel/, "train bus taxi uber tube fuel petrol car"],
  [/cloth|shop/, "clothes shoes shopping"], [/subscri/, "membership streaming app"], [/health|pharmac/, "medicine chemist doctor dentist"], [/gym|health/, "sport fitness"], [/gift/, "present birthday"], [/rent/, "home house flat"],
  [/laundr/, "washing"], [/loan|sfe/, "student finance"], [/^(job|pay|income)$/, "salary wages work"], [/fun/, "cinema going out"], [/gaming/, "games"],
];
/** Does a word of the search mean this kind? From three letters on, so it follows the typing. */
const means = (w: string, cat: string) => w.length > 2 && WORDS.some(([k, l]) => k.test(plain(cat)) && ` ${l}`.includes(` ${w}`));

/** The lines matching the search text (in the description or category) and the category ("" is all), newest first or the `largest`.
    The refunds of a category stand with it, so its lines add up to its sum. */
/** `came`: only what came in as this kind, as in `sources`. */
export function listTx(txs: Tx[], q: string, cat: string, came = false, largest = false): Tx[] {
  const w = plain(q.trim()), c = low(cat);
  return txs.filter((t) => (!came || (t.amount > 0 && !t.cur && !refundFor(t.cat))) && (!c || low(t.cat || NONE) === c || low(refundFor(t.cat)) === c) && (!w || plain(t.desc).includes(w) || plain(t.cat).includes(w) || means(w, t.cat) || (w === "cash" && !!t.cash)))
    .sort((a, b) => (largest && Math.abs(b.amount) - Math.abs(a.amount)) || (a.date < b.date ? 1 : a.date > b.date ? -1 : b.line - a.line));
}

export function spentBy(txs: Tx[], bills: Bill[]): Map<string, number> {
  const m = new Sums();
  for (const t of spending(txs, bills)) m.add(t.cat || NONE, -t.amount);
  for (const t of refunds(txs, bills)) m.add(refundFor(t.cat), -t.amount);
  return new Map([...m.all].map(([k, n]) => [k, p2(n)]));
}

export const nth = (n: number) => n + ["th", "st", "nd", "rd"][(n % 100 >> 3 ^ 1) && n % 10 < 4 ? n % 10 : 0];
/** Says that a month is not whole: "until the 16th", from the day of the newest line. Empty for one that is, or that has no lines. */
export const untilDay = (month: string, newest: string) => (monthOf(newest) === month && Number(newest.slice(8)) < daysIn(month) ? `until the ${nth(Number(newest.slice(8)))}` : "");

/** A label as the page says it. The files keep `Savings`, `Transfers` and `Refund: Fun`. */
export const kindName = (cat: string, amount = -1) => {
  const back = refundFor(cat), c = low(cat);
  return !c ? "Pick a kind" : back ? `Paid back: ${back}` : c === "transfers" ? "Own account" : c === "savings" ? (amount > 0 ? "From savings" : "Savings") : cat;
};

/** The categories of these lines by name, each once however it is spelled. */
export function catList(txs: Tx[]): string[] {
  const m = new Map<string, string>();
  for (const t of txs) { const c = t.cat.trim() || NONE; if (!m.has(low(c))) m.set(low(c), c); }
  return [...m.values()].sort((a, b) => a.localeCompare(b));
}

/** What went in and out in reais, which no other sum has. Null without such a line. */
export function reais(txs: Tx[]): { moneyIn: number; out: number } | null {
  const br = txs.filter((t) => t.cur === "R$");
  const sum = (f: (n: number) => boolean) => p2(Math.abs(br.reduce((a, t) => a + (f(t.amount) ? t.amount : 0), 0)));
  return br.length ? { moneyIn: sum((n) => n > 0), out: sum((n) => n < 0) } : null;
}

/** What went into savings, without what came back from there: the user counts it as spent. Never under 0, so money taken out of savings makes
    no limit larger. A payment that is a bill is with the bills. */
export const setAside = (txs: Tx[], bills: Bill[]) => p2(Math.max(0, txs.reduce((a, t) => a - (!t.cur && isSaving(t) && !isBill(t, bills) ? t.amount : 0), 0)));

/** The bills of this month, how much of them is paid, and what is left to spend without the bills. `limit` is a twelfth of the year's
    income: all bills come off it first, a yearly one with a twelfth, and what went into savings. With no income known the targets are the plan. `more`: what earlier months
    left, see `carried`. As left_in in money.rs. */
export function summary(p: Plan, txs: Tx[], sheet: Sheet | null = null, limit = 0, month = "", more = 0) {
  const now = p.bills.filter((b) => !month || dueOn(b, month) || billTx(b, txs)), all = (l: Bill[]) => p2(l.reduce((a, b) => a + b.amount, 0));
  const kinds = targets(p, sheet).filter((t) => !ASIDE.includes(low(t.name)) && !p.bills.some((b) => names(t.name, b.name))).reduce((a, t) => a + t.amount, 0);
  const plan = (limit > 0 ? limit - p.bills.reduce((a, b) => a + eachMonth(b), 0) - setAside(txs, p.bills) : kinds) + more;
  const spent = spending(txs, p.bills).reduce((a, t) => a - t.amount, 0) - refunds(txs, p.bills).reduce((a, t) => a + t.amount, 0);
  return { bills: all(now), paid: all(now.filter((b) => billTx(b, txs))), plan: p2(plan), kinds: p2(kinds), spent: p2(spent), left: p2(plan - spent) };
}

/** The first month whose rest goes on to the next one. */
export const SINCE = "2026-12";
/** What the months before this one left of their limit. A month that went over takes nothing from the next. A month counts when its lines
    go on to its end, so a missing statement does not look like money saved. As `carried` in money.rs. */
export function carried(p: Plan, by: Map<string, Tx[]>, sheet: Sheet | null, limit: number, month: string, until: string, since = SINCE): number {
  let rest = 0;
  for (let m = since; m < month; m = addMonth(m, 1)) {
    const txs = by.get(m) ?? [];
    rest = until >= `${m}-${daysIn(m)}` && txs.some((t) => !t.cash) ? Math.max(0, summary(p, txs, sheet, limit, m, rest).left) : 0;
  }
  return p2(rest);
}

export const pounds = (n: number, dp = 0, cur = "£") => (n < 0 ? "-" : "") + (cur || "£") + fmtNum(Math.abs(n), dp);
export const money = (n: number, cur = "£") => pounds(n, Number.isInteger(Math.round(n * 100) / 100) ? 0 : 2, cur);

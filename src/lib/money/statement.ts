// The payments of a bank statement, from the words of its PDF: which column is money out, which line belongs to which payment, and which
// of them stand in Money already. No Tauri or $lib imports, so node can test it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { low, monthOf, p2, plain, utc, type Tx } from "./money-logic.ts";
import type { Word } from "./pdf";

export type Paid = { date: string; amount: number; desc: string };
/** `off`: how far the lines are from the balances printed on the statement, 0 when they add up, null when it prints none. */
export type Statement = { lines: Paid[]; from: string; to: string; off: number | null; /** the balance after its last payment, null when it prints none */ end: number | null; saver: boolean; /** what the bank calls the account, "" when it does not say */ account: string;
  /** lines of a CSV that are not here: no day or sum in them can be read, or they are not in pounds */ lost?: number; foreign?: number };

const MONTHS = "jan feb mar apr may jun jul aug sep oct nov dec".split(" ");
export const iso = (y: number, m: number, d: number) => {
  const t = new Date(Date.UTC(y, m - 1, d));
  return t.getUTCMonth() === m - 1 && t.getUTCDate() === d ? t.toISOString().slice(0, 10) : "";
};
const WEEK = "(?:(?:mon|tue|wed|thu|fri|sat|sun)[a-z]*,? )?", YEAR = String.raw`(\d{4}|\d{2})(?![\d.,:])`;
const NAMES = "jan(?:uary)?|feb(?:ruary)?|mar(?:ch)?|apr(?:il)?|may|june?|july?|aug(?:ust)?|sept?(?:ember)?|oct(?:ober)?|nov(?:ember)?|dec(?:ember)?";
/** In "1 Nov - 30 Nov 2026" and "1 Nov-30 Nov" the thirty is the next day and no year. */
const NEXT = String.raw`(?!\s+[-–—]|[-–—]\d{1,2}(?:st|nd|rd|th)? ?(?:${NAMES})(?![a-z]))`;
/** `16 Nov 26`, `16th November`, `16/11/2026`, `16.11.26` and `2026-11-16`. */
const DAYS = [String.raw`(?<d>\d{1,2})(?:st|nd|rd|th)?[ \-/.]?(?<m>${NAMES})(?![a-z])\.?(?:${NEXT}[ \-/,.]*(?<y>${YEAR}))?`, String.raw`(?<d>\d{1,2})([/\-])(?<m>\d{1,2})(?:\2(?<y>\d{4}|\d{2}))?(?![\w/\-£])`, String.raw`(?<d>\d{1,2})\.(?<m>\d{1,2})\.(?<y>\d{4}|\d{2})(?!\w)`, String.raw`(?<y>\d{4})-(?<m>\d{2})-(?<d>\d{2})(?!\w)`];
type Day = { d: number; m: number; y: number; at: number; length: number };
/** The first day in a text, `at` its place. `y` is 0 when it names none. */
function dayIn(text: string, start = false): Day | null {
  let best: Day | null = null;
  for (const re of DAYS) {
    const g = new RegExp(`${start ? "^" : String.raw`(?<![\w/\-.])`}${WEEK}${re}`, "i").exec(text);
    if (!g?.groups || (best && best.at <= g.index)) continue;
    const { d, m, y } = g.groups, year = Number(y ?? 0), month = Number(m) || MONTHS.indexOf(m.slice(0, 3).toLowerCase()) + 1;
    const r = { d: Number(d), m: month, y: year && year < 100 ? 2000 + year : year, at: g.index, length: g[0].length };
    if (iso(r.y || 2024, r.m, r.d)) best = r;
  }
  return best;
}
export const dayAt = (text: string) => dayIn(text, true);
/** Every day in a text. */
const daysIn = (text: string): Day[] => { const d = dayIn(text); return d ? [d, ...daysIn(text.slice(d.at + d.length))] : []; };

const SUM = /^([-+\u2212]?)£?([-+\u2212]?)(\d{1,3}(?:,\d{3})+|\d+)\.(\d{2})([-+]|cr|dr|od|d|c)?\.?$/i;
type Sum = { n: number; /** what the paper says of its direction: a minus, DR, CR, or nothing */ sign: -1 | 0 | 1 };
export function sum(text: string): Sum | null {
  const bare = /^\((.+)\)$/.exec(text), g = SUM.exec(bare?.[1] ?? text);
  if (!g) return null;
  const n = Number(`${g[3].replaceAll(",", "")}.${g[4]}`), mark = `${g[1]}${g[2]}${g[5] ?? ""}`.toLowerCase();
  return { n, sign: bare || /[-\u2212]|dr|od|^d$/.test(mark) ? -1 : /\+|c/.test(mark) ? 1 : 0 };
}

type Role = "date" | "text" | "out" | "in" | "amount" | "balance";
export const HEADS: [Role, RegExp][] = [
  ["date", /^((transaction |posting |value |trans )?date|date( of transaction)?|posted)$/], ["balance", /^((running |account )?balance)$/],
  ["out", /^((paid|money|payments?) out|withdrawn|withdrawals?|debits?|out)$/], ["in", /^((paid|money|payments?) in|deposits?|credits?|receipts?|paid in|in)$/],
  ["amount", /^(amount|value)$/], ["text", /^(description|details?|transactions?( details| description)?|payment type and details|type and details|narrative|particulars|merchant|payee|type)$/],
];
type Col = { role: Role; x: number; x2: number };
type Row = { page: number; y: number; size: number; words: Word[] };

function rowsOf(words: Word[]): Row[] {
  const out: Row[] = [];
  for (const w of words) {
    if (/^blank\.?$/.test(w.text)) continue; // Lloyds writes that in an empty cell, unseen
    const last = out.at(-1);
    if (last && last.page === w.page && last.y === w.y) last.words.push(w); else out.push({ page: w.page, y: w.y, size: w.size, words: [w] });
  }
  // A pound sign, a minus or a CR that stands alone goes with its number.
  for (const r of out) r.words = r.words.reduce<Word[]>((l, w) => {
    const b = l.at(-1);
    if (b && w.x - b.x2 < w.size && (/^[-+\u2212]?£?$|^[-+]$/.test(b.text) && sum(b.text + w.text) || /^(cr|dr|od|d|c|-)$/i.test(w.text) && sum(b.text) && !sum(b.text)!.sign)) l[l.length - 1] = { ...b, x2: w.x2, text: b.text + w.text };
    else l.push(w);
    return l;
  }, []);
  return out;
}

/** The heads of the table, when this line has them. */
function heads(r: Row): Col[] | null {
  const cells: { x: number; x2: number; text: string }[] = [];
  for (const w of r.words) {
    const b = cells.at(-1);
    if (b && w.x - b.x2 < w.size * 0.8) { b.text += ` ${w.text}`; b.x2 = w.x2; } else cells.push({ x: w.x, x2: w.x2, text: w.text });
  }
  const cols: Col[] = cells.flatMap((c) => {
    const t = c.text.toLowerCase().replace(/gbp|blank|[^a-z ]/g, " ").replace(/\s+/g, " ").trim(), role = HEADS.find(([, re]) => re.test(t))?.[0];
    return role ? [{ role, x: c.x, x2: c.x2 }] : [];
  });
  const has = (x: Role) => cols.some((c) => c.role === x);
  return (has("date") || has("text")) && ((has("out") && has("in")) || has("amount")) ? cols : null;
}

/** What Harbour Bank and others print before each payment: a line that starts with one of these is a new payment. */
const CODE = /^(vis|dd|cr|bp|so|obp|atm|tfr|chq|dr|int'l|\)\)\)|deb|fpi|fpo|bgc|sto|pos|d\/d|s\/o|bac|cpt|mtu|cdm|cpm)$/i;
const START = /\b(brought forward|opening balance|start(ing)? balance|previous balance|balance (b\/f|at start)|last statement)\b/i, END = /\b(carried forward|closing balance|end(ing)? balance|new balance|balance (c\/f|at end))\b/i;
type Entry = { date: string; text: string[]; sum: Sum | null; role: Role | null; balance: number | null; page: number; y: number; more: number };

/** Reads the table of a statement. Throws one line for the page when there is none. */
export function statement(words: Word[]): Statement {
  if (!words.length) throw "This PDF is a picture of a page. Life OS needs one with real words in it, as your bank gives it.";
  const rows = rowsOf(words), all = rows.map((r) => r.words.map((w) => w.text).join(" "));
  // The year of a day that names none: the statement says from when to when it goes, or it has a date of its own.
  const top = rows.findIndex(heads), years = new Set<number>(), dates: string[] = [];
  let over = false; // the dates are those over the table
  for (const some of [all.slice(0, top), all]) { // what stands over the table knows best: a line in it can say "31 Dec 12 MONKEYS"
    if (dates.length || top < 0) continue;
    over = some !== all;
    for (const d of some.flatMap(daysIn)) if (d.y) { dates.push(iso(d.y, d.m, d.d)); years.add(d.y); }
    for (const [, m, y] of some.join("\n").matchAll(new RegExp(`\\b(${NAMES}) (20\\d\\d)\\b`, "gi"))) { dates.push(iso(Number(y), MONTHS.indexOf(m.slice(0, 3).toLowerCase()) + 1, 28)); years.add(Number(y)); }
  }
  const span = all.map((t) => { const [a, b] = daysIn(t); return a && b?.y && /^\s*(to|until|[-–—])\s*$/i.test(t.slice(a.at + a.length, a.at + a.length + b.at)) ? b : null; }).find(Boolean);
  // "From" and "To" can stand on two lines: the last day of them is the end.
  const ref = span ? iso(span.y, span.m, span.d) : (over ? dates.toSorted().at(-1) : dates[0]) ?? "";
  const dated = (d: Day) => {
    if (d.y && (d.y > 2000 && (!years.size || [...years].some((y) => Math.abs(y - d.y) < 2)))) return iso(d.y, d.m, d.d);
    if (!ref) return "";
    const y = Number(ref.slice(0, 4)), here = iso(y, d.m, d.d);
    return here && utc(here) <= utc(ref) + 7 * 86400000 ? here : iso(y - 1, d.m, d.d);
  };

  let cols: Col[] | null = null, open: Entry | null = null, date = "", above = "";
  const entries: Entry[] = [], before: string[] = [];
  let opening: number | null = null, closing: number | null = null, inside = false;
  const coded = rows.filter((r) => { const t = r.words.map((w) => w.text), d = dayAt(t.join(" ")); return CODE.test(t[d ? r.words.length - t.join(" ").slice(d.length).trim().split(" ").length : 0] ?? ""); }).length > 2;

  rows.forEach((r, i) => {
    const h = heads(r);
    if (h) { cols = h; inside = true; open = null; above = ""; return; }
    if (!cols) { before.push(all[i]); return; }
    if (!inside) return;
    // The numbers under the heads for money. One further away belongs to the words, such as "@ 1.25".
    const nums = cols.filter((c) => c.role === "out" || c.role === "in" || c.role === "amount" || c.role === "balance");
    let rest = [...r.words];
    const found = new Map<Role, Sum>();
    for (const w of r.words.toReversed()) {
      const s = sum(w.text), c = s && nums.toSorted((a, b) => Math.abs(a.x2 - w.x2) - Math.abs(b.x2 - w.x2))[0];
      if (!s || !c || Math.min(Math.abs(c.x2 - w.x2), Math.abs(c.x - w.x)) > r.size * 5 || found.has(c.role)) continue;
      found.set(c.role, s);
      rest = rest.filter((x) => x !== w);
    }
    // The day, and the second one that a card has beside it.
    let text = rest.map((w) => w.text).join(" "), started = false;
    const textCol = cols.find((c) => c.role === "text"), dateCol = cols.find((c) => c.role === "date");
    const left = rest[0]?.x ?? Infinity, atDate = !dateCol || !textCol || dateCol.x > textCol.x ? left < Math.min(...cols.map((c) => c.x)) + r.size * 3 : left < textCol.x - r.size * 0.5 || left < dateCol.x2;
    for (let k = 0; k < 2 && atDate; k++) {
      let d = dayAt(text);
      if (!d) break;
      // "16 Nov 12 MONKEYS CAFE": twelve is no year when the statement is of another one.
      if (d.y && years.size && ![...years].some((y) => Math.abs(y - d!.y) < 2)) { const short = dayAt(text.split(" ").slice(0, 2).join(" ")); d = short && !short.y ? short : d; }
      if (!k) { const on = dated(d); if (!on) break; date = on; started = true; }
      text = text.slice(d.length).trim();
    }
    const balance = found.get("balance"), bal = balance ? p2(balance.n * (balance.sign < 0 ? -1 : 1)) : null;
    const tight = text.replace(/\s/g, ""); // a PDF can break a word: "Clos ing Balance"
    if (START.test(text) || /^(openingbalance|balancebroughtforward)/i.test(tight)) { if (bal !== null) opening ??= bal; else if (found.size) opening ??= [...found.values()][0].n; open = null; return; }
    if (END.test(text) || /^(closingbalance|balancecarriedforward)/i.test(tight)) { closing = bal ?? [...found.values()][0]?.n ?? closing; open = null; inside = false; return; }
    if (/^(sub)?totals?\b/i.test(text)) { open = null; return; }

    const role = (["out", "in", "amount"] as const).find((x) => found.has(x)) ?? null, amount = role ? found.get(role)! : null;
    const code = CODE.test(text.split(" ")[0]);
    const near = open && open.page === r.page && open.y - r.y < r.size * 2.6;
    // A name of two lines beside a day in the middle of them: the first of the two stands closer to the day than to the payment before.
    const next = rows[i + 1], under = next?.page === r.page ? r.y - next.y : Infinity;
    if (!coded && !started && !amount && text && under < r.size * 1.6 && under < (open ? open.y - r.y : Infinity) * 0.8 && dayAt(all[i + 1])) { above = text; return; }
    const fresh = started || code || !open || (!!amount && !!open.sum) || (!!amount && !near);
    if (fresh) {
      if (!amount && !text && bal === null) return;
      if (!started && !code && !amount) { open = null; return; } // words between the payments, or under the table
      if (above) text = `${above} ${text}`;
      above = "";
      open = { date, text: text ? [text] : [], sum: amount, role, balance: bal, page: r.page, y: r.y, more: 0 };
      entries.push(open);
      return;
    }
    // One more line of the payment above.
    const e = open!;
    if (!near || (textCol && left < textCol.x - r.size && !coded) || (!coded && e.sum && ++e.more > 3)) { open = null; return; }
    if (text) e.text.push(text);
    if (amount) { e.sum = amount; e.role = role; }
    e.balance = bal ?? e.balance;
    e.y = r.y;
  });

  if (!cols) throw /R\$|€/.test(all.join(" ")) && !/£|GBP/.test(all.join(" ")) ? "This statement is not in pounds. Life OS reads those in pounds only." : "Life OS finds no list of payments in this PDF.";
  const paid = entries.filter((e) => e.sum && e.date && e.sum.n);
  if (!paid.length) throw "Life OS finds no payments in this PDF.";

  // One column for both directions: its signs tell them apart. Without a sign the balance does, and without that it is a card: what
  // it says is spent, and CR came back.
  const single = paid.filter((e) => e.role === "amount"), signed = single.some((e) => e.sum!.sign < 0), last = (i: number) => paid[i - 1]?.balance ?? (i ? null : opening);
  const value = (e: Entry) => {
    if (e.role === "out") return -e.sum!.n;
    if (e.role === "in") return e.sum!.n;
    if (e.sum!.sign) return e.sum!.sign * e.sum!.n;
    const i = paid.indexOf(e), was = last(i);
    if (!signed && e.balance !== null && was !== null && Math.abs(Math.abs(e.balance - was) - e.sum!.n) < 0.005) return Math.sign(e.balance - was) * e.sum!.n;
    return signed ? e.sum!.n : -e.sum!.n;
  };
  const lines = paid.map((e) => ({ date: e.date, amount: p2(value(e)), desc: e.text.join(" ").replace(/\s+/g, " ").trim() || "No name on the statement" }));

  // Do the lines lead from one printed balance to the next? Some banks print the newest first.
  const check = (l: { amount: number; balance: number | null }[], from: number | null) => {
    let at = from, wrong = 0, seen = 0, since = 0;
    for (const e of l) {
      since = p2(since + e.amount);
      if (e.balance === null) continue;
      if (at !== null) { wrong = p2(wrong + Math.abs(e.balance - at - since)); seen++; }
      at = e.balance; since = 0;
    }
    if (l === forward && closing !== null && at !== null) { wrong = p2(wrong + Math.abs(closing - at - since)); seen++; }
    return seen ? wrong : null;
  };
  const forward = lines.map((l, i) => ({ amount: l.amount, balance: paid[i].balance }));
  const down = check(forward, opening), up = check(forward.toReversed(), null), ways = [down, up].filter((n) => n !== null), off = ways.length ? Math.min(...ways) : null;
  const days = lines.map((l) => l.date).sort(), newest = (up !== null && down !== null ? up < down : lines[0].date > lines.at(-1)!.date) ? 0 : -1;
  const tail = paid.at(newest)!, after = tail.balance ?? (newest ? closing : null);
  return { lines, from: days[0], to: days.at(-1)!, off, end: newest ? closing ?? after : after, saver: before.some((t) => /\b(saver|savings|isa)\b/i.test(t) && t.length < 60), account: nameOf(all) };
}

/** What the bank calls the account, with the end of its number, as two accounts of one bank can have the same name. */
function nameOf(rows: string[]): string {
  const name = rows.map((t) => /^y ?our (.{3,40}?) d ?e ?t ?a ?i ?l ?s$/i.exec(t)?.[1]).find(Boolean) ?? "";
  const n = rows.map((t) => (/\b\d\d-\d\d-\d\d\D{1,4}(\d{8})\b/.exec(t) ?? /account number\D{0,12}(\d{8})\b/i.exec(t))?.[1]).find(Boolean);
  return [name, n && `…${n.slice(-3)}`].filter(Boolean).join(" ");
}

/** Is this what a savings account pays for the money in it? */
export const isInterestLine = (l: Paid) => l.amount > 0 && /\binterest\b|\bint(erest)? paid\b/i.test(l.desc);

const words = (s: string) => plain(s).replace(/[^a-z ]+/g, " ").split(" ").filter((w) => w.length > 3);
/** The line of Money that may be the same payment. `sure`: the same day, sum and a word in common. `likely`: another name on that day,
    or some days apart although both papers have both days, as one bank writes the day it was paid and another the day it was booked.
    `perhaps`: some days apart, and one of the two does not have the other's day: a bus of Monday and one of Tuesday look so too. */
export type There = { tx: Tx; how: "sure" | "likely" | "perhaps" };
/** For each line of the statement what stands in Money already, or null. Each line of Money stands for one payment, so the second of
    two equal fares is new when Money has only one. */
export function already(lines: Paid[], have: Tx[]): (There | null)[] {
  const out: (There | null)[] = lines.map(() => null), used = new Set<Tx>(), by = Map.groupBy(have.filter((t) => !t.cur && !t.cash), (t) => t.amount);
  const ends = (l: { date: string }[]) => { const d = l.map((x) => x.date).sort(); return [d[0] ?? "", d.at(-1) ?? ""]; };
  const [from, to] = ends(lines), [first, last] = ends(have);
  const mine = lines.map((l) => words(l.desc));
  const give = (fits: (gap: number, common: number) => boolean, how: (l: Paid, t: Tx, common: number) => There["how"]) => lines.forEach((l, i) => {
    if (out[i]) return;
    const best = (by.get(l.amount) ?? []).filter((t) => !used.has(t)).map((t) => {
      const p = words(t.desc);
      return { t, gap: Math.abs(utc(t.date) - utc(l.date)) / 86400000, common: mine[i].filter((w) => p.includes(w)).length };
    }).filter((x) => fits(x.gap, x.common)).sort((a, b) => b.common - a.common || a.gap - b.gap)[0];
    if (best) { out[i] = { tx: best.t, how: how(l, best.t, best.common) }; used.add(best.t); }
  });
  give((gap, common) => gap === 0 && common > 0, () => "sure");
  give((gap) => gap === 0, (l, t) => (low(l.desc) === low(t.desc) ? "sure" : "likely"));
  give((gap, common) => gap < 5 && common > 0, (l, t) => (t.date >= from && t.date <= to && l.date >= first && l.date <= last ? "likely" : "perhaps"));
  return out;
}

/** How many lines each month of these has in Money now: money.rs writes only when that is still so. */
export const seen = (lines: Paid[], have: Tx[]) => Object.fromEntries([...new Set(lines.map((l) => monthOf(l.date)))].map((m) => [m, have.filter((t) => monthOf(t.date) === m).length]));

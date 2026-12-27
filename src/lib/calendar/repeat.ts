// How often an event comes, in the words of the card. The rule in the file is written by calendar/rule.rs.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fmtDate } from "../fmt.ts";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { parseTime } from "../calendar-time.ts";

export type Every = "" | "day" | "week" | "month" | "year";
/** `until` is the last day, "" for no end. */
export type Repeat = { every: Every; until: string };

export const EVERY: { value: Every; label: string }[] = [
  { value: "", label: "Does not repeat" },
  { value: "day", label: "Every day" },
  { value: "week", label: "Every week" },
  { value: "month", label: "Every month" },
  { value: "year", label: "Every year" },
];

const UNIT = { DAILY: "day", WEEKLY: "week", MONTHLY: "month", YEARLY: "year" } as const;
const DAY: Record<string, string> = { MO: "Mon", TU: "Tue", WE: "Wed", TH: "Thu", FR: "Fri", SA: "Sat", SU: "Sun" };

/** Which days of a repeat go: this one, this one and all after it, all of them, or a stretch from one day to another, both off. */
export type Gone = "one" | "later" | "all" | [from: string, to: string];
type Day = { id: string; start: string; all_day: boolean; recurring_id?: string };
const dayOf = (e: Day) => { const d = parseTime(e.start, e.all_day); return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`; };
/** Whether `x` goes when `how` of the repeat of `ev` goes. An event that does not repeat goes alone. */
export function goes(x: Day, ev: Day, how: Gone): boolean {
  if (how === "one" || !ev.recurring_id) return x.id === ev.id;
  if (x.recurring_id !== ev.recurring_id) return false;
  if (typeof how !== "string") return dayOf(x) >= how[0] && dayOf(x) <= how[1];
  return how === "all" || Date.parse(x.start) >= Date.parse(ev.start);
}
/** The same for the day the countdown ticket stands on: the id says it, also when that day is in no list here.
 *  A day of a repeat is named "<repeat>_20270103" or "<repeat>_20270103T180000Z" (book.rs, `day_id`). */
export function counted(id: string, ev: Day, how: Gone): boolean {
  if (id === ev.id) return how === "one" || typeof how === "string" || goes(ev, ev, how);
  const m = ev.recurring_id && how !== "one" && id.startsWith(`${ev.recurring_id}_`) ? /^_(\d{4})(\d\d)(\d\d)(?:T(\d\d)(\d\d)(\d\d)Z)?$/.exec(id.slice(ev.recurring_id.length)) : null;
  if (!m) return false;
  const day = `${m[1]}-${m[2]}-${m[3]}`;
  return goes({ id, all_day: !m[4], start: m[4] ? `${day}T${m[4]}:${m[5]}:${m[6]}Z` : day, recurring_id: ev.recurring_id }, ev, how);
}
/** The words of the Undo bar before the name. `n`: how many days a stretch took. */
export const goneWords = (how: Gone, repeats: boolean, n = 0) =>
  !repeats ? "Deleted" : how === "one" ? "Deleted one day of" : how === "later" ? "Deleted the rest of" : how === "all" ? "Deleted all of" : `Took ${n} ${n === 1 ? "day" : "days"} out of`;

/** What a rule says: "Every week on Mon, Thu until 30 Mar 2027". A rule with parts not read here says so with "and more". */
export function ruleWords(rule: string): string {
  const parts = Object.fromEntries(rule.replace(/^RRULE:/i, "").split(";").map((p) => p.split("=") as [string, string]));
  const unit = UNIT[parts.FREQ as keyof typeof UNIT];
  if (!unit) return "Repeats";
  const n = Number(parts.INTERVAL ?? 1);
  let out = n > 1 ? `Every ${n} ${unit}s` : `Every ${unit}`;
  const days = parts.BYDAY?.split(",").map((d) => DAY[d]);
  if (unit === "week" && days?.every(Boolean)) out += ` on ${days.join(", ")}`;
  else if (parts.BYDAY || parts.BYSETPOS || parts.BYMONTHDAY?.includes(",")) out += ", with its own rule";
  if (parts.COUNT) out += `, ${parts.COUNT} times`;
  const end = lastDay(rule);
  return end ? `${out} until ${fmtDate(parseTime(end, true), { day: "numeric", month: "short", year: "numeric" })}` : out;
}

/** The last day of a rule as YYYY-MM-DD, "" when it has none. A time in UTC is read as the day it is here: Rust gives the rule with its
 *  last day in the zone of the event, as a plain date (own.rs, `rule`). */
export function lastDay(rule: string): string {
  const m = /UNTIL=(\d{4})(\d\d)(\d\d)(?:T(\d\d)(\d\d)(\d\d)Z)?/i.exec(rule);
  if (!m) return "";
  if (m[4] === undefined) return `${m[1]}-${m[2]}-${m[3]}`;
  const d = new Date(Date.UTC(+m[1], +m[2] - 1, +m[3], +m[4], +m[5], +m[6]));
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
}

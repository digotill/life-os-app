// The date field's text and value. Values are "YYYY-MM-DD" or "", as a browser date input gives them.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { parse } from "../plan-logic.ts";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { fmtDate } from "../fmt.ts";

const MONTHS = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
const p2 = (n: number) => String(n).padStart(2, "0");
export const isoDay = (d: Date) => `${d.getFullYear()}-${p2(d.getMonth() + 1)}-${p2(d.getDate())}`;
export const prettyDay = (v: string) => (v ? fmtDate(parse(v), { day: "numeric", month: "short", year: "numeric" }) : "");

const DAYS = ["sun", "mon", "tue", "wed", "thu", "fri", "sat"];
/** The words in one form: "Wed 23 Dec", "Dec 23" and "23rd dec," are all "23 dec". */
const plain = (text: string) => text.trim().toLowerCase().replace(/^(?:mon|tue|wed|thu|fri|sat|sun)[a-z]*,?\s+/, "")
  .replace(/^([a-z]{3,})\s+(\d\d?)(?:st|nd|rd|th)?(?=,?\s|,?$)/, "$2 $1").replace(/^(\d\d?)(?:st|nd|rd|th)\b/, "$1").replace(",", "");
/** What was typed, as a value: "2027-01-07", "7/1", "7/1/27", "7 Jan", "Jan 7", "7 January 2027", "tomorrow", "Friday". "" for nothing, null for no date.
    With no year it is this one, or the next when that day lies half a year back: "7 Jan" typed in December is next month, not eleven months ago. */
export function readDay(text: string, today = new Date()): string | null {
  const t = plain(text);
  if (!t) return "";
  const plus = (n: number) => isoDay(new Date(today.getFullYear(), today.getMonth(), today.getDate() + n));
  if (t === "today") return plus(0);
  if (t === "tomorrow") return plus(1);
  const w = /^(?:sun|mon|tues?|wed(?:nes)?|thu(?:rs?)?|fri|sat(?:ur)?)(?:day)?$/.test(t) ? DAYS.indexOf(t.slice(0, 3)) : -1;
  if (w >= 0) return plus((w - today.getDay() + 7) % 7);
  let y: number, m: number, d: number, hit: RegExpMatchArray | null;
  if ((hit = t.match(/^(\d{4})-(\d\d?)-(\d\d?)$/))) [y, m, d] = [+hit[1], +hit[2], +hit[3]];
  else if ((hit = t.match(/^(\d\d?)(?:[/.-]|\s+)(\d\d?|[a-z]{3,})(?:(?:[/.-]|\s+)(\d\d|\d{4}))?$/))) {
    d = +hit[1];
    m = /\d/.test(hit[2]) ? +hit[2] : MONTHS.indexOf(hit[2].slice(0, 3)) + 1;
    y = !hit[3] ? today.getFullYear() + (today.getMonth() - m + 1 >= 6 ? 1 : 0) : hit[3].length === 2 ? 2000 + +hit[3] : +hit[3];
    if (!hit[3] && m === 2 && d === 29) while (new Date(y, 1, 29).getMonth() !== 1) y++;
  } else return null;
  const at = new Date(y, m - 1, d);
  return at.getMonth() === m - 1 && at.getDate() === d ? isoDay(at) : null;
}

/** The day in the event card: "Fri 1 Jan". Its year stands there only when the words without it would be read as another day. */
export function cardDay(v: string, today = new Date()): string {
  const say = (year?: "numeric") => fmtDate(parse(v), { weekday: "short", day: "numeric", month: "short", year }).replace(",", "");
  return readDay(say(), today) === v ? say() : say("numeric");
}

/** A day and a month with no year, as "28 Dec", "Dec 28" or "28/12". */
export const bareDay = (text: string) => /^\d\d?(?:[/.-]|\s+)(?:\d\d?|[a-z]{3,})$/.test(plain(text));

/** Why this cannot be the day of a field: "" when it can. `min` is the first day the field takes. */
export function wrongDay(text: string, min = "", today = new Date()): string {
  const v = readDay(text, today);
  if (v === null) return "This is no date. Try 7 Jan or 7/1.";
  return v && v < min ? `Too early. The first day here is ${prettyDay(min)}.` : "";
}

/** For the day of a photo, which is never one to come: "28 Dec" typed in January is the December before. */
export function pastDay(day: string, today = new Date()): string {
  for (let y = Number(day.slice(0, 4)), n = 0; n < 9; n++, y--) { const d = `${y}${day.slice(4)}`; if (d <= isoDay(today) && isoDay(parse(d)) === d) return d; }
  return day;
}

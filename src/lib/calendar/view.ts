// The views of the one page, from the narrowest time to the widest, then Details with all kinds. And how a wheel and two fingers go between them.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { addMonths, monthRange, step as stepIn, weekRange, addDays } from "../calendar-time.ts";

export type CalView = "day" | "week" | "month" | "year" | "details";
const VIEWS: CalView[] = ["day", "week", "month", "year", "details"];
export const at = (v: CalView) => VIEWS.indexOf(v);
/** The view of an address; anything else is the week, which the page opens on. */
export const viewOf = (s: string | undefined | null): CalView => VIEWS.find((v) => v === s) ?? "week";

/** The next wider view (`dir` 1) or the next narrower one, null at the end. Nothing is wider than a year: Details is no time, only a press opens it. */
export const wider = (v: CalView, dir: number): CalView | null => (dir > 0 && v === "year" ? null : VIEWS[at(v) + Math.sign(dir)] ?? null);

/** The first of the 12 months that hold `day`: from this month on, or January to December with `whole`. */
export function yearFrom(day: Date, today: Date, whole: boolean): Date {
  if (whole) return new Date(day.getFullYear(), 0, 1);
  const off = (day.getFullYear() - today.getFullYear()) * 12 + day.getMonth() - today.getMonth();
  return addMonths(today, Math.floor(off / 12) * 12);
}

/** What a view loads. Details looks a year ahead from today, whatever day is picked. */
export function loads(view: CalView, day: Date, today: Date, whole: boolean): [Date, Date] {
  if (view === "details") return [yearFrom(today, today, false), addMonths(today, 12)];
  if (view === "year") { const a = yearFrom(day, today, whole); return [a, addMonths(a, 12)]; }
  if (view === "month") return monthRange(day);
  const [from, to] = weekRange(day);
  return [from, view === "day" ? addDays(to, 7) : to];
}

/** One step on or back. A year's step keeps the date, cut to the month's end. */
export function stepOf(view: CalView, day: Date, dir: number): Date {
  if (view === "details") return day;
  if (view !== "year") return stepIn(view, day, dir);
  const last = new Date(day.getFullYear() + dir, day.getMonth() + 1, 0).getDate();
  return new Date(day.getFullYear() + dir, day.getMonth(), Math.min(day.getDate(), last));
}


/** Turns the small parts of a wheel into steps: 1 is on or wider, -1 back or narrower, 0 is nothing yet. One step in `every` ms, however long the wheel turns, and only after `far`. */
export function wheelSteps(far = 4, every = 320) {
  let sum = 0, last = -Infinity, seen = -Infinity;
  return (delta: number, now: number): -1 | 0 | 1 => {
    if (now - seen > 200 || Math.sign(delta) !== Math.sign(sum)) sum = 0; // a new turn, or the other way
    seen = now;
    sum += delta;
    if (Math.abs(sum) < far || now - last < every) return 0;
    last = now;
    const dir = sum > 0 ? 1 : -1;
    sum = 0;
    return dir;
  };
}

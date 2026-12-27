// The gym plan on its days: "When: Mon, Thu 18:00" under a routine of gym\routines.md. It shows by itself and is never written as an event.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { parseClock, ymd } from "../calendar-time.ts";

export type When = { days: number[]; at: number | null }; // Monday is 0; no days: the day the plan is next due
export type GymPlan = { name: string; day: string; at: number | null; done: boolean };

const DAYS = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
export const DAY_NAMES = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/** "Mon, Thu 18:00", "tuesday and friday 6pm", "18:00", "every day". Null when it holds no day and no time. */
export function parseWhen(text: string): When | null {
  const days = new Set<number>();
  let rest = ` ${text.toLowerCase()} `;
  if (/\b(every ?day|daily)\b/.test(rest)) DAYS.forEach((_, i) => days.add(i));
  rest = rest.replace(/\b(mon|tue|wed|thu|fri|sat|sun)[a-z]*\b/g, (_, d) => { days.add(DAYS.indexOf(d)); return " "; });
  const clock = /(\d{1,2}[:.]\d{2}\s*(?:[ap]m)?|\d{1,2}\s*[ap]m)/.exec(rest);
  const at = clock ? parseClock(clock[1]) : null;
  return days.size || at !== null ? { days: [...days].sort(), at } : null;
}

const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
const said = (title: string, name: string) => ` ${title.toLowerCase().split(/[^\p{L}\p{N}]+/u).join(" ")} `.includes(` ${name.trim().toLowerCase()} `);

/**
 * The plans of the days `days`, from today on. `next` is the plan that is due next and its day: a plan with only a time stands there.
 * A plan whose day already has an event of the same name, such as "Push day", is left out: the user planned it by hand.
 */
export function gymOn(
  routines: { name: string; when?: string }[],
  sessions: { date: string; routine: string }[],
  next: { routine: { name: string }; date: string } | null,
  days: Date[],
  today: string,
  titles: (day: Date) => string[] = () => [],
): GymPlan[] {
  const plans = routines.flatMap((r) => { const w = parseWhen(r.when ?? ""); return w ? [{ name: r.name, w }] : []; });
  return days.flatMap((d) => {
    const on = ymd(d);
    if (on < today || !plans.length) return [];
    const names = titles(d);
    return plans
      .filter((p) => (p.w.days.length ? p.w.days.includes((d.getDay() + 6) % 7) : !!next && next.date === on && same(next.routine.name, p.name)))
      .filter((p) => !names.some((t) => said(t, p.name)))
      .map((p) => ({ name: p.name, day: on, at: p.w.at, done: sessions.some((s) => s.date === on && same(s.routine, p.name)) }));
  });
}

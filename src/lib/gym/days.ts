// The days of the gym plan, for Fitness and for Today: what comes next, and the `When:` line that says it (calendar/gymdays.ts
// reads the line and draws it in the calendar). No Tauri or $lib imports, so `npm test` runs it.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { addDays, toHHMM, ymd } from "../calendar-time.ts";
// @ts-expect-error the same
import { DAY_NAMES, gymOn, parseWhen, type GymPlan } from "../calendar/gymdays.ts";
// @ts-expect-error the same
import { fmtDate } from "../fmt.ts";
// @ts-expect-error the same
import { same } from "./live.ts";

type Plan = { name: string; when?: string | null };
type Due = { routine: { name: string }; date: string } | null;

/** "Mon, Thu 18:00" from the chosen days, Monday is 0, and the minutes of the day. "" when nothing is chosen: gym.rs then takes the line away. */
export const whenText = (days: number[], at: number | null) =>
  [[...days].sort((a, b) => a - b).map((d) => DAY_NAMES[d]).join(", "), at === null ? "" : toHHMM(at)].filter(Boolean).join(" ");

/** The plans of `n` days from `from` on. */
export const plansOf = (routines: Plan[], sessions: { date: string; routine: string }[], due: Due, from: Date, today: string, n = 7): GymPlan[] =>
  gymOn(routines.map((r) => ({ name: r.name, when: r.when ?? "" })), sessions, due, Array.from({ length: n }, (_, i) => addDays(from, i)), today);

/** The workout that comes next: the first one on a day of the plan that is not done, or the routine that is due (`due`, gym.ts nextGym)
    when that one has no days of its own and comes first. */
export function nextUp(routines: Plan[], sessions: { date: string; routine: string }[], due: Due, now: Date): GymPlan | null {
  const plan = plansOf(routines, sessions, due, now, ymd(now), 14).find((p) => !p.done) ?? null;
  const own = due && parseWhen(routines.find((r) => same(r.name, due.routine.name))?.when ?? "");
  const free = due && !own?.days.length ? { name: due.routine.name, day: due.date, at: null, done: false } : null;
  return plan && free ? (plan.day <= free.day ? plan : free) : plan ?? free;
}

/** "today at 18:00", "tomorrow", "on Friday at 19:00", "on 4 January". */
export function whenSaid(p: { day: string; at?: number | null }, today: string): string {
  const d = new Date(p.day + "T12:00"), n = Math.round((+d - +new Date(today + "T12:00")) / 864e5);
  const day = n <= 0 ? "today" : n === 1 ? "tomorrow" : `on ${fmtDate(d, n < 7 ? { weekday: "long" } : { day: "numeric", month: "long" })}`;
  return p.at == null ? day : `${day} at ${toHHMM(p.at)}`;
}

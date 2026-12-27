// What is there today, for the likely questions of Jarvis (jarvis-start.ts). Only numbers are kept, and none of it leaves the app.
import { invoke } from "@tauri-apps/api/core";
import { addDays, midnight, parseTime } from "$lib/calendar-time";
import { nextBirthday } from "$lib/life/life-logic";
import { shownCalendars, summary } from "$lib/overview/overview";
import { ymd } from "$lib/plan-logic";
import { todos } from "$lib/plan";
import { food, groceries, recipes } from "$lib/wellbeing/wellbeing";
import type { Facts } from "./jarvis-start";

/** What cannot be read, or takes too long, is left out: the questions do not wait for a file that OneDrive holds. */
const soon = <T>(get: () => Promise<T>, ms = 1500) => Promise.race([Promise.resolve().then(get).catch(() => undefined), new Promise<undefined>((r) => setTimeout(r, ms))]);

async function events(now: Date) {
  const day = midnight(now), next = addDays(day, 1), end = addDays(day, 2);
  const all = await invoke<{ start: string; end: string; all_day: boolean }[]>("calendar_events", { calendars: await shownCalendars(), from: day.toISOString(), to: end.toISOString() });
  const of = (from: Date, to: Date) => all.filter((e) => parseTime(e.end, e.all_day) > from && parseTime(e.start, e.all_day) < to).length;
  return { events: of(now, next), tomorrow: of(next, end) };
}

export async function facts(now: Date): Promise<Facts> {
  const today = ymd(now), open = (l?: { done: boolean }[]) => l?.filter((x) => !x.done).length;
  const [sum, tasks, buy, eat, cook, cal, own] = await Promise.all([
    soon(() => summary(today)), soon(todos), soon(groceries), soon(food), soon(recipes), soon(() => events(now)), soon(() => invoke<string[]>("ask_examples")),
  ]);
  const births = (sum?.births ?? []).flatMap((p) => { const b = nextBirthday(p.born, today); return b ? [b.days] : []; });
  return {
    now, due: sum && sum.due - sum.due_done, open: open(tasks), buy: open(buy), food: !!eat?.length || !!cook?.length, habits: sum?.habits_left.length,
    birthday: births.length ? Math.min(...births) : undefined, money: sum?.money_set, journal: sum?.journal, own: own?.find((q) => q.length <= 48), ...cal,
  };
}

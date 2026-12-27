// The Overview's one read of every area (overview.rs), and the calendar facts setup needs.
import { invoke } from "@tauri-apps/api/core";
import { mark } from "$lib/calendar-time";
import { prefs } from "$lib/prefs.svelte";
import { isOff, shownCals } from "$lib/prefs-logic";
import { AREAS } from "$lib/nav";
import { UNKNOWN, type Facts } from "./setup";
import type { Near } from "$lib/near-logic";

export type Summary = {
  habits: number; habits_today: number; week_done: number; week_of: number; habits_left: string[];
  due: number; due_done: number;
  focus_week: number;
  goals: number;
  deadline: { name: string; date: string; href: string } | null;
  money_left: number | null; money_set: boolean;
  jobs: number; cleaning_due: number;
  births: { name: string; born: string }[];
  trip: { name: string; from: string; to: string } | null;
  journal: number;
  journal_today: boolean; reset_left: number | null;
  watching: string[]; playing: string[];
  dates: Near[];
};

export const summary = (date: string) => invoke<Summary>("overview_summary", { date });

/** False for a page that is hidden: nothing is asked for it then. */
export const pageOn = (href: string) => !isOff(AREAS, prefs.hidden, href);

/** Every calendar of the user's that is switched on in Settings, holidays aside (the backend leaves those out). Throws "not set up", "not signed in" or "offline". */
export async function shownCalendars(): Promise<string[]> {
  return shownCals(await invoke<{ id: string; primary: boolean }[]>("calendar_list"), prefs.calOff).map((c) => c.id);
}

/** "-" periods in the year either side of today. Null when the calendar cannot be read. */
export async function calendarMarks(): Promise<{ period: boolean } | null> {
  if (!pageOn("/calendar")) return null;
  try {
    const ids = await shownCalendars();
    const day = 864e5, now = Date.now();
    const evs = await invoke<{ title: string }[]>("calendar_events", { calendars: ids, from: new Date(now - 365 * day).toISOString(), to: new Date(now + 365 * day).toISOString() });
    return { period: evs.some((e) => mark(e.title).kind === "period") };
  } catch { return null; }
}

// What setup knew at the last look, kept on this machine, so its steps show at once and only a changed tick moves.
const FACTS = "setup.facts";
export type Known = Pick<Facts, keyof typeof UNKNOWN>;
export function knownFacts(): Known {
  try { return { ...UNKNOWN, ...JSON.parse(localStorage.getItem(FACTS) ?? "{}") }; } catch { return { ...UNKNOWN }; }
}
export function noteFacts(f: Partial<Known>): Known {
  const all = { ...knownFacts(), ...f };
  try { localStorage.setItem(FACTS, JSON.stringify(all)); } catch {}
  return all;
}
export const factsOf = (s: Summary) => ({ habits: s.habits, goals: s.goals, money_set: s.money_set, births: s.births.length });

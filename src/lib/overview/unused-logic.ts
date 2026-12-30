// Which pages were never opened for a month, so that Overview can ask once whether they may leave the menu. No Tauri or $lib imports, so
// `npm test` runs it. It counts the days the app was used, not the days that went by: after a holiday nothing is unused.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { switchesOf, visibleAreas } from "../prefs-logic.ts";

/** `n`: on how many days the app was used, `day`: the last of them, `at`: the `n` when a tab was opened last, `asked`: what was asked already. */
export type Used = { day: string; n: number; at: Record<string, number>; asked: string[] };
export const NONE: Used = { day: "", n: 0, at: {}, asked: [] };
export const MONTH = 30;

type Tab = { href: string; label: string };
type Name = { id: string; label: string; subs: Tab[]; one?: true; always?: true };
export type Unused = { what: string; label: string };

/** The app is used today, and `opened` is a tab that opens now. A tab that is new to the count starts today. */
export function use(was: Used, today: string, tabs: string[], opened?: string): Used {
  const n = was.day === today ? was.n : was.n + 1, at = { ...was.at };
  for (const t of tabs) at[t] ??= n;
  if (opened && tabs.includes(opened)) at[opened] = n;
  return { ...was, day: today, n, at };
}

/** Names and tabs of the menu that were not opened on the last 30 days of use and were not asked about. A name goes whole when none of
    its tabs was opened. Overview and Settings always stay. `off` is what does not stand in the menu now. */
export function unused(areas: Name[], off: string[], u: Used): Unused[] {
  const old = (t: Tab) => t.href in u.at && u.n - u.at[t.href] >= MONTH, fresh = (what: string) => !u.asked.includes(what);
  return visibleAreas(areas, off).filter((a) => !a.always).flatMap((a) => {
    const tabs = a.subs.filter((t) => t.href !== "/");
    if (a.id !== "overview" && tabs.every(old)) return fresh(a.id) ? [{ what: a.id, label: a.label }] : [];
    return a.one ? [] : tabs.filter((t) => old(t) && fresh(t.href)).map((t) => ({ what: t.href, label: t.label }));
  });
}

/** What is out of the menu after these names and tabs go, `out`, or after one comes back. */
export const awayAfter = (areas: Name[], away: string[], what: string[]): string[] =>
  [...new Set([...away, ...what.flatMap((w) => { const a = areas.find((a) => a.id === w); return a ? switchesOf(a) : [w]; })])];

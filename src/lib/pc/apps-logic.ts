// The PC section's app list and updates, without the page.
// @ts-ignore node strips types, so the test needs the .ts extension
import { sayWhat } from "./what.ts";

export type Update = { id: string; name: string; version: string; available: string; held: boolean; running: boolean; admin: boolean; ok: boolean | null; result: string };
/** An installed app and who updates it: "winget", "store", a launcher, or "" for nobody that can be asked. `winget` is its id there. */
export type Checked = { id: string; name: string; by: string; winget: string };
export type Updates = { at: number; auto_at: number; missing: boolean; /** winget's id of the one that updates now, also when the background does it */ doing?: string; items: Update[]; apps?: Checked[] };
export type App = { id: string; name: string; version: string; publisher: string; size: number | null; game: boolean; kind: "app" | "store" | "epic" | /** only the install tool of Windows knows it */ "other"; open: boolean; uninstall: boolean };

/** The new versions by the row that shows them, those that did not update yet. One that Windows' install tool knows and the
    list does not comes in `other`: it gets a row of its own, so no new version is lost, and one that is held back can be let go. */
export function fresh({ items, apps = [] }: Updates) {
  const open = items.filter((i) => i.ok !== true), of = new Map(open.map((i) => [i.id, i])), by = new Map<string, Update>();
  for (const a of apps) { const i = of.get(a.winget); if (i) by.set(a.id, i); }
  const shown = new Set([...by.values()].map((i) => i.id));
  return { by, other: open.filter((i) => !shown.has(i.id)) };
}

/** What to know before an update, or how the last try went. */
export const note = (i: Update) => (i.ok !== null ? i.result : i.held ? "" : i.running ? "It is running. Close it to update it." : i.admin ? "Windows may ask you for a yes." : "");

/** A long version for a small button: its start and its end, with the cut in the middle. The menu of the app says all of it. */
export const middle = (v: string, most = 11) => (v.length <= most ? v : `${v.slice(0, Math.ceil((most - 1) / 2))}…${v.slice(-Math.floor((most - 1) / 2))}`);

/** The new versions in one short line: those of open apps wait until they are closed, and `auto`: which ones need a yes. */
export function waiting(items: Update[], auto: boolean): string {
  const open = items.filter((i) => i.ok !== true && !i.held), yes = open.filter((i) => i.admin || i.ok === false).length, runs = open.filter((i) => i.running).length;
  if (!open.length) return "";
  const all = `${open.length} ${open.length === 1 ? "has" : "have"} a new version`;
  const why = [auto && yes && `${yes} ${yes === 1 ? "needs" : "need"} your yes`, runs && `${runs} once closed`].filter(Boolean).join(", ");
  return `${all}${why ? `: ${why}` : ""}.`;
}

export type By = "time" | "size" | "name";
/** The sort that was kept. */
export const sortOf = (kept: unknown): By => (kept === "time" || kept === "name" ? kept : "size");

/** How long an app was in front, by its row. Seconds; `last` is a day, as 2026-12-23, or "". */
export type Used = { secs: number; week: number; last: string };
/** `since`: the first day that Life OS counted, or "". */
export type Times = { since: string; apps: Record<string, Used> };
/** What the time of the apps goes back to, in the first month: after it nobody asks. */
export function sinceWhen(since: string, today: string): string {
  const day = new Date(`${since || today}T12:00`), n = Math.round((+new Date(`${today}T12:00`) - +day) / 864e5);
  return !since ? "The time starts to count today" : n > 30 ? "" : n <= 0 ? "since today" : `since ${day.toLocaleDateString("en-GB", { day: "numeric", month: "short" })}`;
}
/** The time on a row. Under a minute is no use worth a word. */
export const spent = (u?: Used) => (!u || u.secs < 60 ? "" : u.secs < 3570 ? `${Math.round(u.secs / 60)} min` : `${Math.round(u.secs / 3600).toLocaleString("en-GB")} h`);
/** The day an app was used last: "Today", "3 days ago", "12 Nov", "12 Nov 2024". `today` is a day as well. */
export function lastly(last: string, today: string): string {
  if (!last) return "";
  const day = new Date(`${last}T12:00`), n = Math.round((+new Date(`${today}T12:00`) - +day) / 864e5);
  return n <= 0 ? "Today" : n === 1 ? "Yesterday" : n < 7 ? `${n} days ago` : day.toLocaleDateString("en-GB", { day: "numeric", month: "short", ...(last.slice(0, 4) !== today.slice(0, 4) && { year: "numeric" }) });
}

const wordsOf = (q: string) => q.toLowerCase().split(/\s+/).filter(Boolean);
/** The apps to show: every word of the search in the name, the maker or the line that says what it is, by name, the most used first or the biggest first. */
export function pick<T extends App>(apps: T[], q: string, by: By, used: Record<string, Used> = {}) {
  const words = wordsOf(q);
  const found = apps.filter((a) => { if (!words.length) return true; const text = `${a.name} ${a.publisher} ${sayWhat(a.name, a.publisher)}`.toLowerCase(); return words.every((w) => text.includes(w)); });
  if (by === "time") return found.sort((a, b) => (used[b.id]?.secs ?? 0) - (used[a.id]?.secs ?? 0) || (used[b.id]?.last ?? "").localeCompare(used[a.id]?.last ?? ""));
  return by === "size" ? found.sort((a, b) => (b.size ?? -1) - (a.size ?? -1)) : found;
}
/** The line that a search found an app by, when its name does not say it. */
export function why(a: App, q: string) {
  const name = a.name.toLowerCase();
  return wordsOf(q).every((w) => name.includes(w)) ? "" : sayWhat(a.name, a.publisher);
}

/** How many rows of each section stand on the page when `most` are built, one section after the other. -1: its turn has not come,
    so nothing on the page moves down later. */
export function upTo(counts: number[], most: number): number[] {
  let left = most;
  return counts.map((n) => { const now = left > 0 ? Math.min(n, left) : -1; left -= n; return now; });
}

/** What the page asks before it uninstalls. */
export const question = (a: App) =>
  a.kind === "store" ? "Windows takes it away at once, with what it saved inside itself." : a.kind === "epic" ? "Epic uninstalls this one. Epic opens." : "Its own uninstaller opens and does the rest.";

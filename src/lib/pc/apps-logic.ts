// The PC section's app list and updates, without the page.
// @ts-ignore node strips types, so the test needs the .ts extension
import { sayWhat } from "./what.ts";

export type Update = { id: string; name: string; version: string; available: string; held: boolean; running: boolean; admin: boolean; ok: boolean | null; result: string };
/** An installed app and who updates it: "winget", "store", a launcher, or "" for nobody that can be asked. `winget` is its id there. */
export type Checked = { id: string; name: string; by: string; winget: string };
export type Updates = { at: number; auto_at: number; missing: boolean; items: Update[]; apps?: Checked[] };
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

export type By = "size" | "name";
/** The sort that was kept. "date" was a third one. */
export const sortOf = (kept: unknown): By => (kept === "size" || kept === "date" ? "size" : "name");

const wordsOf = (q: string) => q.toLowerCase().split(/\s+/).filter(Boolean);
/** The apps to show: every word of the search in the name, the maker or the line that says what it is, by name or the biggest first. */
export function pick<T extends App>(apps: T[], q: string, by: By) {
  const words = wordsOf(q);
  const found = apps.filter((a) => { if (!words.length) return true; const text = `${a.name} ${a.publisher} ${sayWhat(a.name, a.publisher)}`.toLowerCase(); return words.every((w) => text.includes(w)); });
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

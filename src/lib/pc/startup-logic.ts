// What starts with Windows, as PC > Apps shows it: on which app each entry stands, and what it says.
// @ts-ignore node strips types, so the test needs the .ts extension
import { sayWhat, whatIs } from "./what.ts";

export type Row = {
  id: string; key: string; /** its app in the list of apps, "" for one that belongs to none */ app: string; name: string; maker: string; on: boolean; gone: boolean;
  /** "none": installed, and Windows does not know it as a start-up app. */
  place: "user" | "folder" | "app" | "all" | "all-folder" | "task" | "service" | "none";
  /** It counts for everyone on this PC, so Windows asks for a yes before its switch. */
  asks: boolean;
  /** Why there is no switch, or "". */
  locked: string;
  /** A part of Windows itself. */
  windows: boolean;
  /** Life OS can take the entry out for good, and bring it back. */
  out: boolean;
};

/** Installed, but with no window to open: a command line tool or a part of another app. There is nothing to switch. */
export const windowless = (r: Row) => r.place === "none" && !!r.locked;

/** The entries of each app, by its id, and what is left: no app of the list starts it. `ids`: the apps that show. */
export function byApp(rows: Row[], ids: Set<string>) {
  const by = new Map<string, Row[]>(), rest: Row[] = [];
  for (const r of rows) {
    if (!ids.has(r.app)) { if (!windowless(r)) rest.push(r); }
    else if (by.has(r.app)) by.get(r.app)!.push(r);
    else by.set(r.app, [r]);
  }
  return { by, rest };
}
/** One app and what of it starts with Windows. `id`: its row in the list of apps, "" when it has none. */
export type Starter = { key: string; id: string; name: string; entries: Row[] };
/** What starts with Windows, by app, each app once: those that open, helpers that work in the background, and what is off. Only what can be
    changed is here. `stay`: switched off while the page shows, so the row keeps its place. */
export function starters(rows: Row[], names: Map<string, string>, stay: Set<string>) {
  const all = new Map<string, Starter>();
  for (const r of rows) {
    if (r.locked || (r.place === "none" && !r.on && !stay.has(r.key))) continue;
    const name = names.get(r.app), key = name ? `app ${r.app}` : r.key, g = all.get(key);
    if (g) g.entries.push(r); else all.set(key, { key, id: name ? r.app : "", name: name ?? r.name, entries: [r] });
  }
  const list = [...all.values()].sort((a, b) => a.name.localeCompare(b.name)), on = (r: Row) => r.on || stay.has(r.key);
  return { opens: list.filter((g) => g.entries.some((r) => on(r) && !behind(r))), helpers: list.filter((g) => g.entries.some(on) && !g.entries.some((r) => on(r) && !behind(r))), off: list.filter((g) => !g.entries.some(on)) };
}
/** A service or a task: a helper that works in the background. */
export const behind = (r: Row) => r.place === "task" || r.place === "service";

/** Every word of the search, in the name of the app, or in the name, the maker or the line of one of its entries. */
export function find(list: Starter[], q: string) {
  const words = q.toLowerCase().split(/\s+/).filter(Boolean);
  return words.length ? list.filter((g) => { const text = [g.name, ...g.entries.flatMap((r) => [r.name, r.maker, sayWhat(r.name, r.maker)])].join(" ").toLowerCase(); return words.every((w) => text.includes(w)); }) : list;
}

/** A row stays where it was when the page opened, also after its switch. Only a new app starts the order again. */
export function inPlace(order: string[], rows: Row[]) {
  const at = new Map(order.map((k, i) => [k, i]));
  return rows.every((r) => at.has(r.key)) ? rows.toSorted((a, b) => at.get(a.key)! - at.get(b.key)!) : rows;
}

/** Why it is better to leave this one on, or "". */
export const keep = (r: Row) => (r.on && !r.gone && whatIs(r.name, r.maker)?.stay) || "";

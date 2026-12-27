// What starts with Windows, as PC > Apps shows it: on which app each entry stands, and what it says.
// @ts-ignore node strips types, so the test needs the .ts extension
import { sayWhat, whatIs } from "./what.ts";

export type Row = {
  id: string; key: string; /** its app in the list of apps, "" for one that belongs to none */ app: string; name: string; maker: string; on: boolean; gone: boolean;
  /** "none": installed, and Windows does not know it as a start-up app. */
  place: "user" | "folder" | "app" | "all" | "all-folder" | "task" | "service" | "none";
  /** Why there is no switch, or "". */
  locked: string;
  /** A part of Windows itself. */
  windows: boolean;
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
/** What opens when you sign in, and what would if its file were there. Services and tasks work in the background and open nothing. */
export const starting = (rows: Row[]) => rows.filter((r) => (r.on || (r.gone && !r.locked)) && r.place !== "task" && r.place !== "service");

/** Every word of the search, in the name, the maker or the line that says what it is. */
export function find(rows: Row[], q: string) {
  const words = q.toLowerCase().split(/\s+/).filter(Boolean);
  return words.length ? rows.filter((r) => { const text = `${r.name} ${r.maker} ${sayWhat(r.name, r.maker)}`.toLowerCase(); return words.every((w) => text.includes(w)); }) : rows;
}

/** A row stays where it was when the page opened, also after its switch. Only a new app starts the order again. */
export function inPlace(order: string[], rows: Row[]) {
  const at = new Map(order.map((k, i) => [k, i]));
  return rows.every((r) => at.has(r.key)) ? rows.toSorted((a, b) => at.get(a.key)! - at.get(b.key)!) : rows;
}

/** "On, for everyone": the state of a row without a switch, and what starts it. */
export const stateOf = (r: Row) => {
  const by = r.locked.includes("policy") ? "set by a policy" : r.locked.startsWith("Part") ? "part of Windows" : { all: "for everyone", "all-folder": "for everyone", task: "at a set time", service: "in the background" }[r.place as string] ?? "";
  return [r.on ? "On" : "Off", by].filter(Boolean).join(", ");
};

/** The line on the row of an app: the word at its switch, or what holds when nobody here can switch it. An app can have two
    entries: then the one with a name of its own says it. */
export const lineOf = (r: Row, app: string) =>
  `${r.name === app ? "Starts" : `${r.name} starts`} with Windows${r.locked ? `: ${r.gone ? "its file is gone" : stateOf(r).replace(/^O/, "o")}` : ""}`;

/** Under an app that starts with Windows: safe to turn off, or why it is better to keep. */
export function advice(r: Row): { text: string; safe: boolean } | null {
  const w = whatIs(r.name, r.maker);
  if (!r.on || r.gone || r.locked) return null;
  return w?.off ? { text: `Safe to turn off. ${w.off}`, safe: true } : w?.stay ? { text: `Better on. ${w.stay}`, safe: false } : null;
}

// Pure maths for the Plan page: its lists, kinds, colours, what is due. No Tauri or $lib imports, so `npm test` runs it.
// Dates are local YYYY-MM-DD strings.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { SWATCHES } from "../calendar/colors.ts";
// @ts-expect-error as above
import { fmtDate, fmtNum } from "../fmt.ts";
// @ts-expect-error as above
import { clock, finished, parse, when } from "../plan-logic.ts";
// @ts-expect-error as above
import { keyed as names } from "../steady.ts";

export type Step = { line: number; raw: string; text: string; done: boolean; date: string | null };
/** `mtime` is when its file changed last, in ms since 1970. */
export type Entry = { file: string; title: string; fields: Record<string, string>; items: Step[]; mtime?: number };

export const STATUSES = ["Planning", "Doing", "On hold", "Done"] as const;

/** The status of a project; anything unknown or missing reads as Planning. */
export const status = (e: Entry) => STATUSES.find((s) => s.toLowerCase() === (e.fields.status ?? "").trim().toLowerCase()) ?? "Planning";

/** "£3,350" or "618" into a number; null when empty or not a number. */
export function num(s: string | undefined) {
  const t = (s ?? "").replace(/[£,\s]/g, "");
  const n = t === "" ? NaN : Number(t);
  return Number.isFinite(n) ? n : null;
}

/** 618 as "£618", 12.5 as "£12.50". */
export const money = (n: number) => `£${fmtNum(n, Number.isInteger(n) ? 0 : 2, 2)}`;

/** "£618 of £3,350 spent", or "" when the project has no budget. */
export function spent(e: Entry) {
  const b = num(e.fields.budget);
  return b === null || b <= 0 ? "" : `${money(num(e.fields.spent) ?? 0)} of ${money(b)} spent`;
}

/** Whole days from `a` to `b`, counted on the calendar. */
export const days = (a: string, b: string) => {
  const t = (s: string) => Date.UTC(+s.slice(0, 4), +s.slice(5, 7) - 1, +s.slice(8, 10));
  return Math.round((t(b) - t(a)) / 864e5);
};

/** "14 days to go", "due today", "3 days late". */
export function left(date: string, today: string) {
  const n = days(today, date);
  return n < 0 ? `${-n} day${n === -1 ? "" : "s"} late` : n === 0 ? "due today" : `${n} day${n === 1 ? "" : "s"} to go`;
}

/** When a task is due, in words: "3 days late", "Today", "Friday", "Tue 22 Dec". */
export function dueSays(date: string, today: string) {
  const n = days(today, date);
  return n < 0 ? left(date, today) : n > 1 && n < 7 ? fmtDate(parse(date), { weekday: "long" }) : when(date, today);
}

// ---- The kind of a task ----

export type Kind = "" | "Exam" | "Deadline";
export const KINDS = ["Exam", "Deadline"] as const;
const WORD = { Exam: "Exam", Deadline: "Due" } as const; // how the file writes a kind, as the Work page always did

/** A task line starts with its kind: `Exam: Final`, `Due: Essay` (or `Deadline: Essay`, typed by hand). A plain task has none. */
export function kindOf(text: string): { kind: Kind; name: string } {
  const m = /^\s*(exam|due|deadline)\s*:\s*(\S.*)$/i.exec(text);
  return m ? { kind: m[1].toLowerCase() === "exam" ? "Exam" : "Deadline", name: m[2].trim() } : { kind: "", name: text.trim() };
}

/** A task as its row says it: the time at the end of its words stands beside its day. */
export function rowOf(it: Step) {
  const { kind, name } = kindOf(it.text), time = it.date ? clock(it.text) : "";
  const end = time ? /\s+\d{1,2}:\d\d(?:\s*[-–]\s*(\d{1,2}:\d\d))?\s*$/.exec(name) : null; // "15:00", or "15:00-15:45" from the calendar
  return end ? { kind, name: name.slice(0, end.index), time: time + (end[1] ? `-${end[1]}` : "") } : { kind, name, time: "" };
}

/** The text for the file. A kind typed in front of the name counts when none is picked. */
export function withKind(kind: Kind, text: string) {
  const own = kindOf(text), k = kind || own.kind;
  return k ? `${WORD[k]}: ${own.name}` : own.name;
}

// ---- Groups ----

/** One list as the page shows it: the main list, a project or class, or a goal with its steps. `id` stays the same when the file
    of a project moves out of the old Work folder. */
export type Group = {
  is: "main" | "project" | "goal"; id: string; file: string; title: string; area: string; colour: string; due: string; closed: boolean;
  items: Step[]; done: number; next: string; e: Entry;
};

export const areaOf = (e: Entry) => (e.fields.area ?? e.fields.type ?? "").trim();
/** The date of the group itself, "" when the line holds no date. */
export const dueOf = (e: Entry) => (/^\d{4}-\d{2}-\d{2}$/.test(e.fields.due ?? "") ? e.fields.due : "");
/** The earliest date still open: a task or the group itself. "" when nothing waits. */
export const nextDate = (e: Entry) =>
  status(e) === "Done" ? "" : [dueOf(e), ...e.items.filter((i) => !i.done).map((i) => i.date ?? "")].filter(Boolean).sort()[0] ?? "";

const byName = new Intl.Collator("en", { numeric: true }).compare; // one for all: localeCompare makes a new one each time
export const stem = (file: string) => file.replace(/^.*\//, "").replace(/\.md$/i, "");
/** Where a group stands on this visit, by its id: what was used last has the lowest number (used.svelte.ts). */
export type Place = (id: string) => number;
/** Projects and old Work files as one list, by name, or as `place` says. */
export function groupsOf(projects: Entry[], work: Entry[], place: Place = () => 0): Group[] {
  const taken = new Set(projects.map((e) => stem(e.file)));
  const id = (e: Entry) => (projects.includes(e) || !taken.has(stem(e.file)) ? stem(e.file) : e.file);
  const all = [...projects, ...work].map((e) => ({ id: id(e), e }));
  const colour = coloursOf(all);
  return all.map(({ id, e }) => ({
    ...group("project", id, e), colour: colour.get(id)!, closed: status(e) === "Done",
  })).sort((a, b) => place(a.id) - place(b.id) || byName(a.title, b.title) || byName(a.id, b.id) || (a.id < b.id ? -1 : 1));
}
const group = (is: Group["is"], id: string, e: Entry): Group => ({
  is, id, e, file: e.file, title: e.title, area: areaOf(e), colour: "", due: dueOf(e), closed: false,
  items: e.items, done: e.items.filter((i) => i.done).length, next: nextDate(e),
});

export const MAIN = "todo.md"; // the main list, by its file
type Goal = { file: string; title: string; area: string; by: string | null; steps: Step[]; mtime?: number };
/** Every list of the page: the main list, the projects, then the goals: as `place` and `aim` say, else the one that ends first on top. A finished goal stands last, but `reached` was finished on this visit, and stays where it is. */
export function listsOf(main: Step[], goals: Goal[], projects: Entry[], work: Entry[], reached = "", place?: Place, aim: Place = () => 0): Group[] {
  const aims = goals.map((g): Group => {
    const e = { file: g.file, title: g.title, fields: { area: g.area, due: g.by ?? "" }, items: g.steps, mtime: g.mtime };
    return { ...group("goal", g.file, e), colour: "var(--gold)", closed: finished(g) };
  });
  return [
    { ...group("main", MAIN, { file: MAIN, title: "Main list", fields: {}, items: main }), colour: "var(--accent)" },
    ...groupsOf(projects, work, place),
    ...aims.sort((a, b) => Number(a.closed && a.id !== reached) - Number(b.closed && b.id !== reached) || aim(a.id) - aim(b.id) || (a.due || "9").localeCompare(b.due || "9") || byName(a.title, b.title)),
  ];
}

/** The lists to choose from, with a word in front of a goal: it can have the name of a project. */
export const listNames = (groups: Group[]) => groups.map((g) => ({ value: g.id, label: g.is === "goal" ? `Goal: ${g.title}` : g.title }));

/** The badge of a goal, by what is done. "" before the first step. */
export function badgeOf(g: Group, today: string): "" | "first-step" | "half-way" | "goal-done" | "early" {
  // shortcut: no file says when a goal was done, so "early" lasts until its date and is "goal-done" after it.
  if (g.closed) return g.due > today ? "early" : "goal-done";
  return !g.done ? "" : g.done * 2 >= g.items.length ? "half-way" : "first-step";
}

// ---- Colours ----

export const COLOURS = SWATCHES as readonly (readonly [string, string])[];
const AUTO = COLOURS.slice(0, 8); // Brown and Grey look switched off, so they are only for choosing
const named = (name: string | undefined) => COLOURS.find(([, n]) => n.toLowerCase() === (name ?? "").trim().toLowerCase());

/** The colour of every group. One without a `Colour:` line gets its own from its name, and two of those share one only when all are used. */
export function coloursOf(all: { id: string; e: Entry }[]): Map<string, string> {
  const out = new Map<string, string>(), used = new Map<string, number>();
  for (const { id, e } of [...all].sort((a, b) => (a.id < b.id ? -1 : 1))) {
    const own = named(e.fields.colour);
    if (own) { out.set(id, own[0]); continue; }
    let h = 7;
    for (const c of id) h = (h * 31 + c.codePointAt(0)!) >>> 0;
    const least = Math.min(...AUTO.map(([x]) => used.get(x) ?? 0));
    let k = h % AUTO.length;
    while ((used.get(AUTO[k][0]) ?? 0) > least) k = (k + 1) % AUTO.length;
    out.set(id, AUTO[k][0]);
    used.set(AUTO[k][0], least + 1);
  }
  return out;
}
/** The name of a colour, as the file keeps it. */
export const colourName = (hex: string) => COLOURS.find(([x]) => x === hex)?.[1] ?? COLOURS[0][1];
/** The colour a new group starts with: the one the fewest groups have. */
export function freshColour(groups: { colour: string }[]) {
  const n = (x: string) => groups.filter((g) => g.colour === x).length;
  return AUTO.reduce((best, c) => (n(c[0]) < n(best[0]) ? c : best))[1];
}

// ---- Tasks ----

/** The tasks of a group with their names (steady.ts). */
export const keyed = (id: string, items: Step[]): { key: string; it: Step }[] => names(() => id, items);

/** By day, then by the clock time at the end of the words. Without a day last, and in a day without a time last. */
export const byTime = (a: string | null, at: string, b: string | null, bt: string) =>
  (a ?? "9").localeCompare(b ?? "9") || (a ? (clock(at) || "9").localeCompare(clock(bt) || "9") : 0);
/** Nothing of it asks for him now: it is done, or it is on hold. */
const rests = (g: Group) => g.closed || status(g.e) === "On hold";

export type Soon = { id: string; key: string; name: string; kind: Kind; from: string; date: string; n: number };
/** What is due over all groups within `within` days, late things first: open tasks, and the dates of the groups. */
export function soon(groups: Group[], today: string, within = 7): Soon[] {
  return groups.filter((g) => !rests(g)).flatMap((g) => [
    ...(g.due ? [{ id: g.id, key: "", name: g.title, kind: "" as Kind, from: g.title, date: g.due, text: "" }] : []),
    ...keyed(g.id, g.items).filter(({ it }) => !it.done && it.date).map(({ key, it }) => ({ id: g.id, key, ...kindOf(it.text), from: g.title, date: it.date!, text: it.text })),
  ]).map((x) => ({ ...x, n: days(today, x.date) })).filter((x) => x.n <= within)
    .sort((a, b) => byTime(a.date, a.text, b.date, b.text) || Number(!!b.kind) - Number(!!a.kind) || byName(a.name, b.name))
    .map(({ text: _, ...x }) => x);
}

export type Next = { id: string; key: string; name: string; from: string; date: string };
/** The open tasks in the order to do them: what is due first, then those with no date: of the main list, the goals, the projects. */
export function upNext(groups: Group[], today: string): Next[] {
  const order = { main: 0, goal: 1, project: 2 };
  const due = soon(groups, today, Infinity).filter((x) => x.key);
  const free = groups.filter((g) => !rests(g)).sort((a, b) => order[a.is] - order[b.is])
    .flatMap((g) => keyed(g.id, g.items).filter(({ it }) => !it.done && !it.date).map(({ key, it }) => ({ id: g.id, key, name: kindOf(it.text).name, from: g.title, date: "" })));
  return [...due.map(({ id, key, name, from, date }) => ({ id, key, name: rowOf({ text: name, date } as Step).name, from, date })), ...free];
}
/** The task to do next. */
export const nextUp = (groups: Group[], today: string): Next | undefined => upNext(groups, today)[0];

/** The task to put another one above, so it lands at place `at` of the rows on screen. Null is the end of the group. */
export const above = (rows: { it: Step }[], at: number): [number, string] | null => (at < rows.length ? [rows[at].it.line, rows[at].it.raw] : null);

// The texts of the app that save themselves, each with how it is read, written and put together (put.ts).
import { journalRead, journalSave, notesList, notesMtime, notesSave, resetRead, resetSave } from "$lib/mind/mind";
import { people, savePlan, trips } from "$lib/life/life";
import { saveNote } from "$lib/people/api";
import { merge1, merge3 } from "./merge";
import type { Kind } from "./put";

const trim = (s: string) => s.replace(/\r\n/g, "\n").trim();
const line = (s: string) => s.trim().replace(/\s+/g, " ");
/** The fields that are free text, one by one. */
function texts<V extends Record<string, unknown>>(keys: (keyof V)[], base: V, mine: V, theirs: V) {
  const v = { ...mine };
  let both = false;
  for (const k of keys) {
    const m = merge3(base[k] as string, mine[k] as string, theirs[k] as string);
    v[k] = m.text as V[keyof V];
    both ||= m.both;
  }
  return { v, both };
}

export type NoteText = { title: string; body: string; pinned: boolean };
export const noteText: Kind<NoteText> = {
  name: "note",
  read: async (id) => { const n = (await notesList()).find((x) => x.file === id); return n && { v: { title: n.title, body: n.body, pinned: n.pinned }, mtime: n.mtime }; },
  write: async (id, v, since) => { const file = await notesSave(id, v.title, v.body, v.pinned, id ? since : undefined); return { id: file, mtime: await notesMtime(file) }; },
  merge(base, mine, theirs) {
    const m = texts(["body"], base, mine, theirs);
    const title = line(mine.title) === base.title ? theirs.title : merge1(base.title, mine.title, theirs.title); // two new names: both stay
    return { v: { ...m.v, title, pinned: mine.pinned === base.pinned ? theirs.pinned : mine.pinned }, both: m.both || (title !== mine.title && title !== theirs.title) };
  },
  peek: notesMtime,
  clean: (v) => ({ title: line(v.title), body: trim(v.body), pinned: v.pinned }),
  blank: (v) => !v.title && !v.body,
};

export type DayText = { text: string; grateful: string[] };
export const dayText: Kind<DayText> = {
  name: "day",
  read: async (id) => { const e = await journalRead(id); return { v: { text: e.text, grateful: three(e.grateful) }, mtime: e.mtime }; },
  write: async (id, v, since) => ({ id, mtime: await journalSave(id, v.text, v.grateful, since) }),
  merge(base, mine, theirs) {
    const m = texts(["text"], base, mine, theirs);
    return { v: { ...m.v, grateful: mine.grateful.map((g, i) => (line(g) === (base.grateful[i] ?? "") ? theirs.grateful[i] ?? "" : merge1(base.grateful[i] ?? "", g, theirs.grateful[i] ?? ""))) }, both: m.both };
  },
  peek: async (id) => (await journalRead(id)).mtime,
  clean: (v) => ({ text: trim(v.text), grateful: three(v.grateful).map(line) }),
};
/** The page shows three lines; a file may hold more, and they stay in it. */
export const three = (g: string[]) => [0, 1, 2].map((i) => g[i] ?? "");

export type WeekText = { wins: string; hard: string; next: string };
export const weekText: Kind<WeekText> = {
  name: "week",
  read: async (id) => { const r = await resetRead(id); return { v: { wins: r.wins, hard: r.hard, next: r.next }, mtime: r.mtime }; },
  write: async (id, v, since) => ({ id, mtime: await resetSave(id, v.wins, v.hard, v.next, since) }),
  merge: (base, mine, theirs) => texts(["wins", "hard", "next"], base, mine, theirs),
  peek: async (id) => (await resetRead(id)).mtime,
  clean: (v) => ({ wins: trim(v.wins), hard: trim(v.hard), next: trim(v.next) }),
};

export type PlanText = { plan: string };
export const planText: Kind<PlanText> = {
  name: "plan",
  read: async (id) => { const t = (await trips()).find((x) => x.file === id); return t && { v: { plan: t.plan }, mtime: t.mtime }; },
  write: async (id, v, since) => ({ id, mtime: await savePlan(id, v.plan, since) }),
  merge: (base, mine, theirs) => texts(["plan"], base, mine, theirs),
  clean: (v) => ({ plan: trim(v.plan) }),
};

/** The note about a person. The gifts stand in the same file, and Rust keeps them. */
export type PersonText = { note: string };
export const personText: Kind<PersonText> = {
  name: "person",
  read: async (id) => { const p = (await people()).find((x) => x.name === id); return p && { v: { note: p.note }, mtime: p.at }; },
  write: async (id, v, since) => ({ id, mtime: await saveNote(id, v.note, since) }),
  merge: (base, mine, theirs) => texts(["note"], base, mine, theirs),
  clean: (v) => ({ note: trim(v.note) }),
};

// The texts of the app that save themselves, each with how it is read, written and put together (put.ts).
import { invoke } from "@tauri-apps/api/core";
import { journalRead, journalSave, notesList, notesMtime, notesSave, resetRead, resetSave } from "$lib/mind/mind";
import { people, savePlan, trips } from "$lib/life/life";
import { lesson, saveLesson, type Words } from "$lib/life/learning";
import { saveNote } from "$lib/people/api";
import { dumps, saveDump } from "./dump";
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
  // Without its time the note is saved all the same: told otherwise, the next save would make a second one.
  write: async (id, v, since) => { const file = await notesSave(id, v.title, v.body, v.pinned, id ? since : undefined); return { id: file, mtime: await notesMtime(file).catch(() => 0) }; },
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

export type DumpText = { body: string };
export const dumpText: Kind<DumpText> = {
  name: "dump",
  read: async (id) => { const d = (await dumps()).find((x) => x.file === id); return d && { v: { body: d.body }, mtime: d.mtime }; },
  write: async (id, v, since) => { const p = await saveDump(id, v.body, id ? since : undefined); return { id: p.file, mtime: p.mtime }; },
  merge: (base, mine, theirs) => texts(["body"], base, mine, theirs),
  clean: (v) => ({ body: trim(v.body) }),
  blank: (v) => !v.body,
};

export type PlanText = { plan: string };
export const planText: Kind<PlanText> = {
  name: "plan",
  read: async (id) => { const t = (await trips()).find((x) => x.file === id); return t && { v: { plan: t.plan }, mtime: t.mtime }; },
  write: async (id, v, since) => ({ id, mtime: await savePlan(id, v.plan, since) }),
  merge: (base, mine, theirs) => texts(["plan"], base, mine, theirs),
  clean: (v) => ({ plan: trim(v.plan) }),
};

/** A new lesson has the key of its course and no id yet: "my_algebra#". */
export const isNew = (id: string | undefined) => !!id?.endsWith("#");
const block = (s: string) => s.replace(/\r\n?/g, "\n").replace(/^(?:[^\S\n]*\n)+/, "").trimEnd(); // a first line that is set in stays so
export const lessonText: Kind<Words> = {
  name: "lesson",
  read: async (id) => {
    if (isNew(id)) return;
    try { const { mtime, ...v } = (await lesson(id)).own!; return { v, mtime }; } catch (e) { if (/is gone/.test(String(e))) return; throw e; }
  },
  write: async (id, v, since) => { const r = await saveLesson(id, v, isNew(id) ? null : since); return { id: r.key, mtime: r.mtime }; },
  merge(base, mine, theirs) {
    const m = texts(["text"], base, mine, theirs), at = (l: Words["asks"]) => l.map((a) => JSON.stringify(a));
    const [b, t, own] = [at(base.asks), at(theirs.asks), at(mine.asks)], changed = own.join() !== b.join() && t.join() !== b.join() && own.join() !== t.join();
    // Both changed the questions: mine, and those of the other one that are new to me.
    const asks = !changed ? (own.join() === b.join() ? theirs.asks : mine.asks) : [...mine.asks, ...theirs.asks.filter((_, i) => !b.includes(t[i]) && !own.includes(t[i]))];
    return { v: { ...m.v, title: line(mine.title) === base.title ? theirs.title : merge1(base.title, mine.title, theirs.title), video: line(mine.video) === base.video ? theirs.video : mine.video, asks }, both: m.both || changed };
  },
  peek: async (id) => (await lesson(id)).own!.mtime,
  clean: (v) => ({ title: line(v.title), video: line(v.video), text: block(v.text), asks: v.asks.map((a) => ({ q: block(a.q), answer: block(a.answer) })).filter((a) => a.q || a.answer) }),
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

/** A memory file, one that he writes for Jarvis (brain/memory.rs). It is made with its name, so an empty id never comes here. */
export type MemoryText = { text: string };
export const memoryText: Kind<MemoryText> = {
  name: "memory",
  read: async (id) => { try { const m = await invoke<{ text: string; mtime: number }>("memory_read", { name: id }); return { v: { text: m.text }, mtime: m.mtime }; } catch (e) { if (/is gone/.test(String(e))) return; throw e; } },
  write: async (id, v, since) => ({ id, mtime: await invoke<number>("memory_save", { name: id, text: v.text, since }) }),
  merge: (base, mine, theirs) => texts(["text"], base, mine, theirs),
  peek: async (id) => (await invoke<{ mtime: number }>("memory_read", { name: id })).mtime,
  clean: (v) => ({ text: v.text.replace(/\r\n?/g, "\n").trimEnd() }),
};

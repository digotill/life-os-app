// Study guides (Courses and Uni folders): lessons read from JSON on each call, progress kept in learning.md (learning.rs).
// Your own courses are Markdown in learning\ and can be changed here (learning/own.rs).
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { mdBlocks, numbered, type Course, type Head, type Progress } from "./learning-logic";

export type Block = { p?: string; h?: string; src?: string; ul?: string[]; ol?: string[]; start?: number; code?: string; note?: string; table?: { head: string[]; rows: string[][] }; pics?: { src: string; alt: string; cap?: string }[]; video?: { url: string; title: string; by: string } };
export type Task = { q: string; /** the same as Markdown, for a question typed in the app */ ask?: Block[]; code?: string; answer: Block[] };
export type Problem = { id: string; lang: "cpp" | "lua" | "python"; title: string; q: string; starter: string; tests: string; hint?: string; solution?: string; why?: string; steps?: string };
/** A lesson as it is typed. */
export type Words = { title: string; video: string; text: string; asks: { q: string; answer: string }[] };
export type Lesson = { head: Head; body: Block[]; tasks: Task[]; problems: Problem[]; /** where its facts come from */ sources?: { name: string; url: string }[]; /** only in a course of your own */ own?: Words & { mtime: number } };
export type Index = { courses: Course[]; problems: string[]; progress: Progress };

export const index = () => ask<Index>("learning_index");
export async function lesson(key: string): Promise<Lesson> {
  const l = await invoke<Lesson>("learning_lesson", { key });
  return l.own ? { ...l, body: mdBlocks(l.own.text, true), tasks: l.own.asks.map((a, i) => ({ q: a.q, ask: numbered(a.q, i + 1), answer: mdBlocks(a.answer, true) })) } : l;
}
/** Gives the id of the new course. */
export const newCourse = (name: string, section: string) => invoke<string>("learning_course_new", { name, section });
/** Only what is given changes. */
export const setCourse = (id: string, name: string | null, section: string | null) => invoke<void>("learning_course_set", { id, name, section });
export const removeCourse = (id: string) => invoke<string>("learning_course_remove", { id });
/** `key` ends in `#` for a new lesson. */
export const saveLesson = (key: string, words: Words, since: number | null) => invoke<{ key: string; mtime: number }>("learning_lesson_save", { key, words, since });
export const moveLesson = (key: string, by: number) => invoke<void>("learning_lesson_move", { key, by });
export const removeLesson = (key: string) => invoke<string>("learning_lesson_remove", { key });
/** `read`, `unread` and `last` take a lesson key; `answer` takes `key.taskNumber`. */
export const mark = (kind: "read" | "unread" | "answer" | "last", key: string) => invoke<void>("learning_mark", { kind, key });
/** So many more minutes with this lesson. */
export const addTime = (key: string, min: number) => invoke<void>("learning_time", { key, min });

/** The saved answer, or null when there is none yet. */
/** The answer file: its words, none when there is no file yet, and the time that a save sends back. */
export const codeLoad = (lang: string, id: string) => invoke<{ text: string | null; since: number }>("code_load", { lang, id });
export const codeSave = (lang: string, id: string, text: string, since: number) => invoke<number>("code_save", { lang, id, text, since });
/** Runs the answer against the tests. Returns the panel text. */
export const codeSkipped = () => invoke<string[]>("code_skipped");
export const codeSkip = (id: string) => invoke<void>("code_skip", { id });
export const codeRun = (lang: string, answer: string, tests: string) => invoke<string>("code_run", { lang, answer, tests });
export const codeAsk = (lesson: string, q: string, answer: string, output: string) => invoke<string>("code_ask", { lesson, q, answer, output });

// Study guides (Courses and Uni folders): lessons read from JSON on each call, progress kept in learning.md (learning.rs).
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import type { Course, Head, Progress } from "./learning-logic";

export type Block = { p?: string; h?: string; src?: string; ul?: string[]; ol?: string[]; start?: number; code?: string; note?: string };
export type Task = { q: string; code?: string; answer: Block[] };
export type Problem = { id: string; lang: "cpp" | "lua" | "python"; title: string; q: string; starter: string; tests: string; hint?: string; solution?: string; why?: string; steps?: string };
export type Lesson = { head: Head; body: Block[]; tasks: Task[]; problems: Problem[] };
export type Index = { courses: Course[]; problems: string[]; progress: Progress };

export const index = () => ask<Index>("learning_index");
export const lesson = (key: string) => invoke<Lesson>("learning_lesson", { key });
/** `read`, `unread` and `last` take a lesson key; `answer` takes `key.taskNumber`. */
export const mark = (kind: "read" | "unread" | "answer" | "last", key: string) => invoke<void>("learning_mark", { kind, key });

/** The saved answer, or null when there is none yet. */
/** The answer file: its words, none when there is no file yet, and the time that a save sends back. */
export const codeLoad = (lang: string, id: string) => invoke<{ text: string | null; since: number }>("code_load", { lang, id });
export const codeSave = (lang: string, id: string, text: string, since: number) => invoke<number>("code_save", { lang, id, text, since });
/** Runs the answer against the tests. Returns the panel text. */
export const codeSkipped = () => invoke<string[]>("code_skipped");
export const codeSkip = (id: string) => invoke<void>("code_skip", { id });
export const codeRun = (lang: string, answer: string, tests: string) => invoke<string>("code_run", { lang, answer, tests });
export const codeAsk = (lesson: string, q: string, answer: string, output: string) => invoke<string>("code_ask", { lesson, q, answer, output });

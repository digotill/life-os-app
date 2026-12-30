// Plan > Brain dump: its files (src-tauri/src/dump.rs), and small rules for the words. The microphone is in dump-ear.svelte.ts.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { binned } from "$lib/undo.svelte";
import type { Step } from "./steps-logic";

export type Found = { text: string; done: boolean };
/** What Jarvis found in the words. A task that is `done` is in its place by now. */
export type Sorted = { tasks: Found[]; bugs: Found[]; ideas: Found[] };
/** `at`: when it began, "2027-03-03 09:15"; "" for a file that was named by hand. */
export type Dump = { file: string; at: string; body: string; sorted: Sorted | null; mtime: number; /** one for each task, in their order */ steps: Step[] };

/** The newest first. */
export const dumps = () => ask<Dump[]>("dump_list");
export const saveDump = (file: string, body: string, since?: number) => invoke<{ file: string; mtime: number }>("dump_save", { file, body, since });
export const deleteDump = (file: string) => invoke<string>("dump_delete", { file }).then(binned("Brain dump"));
/** Asks Claude, for up to a few minutes. */
export const sortDump = (file: string) => invoke<void>("dump_sort", { file });
/** Puts one task in its place, with the answers. */
export const doStep = (file: string, text: string, given: Record<string, string>) => invoke<void>("dump_do", { file, text, given });
export const undoStep = (file: string, text: string) => invoke<void>("dump_undo", { file, text });
/** Between tasks and ideas, or out of both (""), at a place in the list. */
export const moveLine = (file: string, text: string, from: "" | "tasks" | "ideas", to: "" | "tasks" | "ideas", at: number) => invoke<void>("dump_move", { file, text, from, to, at });

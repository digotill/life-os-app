// Watch, Games and Reading lists: Markdown files read and written by media.rs. The pages use the plan section only.
import { invoke } from "@tauri-apps/api/core";
import { binned } from "$lib/undo.svelte";
import type { Entry } from "./logic";

export type File = "watch" | "games" | "reading";

export const list = (file: File) => invoke<Entry[]>("media_list", { file });
export const add = (file: File, title: string, tag: string) => invoke<void>("media_add", { file, title, tag });
export const remove = (file: File, e: Entry) => invoke<string>("media_remove", { file, line: e.line, raw: e.raw }).then(binned(e.title));
/** Moves lines left in the old Watching or Playing section into the plan, and finished ones into the history. Returns how many moved. */
export const tidy = (file: File) => invoke<number>("media_tidy", { file });
/** Takes a planned title out and adds it to the history with the date. */
export const done = (file: File, e: Entry, date: string) => invoke<unknown>("media_done", { file, line: e.line, raw: e.raw, date });
/** Takes a tick back, with what `done` gave. */
export const undone = (file: File, ticked: unknown) => invoke<void>("media_undone", { file, ticked });

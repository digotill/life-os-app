// Journal, notes and Sunday reset: Markdown files read and written by mind.rs.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { binned } from "$lib/undo.svelte";
import { undoAway } from "$lib/life/life";

// `mtime` is ms since 1970 (0 = no file); pass it back as `since` and a save fails if the file changed after it.
export type Entry = { text: string; grateful: string[]; mtime: number };
export type Past = { date: string; first: string; words: number };
export type Note = { file: string; title: string; pinned: boolean; body: string; modified: string; mtime: number };
export type Tick = { text: string; done: boolean };
export type Reset = { checklist: Tick[]; wins: string; hard: string; next: string; mtime: number; steps: string[] };

/** Newest first. With `since` only the days from that one on: years of files take seconds on a cold disk. */
export const journalList = (since?: string) => ask<Past[]>("journal_list", { since });
/** The days with all these words, also the words of a date ("march 2025"). `first` is the line they are in. */
export const journalFind = (query: string) => invoke<Past[]>("journal_find", { query });
export const journalRead = (date: string) => invoke<Entry>("journal_read", { date });
/** Returns the new mtime. */
export const journalSave = (date: string, text: string, grateful: string[], since: number) => invoke<number>("journal_save", { date, text, grateful, since });

export const notesList = () => ask<Note[]>("notes_list");
/** An empty `file` makes a new note and returns its file name. */
export const notesSave = (file: string, title: string, body: string, pinned: boolean, since?: number) => invoke<string>("notes_save", { file, title, body, pinned, since });
export const notesMtime = (file: string) => invoke<number>("notes_mtime", { file });
export const notesArchive = (file: string, title: string) => invoke<string>("notes_archive", { file }).then(undoAway(`notes/${file}.md`, title || file));

/** A step that was written twice by hand is one step: the page finds it by its words. */
export const resetRead = (date: string) => invoke<Reset>("reset_read", { date }).then((r) => ({ ...r, checklist: r.checklist.filter((t, i, all) => all.findIndex((x) => x.text === t.text) === i) }));
/** The steps every week starts from, in reset.md. */
export const resetStepAdd = (name: string) => invoke<void>("reset_step_add", { name });
export const resetStepRename = (old: string, name: string) => invoke<void>("reset_step_rename", { old, new: name });
export const resetStepRemove = (name: string) => invoke<string>("reset_step_remove", { name }).then(binned(name));
/** Returns the new mtime. */
export const resetTick = (date: string, name: string, done: boolean, since?: number) => invoke<number>("reset_tick", { date, name, done, since });
export const resetSave = (date: string, wins: string, hard: string, next: string, since: number) => invoke<number>("reset_save", { date, wins, hard, next, since });

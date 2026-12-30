// Projects: Markdown files read and written by projects.rs.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import type { Entry, Step } from "./logic";

export type { Entry, Step } from "./logic";

/** `work` holds what the old Work page wrote. Such a file moves to `projects` by itself when something in it changes. */
export const entries = (folder: "projects" | "work", archived = false) => ask<Entry[]>("proj_list", { folder, archived });
export const createEntry = (title: string, fields: [string, string][]) => invoke<string>("proj_create", { folder: "projects", title, fields });
/** The key `title` is the name of the project. Returns the file as it is called now. */
export const setField = (file: string, key: string, value: string) => invoke<string>("proj_set", { file, key, value });
/** Puts a project away; returns where its file went, for `restoreEntry`. */
export const archiveEntry = (file: string) => invoke<string>("proj_archive", { file });
/** Moves a task above another one (its line and text), or to the end of a project. */
export const moveStep = (file: string, it: Step, to: string, above: [number, string] | null) => invoke<void>("proj_move", { file, line: it.line, raw: it.raw, to, above });
/** Moves a put-away project back; returns its new file. */
export const restoreEntry = (file: string) => invoke<string>("shelf_restore", { file });

// Projects and the vision board: Markdown files read and written by projects.rs and vision.rs.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { binned } from "$lib/undo.svelte";
import type { Entry, Step } from "./logic";
import type { Place } from "./pinboard";

export type { Entry, Step } from "./logic";
export type Tile = { line: number; raw: string; text: string; photo: string | null; /** of a photo, in pixels */ size?: [number, number] | null };
export type Board = { word: string; tiles: Tile[]; places: Place[] };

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

export const board = () => invoke<Board>("vision_board");
export const addWords = (text: string) => invoke<void>("vision_add_words", { text });
export const addPhoto = (name: string, caption: string, data: string) => invoke<string>("vision_add_photo", { name, caption, data });
/** Copies one of the Life OS photos onto the board; `key` is its key from the photo scan. */
export const addFromPhotos = (path: string, key: string) => invoke<string>("vision_add_from_photos", { path, key });
/** Where the pieces hang, from the back to the front. */
export const savePlaces = (places: Place[]) => invoke<void>("vision_places", { places });
export const photoUrl = (file: string) => invoke<string>("vision_photo", { file });
export const removeTile = (t: Tile) => invoke<string>("vision_remove", { line: t.line, raw: t.raw }).then(binned(t.text || "Picture"));

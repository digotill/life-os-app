// Watched, read and played lists: Markdown files read and written by history.rs.
import { invoke } from "@tauri-apps/api/core";
import { binned } from "$lib/undo.svelte";
import type { Item } from "./history-logic";

export type Kind = "watched" | "read" | "played";
export type Fields = { title: string; tag: string; rating: number; date: string; note: string };

export const list = (kind: Kind) => invoke<Item[]>("history_list", { kind });
export const add = (kind: Kind, f: Fields) => invoke<void>("history_add", { kind, ...f });
export const edit = (kind: Kind, e: Item, f: Fields) => invoke<void>("history_edit", { kind, line: e.line, raw: e.raw, ...f });
export const rate = (kind: Kind, e: Item, rating: number) => invoke<void>("history_rate", { kind, line: e.line, raw: e.raw, rating });
export const remove = (kind: Kind, e: Item) => invoke<string>("history_remove", { kind, line: e.line, raw: e.raw }).then(binned(e.title));

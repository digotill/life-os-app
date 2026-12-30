// The sections of one's own (src-tauri/src/sections.rs), read whole: the menu needs their names, a page its parts. The names of the last
// time are there from the first paint, so the menu does not move when the file is read.
import { invoke } from "@tauri-apps/api/core";
import { setOwn } from "$lib/nav";
import { iconOf } from "./icons";

export type Line = { line: number; raw: string; fields: string[]; done: boolean };
export type Held = { name: string; size: number; at: number; folder: boolean };
export type Kind = "files" | "list" | "cards" | "notes" | "table" | "numbers";
export type Part = { line: number; raw: string; title: string; kind: Kind; folder: string; head: Line | null; rows: Line[]; text: string; files: Held[] };
export type Section = { id: string; name: string; under: string; icon: string; parts: Part[] };
type Tab = Pick<Section, "id" | "name" | "under" | "icon">;

const KEY = "own.sections";
let last = "";
try { last = localStorage.getItem(KEY) ?? ""; } catch {}
const tabs = (): Tab[] => { try { const l = JSON.parse(last || "[]"); return Array.isArray(l) ? l : []; } catch { return []; } };

class Own {
  /** Undefined until it was read once. */
  all = $state.raw<Section[]>();
  problem = $state("");
  /** Counts each change of the menu: who shows AREAS reads it, so it draws again. */
  n = $state(0);
  /** The window that makes a section or changes one: what is known of it already. */
  making = $state.raw<{ /** the one that is changed */ id?: string; name: string; under: string }>();
  icons = $state.raw<Record<string, string>>({});
}
export const own = new Own();

function menu(list: Tab[]) {
  setOwn(list);
  own.icons = Object.fromEntries(list.map((s) => [s.id, iconOf(s.icon, s.name)]));
  own.n++;
}
menu(tabs());

let turn = 0;
export async function loadOwn() {
  const n = ++turn;
  try {
    const all = await invoke<Section[]>("section_list");
    if (n !== turn) return;
    own.all = all;
    own.problem = "";
    const now = JSON.stringify(all.map(({ id, name, under, icon }) => ({ id, name, under, icon })));
    if (now === (last || "[]")) return;
    last = now;
    localStorage.setItem(KEY, now);
    menu(tabs());
  } catch (e) { if (n === turn) { own.problem = String(e); own.all ??= []; } }
}

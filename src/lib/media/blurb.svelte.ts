// What a title is about (covers/blurb.rs), for the top of its page. Known ones are kept here too, so the words stand from the first frame.
import { invoke } from "@tauri-apps/api/core";
import { slug } from "./cover-logic";

export type Blurb = { text: string; year: number; genres: string[]; from: string };
const KEY = "media.blurbs", MOST = 80;
const load = (): Record<string, Blurb> => { try { return JSON.parse(localStorage.getItem(KEY) ?? "{}") ?? {}; } catch { return {}; } };
const store = $state<{ map: Record<string, Blurb> }>({ map: load() });
const asked = new Set<string>();
const keyOf = (title: string, kind: string) => `${kind === "show" ? "series" : kind} ${slug(title)}`;

/** Undefined while nobody has answered yet, an empty text when nobody knows it. */
export const blurbOf = (title: string, kind: string): Blurb | undefined => store.map[keyOf(title, kind)];

/** Asks once for each title, until one answer is here. No answer is no trouble: the page works without the words. */
export function wantBlurb(title: string, kind: string) {
  const k = keyOf(title, kind);
  if (!title || !["movie", "series", "show", "anime", "manga", "comic"].includes(kind) || asked.has(k)) return;
  asked.add(k);
  invoke<Blurb>("title_blurb", { title, kind }).then((b) => {
    if (!b) return;
    const { [k]: _, ...rest } = store.map;
    store.map = { ...Object.fromEntries(Object.entries(rest).slice(-MOST)), [k]: { text: b.text, year: b.year, genres: b.genres, from: b.from } };
    try { localStorage.setItem(KEY, JSON.stringify(store.map)); } catch { /* full: asked again next time */ }
  }, () => asked.delete(k)); // no web now: the next look at the title asks again
}

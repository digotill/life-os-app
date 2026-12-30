// Which albums, playlists and links were opened last, for the row "Played lately" of Music. Only in this window's own memory, no file has it.
import { lately } from "./play-logic";

const KEY = "music.lately";
export const lastHeard = (): string[] => { try { const l = JSON.parse(localStorage.getItem(KEY) ?? "[]"); return Array.isArray(l) ? l.filter((x) => typeof x === "string") : []; } catch { return []; } };
/** `id` as the page names it: that of an album, `list:` and a playlist, or the address of a link. All songs and a search are none of them. */
export function heard(id: string) {
  if (!id || id === "next" || id.startsWith("find:")) return;
  try { localStorage.setItem(KEY, JSON.stringify(lately(lastHeard(), id))); } catch { /* full */ }
}

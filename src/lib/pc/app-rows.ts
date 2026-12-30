// What the finder in Rust says about each app beside the old fields, without the page (src-tauri/src/apps/find.rs).
import type { App } from "./apps-logic";

export type Row = App & { /** the launcher, "folder" (a folder with games), "seen" (it ran once) or "" */ from: string; /** for the terminal */ tool: boolean; /** only its entry is left */ gone: boolean; hidden: boolean; /** its picture on this computer, once it was read */ icon: string | null };
export type Folder = { path: string; mine: boolean };
export type Mark = "game" | "not-game" | "hide" | "show" | "out" | "back";

export const LAUNCHERS: Record<string, string> = { steam: "Steam", epic: "Epic", riot: "Riot", xbox: "Xbox", ea: "EA", gog: "GOG", ubisoft: "Ubisoft", battlenet: "Battle.net" };
/** The launcher's own name, "" for a game that needs none. */
export const launcher = (from: string) => LAUNCHERS[from] ?? "";

/** The line under a name. */
export const about = (a: Row) => (a.gone ? "Not on this PC any more. Only its entry is left." : [a.tool && "Command line tool", launcher(a.from), a.publisher, a.version].filter((s, i, all) => s && all.indexOf(s) === i).join(" · "));

/** The three sections of the page, and the hidden ones that stay folded under them. Hidden wins, and a tool is no game. */
export const parts = <T extends Row>(rows: T[]) => {
  const seen = rows.filter((a) => !a.hidden);
  return { apps: seen.filter((a) => !a.tool && !a.game), games: seen.filter((a) => !a.tool && a.game), tools: seen.filter((a) => a.tool), hidden: rows.filter((a) => a.hidden) };
};

/** The list after a choice, so the page shows it at once. By name, as it is kept: two rows with one name change together. */
export function marked(rows: Row[], name: string, what: Mark): Row[] {
  if (what === "out") return rows.filter((a) => a.name !== name || !a.gone);
  const change = { game: { game: true }, "not-game": { game: false }, hide: { hidden: true }, show: { hidden: false }, back: {} }[what];
  return rows.map((a) => (a.name === name ? { ...a, ...change } : a));
}

/** What the Undo bar says, and what takes it back. "show" needs none: the row is on screen again. */
export const SAID: Partial<Record<Mark, { verb: string; back: Mark }>> = {
  game: { verb: "Now a game:", back: "not-game" }, "not-game": { verb: "No longer a game:", back: "game" }, hide: { verb: "Hidden", back: "show" }, out: { verb: "Taken off the list:", back: "back" },
};

const wordsIn = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().split(/[^\p{L}\p{N}]+/u).filter(Boolean);
/** The apps that the one field offers for these words, 3 at most: each word starts a word of the name. The name that is the words comes first, then one that begins with them. */
export function startable<T extends Row>(rows: T[], words: string): T[] {
  const q = wordsIn(words), all = q.join(" ");
  if (all.length < 2) return [];
  const fit = (a: T) => { const n = wordsIn(a.name).join(" "); return n === all ? 0 : n.startsWith(all) ? 1 : 2; };
  return rows.filter((a) => a.open && !a.hidden && !a.gone && q.every((w) => wordsIn(a.name).some((h) => h.startsWith(w)))).sort((a, b) => fit(a) - fit(b) || a.name.length - b.name.length).slice(0, 3);
}

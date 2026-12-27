// Where the user stopped in each file, shared by the watch and read pages. Writes go to media\progress.md.
import { progress, setProgress } from "./library";
import { openedLast, type Prog } from "./lib-logic";
import { ratios } from "./ratios.svelte";
import { sameOr } from "$lib/remember";

/** The length of a video in seconds, by its `rel`: noted by the player, or read once for the banner. */
export const lengths = ratios("lib.len");

class Store {
  map = $state.raw<Record<string, Prog>>({}); // in the order he opened them, the last one last, as in the file
  problem = $state("");

  async load() {
    try { this.map = sameOr(this.map, Object.fromEntries((await progress()).map((p) => [p.rel, p]))); this.problem = ""; } catch (e) { this.problem = String(e); }
  }
  /** A film, or a whole series, that he says he has seen. One after another, so the file keeps their order. */
  async done(rels: string[]) {
    const left = rels.filter((rel) => !this.map[rel]?.done);
    for (const rel of left) this.map = openedLast(this.map, { rel, pos: 0, done: true });
    for (const rel of left) await setProgress(rel, 0, true);
  }
  /** Updates the page at once, then the file. */
  set(rel: string, pos: number, done: boolean) {
    this.map = openedLast(this.map, { rel, pos: Math.floor(pos), done });
    setProgress(rel, Math.floor(pos), done).catch((e) => (this.problem = String(e)));
  }
}
export const prog = new Store();

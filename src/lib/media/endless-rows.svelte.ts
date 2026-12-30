// The rows without an end and the page of cards (src-tauri/src/endless.rs). What came is kept while the app runs, so a page that opens again
// stands at once as it was left.
import { invoke } from "@tauri-apps/api/core";
import { url } from "./library";

/** One cover. `art` is its file when it is on the disk already. */
export type Card = { id: string; title: string; kind: string; year: number; why: string; link: string; art: string };
export type Row = { key: string; title: string; cards: Card[] };
type View = { rows: Row[]; end: boolean; key: boolean };
export type Finds = { cards: Card[]; like: string; more: Card[]; key: boolean; problem: string };
export type Page = "watch" | "read";

/** All rows that a page has so far, and what it asks next. */
class Rows {
  all = $state.raw<Row[]>([]);
  end = $state(false);
  busy = $state(false);
  problem = $state("");
  /** Films are missing, as there is no TMDB key. */
  key = $state(false);
  #day = "";
  #page: Page;
  constructor(page: Page) { this.#page = page; }

  /** Tomorrow has other rows. They come when the page opens the next time, never under his hand. */
  open() { const d = new Date().toDateString(); if (this.#day !== d && !this.busy) this.fresh(d); }
  fresh(day = this.#day) { this.#day = day; this.all = []; this.end = false; this.problem = ""; }
  async more() {
    if (this.busy || this.end) return;
    this.busy = true; this.problem = "";
    try {
      const v = await invoke<View>("endless_rows", { page: this.#page, from: this.all.length });
      this.all = [...this.all, ...v.rows]; this.key = v.key;
      this.end = v.end || !v.rows.length;
    } catch (e) { this.problem = String(e); }
    this.busy = false;
  }
}
const pages = { watch: new Rows("watch"), read: new Rows("read") };
export const rowsOf = (page: Page) => pages[page];

let last: { of: string; finds: Finds } | undefined;
/** The answer that is here already, for a page that comes back from a title. */
export const foundOf = (page: Page, text: string) => (last?.of === `${page} ${text}` ? last.finds : undefined);
export async function findAll(page: Page, text: string): Promise<Finds> {
  const has = foundOf(page, text);
  if (has) return has;
  const finds = await invoke<Finds>("endless_find", { text, page });
  if (!finds.problem) last = { of: `${page} ${text}`, finds };
  return finds;
}

// ---- Pictures: six at a time, and only for covers that are still on the page ----

const files = $state<Record<string, string>>({}); // by id, "" when it could not come
type Job = { id: string; wanted: number };
const line: Job[] = [], due = new Map<string, Job>();
let running = 0;
const AT_ONCE = 6;

/** The picture of a cover, undefined while it is on its way. */
export const artOf = (c: Card): string | undefined => (c.art ? url(c.art) : files[c.id]);
/** Asks for it. What it gives back says that the cover left: a picture nobody waits for is not fetched. */
export function wantArt(c: Card): (() => void) | void {
  if (c.art || files[c.id]) return;
  let job = due.get(c.id);
  if (!job) { job = { id: c.id, wanted: 0 }; due.set(c.id, job); line.push(job); }
  const mine = job;
  mine.wanted++;
  next();
  return () => { mine.wanted--; };
}
function next() {
  while (running < AT_ONCE && line.length) {
    const job = line.shift()!;
    if (!job.wanted) { due.delete(job.id); continue; }
    running++;
    invoke<string | null>("endless_picture", { id: job.id }).catch(() => null).then((f) => { files[job.id] = f ? url(f) : ""; due.delete(job.id); running--; next(); });
  }
}

// Titles found by a name he types: the field on the page (Find.svelte) and the windows behind Add (AddBox.svelte) ask the same way,
// half a second after the last letter.
import { picture, plan, search, type Hits } from "./where.svelte";
import type { Found } from "./where-logic";

const NOBODY: Hits = { rows: [], key: false, problem: "" };

/** What to watch and what to read, one after the other: the best of each stands on top. One of the two may fail. */
async function both(text: string): Promise<Hits> {
  const all = await Promise.allSettled([search(text, "watch"), search(text, "read")]), got = all.flatMap((a) => (a.status === "fulfilled" ? [a.value] : []));
  if (!got.length) throw (all[0] as PromiseRejectedResult).reason;
  const [a, b] = [got[0].rows, got[1]?.rows ?? []], rows = Array.from({ length: Math.max(a.length, b.length) }, (_, i) => [...a.slice(i, i + 1), ...b.slice(i, i + 1)]).flat();
  return { rows: rows.filter((f, i) => rows.findIndex((x) => x.id === f.id) === i), key: got.some((g) => g.key), problem: got.map((g) => g.problem).find(Boolean) ?? "" };
}

export class Names {
  q = $state("");
  busy = $state(false);
  problem = $state("");
  hits = $state<Hits>();
  pics = $state<Record<string, string>>({});
  added = $state<Record<string, "wait" | "yes">>({});
  #turn = 0;
  #timer: ReturnType<typeof setTimeout> | undefined;
  #page: () => "watch" | "read" | "home" | "";

  /** `page` says who is asked: "" is nobody, for a game or a comic, and "home" everybody. */
  constructor(page: () => "watch" | "read" | "home" | "") { this.#page = page; }

  /** Enough letters to look for. */
  get enough() { return this.q.trim().length > 1; }

  typed(at = 500) {
    clearTimeout(this.#timer);
    if (!this.enough) { this.stop(); this.hits = undefined; this.problem = ""; return; }
    this.busy = true;
    const text = this.q.trim();
    this.#timer = setTimeout(() => this.#ask(text), this.#page() ? at : 0);
  }
  stop() { this.#turn++; clearTimeout(this.#timer); this.busy = false; }

  async #ask(text: string) {
    const mine = ++this.#turn, page = this.#page();
    this.busy = true; this.problem = "";
    try {
      const h = page === "home" ? await both(text) : page ? await search(text, page) : NOBODY;
      if (mine !== this.#turn) return;
      this.hits = h;
      this.#load(h.rows, mine);
    } catch (e) { if (mine === this.#turn) { this.hits = undefined; this.problem = String(e); } }
    if (mine === this.#turn) this.busy = false;
  }
  /** One picture after the other, so a slow one holds up nothing else. */
  async #load(rows: Found[], mine: number) {
    for (const f of rows) {
      if (mine !== this.#turn) return;
      if (f.art && !this.pics[f.id]) this.pics[f.id] = await picture(f.id).catch(() => "");
    }
  }
  /** Puts a found title on the plan. */
  async add(f: Found) {
    if (this.added[f.id]) return;
    this.added[f.id] = "wait"; this.problem = "";
    try { await plan(f, this.pics[f.id]); this.added[f.id] = "yes"; } catch (e) { delete this.added[f.id]; this.problem = String(e); }
  }
}

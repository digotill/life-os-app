// The question to Claude for each trip and for the town at home. It lives here, so leaving the page loses neither the words nor the answer,
// and what was found stays until it is cleared, also when the app closes.
import { page } from "$app/state";
import { Online } from "$lib/mind/online.svelte";
import { loose } from "$lib/shell/loose";
import type { Step } from "./life";

export const sameName = (a: { title: string }, b: { title: string }) => a.title.trim().toLowerCase() === b.title.trim().toLowerCase();

/** `where` is the town as he typed it, or the one of the trip that is chosen. Null while it is the guess. */
export class Planning {
  wish = $state("");
  where = $state<string | null>(null);
  /** The words that went out last: they are not lost with the window. */
  sent = "";
  /** What was kept, by its name, and where it went. It stays in its place in the list. */
  kept = $state<Record<string, string>>({});
  /** What he does not want. The whole answer can hold it again. */
  #not = $state<string[]>([]);
  online: Online<Step>;
  /** Not a $derived: that belongs to the page that asked first and stands still once that page is gone. */
  get items() { return this.online.items.filter((s) => !this.#not.includes(s.title)); }
  constructor(readonly key: string) {
    this.online = new Online(`travel ${key}`);
    try { const was = JSON.parse(localStorage.getItem(this.#file) ?? "null"); if (was) { Object.assign(this.online, { items: was.items, note: was.note, done: true }); this.kept = was.kept; } } catch { /* nothing kept */ }
  }
  get #file() { return `travel.found ${this.key}`; }
  /** After each change of what is found. Nothing left: nothing is kept. */
  save() {
    if (this.online.busy) return;
    try { if (this.items.length) localStorage.setItem(this.#file, JSON.stringify({ items: this.items, note: this.online.note, kept: this.kept })); else localStorage.removeItem(this.#file); } catch { /* full: it lives until the window closes */ }
  }
  /** True when an answer came. `name` is said when he is on another page by then. */
  async ask(name: string, ask: Parameters<Online<Step>["run"]>[0]) {
    this.kept = {}; this.#not = [];
    const ok = await this.online.run(ask, true);
    this.save();
    const n = this.items.length;
    if (ok && n && !page.url.pathname.startsWith("/travel")) window.dispatchEvent(new CustomEvent("tell", { detail: { title: `${n} ${n === 1 ? "thing" : "things"} to do in ${name}`, sub: "The plan is ready", href: "/travel", icon: "/travel" } }));
    return ok;
  }
  put(s: Step, to: string) { this.kept[s.title] = to; this.save(); }
  back(s: Step) { delete this.kept[s.title]; this.save(); }
  not(s: Step) { this.#not.push(s.title); this.save(); }
  again(s: Step) { this.#not = this.#not.filter((t) => t !== s.title); this.save(); }
  clear() { this.online.clear(); this.kept = {}; this.#not = []; this.save(); }
}
const all = new Map<string, Planning>();
/** Of a trip by its file, or "" for home. */
export function planning(file: string) {
  let p = all.get(file);
  if (!p) all.set(file, (p = new Planning(file)));
  return p;
}
loose.add(() => [...all.values()].map((p) => p.wish.trim()).find((w, i) => w && w !== [...all.values()][i].sent) ?? "", "wish",
  () => [...all].filter(([, p]) => p.wish.trim() && p.wish.trim() !== p.sent).map(([file, p]) => [file, p.wish]), (v: [string, string][]) => { for (const [file, w] of v) planning(file).wish = w; });

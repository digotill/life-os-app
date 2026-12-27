// When a note, a list, a project or a goal was used last: opened to write, changed, or something on it ticked. A change is in the time of
// its file already. Opening writes no file, as OneDrive would carry it to every PC: that time stays in the storage of this window.
import { afterNavigate } from "$app/navigation";
import { noted, settled, type Used } from "./used-logic";

const KEY = "used";
function times(): Record<string, number> {
  try { const v = JSON.parse(localStorage.getItem(KEY) ?? "{}"); return v && typeof v === "object" && !Array.isArray(v) ? v : {}; } catch { return {}; }
}
/** `file` is opened to write now. */
export function use(file: string) { try { localStorage.setItem(KEY, JSON.stringify(noted(times(), file, Date.now()))); } catch {} }
/** The files with the time each was used last. `mtime` is the time of the file itself. */
export function lastUsed<T extends { mtime?: number }>(all: T[], id: (x: T) => string, file = id): Used[] {
  const seen = times();
  return all.map((x) => ({ id: id(x), at: Math.max(x.mtime ?? 0, Number(seen[file(x)]) || 0) }));
}

/** `run` when this page opens again after another one, also when it stood alive behind that one. Not at its first look. */
export function comesBack(run: () => void) {
  let mine = "";
  afterNavigate(({ from, to }) => {
    const at = to?.url.pathname ?? "";
    if (!mine) mine = at; else if (at === mine && from?.url.pathname !== mine) run();
  });
}

/** The order of one page. It is made when the page opens, and stands still until it opens again. */
export class Order {
  visit = $state(0); // goes up when the cards are dealt anew
  #ids = $state.raw<string[]>([]);
  #fresh = true;
  #rank = $derived(new Map(this.#ids.map((id, i) => [id, i])));

  /** The page opens. `now` is what it still knows from the last visit: the first read after it may still change the order. */
  open(now: Used[] = []) { this.#fresh = true; if (now.length) { this.take(now); this.#fresh = true; } }
  take(now: Used[]) {
    const next = settled(this.#ids, now, this.#fresh);
    if (this.#fresh && next.join("\n") !== this.#ids.join("\n")) this.visit++;
    this.#ids = next;
    this.#fresh = false;
  }
  at = (id: string) => this.#rank.get(id) ?? -1; // what the order does not know yet is new, so it stands on top
  sort = <T>(all: T[], id: (x: T) => string) => [...all].sort((a, b) => this.at(id(a)) - this.at(id(b)));
  /** It has another name now, and keeps its place. */
  rename(was: string, id: string) { this.#ids = this.#ids.map((x) => (x === was ? id : x)); }
}

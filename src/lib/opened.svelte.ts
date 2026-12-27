// The cards that stand open on a page. Kept in the storage of the window, so they are open on the next visit and after a start.
import { SvelteSet } from "svelte/reactivity";

export class Opened {
  #key: string;
  #set: SvelteSet<string>;
  constructor(key: string) {
    this.#key = key;
    let was: unknown;
    try { was = JSON.parse(localStorage.getItem(key) ?? "[]"); } catch {}
    this.#set = new SvelteSet(Array.isArray(was) ? was.map(String) : []);
  }
  has = (id: string) => this.#set.has(id);
  turn(id: string, on = !this.has(id)) {
    if (on) this.#set.add(id); else this.#set.delete(id);
    try { localStorage.setItem(this.#key, JSON.stringify([...this.#set].slice(-200))); } catch {} // one that is gone long ago drops out by itself
  }
}

// A question that Claude looks up online (online.rs), and the things it gave back. Make one with `new Online<Thing>("name")` in a
// module, not in a page: it takes a minute or two, and leaving the page does not lose it.
import { invoke } from "@tauri-apps/api/core";

export type Found<T> = { items: T[]; note: string };

export class Online<T> {
  busy = $state(false);
  /** What it does right now: "Searches the web". */
  doing = $state("");
  /** The seconds since it was asked. */
  secs = $state(0);
  items = $state<T[]>([]);
  note = $state("");
  problem = $state("");
  /** It gave an answer, also one with nothing in it. */
  done = $state(false);
  #run = 0;
  constructor(readonly id: string) {}

  /** `ask` calls the command of the feature with this id. An older question ends, and what comes back for it is dropped.
      `early`: things show as Claude settles them, before the whole answer is there. The feature says in Rust how they look (`Look.early`). */
  async run(ask: (id: string) => Promise<Found<T>>, early = false): Promise<boolean> {
    if (this.busy) this.stop();
    const run = ++this.#run, from = Date.now();
    Object.assign(this, { busy: true, doing: "Thinks", secs: 0, problem: "", done: false, items: [], note: "" });
    const timer = setInterval(async () => {
      if (run !== this.#run) return clearInterval(timer);
      this.secs = Math.round((Date.now() - from) / 1000);
      const now = await invoke<string>("online_doing", { id: this.id }).catch(() => "");
      if (run === this.#run && now) this.doing = now;
      const some = early ? await invoke<T[]>("online_so_far", { id: this.id }).catch(() => []) : [];
      if (run === this.#run && this.busy && some.length > this.items.length) this.items = [...this.items, ...some.slice(this.items.length)];
    }, 1000);
    try {
      const got = await ask(this.id);
      if (run !== this.#run) return false;
      this.items = got.items; this.note = got.note; this.done = true;
      return true;
    } catch (e) {
      if (run === this.#run && String(e) !== "Stopped.") this.problem = String(e);
      return false;
    } finally {
      clearInterval(timer);
      if (run === this.#run) this.busy = false;
    }
  }
  /** What it found until now stays. */
  stop() { this.#run++; this.busy = false; this.done = !!this.items.length; invoke("online_stop", { id: this.id }).catch(() => {}); }
  clear() { if (this.busy) this.stop(); Object.assign(this, { items: [], note: "", problem: "", done: false }); }
}

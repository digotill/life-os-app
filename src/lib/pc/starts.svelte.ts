// What starts with Windows: the list, and each press on one of its switches. Windows starts them, not Life OS.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { offerBack } from "$lib/undo.svelte";
import { inPlace, type Row } from "./startup-logic";

export class Starts {
  /** Not raw: a switch changes one entry, and only the row that shows it is drawn again. */
  list = $state<Row[] | null>(null);
  problem = $state("");
  #order: string[] = [];
  #waiting = 0; // switches Windows has not saved yet
  // One after the other: a second switch does not wait for the first one to show. The first may give the row another id.
  #last: Promise<unknown> = Promise.resolve();
  #ids = new Map<string, string>();

  constructor(kept?: Row[] | null) { if (kept) this.#show(kept); }

  #show(rows: Row[]) {
    const next = inPlace(this.#order, rows), now = this.list;
    if (now?.length === next.length && next.every((r, i) => r.key === now[i].key)) next.forEach((r, i) => Object.assign(now[i], r));
    else this.list = next;
    this.#order = next.length < this.#order.length && next.every((r) => this.#order.includes(r.key)) ? this.#order : next.map((r) => r.key); // Undo brings a row back to its place
  }
  #turn(key: string, on: boolean) { const e = this.list?.find((r) => r.key === key); if (e) e.on = on; }

  async load() {
    try {
      const next = await ask<Row[]>("startup_list");
      if (!this.#waiting) this.#show(next);
      this.problem = "";
    } catch (e) { this.problem = String(e); }
  }

  #send(command: string, { key, id: was }: Row, args: Record<string, unknown>, done: (id: string) => void, failed: () => void) {
    if (!this.#waiting) this.#ids = new Map();
    this.#waiting++;
    this.problem = "";
    this.#last = this.#last.then(async () => {
      try {
        const id = this.#ids.get(key) ?? was;
        const next = await invoke<Row[]>(command, { ...args, id });
        this.#ids = new Map(next.map((r) => [r.key, r.id]));
        if (this.#waiting === 1) this.#show(next);
        done(id);
      } catch (e) { failed(); this.problem = String(e); }
      this.#waiting--;
    });
  }
  flip = (e: Row, on: boolean) => {
    this.#turn(e.key, on);
    this.#send("startup_set", e, { on }, (id) => offerBack(on ? "Turned on" : "Turned off", e.name, back(id)), () => this.#turn(e.key, !on));
  };
  takeOut = (e: Row) => this.#send("startup_take_out", e, {}, (id) => offerBack("Took out", e.name, back(id)), () => {});
}
const back = (id: string) => () => invoke("startup_undo", { id });

// The low days (overview.rs): a day with three small things in place of the whole list. It takes nothing off a habit.
import { invoke } from "@tauri-apps/api/core";
import { Lists } from "$lib/lists.svelte";
import type { Todo } from "$lib/today";

export const SMALL = ["Drink some water", "One small thing", "Bed before 23:00"]; // as in overview.rs

class Low extends Lists<Record<string, Todo[]>> {
  constructor() { super({}); }
  protected read = () => invoke<Record<string, Todo[]>>("low_days", { from: "1970-01-01", to: "2999-12-31" });
  set(date: string, on: boolean) {
    this.show(({ [date]: was, ...rest }) => (on ? { ...rest, [date]: was ?? SMALL.map((text) => ({ text, done: false })) } : rest));
    return this.run(() => invoke("low_day_set", { date, on }), false);
  }
  tick(date: string, text: string, done: boolean) {
    this.show((v) => ({ ...v, [date]: (v[date] ?? []).map((t) => (t.text === text ? { ...t, done } : t)) }));
    return this.run(() => invoke("low_day_tick", { date, text, done }), false);
  }
}
export const lows = new Low();

// The Top 3 and the daily goals of the day that Overview shows. Nothing is saved before a day was read, and then only what changed here
// (day-save.ts): what the phone or the other computer wrote into the file meanwhile stays, and comes in.
import { readDay, saverOf, offerTop, readGoals, mergeGoals, goalOf, removeGoal, setGoal, iso, type Goal, type Gone, type Item, type Todo } from "$lib/today";
import type { Day, Saver } from "$lib/day-save";
import { Draft } from "$lib/lists.svelte";
import { hold } from "$lib/mind/autosave";
import { plus } from "$lib/plan-logic";
import { saving } from "$lib/run";
import { keepIds } from "$lib/top-logic";
import { invoke } from "@tauri-apps/api/core";
import { offerBack } from "$lib/undo.svelte";

export class DayFile {
  today = $state(iso(new Date()));
  date = $state(iso(new Date()));
  top = $state<Item[]>([]);
  goals = $state<Goal[]>([]);
  before = $state.raw<Todo[]>([]); // yesterday's Top 3
  problem = $state("");
  loaded = $state(false);
  draft = new Draft("day"); // a typed line outlives its page
  #file?: Saver; // the day `top` and `goals` hold, which lags `date` until a load ends; a save goes there
  #loads = 0;
  #saves = 0;
  #saving: Promise<unknown> = Promise.resolve(); // one write at a time, so two quick ticks cannot land in the wrong order
  #id = 0;
  #failed = false; // the last save did not reach the file, so what stands here is newer
  #free?: () => void; // while it did not, the window asks once before it closes

  nextId = () => ++this.#id;
  get read() { return this.loaded ? "ok" : this.problem ? "failed" : "loading"; }

  load = async (): Promise<void> => {
    const now = iso(new Date());
    // The window stayed open past midnight. Never from under a line that is being changed: the page asks again until he is done.
    if (now !== this.today && !document.activeElement?.matches(".things .edit")) {
      if (this.date === this.today) this.date = now;
      this.today = now;
    }
    if (this.#failed && !(await this.#again())) return; // a read would throw the typed words away
    const want = this.date, n = ++this.#loads;
    try {
      await this.#saving;
      const had = this.#saves;
      const [day, list, was] = await Promise.all([readDay(want), readGoals(), readDay(plus(now, -1)).catch(() => null)]);
      if (n !== this.#loads) return; // a newer load started
      if (had !== this.#saves) return this.load(); // a tick since: this answer may be older than it
      this.top = keepIds(this.top, day.top, this.nextId);
      this.goals = mergeGoals(list, day.goals);
      this.before = was?.top ?? [];
      this.#file = saverOf(want, day);
      this.loaded = true;
      this.problem = "";
    } catch (e) { if (n === this.#loads) this.problem = String(e); }
  };
  pick(date: string) { this.date = date; this.load(); }

  save = (gone?: Gone) => {
    const file = this.#file;
    if (!file) { this.problem = "The file of this day has not loaded yet, so nothing was saved. Try again in a moment."; return; }
    const now = this.#now(), mine = ++this.#saves;
    this.#saving = saving(this.#saving.then(() => file.save(now)).then((got) => {
      this.#failed = false;
      this.#free?.();
      this.#free = undefined;
      this.problem = "";
      if (mine === this.#saves) { this.#show(got); file.shows(); } // a later change still goes on from what stood here
      if (gone) offerTop(file.date, gone);
    }, (e) => {
      this.#failed = !/on the laptop too/.test(String(e)); // a phone puts those words in its own notice, and shows the laptop's
      if (this.#failed) this.#free ??= hold(this.#again);
      this.problem = `Not saved, it waits here. ${e}`;
      return false;
    }));
  };
  #again = async () => { this.save(); await this.#saving; return !this.#failed; };
  /** All that was changed here is in the file, or is known not to be. */
  done = () => this.#saving;
  #now(): Day { return $state.snapshot({ top: this.top.map(({ text, done }) => ({ text, done })), goals: this.goals }); }
  /** What came into the file from elsewhere comes on the page too. */
  #show(day: Day) {
    if (JSON.stringify(day) === JSON.stringify(this.#now())) return;
    this.top = keepIds(this.top, day.top, this.nextId);
    this.goals = day.goals;
  }

  /** A goal gets a new name or target, also in the file of today while another day is open: a goal that only a day file has would stay there. */
  async changeGoal(g: Goal, name: string, target: number) {
    const old = g.name, date = this.date;
    await saving(setGoal(old, name, target === g.target ? null : target));
    g.name = name; g.target = target;
    this.save();
    if (date !== this.today) await goalOf(this.today, old, (was) => was && { ...was, name, target });
  }
  /** Takes a goal out of the list, the open day and today. Undo brings its counts back too. */
  async dropGoal(g: Goal) {
    const { name } = g, was = $state.snapshot(g), date = this.date, today = this.today;
    const key = await removeGoal(name).catch((e) => { if (/goal is gone/.test(String(e))) return ""; throw e; }); // only the day still had it
    this.goals = this.goals.filter((x) => x.name !== name);
    this.save();
    const had = date === today ? undefined : await goalOf(today, name, () => null);
    offerBack("Deleted", name, async () => {
      await this.done(); // or a save still on its way takes it out again
      if (key) await invoke("bin_restore", { kept: key });
      await goalOf(date, name, (now) => now ?? was);
      if (had) await goalOf(today, name, (now) => now ?? had);
    });
  }
  add(text: string) { this.top.push({ id: this.nextId(), text, done: false }); this.save(); }
}
export const dayFile = new DayFile();

// What stands in the calendar and is no event of its files: the quiet periods, the gym plan and the to-dos. All of it is read from the files
// of its own page, and nothing of it is ever written as an event.
import { SvelteSet } from "svelte/reactivity";
import { nextGym, readRoutines, readSessions, type Routine, type Session } from "../gym/gym";
import { todoList } from "../plan-lists.svelte";
import { trips, type Trip } from "../life/life";
import { allDayOn, mark, timedOn, ymd } from "../calendar-time";
import type { Task } from "../plan";
import { gymOn, type GymPlan } from "./gymdays";
import { prefs } from "../prefs.svelte";
import { colorId, type Kind } from "./kinds";
import { quietIn, type Quiet } from "./quiet";
import type { CalendarStore, Ev } from "./store.svelte";
import { todoTime, withTime, type TodoTime } from "./todo-time";

/** A to-do with a date, or a project's task. `key` names its line for good, `time` is its place in the day. */
export type Due = { key: string; it: Task; name: string; time: TodoTime | null };

export class Beside {
  #trips = $state.raw<Trip[]>([]);
  #gym = $state.raw<{ routines: Routine[]; sessions: Session[] }>({ routines: [], sessions: [] });
  // Ticked here: such a line stays, crossed out, until the lists are read again, so a wrong press can be taken back.
  #ticked = new SvelteSet<string>();
  #cal: CalendarStore;
  #range: () => [Date, Date];

  constructor(cal: CalendarStore, range: () => [Date, Date]) { this.#cal = cal; this.#range = range; }

  /** Reads the files of Travel and the gym. One that is not there gives nothing. The to-dos are read by `todoList`. */
  load = () => {
    trips().then((t) => (this.#trips = t), () => {});
    Promise.all([readRoutines(), readSessions()]).then(([r, sessions]) => (this.#gym = { routines: r.routines, sessions }), () => {});
  };
  /** The window came to the front: what was ticked here is over. */
  again = () => { this.#ticked.clear(); this.load(); };

  /** A kind that the view Details switched off: it stays out of Day, Week, Month and Year. */
  off = (k: Kind) => prefs.kindsOff.includes(k);
  #quiet = $derived.by(() => quietIn(this.#cal.events, this.#trips, ...this.#range()));
  /** The holidays, trips and periods of the shown days, the first to start first. */
  allQuiet = $derived.by(() => {
    const tone = (q: Quiet<Ev>) => prefs.calColors[colorId(q.trip ? "travel" : "periods")] ?? q.tone;
    return this.#quiet.quiet.map((q) => (tone(q) === q.tone ? q : { ...q, tone: tone(q) }));
  });
  /** Those that are switched on. */
  quiet = $derived.by(() => this.allQuiet.filter((q) => !this.off(q.trip ? "travel" : "periods")));
  /** The events that are not said by a period: what the views draw as events. */
  events = $derived.by((): Ev[] => this.#cal.events.filter((e) => { const k = this.#cal.kindOf(e); return !this.#quiet.taken.has(e.id) && !(k && this.off(k)); }));
  /** Events of a calendar, also one that is switched off, that no period says. */
  every = $derived.by((): Ev[] => this.#cal.every.filter((e) => !this.#quiet.taken.has(e.id)));

  /** The to-dos of each day. None while they are switched off. */
  due = $derived.by(() => (this.off("tasks") ? new Map<string, Due[]>() : this.allDue));
  allDue = $derived.by(() => {
    const by = new Map<string, Due[]>();
    for (const { key, it } of todoList.rows(todoList.shown)) {
      if (!it.date || (it.done && !this.#ticked.has(key))) continue;
      const time = todoTime(it.text);
      by.set(it.date, [...(by.get(it.date) ?? []), { key, it, name: time?.name ?? it.text, time }]);
    }
    return by;
  });
  dueOn = (d: Date): Due[] => this.due.get(ymd(d)) ?? [];
  /** To-dos of the list with no day yet, to pull into one. */
  someday = $derived(todoList.rows(todoList.shown).filter(({ it }) => !it.date && !it.done && !it.goal && it.line >= 0).map(({ key, it }): Due => ({ key, it, name: it.text, time: null })));

  tick = (t: Due) => {
    this.#ticked.add(t.key);
    return this.#said(todoList.tick(t.key, !t.it.done));
  };
  /** Gives a to-do its day, and its hours or none. */
  place = (t: Due, d: Date, s: number | null, e = 0) => {
    const text = withTime(t.it.text, s, e), date = ymd(d);
    if (text === t.it.text && date === t.it.date) return Promise.resolve(true);
    if (s !== null && !withTime(t.it.text, null)) return Promise.resolve(false);
    return this.#said(todoList.edit(t.key, text, date));
  };
  /** Another day for a to-do, with its words and its time as they are. */
  toDay = (t: Due, d: Date) => this.#said(todoList.edit(t.key, t.it.text, ymd(d)));
  #said = async (p: Promise<boolean>) => {
    const ok = await p;
    if (!ok) this.#cal.say(todoList.problem || "That to-do was not saved. It is as it was.");
    return ok;
  };

  /** The gym plan of a day, from today on. */
  gymOn = (d: Date): GymPlan[] => {
    const { routines, sessions } = this.#gym, now = new Date();
    if (!routines.some((r) => r.when)) return [];
    return gymOn(routines.map((r) => ({ name: r.name, when: r.when ?? "" })), sessions, nextGym(sessions, routines, now), [d], ymd(now), (day) =>
      [...timedOn(this.#cal.events, day), ...allDayOn(this.#cal.events, day)].map((e) => mark(e.title).name));
  };
}

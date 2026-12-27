// The events of today and tomorrow, for the first card and the evening. The saved copy comes first, so a slow line does not hold back the day.
import { invoke } from "@tauri-apps/api/core";
import { addDays, mark, midnight, once, parseTime, timesOn } from "$lib/calendar-time";
import { shownCals } from "$lib/prefs-logic";
import { prefs } from "$lib/prefs.svelte";
import { noteFacts, pageOn, shownCalendars } from "./overview";

export type Ev = { id: string; calendar_id: string; title: string; start: string; end: string; all_day: boolean };

class Events {
  list = $state.raw<Ev[]>([]);
  read = $state(false);
  note = $state.raw<{ text: string; href?: string } | null>(null); // "not set up", "not signed in", "offline": said quietly
  #loads = 0;

  // "-" and "*" are marks, not part of the name.
  #keep(all: Ev[]) { this.list = once(all).map((e) => ({ ...e, title: mark(e.title).name })); this.read = true; }
  load = async () => {
    const me = ++this.#loads, t = new Date(), span = { from: midnight(t).toISOString(), to: addDays(t, 2).toISOString() };
    if (!pageOn("/calendar")) { this.#keep([]); this.note = null; return; }
    let fresh = false;
    if (!this.read) invoke<[{ id: string; primary: boolean }[], Ev[]] | null>("calendar_saved", span).then((s) => {
      const ok = new Set(shownCals(s?.[0] ?? [], prefs.calOff).map((c) => c.id)), all = s?.[1].filter((e) => ok.has(e.calendar_id)) ?? [];
      if (!fresh && all.length) this.#keep(all);
    }, () => {});
    try {
      const calendars = await shownCalendars();
      noteFacts({ calendar: true });
      const all = await invoke<Ev[]>("calendar_events", { calendars, ...span });
      if (me !== this.#loads) return;
      fresh = true;
      this.#keep(all);
      this.note = null;
    } catch (e) {
      const err = String(e);
      if (err === "not set up" || err === "not signed in") noteFacts({ calendar: false });
      this.note = /^not (set up|signed in)$/.test(err) ? { text: "Your events are not in Life OS yet.", href: "/calendar/week" }
        : { text: err === "offline" ? "Offline. Events show when you are back online." : "Could not load your events." };
      this.read = true;
    }
  };
}
export const events = new Events();

/** The day an event is told under: today, also when it began before, or the day it starts. */
export const shownOn = (e: Ev, now: Date) => { const d = midnight(parseTime(e.start, e.all_day)), t = midnight(now); return d > t ? d : t; };
export const isTomorrow = (e: Ev, now: Date) => shownOn(e, now) > now;
export const timeOf = (e: Ev, now: Date) => (e.all_day ? "All day" : timesOn(e, shownOn(e, now)).short);

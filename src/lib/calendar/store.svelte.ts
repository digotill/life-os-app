// The events of one view: loads that cannot overwrite each other, optimistic writes with rollback, the calendar picker's choice.
// Schedule and the Calendar page each make one. Until the events are copied out of Google (home.svelte.ts) a load can be offline
// or not signed in; after that both are gone.
import { invoke } from "@tauri-apps/api/core";
import { goto } from "$app/navigation";
import { swapDone } from "../motion";
import { newest, inLine } from "../newest";
import { addDays, atMinutes, daysFor, mark, midnight, minutesInDay, monthRange, once, onto, parseTime, ymd, type Run } from "../calendar-time";
import { withBirthdays } from "../life/life-logic";
import { prefs, setPref } from "../prefs.svelte";
import { offerBack, undo } from "../undo.svelte";
import { nearDates, shownNear } from "../near";
import { nearEvents, type Near } from "../near-logic";
import { shownCals } from "../prefs-logic";
import { saving } from "../run";
import { colored } from "./colors";
import { home, own } from "./home.svelte";
import { calsOf, colorId, sorter } from "./kinds";
import { counted, goes, goneWords, type Gone, type Repeat } from "./repeat";
import { dayAhead } from "./there";
import type { Cal, Draft } from "./EventPopover.svelte";
import type { Person } from "../life/life";

export type Ev = { id: string; calendar_id: string; title: string; start: string; end: string; all_day: boolean; location: string; recurring_id?: string; turning?: number | null; note?: string; /** the zone its clock time is said in, "" for a whole day */ zone?: string };

/** The popover's form of an event. */
export function toDraft(ev: Ev): Draft {
  const start = parseTime(ev.start, ev.all_day);
  const end = parseTime(ev.end, ev.all_day);
  const date = midnight(start);
  const days = Math.max(1, Math.round((midnight(end).getTime() - date.getTime()) / 864e5));
  // An event over days keeps its last day when "All day" goes on or off.
  const [s, e] = ev.all_day ? [9 * 60, 10 * 60 + (days - 1) * 1440] : [minutesInDay(start, date), minutesInDay(end, date)];
  return { id: ev.id, calendar_id: ev.calendar_id, title: ev.title, date, s, e, allDay: ev.all_day, days: ev.all_day ? days : daysFor(s, e), location: ev.location, note: ev.note ?? "", series: ev.recurring_id || undefined, from: ev };
}

/** An empty card for a new event. */
export const newDraft = (calendar_id: string, date: Date, s: number, e: number): Draft => ({ id: null, calendar_id, title: "", date: midnight(date), s, e, allDay: false, days: 1, location: "", note: "" });

export function fromDraft(d: Draft): Ev {
  const start = atMinutes(d.date, d.s), end = atMinutes(d.date, d.e);
  // The night summer time begins has no 01:00 to 02:00: it is 02:00 to 03:00 then, and not nothing.
  if (d.e > d.s && end <= start) end.setTime(+start + (d.e - d.s) * 60_000);
  return {
    id: d.id ?? "",
    calendar_id: d.calendar_id,
    title: d.title,
    location: d.location,
    note: d.note ?? "",
    all_day: d.allDay,
    start: d.allDay ? ymd(d.date) : start.toISOString(),
    end: d.allDay ? ymd(addDays(d.date, d.days)) : end.toISOString(),
  };
}

// Every view is its own page, so a store lives only as long as its tab. The last loads stay here, so a tab
// switch shows events at once while they are read again. Each load fetches the whole month grid around its
// range, so Day, Week and Month of one month share it. Any write empties it.
let lastCals: Cal[] | null = null;
const loaded: { from: number; to: number; events: Ev[] }[] = [];
// `events` holds the whole month grid around the range, not just the range: views draw by day anyway,
// and a repeat that runs past the week still shows its true first and last day.
const cached = (from: Date, to: Date) => loaded.find((c) => c.from <= +from && c.to >= +to)?.events;
function remember(from: Date, to: Date, events: Ev[]) {
  loaded.unshift({ from: +from, to: +to, events });
  loaded.length = Math.min(loaded.length, 6); // shortcut: a few month grids at most; plenty for tab switches
}

/** What a load reads for a view from one day to another: the whole month grid, and at least five weeks ahead, so the copy kept for offline covers a long trip. */
const wideOf = (from: Date, to: Date): [Date, Date] => [monthRange(from)[0], new Date(Math.max(+monthRange(to)[1], +addDays(midnight(new Date()), 35)))];
const read = (cals: Cal[], [from, to]: [Date, Date]) => invoke<Ev[]>("calendar_events", { calendars: cals.map((c) => c.id), from: from.toISOString(), to: to.toISOString() });

/** Once after a start, in an idle moment: this month from the user's own files, so the first opening of Calendar has its events from the beginning
    and nothing comes in after the page has glided in. Google is not asked for it. */
export async function readyEvents() {
  if (lastCals || !(await own())) return;
  const now = midnight(new Date()), wide = wideOf(now, now), cals = await invoke<Cal[]>("calendar_list"), got = await read(cals, wide);
  if (lastCals) return; // the page was faster
  lastCals = cals;
  remember(...wide, got);
}

/** What is saved beside the title, the times and the place; null when that is nothing. */
const asked = (note: string | null | undefined, r: Repeat, isNew = false, noteWas: string | null = null) =>
  note == null && !r.every && !isNew ? null : { note: note ?? null, note_was: noteWas, repeat: r.every || null, until: r.until || null, zone: Intl.DateTimeFormat().resolvedOptions().timeZone };

/** A day of the page as the file of the event counts it (`back`: the other way), only once the events are in Life OS. */
const inFile = (iso: string, e: Pick<Ev, "zone" | "start"> | undefined, back = false) => {
  const n = home.own && e ? dayAhead(e.zone, e.start) : 0;
  return iso && n ? ymd(addDays(parseTime(iso, true), back ? -n : n)) : iso;
};

type Which = { calendarId: string; id: string };
/** The ticket counted to an event that is gone. */
const uncount = (gone: string | ((id: string) => boolean)) => { const id = prefs.countdown?.id; if (id && (typeof gone === "string" ? id === gone : gone(id))) setPref("countdown", null).catch(() => {}); };
/** The ticket follows its event to another day, and takes a new name along. */
const recount = (id: string, e: Ev) => {
  const c = prefs.countdown, title = mark(e.title).name.slice(0, 200), date = ymd(parseTime(e.start, e.all_day));
  if (c?.id === id && (c.id !== e.id || c.title !== title || c.date !== date)) setPref("countdown", { ...c, id: e.id, title, date }).catch(() => {});
};
/** Only while the events are at Google. The Undo bar is gone: now Google deletes them, one after the other. What it does not delete
 *  is back, and the bar says so. */
async function deleteNow(all: Which[], name: string) {
  let no = "";
  for (const which of all) {
    try {
      await invoke("calendar_delete", which);
      uncount(which.id);
    } catch (e) {
      no = String(e);
      await bringBack(which).catch(() => {});
    }
  }
  if (no) stays(no, name);
}
function stays(why: string, name: string) {
  undo.problem = `${why === "offline" ? "Offline" : why}, so “${name}” is still there.`;
  window.dispatchEvent(new Event("focus")); // the lists load again
}
/** A repeat at Google that ends while its Undo bar stands: Google hears of it after that, so its days stay out of the lists here. */
let ending: Ev | null = null;
/** `kept`: the key of the bin, for a whole event. */
async function bringBack(which: Which, kept = "") {
  await (kept ? invoke("bin_restore", { kept }) : invoke("calendar_undelete", which));
  loaded.length = 0;
}

export class CalendarStore {
  phase = $state<"loading" | "ready" | "not set up" | "not signed in">("loading");
  offline = $state(false);
  /** Seconds since 1970 of the saved copy on screen while offline; 0 when the events are live. */
  cachedAt = $state(0);
  note = $state("");
  /** The last look at the events failed: days that are empty on screen may not be free. Stays until a look works. */
  unread = $state(false);
  #all = $state.raw<Cal[]>([]);
  /** Every calendar, also those that are switched off. */
  get all() { return this.#all; }
  // Coloured from every calendar, so hiding one does not recolour the others.
  calendars = $derived.by(() => shownCals(this.coloured, prefs.calOff));
  /** The events of every calendar, also of those that are switched off. */
  #list = $state.raw<Ev[]>([]); // never changed in place: a proxy round 500 events makes each look at them slow
  #people = $state.raw<Person[]>([]);
  #near = $state.raw<Near[]>([]);
  /** What the views draw: the events, the birthdays of people.md over the years the range's month grids touch, and the last days of papers. */
  events = $derived.by((): Ev[] => this.#with(this.#list.filter(this.#on)));
  /** The same with the calendars that are switched off: the view Details shows what is in them. */
  every = $derived.by((): Ev[] => this.#with(this.#list));
  #on = $derived.by(() => { const ok = new Set(shownCals(this.#all, prefs.calOff).map((c) => c.id)); return (e: Ev) => ok.has(e.calendar_id); });
  #with = (list: Ev[]) => {
    const [from, to] = this.#range();
    return [...withBirthdays(once(list), this.#people, monthRange(from)[0].getFullYear(), monthRange(to)[1].getFullYear()), ...nearEvents(shownNear(this.#near))] as Ev[];
  };
  /** Every calendar in its colour, also those that are switched off. */
  coloured = $derived(colored(this.#all, prefs.calColors));
  /** Which kind of the view Details an event is. */
  kindOf = $derived(sorter(this.#all));
  writableCals = $derived(this.calendars.filter((c) => c.writable));
  /** Set while the user drags an event: a load then waits, or it would undo what he is doing. */
  hold = false;
  /** A load was blocked by an edit or a drag; run one when it is over. */
  stale = false;

  #range: () => [Date, Date];
  #pending = 0;
  // `loads` numbers each load so a late older one never overwrites a newer one or an edit.
  #loads = 0;
  #loading = false;
  #noteTimer: ReturnType<typeof setTimeout> | undefined;

  /** `range` gives the from and to of the events to load; it is read at each load. */
  constructor(range: () => [Date, Date]) {
    this.#range = range;
  }

  // Of a calendar that is gone nothing stays.
  #shown = (evs: Ev[], cals: Cal[]) => {
    const ok = new Set(cals.map((c) => c.id));
    return evs.filter((e) => ok.has(e.calendar_id) && !(ending && goes(e, ending, "later")));
  };

  #reading: Promise<void> = Promise.resolve();
  load = () => (this.#reading = this.#load());
  #load = async () => {
    if (this.#pending || this.hold) return void (this.stale = true);
    this.stale = false;
    const n = ++this.#loads;
    this.#loading = true;
    own();
    this.readPeople().catch(() => {}); // no file: no birthdays
    nearDates().then((d) => (this.#near = d), () => {});
    const [from, to] = this.#range();
    const seen = lastCals && cached(from, to);
    let fresh = false;
    const paint = (cals: Cal[], events: Ev[]) => {
      if (fresh || n !== this.#loads) return;
      this.#all = cals;
      this.#list = this.#shown(events, cals);
      this.phase = "ready";
    };
    // A frame later: a view's first render is inside its page swap, and drawing the events in it stalls the animation.
    if (seen) requestAnimationFrame(() => paint(lastCals!, seen));
    // Nothing in memory (the app just opened, or a range not seen yet): the backend's saved copy, no network.
    else invoke<[Cal[], Ev[]] | null>("calendar_saved", { from: from.toISOString(), to: to.toISOString() }).then((s) => s && paint(...s), () => {});
    try {
      const cals = await invoke<Cal[]>("calendar_list");
      if (n !== this.#loads) return;
      this.#all = cals;
      const wide = wideOf(from, to), got = await read(cals, wide);
      await swapDone(); // data that lands mid-swap would render inside it
      if (n !== this.#loads) return;
      fresh = true;
      lastCals = cals;
      remember(wide[0], wide[1], got);
      this.#list = this.#shown(got, cals);
      this.phase = "ready";
      this.unread = false;
      // The backend answers from its saved copy when Google cannot be reached, and says when that copy was made.
      this.cachedAt = await invoke<number>("calendar_cached_at");
      this.offline = this.cachedAt > 0;
    } catch (e) {
      if (n !== this.#loads) return;
      const err = String(e);
      if (err === "not set up" || err === "not signed in") { fresh = true; this.phase = err; } // a quick no: the days from memory must not cover it
      else {
        if (err === "offline") { this.offline = true; this.cachedAt = 0; }
        else { this.unread = true; this.say(err); }
        if (this.phase === "loading") this.phase = "ready";
      }
    } finally {
      if (n === this.#loads) this.#loading = false;
    }
  };

  /** A calendar is added or gets a name: writes, then reads all again. Gives the reason when it did not work. */
  change = async (write: () => Promise<unknown>): Promise<string> => {
    let no = "";
    await saving(write()).catch((e) => (no = String(e)));
    loaded.length = 0; // it holds the calendars from before
    await this.load();
    return no;
  };

  /** Polls every 5 minutes and looks again when the window gets focus or the internet is back. Call in an `$effect`; it returns the cleanup. */
  live = () => {
    const poll = setInterval(this.load, 5 * 60_000);
    // Back from the browser: look again.
    const focus = () => home.busy !== "sign" && this.load();
    window.addEventListener("focus", focus);
    window.addEventListener("online", focus);
    return () => {
      clearInterval(poll);
      window.removeEventListener("focus", focus);
      window.removeEventListener("online", focus);
    };
  };


  say = (text: string) => {
    this.note = text;
    clearTimeout(this.#noteTimer);
    this.#noteTimer = setTimeout(() => (this.note = ""), 5000);
  };

  /** The header's quiet note while offline: when the copy on screen was saved. */
  offlineNote = $derived.by(() => {
    if (!this.cachedAt) return "Offline · Retry";
    const d = new Date(this.cachedAt * 1000);
    const time = d.toLocaleTimeString([], { hour: "2-digit", minute: "2-digit", hour12: false });
    return `Offline · calendar from ${ymd(d) === ymd(new Date()) ? time : `${d.toLocaleDateString([], { weekday: "short" })} ${time}`} · Retry`;
  });

  colorOf = (id: string) => this.coloured.find((c) => c.id === id)?.color ?? "var(--accent)";
  /** The colour of an event: the one of its kind, else that of a birthday or of its calendar. Work and lessons have the colour of their calendar once there is one. */
  tint = (ev: Ev) => { const k = this.kindOf(ev), own = k ? calsOf(k, this.coloured) : []; if (own.length) return (own.find((c) => c.id === ev.calendar_id) ?? own[0]).color; return (k && prefs.calColors[colorId(k)]) || (k === "birthdays" ? "var(--gold)" : this.colorOf(ev.calendar_id)); };
  /** A band and a birthday have their own colour; a one-day event keeps its calendar's. */
  runColor = (r: Run<Ev>) => (r.band && r.kind !== "birthday" ? r.tone : this.tint(r.events[0]));
  /** The names and birthdays of people.md, read again. */
  readPeople = () => invoke<Person[]>("life_people").then((p) => (this.#people = p));
  /** Whose birthday an event is, as people.md has them. */
  person = (ev: Ev) => (ev.calendar_id === "people" ? this.#people.find((p) => p.name === ev.id.slice(3, -5)) : undefined);
  /** The same person as the file has them now: a line can move under an open card. */
  asNow = (p: Person) => this.#people.find((x) => x.name === p.name) ?? p;
  /** The small form of a birthday: `p` is null for a new one, `by` is what was pressed. `day` opens the day, where the press has no other way to it. */
  birthday = $state.raw<{ p: Person | null; by: Element; day?: () => void } | null>(null);
  /** A birthday of people.md is no event: its small form opens. A paper opens its page. True when it was one. */
  openPerson = (ev: Ev, by: Element, day?: () => void) => {
    if (ev.calendar_id === "papers") { goto("/photos/albums/documents"); return true; }
    if (ev.calendar_id !== "people") return false;
    const p = this.person(ev);
    if (p) this.birthday = { p, by, day };
    return true;
  };
  writable = (ev: Ev) => !ev.id.startsWith("tmp-") && (this.calendars.find((c) => c.id === ev.calendar_id)?.writable ?? false);
  cantEdit = () => {
    this.say("Offline, so events can only be read. Edit again when you are back online.");
    return false;
  };
  /** Says why a new event cannot start: with no connection the calendars never loaded. */
  cantNew = () => this.say(this.offline ? "Offline, so new events must wait." : "None of your calendars can take new events.");
  /** Where a new event goes: the primary calendar, else a shown one the user can write to. */
  newCal = () =>
    this.calendars.find((c) => c.primary && c.writable) ?? this.writableCals[0];

  // ---- Writes, optimistic with rollback ----

  // One after the other: quick presses of an arrow key are saved in their order. Only the newest answer about an event is
  // drawn, or an older one would pull the block back under the next press.
  #line = inLine();
  #asked = new Map<string, ReturnType<typeof newest>>();

  /** True when it is saved. */
  async #write<T>(apply: () => void, undo: () => void, call: () => Promise<T>, done?: (r: T) => void) {
    let saved = false;
    loaded.length = 0;
    // A load already on its way holds the events from before this edit: drop it and load again after.
    if (this.#loading) {
      this.#loads++;
      this.#loading = false;
      this.stale = true;
    }
    apply();
    this.#pending++;
    try {
      const r = await this.#line(call);
      done?.(r);
      saved = true;
      window.dispatchEvent(new Event("calendar")); // the red card of Overview reads its events again
    } catch (e) {
      undo();
      this.stale = true; // a write can fail half done (moved, not changed): load what there is
      const err = String(e);
      if (err === "not signed in") this.phase = err;
      this.say(err === "offline" ? "Offline, so that change was undone." : `${err}. The change was undone.`);
    }
    this.#pending--;
    if (!this.#pending && this.stale) this.load();
    return saved;
  }

  #put = (id: string, next: Ev) => (this.#list = this.#list.map((x) => (x.id === id ? next : x)));

  /** Saves the fields of `next` that differ from the event now. With `more` it starts to repeat. `later`: a day of a repeat takes all
   *  days after it along. `saved` gets the event as it is now. */
  update = async (id: string, next: Ev, more: Repeat = { every: "", until: "" }, later = false, saved?: (e: Ev) => void) => {
    if (this.offline) return this.cantEdit();
    const before = this.every.find((x) => x.id === id)!; // Details also changes what is switched off
    const changed = <K extends keyof Ev>(k: K) => (next[k] !== before[k] ? next[k] : null);
    // The file says "+00:00" and the card "Z": by the moment, or a new title would also send old times.
    const moved = (a: string, b: string) => a !== b && Date.parse(a) !== Date.parse(b);
    // A repeat needs the times too: its days are counted from them.
    const when = !!more.every || moved(next.start, before.start) || moved(next.end, before.end) || next.all_day !== before.all_day;
    const note = (next.note ?? "") !== (before.note ?? "") ? next.note : null;
    if (!when && note === null && changed("title") === null && changed("location") === null && next.calendar_id === before.calendar_id) return true;
    if (!this.#asked.has(id)) this.#asked.set(id, newest());
    const last = this.#asked.get(id)!();
    return this.#write(
      () => this.#put(id, next),
      () => last() && this.#put(id, before),
      () =>
        invoke<Ev>("calendar_update", {
          calendarId: before.calendar_id,
          id,
          title: changed("title"),
          start: when ? next.start : null,
          end: when ? next.end : null,
          allDay: next.all_day,
          location: changed("location"),
          moveTo: changed("calendar_id"),
          more: asked(note, more, next.all_day !== before.all_day, before.note ?? ""), // one that gets a clock time gets this zone too
          later,
        }),
      (fresh) => { if (more.every || later) this.stale = true; saved?.(fresh); recount(id, fresh); if (last()) this.#put(id, fresh); }, // the other days of a repeat come with a load
    );
  };

  create = async (next: Ev, more: Repeat = { every: "", until: "" }) => {
    if (this.offline) return this.cantEdit();
    const tmp = { ...next, id: `tmp-${Date.now()}` };
    return this.#write(
      () => (this.#list = [...this.#list, tmp]),
      () => (this.#list = this.#list.filter((x) => x.id !== tmp.id)),
      () => invoke<Ev>("calendar_create", { calendarId: tmp.calendar_id, title: tmp.title, start: tmp.start, end: tmp.end, allDay: tmp.all_day, location: tmp.location, more: asked(tmp.note || null, more, true) }),
      (fresh) => { if (more.every) this.stale = true; this.#put(tmp.id, fresh); },
    );
  };

  /** The events of a repeat between two days, both of them in, by their time. */
  daysOf = async (ev: Pick<Ev, "calendar_id" | "recurring_id">, from: string, to: string): Promise<Ev[]> => {
    const all = await invoke<Ev[]>("calendar_events", { calendars: [ev.calendar_id], from: parseTime(from, true).toISOString(), to: addDays(parseTime(to, true), 1).toISOString() });
    return all.filter((x) => goes(x, { ...x, recurring_id: ev.recurring_id }, [from, to])).sort((a, b) => Date.parse(a.start) - Date.parse(b.start));
  };

  /** Takes an event away; of a repeat `how` says which days. Undo brings them back: a day and a stretch by their line in the file, the
   *  rest from the bin. While the events are at Google they only leave the lists, as Google cannot give one back, and Google hears
   *  of it when the Undo bar is gone: a stretch is every day of it by itself, "all after it" is a new last day. */
  remove = async (ev: Ev, how: Gone = "one") => {
    if (this.offline) return this.cantEdit();
    const mine = await own(), name = mark(ev.title).name, series = ev.recurring_id ?? "";
    if (!series) how = "one";
    const before = this.#list, off = (x: Ev) => goes(x, ev, how), of = (id: string) => ({ calendarId: ev.calendar_id, id });
    let all: Which[] = [of(how === "all" ? series : ev.id)], n = 1, kept = "";
    let stretch = typeof how === "string" ? null : { ...of(series), from: how[0], to: how[1] };
    if (stretch) {
      const days = await this.daysOf(ev, stretch.from, stretch.to).catch((e) => { this.say(String(e)); return []; });
      if (!days.length) return;
      [all, n] = [days.map((x) => of(x.id)), days.length];
      stretch = { ...stretch, from: inFile(stretch.from, days[0]), to: inFile(stretch.to, days[0]) };
    }
    const last = how === "later" && !mine; // Google: the repeat gets another last day, once the bar is gone
    const left = await this.#write<string | null | void>(
      () => { if (last) ending = ev; this.#list = this.#list.filter((x) => !off(x)); },
      () => (this.#list = before.filter((x) => off(x) || this.#list.some((y) => y.id === x.id))),
      async () => {
        if (mine) return stretch ? invoke("calendar_pause", stretch) : invoke<string>("calendar_delete", { ...all[0], later: how !== "one" });
        if (!last) for (const which of all) await invoke("calendar_delete_later", which);
      },
      (key) => { kept = key ?? ""; },
    );
    if (!left) return void (last && (ending = null));
    offerBack(goneWords(how, !!series, n), name, async () => {
      if (last) { ending = null; loaded.length = 0; return; }
      if (mine && stretch) { loaded.length = 0; return invoke("calendar_pause_off", stretch); }
      for (const which of all) await bringBack(which, kept);
    }, async () => {
      if (mine) return uncount((id) => counted(id, ev, how));
      if (!last) return deleteNow(all, name);
      await invoke("calendar_repeat_end", { ...of(series), until: ymd(addDays(parseTime(ev.start, ev.all_day), -1)) }).catch((e) => stays(String(e), name));
      if (ending === ev) ending = null;
    });
  };

  /** The days a repeat rests, as first and last day. */
  pauses = (d: Draft) => invoke<[string, string][]>("calendar_pauses", { calendarId: d.calendar_id, id: d.series }).then((l) => l.map(([a, b]): [string, string] => [inFile(a, d.from, true), inFile(b, d.from, true)]));
  /** The days from today on that were taken out one by one, each with the id that brings it back. */
  leftOut = (d: Draft) => invoke<[string, string][]>("calendar_left_out", { calendarId: d.calendar_id, id: d.series }).then((l) => l.map(([a, id]): [string, string] => [inFile(a, d.from, true), id]));
  /** Brings a rest of a repeat back, or with `id` one day that was taken out. The bar takes that back. */
  back = async (d: Draft, from: string, to: string, id = "") => {
    const at = { calendarId: d.calendar_id };
    const set = (on: boolean) => {
      loaded.length = 0;
      return id ? invoke(on ? "calendar_undelete" : "calendar_delete", { ...at, id }) : invoke(on ? "calendar_pause_off" : "calendar_pause", { ...at, id: d.series, from: inFile(from, d.from), to: inFile(to, d.from) });
    };
    if (await this.#write(() => {}, () => {}, () => set(true), () => (this.stale = true))) offerBack("Back in the calendar:", mark(d.title).name, () => set(false));
  };

  /** The rule of a repeating event, "" when it cannot be read now. */
  rule = (d: Draft) => (d.series ? invoke<string>("calendar_repeat", { calendarId: d.calendar_id, id: d.series }).then((r) => (home.own ? r.replace(/(?<=UNTIL=)(\d{4})(\d\d)(\d\d)$/, (_, y, m, day) => inFile(`${y}-${m}-${day}`, d.from, true).replaceAll("-", "")) : r), () => "") : Promise.resolve(""));

  /** The last day of a repeat, "" for none. Its days come back with the load after it. */
  #end = (calendarId: string, id: string, until: string) =>
    this.#write(() => {}, () => {}, () => invoke("calendar_repeat_end", { calendarId, id, until }), () => (this.stale = true));

  /** What he just added shows: its calendar and its kind are switched on. */
  #show = (e: Ev) => {
    const k = this.kindOf(e), on = (e: unknown) => this.say(String(e));
    if (k && prefs.kindsOff.includes(k)) setPref("kindsOff", prefs.kindsOff.filter((x) => x !== k)).catch(on);
    if (prefs.calOff.includes(e.calendar_id)) setPref("calOff", prefs.calOff.filter((x) => x !== e.calendar_id)).catch(on);
  };

  /** Creates or updates from the popover; false when it was not saved. An edit of an event a reload took away adds it again. */
  save = async (d: Draft) => {
    // A note typed into a card of the saved copy waits for the answer: the event may have got another one since.
    if (d.from && this.#loading && (d.note ?? "") !== (d.from.note ?? "")) await this.#reading;
    const before = d.id ? this.every.find((x) => x.id === d.id) : null;
    const clock = { zone: d.allDay ? "" : d.from?.zone, start: fromDraft(d).start };
    const more = { every: d.series ? "" : (d.repeat ?? ""), until: inFile(d.until ?? "", clock) } as Repeat;
    if (!before) { const made = fromDraft(d), ok = await this.create(made, more); if (ok) this.#show(made); return ok; }
    // The card gives a title without blanks at the ends, which is no change.
    const next = d.from ? onto(fromDraft(toDraft({ ...d.from, title: d.from.title.trim() })), fromDraft(d), before) : fromDraft(d);
    // The last day goes to the repeat that this day is in now: `later` can have cut it in two.
    let at = { cal: before.calendar_id, id: d.series ?? "" };
    const ok = await this.update(before.id, next, more, !!d.series && !!d.later, (e) => { if (d.later) at = { cal: e.calendar_id, id: e.recurring_id || at.id }; });
    return ok && d.series && d.ends !== undefined ? this.#end(at.cal, at.id, inFile(d.ends, clock)) : ok;
  };
}

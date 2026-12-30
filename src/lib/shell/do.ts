// Does what a line of Search says (do-logic.ts), with the commands the pages use, and offers Undo.
import { invoke } from "@tauri-apps/api/core";
import { addItem, habits, habitTicks, setDone, setHabit, todos, type Item } from "$lib/plan";
import { addGroceries, dropGroceries, groceries, setGrocery } from "$lib/wellbeing/wellbeing";
import { isLink } from "$lib/home/home-logic";
import { addThing, removeThing, shopping, type Put } from "$lib/shopping/shopping";
import { addCheck, lists } from "$lib/life/life";
import { addLines } from "$lib/money/money";
import type { Tx } from "$lib/money/money-logic";
import { seen } from "$lib/money/statement";
import { notesSave } from "$lib/mind/mind";
import { ymd } from "$lib/plan-logic";
import { focus } from "$lib/focus.svelte";
import { alarms, askFocus, askTimer } from "$lib/alarms/store.svelte";
import { FRESH, short, type Clock } from "$lib/alarms/logic";
import { ready } from "$lib/treat.svelte";
import { noteDone } from "$lib/overview/kept.svelte";
import { offerBack } from "$lib/undo.svelte";
import type { Act, Known } from "./do-logic";

export async function read(): Promise<Known<Item>> {
  const day = ymd(new Date());
  const [h, t, d, l, s, g] = await Promise.all([habits(), habitTicks(day, day), todos(), lists(), shopping(), groceries()]);
  return { habits: h, ticked: t[day] ?? [], todos: d, lists: l, albums: s.albums, food: g.map((x) => ({ text: x.text, done: x.done === true })) };
}

const spent = () => invoke<Tx[]>("money_all"); // never the answer that was read ahead
const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
/** The newest open line with these words, for Undo: its place in the file may have moved. */
function newest(all: Item[], text: string, date: string | null, done = false) {
  const it = all.findLast((x) => x.done === done && same(x.text, text) && x.date === date);
  if (!it) throw "That line changed since. Undo it on its page.";
  return it;
}

/** Takes a tick back: the to-do is open again. */
export async function openAgain(it: Item) {
  await setDone("todo.md", newest(await todos(), it.text, it.date, true), false);
  noteDone(it.text, false);
  ready(it, false);
}

/** Puts things on the groceries and gives the way back. What is on the list already keeps its aisle: a ticked one opens again, an open one is not doubled. */
async function buyFood(items: string[]) {
  const all = await groceries(), was = items.map((text) => all.find((g) => !g.done && same(g.text, text)) ?? all.find((g) => same(g.text, text)) ?? { aisle: "", text, done: null });
  const change = was.filter((g) => g.done !== false);
  if (!change.length) return;
  const asked = change.map(({ aisle, text }) => ({ aisle, text })), on = (await addGroceries(asked)) ?? asked.map((g) => ({ aisle: g.aisle || "Other", text: g.text }));
  const ticked = (g: { text: string }) => change.some((c) => c.done && same(c.text, g.text));
  return async () => {
    for (const g of on.filter(ticked)) await setGrocery(g.aisle, g.text, true);
    await dropGroceries(on.filter((g) => !ticked(g)));
  };
}

/** Into his own calendar, with Undo. The times are `2027-01-10T18:00`. Throws with plain words when it can't. */
type NewEvent = { title: string; start: string; end: string; allDay?: boolean; location?: string; note?: string; /** more to take back with Undo */ back?: () => unknown };
export async function addEvent(a: NewEvent) {
  const back = await putEvent(a);
  offerBack("Added", a.title, async () => { await back(); await a.back?.(); });
}
/** Into his main calendar, and gives the way back. */
export async function putEvent(a: NewEvent) {
  const c = (await invoke<{ id: string; primary: boolean; writable: boolean }[]>("calendar_list").catch((e) => { throw String(e) === "offline" ? "You are offline, so the calendar can't take it. Add it as a to-do." : /^not /.test(String(e)) ? "Your calendar is not set up yet. Open Calendar, or add it as a to-do." : e; })).filter((x) => x.writable);
  const to = c.find((x) => x.primary) ?? c[0];
  if (!to) throw "None of your calendars can take new events.";
  const e = await invoke<{ id: string; calendar_id: string }>("calendar_create", { calendarId: to.primary ? "primary" : to.id, title: a.title, start: a.start, end: a.end, allDay: !!a.allDay, location: a.location ?? "", more: { note: a.note || null, note_was: null, repeat: null, until: null, zone: Intl.DateTimeFormat().resolvedOptions().timeZone } });
  const told = () => window.dispatchEvent(new Event("calendar"));
  told();
  return async () => { await invoke("calendar_delete", { calendarId: e.calendar_id || to.id, id: e.id }); told(); };
}

/** Throws when it was not saved, so the typed words can stay. */
export async function run(a: Act<Item>) {
  if (a.kind === "todo") {
    await addItem("todo.md", a.text, a.date);
    offerBack("Added", a.text, async () => { const it = newest(await todos(), a.text, a.date || null); await invoke("plan_item_remove", { file: "todo.md", line: it.line, raw: it.raw }); });
  } else if (a.kind === "list") {
    await addCheck(a.file, a.text);
    offerBack("Added", a.text, async () => { const it = newest((await lists()).find((l) => l.file === a.file)?.items ?? [], a.text, null); await invoke("life_check_remove", { file: a.file, line: it.line, raw: it.raw }); });
  } else if (a.kind === "grocery") {
    const undo = await buyFood(a.items);
    if (!undo) throw "It is on the groceries already.";
    offerBack("Added", a.items.join(", "), undo);
  } else if (a.kind === "shop") {
    const put: Put[] = [];
    for (const t of a.things) put.push(await addThing(t.album, isLink(t.name) ? { link: t.name } : { name: t.name }));
    const made = put.filter((p) => p && !p.again), undo = a.items.length ? await buyFood(a.items) : undefined;
    if (put.every((p) => p?.again) && !undo) throw `It is on the list already${put[0]?.album ? `, in ${put[0].album}` : ""}.`;
    offerBack("Added", [...a.things.map((t) => t.name), ...a.items].join(", "), async () => {
      for (const p of made) await removeThing(p);
      await undo?.();
    });
  } else if (a.kind === "habit") {
    const day = ymd(new Date());
    await setHabit(day, a.name, true);
    offerBack("Ticked", a.name, () => setHabit(day, a.name, false));
  } else if (a.kind === "done") {
    const it = a.item;
    await setDone("todo.md", it, true);
    noteDone(it.text, true);
    ready(it, true);
    offerBack("Ticked", it.text, () => openAgain(it));
  } else if (a.kind === "focus") {
    const was = focus.minutes;
    if (!(await askFocus(() => { focus.minutes = a.minutes; focus.go(a.what); }))) throw "Focus was not started, your timer goes on.";
    offerBack("Started", `${a.minutes} min of focus`, async () => { focus.stop(); focus.minutes = was; }); // under a minute, so nothing is kept
  } else if (a.kind === "timer") {
    if (!(await askTimer(() => void alarms.start(a.secs)))) throw "The timer was not started, Focus goes on.";
    offerBack("Started", `a timer, ${short(a.secs)}`, () => alarms.stop());
  } else if (a.kind === "alarm") {
    const had = new Set((await invoke<Clock>("clock_get")).alarms.map((x) => x.raw));
    await invoke("clock_alarm_save", { line: null, raw: "", alarm: { ...FRESH, time: a.time, name: a.name } });
    offerBack("Set", `an alarm for ${a.time}`, async () => {
      const x = (await invoke<Clock>("clock_get")).alarms.find((x) => !had.has(x.raw) && x.time === a.time);
      if (!x) throw "That alarm changed since. Undo it on its page.";
      await invoke("clock_alarm_remove", { line: x.line, raw: x.raw });
    });
  } else if (a.kind === "event") {
    await addEvent(a);
  } else if (a.kind === "money") {
    const line = { date: a.date, amount: a.amount, desc: a.what, cat: "", cash: !!a.cash }, month = a.date.slice(0, 7);
    await addLines([line], seen([line], await spent()));
    offerBack("Added", a.what, async () => {
      const t = (await spent()).findLast((x) => x.date === a.date && x.amount === a.amount && same(x.desc, a.what));
      if (!t) throw "That line changed since. Undo it in Money.";
      await invoke("money_remove", { month, line: t.line, raw: t.raw });
    });
  } else if (a.kind === "note") {
    const file = await notesSave("", a.title, a.body, false);
    offerBack("Added", a.title, () => invoke("notes_archive", { file }));
  }
}

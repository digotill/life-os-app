// Birthdays, trips and lists: Markdown files read and written by life.rs. `line` and `raw` let a write find a line again.
import { invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { binned, offerBack } from "$lib/undo.svelte";
import type { Found } from "$lib/mind/online.svelte";
import type { Item } from "$lib/plan";
import { onlyBirthday } from "./life-logic";

export type Person = { line: number; raw: string; name: string; relation: string; born: string; seen: string; gift: string; note: string; /** ideas, ticked when given */ gifts: Gift[]; /** when the file of the note changed last */ at: number };
export type Gift = { text: string; done: boolean };
export type Trip = { file: string; name: string; from: string; to: string; packing: Item[]; back: Item[]; plan: string; mtime: number; /** the first of its towns, or "" */ place: string; places: string[]; /** what to do, in the order of the days */ steps: Step[] };
/** One thing to do on a trip. The day and the times are "" when they are not set. */
export type Step = { line: number; raw: string; done: boolean; day: string; start: string; end: string; title: string; place: string; why: string; tip: string; link: string };
/** `mtime` is when its file changed last, in ms since 1970. */
export type List = { file: string; name: string; pinned: boolean; items: Item[]; mtime?: number };

export const people = () => invoke<Person[]>("life_people");
/** On the line of that person when they have no birthday yet, else on a new line. */
export const addPerson = (name: string, born: string) => invoke<void>("life_person_add", { name, born });
/** The new name and birthday, or none with "". All other parts of the line stay. Gives the line as it is now. */
export const editPerson = ({ line, raw }: Person, name: string, born: string) => invoke<string>("life_person_set", { line, raw, name, born });
/** Takes the birthday away, and Undo brings it back. A line that says no more than that goes to the bin, any other one stays without it. */
export async function removeBirthday(p: Person) {
  const what = `${p.name}'s birthday`;
  if (onlyBirthday(p)) return void (await invoke<string[]>("life_person_remove", { line: p.line, raw: p.raw }).then(binned(what)));
  const raw = await editPerson(p, p.name, "");
  offerBack("Deleted", what, () => invoke("life_person_back", { line: p.line, raw, was: p.raw }));
}

export const trips = () => ask<Trip[]>("life_trips");
export const createTrip = (name: string, from: string, to: string) => invoke<string>("life_trip_create", { name, from, to });
/** A new name and new dates; the file keeps its own name. Only what differs from `was` goes: the file may have a newer one of the rest. */
export const setTrip = (file: string, now: Head, was: Head) =>
  invoke<void>("life_trip_set", { file, ...Object.fromEntries((["name", "from", "to"] as const).filter((k) => now[k] !== was[k]).map((k) => [k, now[k]])) });
type Head = { name: string; from: string; to: string };
/** Puts away is not a delete: the file waits in `archive\\`, and Undo brings it back. `kept` is where it is there. */
export const undoAway = (file: string, name: string) => (kept: string | null | void) => { if (kept) offerBack("Put away", name, () => invoke("life_put_back", { kept, file })); };
export const archiveTrip = (t: Trip) => invoke<string>("life_trip_archive", { file: t.file }).then(undoAway(t.file, t.name));
/** Returns the new mtime; fails if the file changed after `since`. */
export const savePlan = (file: string, plan: string, since: number) => invoke<number>("life_trip_plan", { file, plan, since });

export const addSteps = (file: string, steps: Partial<Step>[]) => invoke<void>("life_trip_steps_add", { file, steps });
export const setStep = (file: string, was: Step, step: Step) => invoke<void>("life_trip_step_set", { file, line: was.line, raw: was.raw, step });
export const removeStep = (file: string, s: Step) => invoke<string>("life_check_remove", { file, line: s.line, raw: s.raw }).then(binned(s.title));
/** One more town of the trip, or with `gone` one less. */
export const setPlace = (file: string, place: string, gone = false) => invoke<void>("life_trip_place", { file, place, gone });
/** What Claude would do there. `file` is the trip, or "" for a plan at home. */
export const planWith = (id: string, a: { file: string; place: string; from: string; to: string; wish: string; ideas: boolean }) => invoke<Found<Step>>("travel_plan", { id, ...a });

export const lists = () => ask<List[]>("life_lists");
export const createList = (name: string) => invoke<string>("life_list_create", { name });
export const renameList = (file: string, name: string) => invoke<void>("life_list_rename", { file, name });
export const archiveList = (l: List) => invoke<string>("life_list_archive", { file: l.file }).then(undoAway(l.file, l.name));
export const pinList = (file: string, on: boolean) => invoke<void>("life_list_pin", { file, on });
/** Takes every ticked line out, as one thing in the bin. */
export const clearList = (l: List, n: number) => invoke<string>("life_list_clear", { file: l.file }).then(binned(n === 1 ? "1 ticked line" : `${n} ticked lines`));
/** Adds to the trip's Bring back list, unticked; what is on it already is skipped. */
export const addBack = (file: string, things: string[]) => invoke<void>("life_trip_back", { file, things });
/** Packing and Bring back items of a trip and items of a list share these. */
export const addCheck = (file: string, text: string) => invoke<void>("life_check_add", { file, text });
export const setCheck = (file: string, it: { line: number; raw: string }, done: boolean) => invoke<void>("life_check_set", { file, line: it.line, raw: it.raw, done });
/** Ticks a line of a trip, or takes its tick away. It shows with the press. `run` writes one after the other, so a second quick
    press finds the line as the first one left it. */
export function tick(file: string, it: { line: number; raw: string; done: boolean }, run: (write: () => Promise<unknown>) => Promise<boolean>) {
  const done = (it.done = !it.done);
  return run(async () => {
    await setCheck(file, it, done);
    it.raw = it.raw.replace(/^(\s*[-*+] )(\[[ xX]\] )?/, done ? "$1[x] " : "$1[ ] ");
  });
}
export const editCheck = (file: string, it: Item, text: string) => invoke<void>("life_check_edit", { file, line: it.line, raw: it.raw, text });
export const removeCheck = (file: string, it: Item) => invoke<string>("life_check_remove", { file, line: it.line, raw: it.raw }).then(binned(it.text));

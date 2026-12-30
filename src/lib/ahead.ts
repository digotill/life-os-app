// A page starts to load while the pointer still rests on its name in the menu: its code, the pictures it showed last, and the files it
// reads first. Only local files (AHEAD): nothing here starts a program or goes to the internet. The answer waits a few seconds, the page
// takes it once (`ask`), and any press or key elsewhere throws it away: a change of a file starts with one, and an old answer would hide it.
import { invoke } from "@tauri-apps/api/core";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { plus, ymd } from "./plan-logic.ts";

type Args = Record<string, unknown>;
type Ask = [cmd: string, args?: Args];
/** How long a pointer rests before it counts, how long after a press nothing is read (that change is still being saved), how long an answer waits. */
const REST = 60, SAVES = 500, FRESH = 5000;
/** Reads at the same time, at most. */
const MOST = 8;

const today = () => ymd(new Date());
/** What each page reads first. Not here: Documents and Private (the PIN), Calendar, Updates and Weather (the internet), Jarvis (a program), the list of Shopping (its first read brings the old wishes over). */
export const AHEAD: Record<string, () => Ask[]> = {
  "/plan": () => [["plan_todos"], ...["projects", "work"].flatMap((folder): Ask[] => [["proj_list", { folder, archived: false }], ["proj_list", { folder, archived: true }]])],
  "/travel": () => [["life_trips"]],
  "/wellbeing/self-care": () => [["wb_selfcare", { date: today() }], ["home_cleaning"]],
  "/wellbeing/meals": () => [["wb_food"], ["wb_recipes"], ["wb_groceries"], ["wb_usual"], ["wb_aisles"]],
  "/fitness": () => [["gym_sessions"]],
  "/money": () => [["money_plan"], ["money_all"], ["money_accounts"], ["money_more"]],
  "/learning": () => [["learning_index"], ["proj_list", { folder: "projects", archived: false }], ["proj_list", { folder: "work", archived: false }]],
  "/learning/driving": () => [["learning_index"], ["theory_state"]],
  "/journal": () => [["journal_list", { since: plus(`${today().slice(0, 7)}-01`, -31) }]], // the same day the page counts from
  "/notes": () => [["notes_list"]],
  "/notes/lists": () => [["life_lists"]],
  "/plan/dump": () => [["dump_list"]],
  "/media/music": () => [["music_playlists"], ["music_lists"], ["music_songs"]],
  "/pc/apps": () => (globalThis.document && "web" in document.documentElement.dataset ? [] : [["startup_list"]]), // a phone has no switches there
  "/jarvis": () => (globalThis.document && "web" in document.documentElement.dataset ? [] : [["make_list"]]), // a phone has no tools
  "/jarvis/brain": () => (globalThis.document && "web" in document.documentElement.dataset ? [] : [["brain_list"]]),
  "/pc/bin": () => (globalThis.document && "web" in document.documentElement.dataset ? [] : [["bin_windows", { seen: "" }]]), // nor the bin of Windows
};

const box = new Map<string, { answer: Promise<unknown>; at: number }>();
const nameOf = (cmd: string, args: Args = {}) => JSON.stringify([cmd, args]);
let running = 0;

/** Reads what `path` shows first. */
export function readAhead(path: string) {
  for (const [cmd, args] of AHEAD[path]?.() ?? []) {
    const name = nameOf(cmd, args), old = box.get(name);
    if (running >= MOST || (old && performance.now() - old.at < FRESH)) continue;
    running++;
    const it = { answer: invoke(cmd, args), at: performance.now() };
    box.set(name, it);
    const drop = () => { if (box.get(name) === it) box.delete(name); };
    it.answer.then(() => setTimeout(drop, FRESH), drop).finally(() => running--); // one that failed is asked again by its page
  }
}
export const forgetAhead = () => box.clear();

/** `invoke` for what a page reads first: the answer that was asked for ahead, once, or a new one. */
export function ask<T>(cmd: string, args?: Args): Promise<T> {
  const name = nameOf(cmd, args), it = box.get(name);
  box.delete(name);
  return it && performance.now() - it.at < FRESH ? (it.answer as Promise<T>) : args ? invoke<T>(cmd, args) : invoke<T>(cmd);
}

/** Follows the pointer and the focus over the names (`names`, a selector). `go` runs with the address of one they rest on. */
export function watchNames(names: string, go: (path: string) => void): () => void {
  let on: Element | null = null, pressed = -SAVES, timer: ReturnType<typeof setTimeout>;
  const nameAt = (e: Event) => (e.target as Element | null)?.closest?.<HTMLAnchorElement>(names) ?? null;
  const over = (e: Event) => {
    const a = nameAt(e);
    if (a === on) return; // from the icon of a name to its word
    on = a;
    clearTimeout(timer);
    if (a) timer = setTimeout(() => go(a.pathname), Math.max(REST, pressed + SAVES - performance.now()));
  };
  const press = (e: Event) => {
    if (nameAt(e) || (e instanceof KeyboardEvent && /^(Tab|Arrow|Shift|Control|Alt)/.test(e.key))) return;
    pressed = performance.now();
    forgetAhead();
  };
  const how = { capture: true, passive: true };
  const all: [string, (e: Event) => void][] = [["pointerover", over], ["focusin", over], ["pointerdown", press], ["keydown", press]];
  for (const [type, f] of all) window.addEventListener(type, f, how);
  return () => { clearTimeout(timer); for (const [type, f] of all) window.removeEventListener(type, f, how); };
}

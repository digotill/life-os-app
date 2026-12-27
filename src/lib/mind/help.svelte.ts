// "What now?" and "Plan my day" (jarvis_more.rs), on the Jarvis page and on Overview. It lives here, so leaving the page loses nothing.
import { invoke } from "@tauri-apps/api/core";
import { withTime } from "$lib/calendar/todo-time";
import { ymd } from "$lib/plan-logic";
import { todoList } from "$lib/plan-lists.svelte";
import { loadPrefs, prefs, setPref } from "$lib/prefs.svelte";
import { offerBack } from "$lib/undo.svelte";
import { tooOld, type Put } from "./more-logic";

export type Kind = "now" | "plan";
export const PREF = { now: "jarvisNow", plan: "jarvisPlan" } as const;

/** `state`: "ask" waits for the first yes, "busy" for Claude, "said" has the answer, "kept" is a plan that stands in the to-dos. */
export const help = $state({ kind: "" as Kind | "", state: "ask" as "ask" | "busy" | "said" | "kept", problem: "", task: "", step: "", puts: [] as Put[], note: "" });

let turn = 0; // an answer that comes back after it was closed is dropped
let skip: string[] = []; // what "Something else" passed over
let made = "";

export function begin(kind: Kind) {
  skip = [];
  help.kind = kind;
  if (prefs[PREF[kind]]) return run();
  turn++;
  Object.assign(help, { state: "ask", problem: "" });
}
export function close() { turn++; help.kind = ""; }

export async function yes() {
  if (!help.kind) return;
  try { await setPref(PREF[help.kind], true); run(); } catch (e) { help.problem = String(e); }
}

export async function run() {
  const mine = ++turn;
  Object.assign(help, { state: "busy", problem: "", task: "", step: "", puts: [], note: "" });
  try {
    if (help.kind === "now") {
      const r = await invoke<{ text: string; step: string }>("jarvis_now", { skip });
      if (mine === turn) Object.assign(help, { task: r.text, step: r.step, note: r.text ? "" : skip.length ? "That was the last one on your list." : "No to-do is open." });
    } else {
      made = ymd(new Date());
      const r = await invoke<{ puts: Put[]; note: string }>("jarvis_plan");
      if (mine === turn) Object.assign(help, r);
    }
  } catch (e) {
    if (mine !== turn) return;
    if (String(e) === "ask first") { loadPrefs(); help.state = "ask"; return; } // turned off in the file since
    help.problem = String(e);
  }
  if (mine === turn) help.state = "said";
}

export function other() {
  if (help.task) skip = [...skip, help.task];
  return run();
}

export const leaveOut = (p: Put) => (help.puts = help.puts.filter((x) => x !== p));

/** The yes to a plan: each to-do gets today and its time, as when it is pulled into the calendar. Nothing goes into a calendar file. */
export async function keep() {
  const now = new Date(), today = ymd(now), mine = turn;
  help.problem = "";
  if (tooOld(help.puts, made, today, now.getHours() * 60 + now.getMinutes())) return void (help.problem = "This plan is from a while ago. Make a new one.");
  await todoList.load();
  const was: { key: string; text: string; date: string }[] = [], left: Put[] = [];
  for (const p of help.puts) {
    const x = todoList.rows(todoList.shown).find(({ it }) => it.file === "todo.md" && it.raw === p.raw && !it.done);
    const old = x && { key: x.key, text: x.it.text, date: x.it.date ?? "" };
    if (old && (await todoList.edit(old.key, withTime(old.text, p.s, p.e), today))) was.push(old); else left.push(p);
  }
  if (was.length) offerBack("Planned", was.length === 1 ? was[0].text : `${was.length} to-dos`, async () => {
    for (const o of was) if (!(await todoList.edit(o.key, o.text, o.date))) throw todoList.problem || "A to-do could not go back.";
    if (help.state === "kept") close();
  });
  if (mine !== turn) return;
  if (left.length) { help.puts = left; help.problem = todoList.problem || "This to-do changed since, so it has no time yet. Make a new plan."; }
  else help.state = "kept";
}

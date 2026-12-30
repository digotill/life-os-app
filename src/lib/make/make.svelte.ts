// The tools on the page of Jarvis and the one that is being made (src-tauri/src/make). It lives here, so leaving the page loses nothing:
// Claude writes on, and the look at the tool runs from here too.
import { tick } from "svelte";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { shared } from "$lib/shell/keep.svelte";
import { loose } from "$lib/shell/loose";
import { ask } from "$lib/ahead";
import { begin } from "$lib/mind/jarvis.svelte";
import { swap } from "$lib/motion";
import { sameOr } from "$lib/remember";
import { binned, offerBack } from "$lib/undo.svelte";
import type { Used } from "$lib/claude";
import { look } from "./look";
import { giveBack, inTurn, newer, STOPPED, type Job, type Tool } from "./make-logic";

/** `open` is the tool that shows, "" for the start. `front`: the tool that is being made shows, also before it has a name.
    `chat`: the talk stands beside the tool. `words` are the boxes beside the tools, by tool; "" is the one beside a tool that has no name yet. */
export const make = $state({
  tools: null as Tool[] | null, job: null as Job | null, open: "", front: false, chat: false, words: {} as Record<string, string>,
  error: "", sending: false, stopping: false, since: 0, looks: "", month: null as number | null, failed: "",
  /** How often a tool was repaired since the app opened: its frame opens it anew then. */ mended: {} as Record<string, number>,
});

loose.add(() => Object.values(make.words).join(""), "make", () => make.words, (v) => Object.assign(make.words, v));

export const busy = () => make.sending || (!!make.job && make.job.step !== "done");
/** The tool on the page is the one that is being made. */
export const here = () => busy() && (make.front || (!!make.open && make.job?.tool === make.open));

export async function load() {
  try {
    make.tools = sameOr(make.tools, await ask<Tool[]>("make_list"));
    make.failed = "";
  } catch (e) { make.failed = String(e); }
  // About how much this month cost, from the count that is there. Without a key there is none, and no line.
  invoke<{ month: Used[] }>("claude_key").then((k) => (make.month = k.month.find((l) => l.name === "Make")?.dollars ?? 0), () => (make.month = null));
}

let listening: Promise<unknown> | null = null;
/** Hears of the tool that is being made, also of one that a page before this one began. */
export const hear = () => (listening ??= shared(() => getCurrentWindow().listen<Job>("make", ({ payload }) => take(payload)))
  .then(() => invoke<Job | null>("make_job")).then((j) => { if (j && j.step !== "done") take(j); }).catch(() => (listening = null)));

let looked = ""; // the look that ran, or runs: an event can come twice
function take(j: Job) {
  if (!newer(make.job, j)) return;
  const was = make.job?.id === j.id ? make.job : null;
  make.job = j;
  if (!was) make.since = Date.now();
  if (j.step !== was?.step) make.looks = "";
  // It is whole and saved: from here on it is a tool like the others, and stands on the page if its making did.
  if (j.tool && !was?.tool && make.front) {
    if (make.words[""]) Object.assign(make.words, { [j.tool]: make.words[""], "": "" }); // the next wish, typed meanwhile, is one for this tool
    Object.assign(make, { open: j.tool, front: false, chat: true });
  }
  if (j.step === "looking" && looked !== `${j.id}.${j.look}`) { looked = `${j.id}.${j.look}`; if (j.look > 1) make.mended[j.tool] = (make.mended[j.tool] ?? 0) + 1; load(); see(j); }
  if (j.step === "done") {
    make.stopping = false;
    load();
    if (!j.version || !j.tool) back(j.wish, j.problem);
    else if (j.problem && j.problem !== STOPPED) make.error = j.problem;
  }
}

/** Opens the tool in the frame that nobody sees, and tells Rust what happened there. */
async function see(j: Job) {
  try {
    const src = await invoke<string>("make_show", { name: j.tool, probe: true });
    const { points, bad } = await shared(() => look(src, (s) => { if (make.job?.id === j.id) make.looks = s; }));
    await invoke("make_looked", { id: j.id, look: j.look, points, bad });
  } catch { /* Rust waits a minute, and then says that nobody looked */ }
}

/** Nothing came of a wish: its words go back in the box. A stop needs no line, one sees it. For a new tool the card in the chat has the
    words and says why, and what was typed beside it goes in the box of the chat. */
function back(wish: string, why: string) {
  const box = make.job?.tool;
  if (box) make.words[box] = giveBack(wish, make.words[box] ?? "");
  else if (make.words[""]?.trim()) { begin(make.words[""]); make.words[""] = ""; }
  make.error = why === STOPPED || !box ? "" : why;
  make.front = false;
}

/** Builds a new tool once more, from its card in the chat. */
export async function build(wish: string) {
  if (busy()) throw "One tool at a time: the next can start when this one is done.";
  await hear();
  take(await invoke<Job>("make_send", { tool: null, wish }));
}

/** Makes a new version of the tool that is open. */
export async function send(text: string) {
  const wish = text.trim(), tool = make.open, box = make.open;
  if (!wish || !tool || busy()) return;
  make.sending = true;
  make.error = "";
  make.since = Date.now();
  if ((make.words[box] ?? "").trim() === wish) make.words[box] = "";
  make.chat = true;
  try {
    await hear();
    const j = await invoke<Job>("make_send", { tool, wish });
    if (newer(make.job, j) && make.job?.id !== j.id) make.job = j;
  } catch (e) {
    make.words[box] = giveBack(wish, make.words[box] ?? "");
    make.error = String(e);
    make.front = false;
  }
  make.sending = false;
}

export async function stop() { make.stopping = true; await invoke("make_stop").catch((e) => { make.error = String(e); make.stopping = false; }); }

/** `chat`: the talk stands beside it from the start, as it does while the tool is being changed. */
export function show(name: string, chat = busy() && make.job?.tool === name) { Object.assign(make, { open: name, front: false, chat, error: "" }); if (!make.tools?.some((t) => t.name === name)) load(); }
/** Back to the chat. What is being made goes on, and shows there. */
function home() { Object.assign(make, { open: "", front: false, error: "" }); load(); }
/** The same with the move of a page: the card grows into its tool, and Back folds the tool into the card. No name: the one that is being made. */
export const enter = (name: string) => swap(async () => { if (name) show(name); else make.front = true; await tick(); });
export const leave = () => swap(async () => { home(); await tick(); }, "fade", { back: true });

const put = (t: Tool) => { make.tools = (make.tools ?? []).map((x) => (x.name === t.name ? t : x)); };
/** A step back or forward: another version shows. */
export async function step(name: string, to: number) { put(await invoke<Tool>("make_step", { name, to })); }

export async function rename(name: string, to: string) {
  const now = await inTurn(name, () => invoke<string>("make_rename", { name, to }));
  if (make.words[name] !== undefined) { make.words[now] = make.words[name]; if (now !== name) delete make.words[name]; }
  if (make.tools) make.tools = make.tools.map((t) => (t.name === name ? { ...t, name: now } : t));
  if (make.open === name) make.open = now;
  await load();
}
export async function copy(name: string) {
  const now = await inTurn(name, () => invoke<string>("make_copy", { name }));
  await load();
  offerBack("Copied", now, async () => { await invoke("make_remove", { name: now }); if (make.open === now) leave(); await load(); });
}
/** Takes a tool away with all it kept. It waits in the bin, and Undo brings it back. */
export async function remove(name: string) {
  const was = make.open === name;
  if (was) home();
  try { await inTurn(name, () => invoke<string>("make_remove", { name })).then(binned(name)); } catch (e) { if (was) show(name); throw e; }
  await load();
}

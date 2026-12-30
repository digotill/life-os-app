// The microphone of the Brain dump. It listens until it is stopped, on every page of Life OS (shell/DumpEar.svelte shows it there).
// Rust keeps the sound and the words on the disk (dictation/flow.rs). The page takes them line by line, and only when they are in the
// file of the dump they are forgotten there. Without a page they wait, also over a crash or a restart.
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { music } from "$lib/focus.svelte";
import { player } from "$lib/media/own.svelte";
import { beganAt, WHY } from "./dump-logic";
import { louder, QUIET } from "./mic-logic";

export type Line = { text: string; fresh: boolean };
type Heard = { lines: Line[]; on: boolean; over: boolean; why: string; fault: string; gone: boolean };
/** The page. `put` adds the lines to its text at once, `save` says whether that text is in its file. */
export type Sink = { put: (lines: Line[]) => void; save: () => Promise<boolean> };

/** `on`: it listens. `writes`: it stopped, and the last words are made. */
export const ear = $state({ on: false, writes: false, secs: 0, bars: QUIET, problem: "", note: "" });

let sink: Sink | undefined; // the text that takes the words: of all that are open, the one opened last
let open: Sink[] = [];
let now = ""; // the talk that is followed
let round: Promise<void> | undefined;
let goOn = () => {};
/** What Life OS plays itself is silent while it listens, or its words would come into the text. */
function hush() { const back = [player.hush(), music.hush()]; goOn = () => { goOn = () => {}; back.forEach((go) => go()); }; }

let hearing: Promise<unknown> | undefined;
const loud = () => (hearing ??= getCurrentWindow().listen<number>("dump-mic", ({ payload }) => { if (ear.on) ear.bars = louder(ear.bars, payload); }).catch(() => (hearing = undefined)));

// How many lines of a talk are in the text. The text itself is kept in the window with each change (put.ts), so both survive a crash.
const KEY = "dump.lines";
const counts = (): Record<string, number> => { try { return JSON.parse(localStorage.getItem(KEY) ?? "{}"); } catch { return {}; } };
function count(name: string, n: number | undefined) {
  const all = counts();
  if (n === undefined) delete all[name]; else all[name] = n;
  try { localStorage.setItem(KEY, JSON.stringify(all)); } catch {}
}

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

/** Follows one talk until all its words are in a file. */
async function follow(name: string) {
  now = name;
  loud();
  for (;;) {
    const n = counts()[name] ?? 0;
    let h: Heard;
    try { h = await invoke<Heard>("dump_heard", { name, from: n }); } catch (e) { ear.problem = String(e); await sleep(2000); continue; }
    if (h.gone) break;
    if (ear.on && !h.on) { ear.on = false; goOn(); } // it stopped by itself
    if (h.on) ear.on = true;
    ear.secs = ear.on ? Math.max(0, Math.floor((Date.now() - beganAt(name)) / 1000)) : ear.secs;
    ear.writes = !h.on && !h.over;
    ear.problem = h.fault ? `Your words can't be written yet, but every one is kept. ${h.fault}` : "";
    if (WHY[h.why]) ear.note = WHY[h.why];
    if (h.lines.length && sink) { sink.put(h.lines); count(name, n + h.lines.length); }
    if (h.over && sink && (await sink.save())) {
      const left = await invoke("dump_forget", { name }).then(() => true, () => false);
      if (left) { count(name, undefined); break; }
    }
    await sleep(h.fault || (h.over && !sink) ? 2000 : 300);
  }
  ear.writes = false;
  now = "";
}

/** All talks that wait, one after the other. */
const catchUp = () => (round ??= (async () => {
  for (;;) {
    const names = await invoke<string[]>("dump_left").catch(() => [] as string[]);
    if (!names.length) return;
    for (const n of names) await follow(n);
  }
})().finally(() => { round = undefined; }));

/** The page is there and has a text open. Gives what takes it back. */
export function takesWords(s: Sink) {
  open.push((sink = s));
  catchUp();
  return () => { open = open.filter((x) => x !== s); sink = open.at(-1); };
}

export async function listen() {
  if (ear.on) return;
  Object.assign(ear, { on: true, secs: 0, bars: QUIET, problem: "", note: "" });
  hush();
  try { await invoke<string>("dump_mic_start"); catchUp().then(() => { if (ear.on && !now) catchUp(); }); } // the round before it may just have ended
  catch (e) { ear.on = false; goOn(); ear.problem = String(e); }
}

/** Resolves when the last words are in the text. */
export async function stop() {
  if (!ear.on) return;
  Object.assign(ear, { on: false, writes: true });
  await invoke("dump_mic_stop").catch((e) => { ear.problem = String(e); });
  goOn();
  while (ear.writes && now && !ear.problem) await sleep(60);
}

/** The window was loaded again while it listened: it shows so. */
export const findTalk = () => invoke<string[]>("dump_left").then(async (names) => {
  const last = names.at(-1);
  if (last && (await invoke<Heard>("dump_heard", { name: last, from: 0 })).on) { ear.on = true; catchUp(); }
}).catch(() => {});

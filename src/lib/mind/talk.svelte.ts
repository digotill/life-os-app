// The talk with Jarvis: he hears a question, answers in a few spoken sentences, and hears the next one. A pause ends the question. Speaking
// into his answer, or a press, stops him. The words and the answer are a normal chat (jarvis.svelte.ts); the microphone is that of ear.rs,
// the voice is voice/mod.rs. Nothing listens before a press, and it ends by itself when nobody speaks.
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { music } from "$lib/focus.svelte";
import { player } from "$lib/media/own.svelte";
import { prefs } from "$lib/prefs.svelte";
import { ear as dump } from "./dump-ear.svelte";
import { busy, jarvis, stop as stopAnswer } from "./jarvis.svelte";
import { mic } from "./mic.svelte";
import { Cut, Ear, sentences } from "./talk-logic";

export type Step = "" | "hears" | "writes" | "thinks" | "speaks";
/** `step`: "" when no talk goes on. `level`: how loud the one who speaks now is, 0 to 1. */
export const talk = $state({ step: "" as Step, level: 0, problem: "" });

let ask: (words: string) => Promise<void> = async () => {}; // sends the question where the talk is
let turn = 0; // each start and each end takes the next number, so what comes back late is dropped
let run = 0; // the answer that is said now
let ear = new Ear(), cut = new Cut();
let open = false; // the microphone is open
let sent = 0, done = 0; // sentences on their way to the voice, and those that were heard
let goOn = () => {};
let timer: ReturnType<typeof setInterval> | undefined;
let empty = 0; // interruptions in a row that had no words: it was his own echo, so only a press stops him for the rest of this visit
let loose = false; // what is heard now cut into an answer

let hearing: Promise<unknown> | undefined;
const hear = () => (hearing ??= Promise.all([
  getCurrentWindow().listen<number>("jarvis-mic", ({ payload }) => heard(payload)),
  getCurrentWindow().listen<{ run: number; done: number; level: number }>("voice", ({ payload: p }) => {
    if (p.run !== run) return;
    done = p.done;
    if (talk.step === "speaks") { talk.level = p.level; cut.says(p.level, performance.now()); }
  }),
]).catch(() => (hearing = undefined)));

function heard(level: number) {
  const now = performance.now();
  if (talk.step === "hears") {
    talk.level = level;
    const r = ear.feed(level, now);
    if (r === "none") void end(); else if (r) void finish();
  } else if (talk.step === "speaks" && open && cut.hears(level, now)) void interrupt();
}

const fail = (e: unknown) => { void end(); talk.problem = String(e); };

let starting: Promise<unknown> = Promise.resolve(); // a stop waits for the start before it
function opens(held: boolean) { open = true; starting = invoke("jarvis_mic_start", { held }).catch((e) => { open = false; if (!held) throw e; }); return starting; }

/** Opens the microphone, or lets the words into the one that is open. */
async function listen() {
  const mine = turn;
  Object.assign(talk, { step: "hears", level: 0 });
  ear = new Ear();
  try {
    await starting;
    if (mine === turn) await (open ? invoke("jarvis_mic_go") : opens(false));
  } catch (e) { if (mine === turn) fail(e); }
}
async function shut(keep = false): Promise<string> {
  await starting.catch(() => {});
  if (!open) return "";
  open = false;
  return invoke<string>("jarvis_mic_stop", { keep });
}

/** `how` sends the words to Jarvis. What goes wrong stands in `talk.problem`. */
export async function start(how: typeof ask) {
  if (talk.step) return;
  if (mic.on || mic.writes || dump.on) { talk.problem = "The microphone is busy. Stop the other one first."; return; }
  ask = how;
  talk.problem = "";
  turn++;
  empty = 0;
  loose = false;
  const back = [player.hush(), music.hush()]; // or its words would come into the question
  goOn = () => { goOn = () => {}; back.forEach((go) => go()); };
  talk.step = "hears";
  const mine = turn;
  await hear();
  if (mine !== turn) return;
  if (prefs.voice === "man" || prefs.voice === "woman") void invoke("voice_get"); // once, 145 MB
  void listen();
}

/** The question is over: by the pause, or by a press. */
async function finish() {
  if (talk.step !== "hears") return;
  const mine = turn;
  Object.assign(talk, { step: "writes", level: 0 });
  try {
    const words = (await shut(true)).trim();
    if (mine !== turn) return;
    if (!words) { if (loose) empty++; loose = false; return void listen(); } // a cough, or his echo
    empty = 0;
    loose = false;
    talk.step = "thinks";
    const before = jarvis.chat?.turns.length ?? 0, was = jarvis.chat?.id;
    await ask(words);
    if (mine !== turn) return;
    if (jarvis.error || jarvis.offline) return void end();
    say(jarvis.chat?.id === was ? before : 0);
  } catch (e) { if (mine === turn) fail(e); }
}

/** Says the answer while it is written, then hears again. */
function say(n: number) {
  const mine = turn, chat = jarvis.chat?.id;
  let to = 0;
  run++;
  sent = done = 0;
  cut = new Cut();
  clearInterval(timer);
  timer = setInterval(() => {
    const t = jarvis.chat?.id === chat ? jarvis.chat?.turns[n] : undefined;
    if (mine !== turn) return;
    if (!t) return void end(); // another chat was opened
    const more = sentences(t.a, to, t.done);
    to = more.to;
    if (prefs.voice !== "none") for (const text of more.said) { sent++; invoke("voice_say", { text, run }).catch(() => done++); }
    if (talk.step === "thinks" && sent) {
      talk.step = "speaks";
      // The microphone only listens for a loud voice meanwhile. With a Bluetooth headset it stays shut, or he would sound like a phone call.
      if (empty < 1) void opens(true);
    }
    if (!t.done || done < sent) return;
    clearInterval(timer);
    if (t.problem || t.cards.some((c) => c.state === "asks")) return void end();
    void listen();
  }, 60);
}

/** Stops him, and hears what comes. */
export async function interrupt() {
  if (talk.step !== "speaks" && talk.step !== "thinks") return;
  clearInterval(timer);
  loose = talk.step === "speaks";
  turn++;
  run++;
  void invoke("voice_hush");
  const words = listen(); // the microphone first: the words are coming
  if (busy()) { const draft = jarvis.draft; void stopAnswer(); jarvis.draft = draft; } // what was asked is no text to change
  await words;
}

/** The one button of a talk: the question is over, or he is to be quiet. */
export const press = () => (talk.step === "hears" ? finish() : interrupt());

export async function end() {
  if (!talk.step) return;
  const speaks = talk.step === "speaks";
  turn++;
  run++;
  clearInterval(timer);
  Object.assign(talk, { step: "", level: 0 });
  if (speaks) void invoke("voice_hush");
  try { await shut(); } catch {}
  goOn();
}

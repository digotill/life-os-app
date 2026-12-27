// The microphone of Jarvis (ear.rs): one press starts, one press stops, and then the words stand in the box, to be changed and sent.
// Nothing else hears them: the page asks for them, and they come back to it alone, also when another window is in front.
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { music } from "$lib/focus.svelte";
import { player } from "$lib/media/own.svelte";
import { jarvis } from "./jarvis.svelte";
import { added, LONGEST, louder, QUIET } from "./mic-logic";

/** `on`: it listens. `writes`: it stopped, and the words are made. */
export const mic = $state({ on: false, writes: false, secs: 0, bars: QUIET });

let listening: Promise<unknown> | null = null;
const hear = () => (listening ??= getCurrentWindow().listen<number>("jarvis-mic", ({ payload }) => { if (mic.on) mic.bars = louder(mic.bars, payload); }).catch(() => (listening = null)));

let started: Promise<unknown> = Promise.resolve();
let timer: ReturnType<typeof setInterval> | undefined;
function off() { clearInterval(timer); mic.on = false; }
/** What Life OS plays itself is silent while it listens, or its words would come into the box. Other players are left alone. */
let goOn = () => {};
function hush() { const back = [player.hush(), music.hush()]; goOn = () => { goOn = () => {}; back.forEach((go) => go()); }; }

export async function listen() {
  if (mic.on || mic.writes) return;
  jarvis.error = "";
  Object.assign(mic, { on: true, secs: 0, bars: QUIET });
  hear();
  hush();
  const from = Date.now();
  timer = setInterval(() => { mic.secs = Math.floor((Date.now() - from) / 1000); if (mic.secs >= LONGEST) stop(); }, 250);
  started = invoke("jarvis_mic_start");
  await started.catch((e) => { off(); goOn(); jarvis.error = String(e); });
}

/** With `keep` false what was said is thrown away. */
export async function stop(keep = true) {
  if (!mic.on) return;
  off();
  mic.writes = keep;
  try {
    await started; // a very quick second press waits for the first
    const words = invoke<string>("jarvis_mic_stop", { keep });
    goOn();
    const said = await words;
    if (keep && !said) jarvis.error = "I heard no words. Try again.";
    if (keep) jarvis.draft = added(jarvis.draft, said);
  } catch (e) { jarvis.error = String(e); }
  mic.writes = false;
}

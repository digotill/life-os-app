// The ear of a recipe that is cooked hands free: the endless microphone of the Brain dump (flow.rs) under a name of its own. It listens only
// while its component stands, and all it heard goes with it.
import { invoke } from "@tauri-apps/api/core";
import { untrack } from "svelte";
import { onPhone } from "$lib/phone";
import { saidOf } from "./meals-logic";

type Heard = { lines: { text: string }[]; on: boolean; why: string; fault: string; gone: boolean };
const WHY: Record<string, string> = { mic: "The microphone is gone.", disk: "The disk is full.", quiet: "It stopped after a long quiet." };
const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));

export function cookEar(tell: (w: "next" | "back" | "timer") => void) {
  const ear = $state({ on: false, problem: "", start, stop });
  let turn = 0, talk = "", from = 0; // the talk, and how many of its lines were heard
  async function start() {
    if (onPhone()) { ear.problem = "Only the laptop listens."; return; }
    const me = ++turn;
    Object.assign(ear, { on: true, problem: "" });
    let name = "";
    try {
      name = await invoke<string>("cook_mic_start");
      if (name !== talk) { talk = name; from = 0; }
      for (; me === turn; await sleep(250)) {
        const h = await invoke<Heard>("dump_heard", { name, from });
        if (me !== turn) break;
        from += h.lines.length;
        for (const l of h.lines) { const w = saidOf(l.text); if (w) tell(w); }
        ear.problem = h.fault;
        if (!h.on) { Object.assign(ear, { on: false, problem: h.fault || (WHY[h.why] ?? "") }); break; }
      }
    } catch (e) { if (me === turn) Object.assign(ear, { on: false, problem: String(e) }); }
    if (!name) return;
    if (me !== turn && ear.on) return; // it was started again, with the same talk
    await invoke("dump_mic_stop").catch(() => {});
    await invoke("dump_forget", { name }).catch(() => {}); // what can't go now goes at the next start
  }
  function stop() { turn++; ear.on = false; }
  $effect(() => { untrack(start); return stop; });
  return ear;
}

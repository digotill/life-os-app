// Alarms and the timer of Plan > Clock, one state for the page and the small clock in the bar. The file is clock.md and the background process rings,
// so both go on without this window. Only a timer that ends with nothing in the background is heard here.
import { invoke } from "@tauri-apps/api/core";
import { sound } from "$lib/delight";
import { focus } from "$lib/focus.svelte";
import { attempt } from "$lib/run";
import { sameOr } from "$lib/remember";
import { shared } from "$lib/shell/keep.svelte";
import { binned } from "$lib/undo.svelte";
import { known, leftOf, type Alarm, type Clock, type Want } from "./logic";

class Alarms {
  now = $state(Date.now());
  data = $state.raw<Clock>();
  problem = $state("");
  /** a timer that is over since the page was looked at */
  done = $state("");
  #tick: ReturnType<typeof setInterval> | undefined;
  #turn = 0;
  readonly timer = $derived(this.data?.timer ?? null);
  readonly left = $derived(leftOf(this.timer, this.now));
  /** It is there, running or paused. */
  readonly on = $derived(!!this.timer && this.left > 0);

  load = async () => {
    const turn = ++this.#turn;
    try {
      const d = await invoke<Clock>("clock_get");
      if (turn !== this.#turn) return;
      this.now = Date.now();
      this.data = sameOr(this.data, { ...d, alarms: known(this.data?.alarms ?? [], d.alarms) }) as Clock;
      this.problem = "";
      // The two never run together: a timer that Jarvis or another window started ends Focus, and its minutes are kept.
      if (d.timer?.ends && focus.running && d.timer.ends - d.timer.secs * 1000 > focus.start) focus.stop();
    } catch (e) { if (turn === this.#turn) this.problem = String(e); }
    this.#beat();
  };
  #beat() {
    clearInterval(this.#tick);
    if (this.timer?.ends) this.#tick = shared(() => setInterval(this.check, 250)); // it belongs to no page
  }
  check = () => {
    this.now = Date.now();
    const t = this.timer;
    if (!t?.ends || t.ends > this.now) return;
    clearInterval(this.#tick);
    this.done = t.name;
    if (!this.data!.rings && this.now - t.ends < 60_000) sound("timer");
    this.data = { ...this.data!, timer: null };
    this.load();
  };
  #do = (cmd: string, args: object) => attempt(() => invoke(cmd, args as Record<string, unknown>), this.load, (m) => (this.problem = m));

  save = (a: Alarm | null, want: Want) => this.#do("clock_alarm_save", { line: a?.line ?? null, raw: a?.raw ?? "", alarm: want });
  turn = (a: Alarm, on: boolean) => this.#do("clock_alarm_on", { line: a.line, raw: a.raw, on });
  skip = (a: Alarm, on: boolean) => this.#do("clock_alarm_skip", { line: a.line, raw: a.raw, on });
  remove = (a: Alarm) => attempt(() => invoke<string>("clock_alarm_remove", { line: a.line, raw: a.raw }).then(binned(`${a.name}, ${a.time}`)), this.load, (m) => (this.problem = m));

  /** Shows at once, the file follows. */
  start(secs: number, name = "") {
    this.done = "";
    this.#shows({ name: name || "Timer", secs, ends: Date.now() + secs * 1000, left: 0 });
    return this.#do("clock_timer", { act: "start", secs, name });
  }
  pause() { const t = this.timer; if (t) this.#shows({ ...t, ends: null, left: this.left }); return this.#do("clock_timer", { act: "pause", secs: 0, name: "" }); }
  go() { const t = this.timer; if (t) this.#shows({ ...t, ends: Date.now() + t.left * 1000, left: 0 }); return this.#do("clock_timer", { act: "go", secs: 0, name: "" }); }
  more(secs: number) { return this.#do("clock_timer", { act: "add", secs, name: "" }); }
  stop() { this.#shows(null); return this.#do("clock_timer", { act: "stop", secs: 0, name: "" }); }
  #shows(timer: Clock["timer"]) {
    this.#turn++;
    this.now = Date.now();
    this.data = { alarms: [], last: [], rings: false, ...this.data, timer };
    this.#beat();
  }
}
export const alarms = new Alarms();
if (typeof document !== "undefined") document.addEventListener("visibilitychange", () => alarms.check());

/** The question before one of the two takes the place of the other (Clash.svelte in the layout draws it). */
export const clash = $state({ /** what wants to start */ asks: "" as "" | "focus" | "timer", answer: (_yes: boolean) => {} });
function ask(what: "focus" | "timer", go: () => void): Promise<boolean> {
  clash.answer(false); // a question that still stood
  return new Promise((is) => { clash.answer = (yes) => { clash.answer = () => {}; clash.asks = ""; if (yes) go(); is(yes); }; clash.asks = what; });
}
/** Starts Focus. With a timer on it asks first, and the timer ends with the yes. False when it was not started. */
export async function askFocus(go: () => void) {
  if (alarms.on) return ask("focus", () => { alarms.stop(); go(); });
  go();
  return true;
}
/** The same for a timer while Focus runs. The minutes so far are kept. */
export async function askTimer(go: () => void) {
  if (focus.running) return ask("timer", () => { focus.stop(); go(); });
  go();
  return true;
}

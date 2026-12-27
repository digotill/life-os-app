// Where the events are. They began in Google Calendar and come into Life OS's own files when he presses the button of the card
// (Gate.svelte, calendar/copy.rs). Until then all goes on as it was; from then on nothing asks Google, and that never goes back.
import { invoke } from "@tauri-apps/api/core";
import { onPhone } from "../phone";
import type { Tried } from "./copy-words";

// What the last look said, so the card stands at once and the page does not move when the answer comes.
const AT_GOOGLE = "calendar.google", CLOSED = "calendar.closed";
export const home = $state<Tried & { own: boolean; known: boolean; twice: string[]; closed: string }>({
  own: false, known: !!localStorage.getItem(AT_GOOGLE), empty: false, at: 0, done: false, say: "", rows: [], notes: [], twice: [],
  busy: "", problem: "", closed: localStorage.getItem(CLOSED) ?? "",
});

export async function look() {
  try { Object.assign(home, await invoke("calendar_home"), { known: true }); } catch { return; /* no answer: as before */ }
  if (home.own) localStorage.removeItem(AT_GOOGLE); else localStorage.setItem(AT_GOOGLE, "1");
}
/** True once the events are in Life OS. */
export async function own(): Promise<boolean> {
  if (!home.own) await look();
  return home.own;
}

/** The card stands in the calendar's view Details and on Start here, and nowhere else: until the events are here, and then on the laptop with the counts until
    it is closed. */
export const cardOn = () => home.known && (!home.own || (!onPhone() && home.done && home.closed !== String(home.at)));
export function closeCard() { localStorage.setItem(CLOSED, (home.closed = String(home.at))); }

// A browser that was closed never answers, so a second press starts again and the first one is no longer heard.
let turn = 0;
async function run(busy: "sign" | "copy" | "empty", cmd: string) {
  const mine = ++turn;
  home.busy = busy;
  home.problem = "";
  let problem = "";
  try { await invoke(cmd); } catch (e) { problem = String(e); }
  if (mine !== turn) return;
  await look();
  home.problem = problem;
  home.busy = "";
  window.dispatchEvent(new Event("focus")); // every list loads again
}
export const signIn = () => run("sign", "calendar_sign_in");
export const bringIn = () => run("copy", "calendar_copy");
export const startEmpty = () => run("empty", "calendar_start_empty");

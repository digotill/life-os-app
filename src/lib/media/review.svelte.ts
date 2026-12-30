// New photos on their way into Photos (src-tauri/src/review): from a Google Takeout in Downloads, from the old Camera Roll, and what waited on the
// page Review before that page went. Only on the laptop. A phone gets no answer to any of this (src-tauri/src/link/table.rs).
import { invoke } from "@tauri-apps/api/core";
import { onPhone } from "$lib/phone";
import type { State, Strangers } from "./review-logic";

export const review = $state({ /** Undefined until it was asked, and on a phone. */ now: undefined as State | undefined, problem: "" });
/** `review.trial` is for the app test, whose pages come over the link too: only a test build answers it. */
export const here = !onPhone() || localStorage.getItem("review.trial") === "1";

let asked = 0;
/** Asks how it stands. When it was at work as the app was closed, it goes on from here. */
export async function look() {
  if (!here) return;
  const n = ++asked;
  const s = await invoke<State>("review_state").then((s) => ((review.problem = ""), s), (e) => void (review.problem = String(e)));
  if (s && n === asked && JSON.stringify(s) !== JSON.stringify(review.now)) review.now = s;
}
/** Looks once the start is over, when the window is used again, and each second while it is at work. */
export function followReview() {
  if (!here) return;
  const first = setTimeout(look, 2500), often = setInterval(() => { if ((review.now?.going || review.now?.moving) && !document.hidden) look(); }, 1000);
  window.addEventListener("focus", look);
  return () => { clearTimeout(first); clearInterval(often); window.removeEventListener("focus", look); };
}
const run = async (cmd: string) => { review.problem = ""; const e = await invoke(cmd).then(() => "", String); await look(); if (e) review.problem = e; };
/** Reads the zips and the Camera Roll. What is new goes into Photos right after. */
export const start = () => run("review_start");
export const stop = () => run(review.now?.moving ? "review_add_stop" : "review_stop");
/** All that waits goes into Photos, each into its month. */
export const add = () => run("review_add");
/** All that came this way goes back to where it waited. */
export const back = () => run("review_add_back");
/** What came this way, by its path in the library. */
export const came = () => invoke<string[]>("review_came");
export const strangers = () => invoke<Strangers>("faces_strangers");

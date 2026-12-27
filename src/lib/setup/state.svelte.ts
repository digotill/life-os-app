// The first-time setup (Setup.svelte): on at the first start, and again from Start here. A start that was closed halfway shows it once more.
import { ymd } from "$lib/calendar-time";
import { mayAsk } from "./setup-logic";

const HALF = "setup.half"; // it began and did not end yet
export const setup = $state<{ on: boolean; first: boolean; /** it was closed halfway the last time */ half: boolean }>({ on: false, first: false, half: false });

/** Decided once, when the window opens. */
export function beginSetup(first: boolean, desk: boolean): boolean {
  const half = localStorage.getItem(HALF) !== null;
  if (!mayAsk({ first, half, desk })) return false;
  localStorage.setItem(HALF, "1");
  Object.assign(setup, { on: true, first: true, half });
  return true;
}
export const askAgain = () => Object.assign(setup, { on: true, first: false });

/** It is over: no start asks again. */
export function settled() {
  localStorage.setItem("start.seen", "1");
  localStorage.setItem("morning.seen", ymd(new Date())); // the greeting goes to Overview: a morning page with nothing in it says nothing
  localStorage.removeItem(HALF);
}

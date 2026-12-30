// Three ideas for a date (dates.rs). It lives here, so leaving the page loses neither the question nor the answer.
import { invoke } from "@tauri-apps/api/core";
import type { Step } from "$lib/life/life";
import { Online, type Found } from "$lib/mind/online.svelte";
import { shownCalendars } from "$lib/overview/overview";
import { freeEvenings } from "./today-logic";

export const dates = new Online<Step>("dates");
/** The calendar did not answer, so every evening looked free. */
export const blind = $state({ on: false });
let seen: string[] = [];

/** Only the free hours go out, never what is in the calendar. */
export function askDates() {
  const now = new Date(), to = new Date(now.getFullYear(), now.getMonth(), now.getDate() + 14);
  seen = [...seen, ...dates.items.map((s) => s.title)].slice(-30);
  return dates.run(async (id) => {
    let events: { start: string; end: string; all_day: boolean }[] = [];
    blind.on = false;
    try { events = await invoke("calendar_events", { calendars: await shownCalendars(), from: now.toISOString(), to: to.toISOString() }); } catch { blind.on = true; }
    return invoke<Found<Step>>("date_ideas", { id, free: freeEvenings(events, now), seen });
  });
}

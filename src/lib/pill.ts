// Says something on the pill, the small bar at the bottom of the screen. The background process shows it, also while this
// window is minimised. Where there is no pill (the phone) it gives false, and the page says it itself.
import { invoke } from "@tauri-apps/api/core";
import { prefs } from "$lib/prefs.svelte";

export type Note = { kind: "timer" | "jarvis"; topic: string; title: string; line?: string; page?: string; at?: number };

export const say = (note: Note) => invoke<boolean>("pill_say", { note }).then((took) => took === true, () => false);
/** Takes back a note that is planned, waits or shows. */
export const unsay = (topic: string) => { invoke("pill_unsay", { topic }).catch(() => {}); };
/** The page makes the sound of a timer itself: the pill did not take it, or timers are off there. Never with "Soft sound" off. */
export const pageSound = (took: boolean) => prefs.says.sound !== false && (!took || prefs.says.timer === false);

// The timers of Cook view. They live outside it, so they go on when it closes or another page opens. The pill says the end, also
// with the window minimised. shortcut: they are gone when the app closes; when that hurts, keep them as the focus timer is kept.
import { sound } from "$lib/delight";
import { pageSound, say, unsay } from "$lib/pill";

export type Timer = { id: string; file: string; dish: string; label: string; end: number; done: boolean };
export const cooking = $state({ timers: [] as Timer[], now: Date.now() });

/** The step a recipe was left at, so "Go back to it" opens there. */
export const steps = new Map<string, number>();

const took = new Set<string>(); // what the pill says itself
let beat: ReturnType<typeof setInterval> | undefined;

function look() {
  cooking.now = Date.now();
  for (const t of cooking.timers) {
    if (t.done || cooking.now < t.end) continue;
    t.done = true;
    if (pageSound(took.has(t.id))) sound("timer");
    navigator.vibrate?.([300, 150, 300]);
  }
  if (cooking.timers.every((t) => t.done)) { clearInterval(beat); beat = undefined; }
}

export function startTimer(file: string, dish: string, label: string, secs: number) {
  const id = `cook-${Date.now()}-${cooking.timers.length}`, end = Date.now() + secs * 1000;
  cooking.now = Date.now();
  cooking.timers.push({ id, file, dish, label, end, done: false });
  beat ??= setInterval(look, 250);
  say({ kind: "timer", topic: id, title: `${dish}: ${label} over`.slice(0, 200), page: "/wellbeing/meals", at: end }).then((yes) => { if (yes) took.add(id); });
}
export function stopTimer(id: string) {
  const i = cooking.timers.findIndex((t) => t.id === id);
  if (i < 0) return;
  if (!cooking.timers[i].done) unsay(id);
  took.delete(id);
  cooking.timers.splice(i, 1);
  if (cooking.timers.every((t) => t.done)) { clearInterval(beat); beat = undefined; }
}

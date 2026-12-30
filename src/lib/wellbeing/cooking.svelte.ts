// What is being cooked: the step each recipe is at, and its timers. They live outside the page, so they go on when another one opens. The pill
// says the end of a timer, also with the window minimised or closed (post.rs). All is written down, so an app that opens again shows it.
import { sound } from "$lib/delight";
import { pageSound, say, unsay } from "$lib/pill";

export type Timer = { id: string; file: string; dish: string; label: string; end: number; done: boolean; /** the step that started it */ step?: number };
const KEY = "cook.timers";
const HALF_DAY = 12 * 3_600_000;
function left(): Timer[] {
  try {
    const all = JSON.parse(localStorage.getItem(KEY) ?? "[]") as Timer[], now = Date.now();
    return all.filter((t) => now - t.end < HALF_DAY).map((t) => ({ ...t, done: t.end <= now }));
  } catch { return []; }
}
export const cooking = $state({ timers: left(), now: Date.now() });
const keep = () => { try { localStorage.setItem(KEY, JSON.stringify(cooking.timers)); } catch {} };

/** A recipe that was started. Step 0 is to collect the ingredients, `got` holds the ones that are there. Half a day later it is over. */
export type Going = { at: number; got: string[]; when: number };
const STEPS = "cook.steps";
function under(): Record<string, Going> {
  try { return Object.fromEntries(Object.entries(JSON.parse(localStorage.getItem(STEPS) ?? "{}") as Record<string, Going>).filter(([, g]) => Date.now() - g.when < HALF_DAY)); } catch { return {}; }
}
const steps = $state(under());
export const going = (file: string): Going | undefined => { const g = steps[file]; return g && cooking.now - g.when < HALF_DAY ? g : undefined; };
/** Goes to a step, and begins with it. Undefined ends it. */
export function goTo(file: string, at: number | undefined, got = steps[file]?.got ?? []) {
  if (at === undefined) delete steps[file]; else steps[file] = { at, got, when: Date.now() };
  try { localStorage.setItem(STEPS, JSON.stringify(steps)); } catch {}
}
/** A recipe got a new name: it goes on under that one. */
export function goesOn(from: string, to: string) { const g = steps[from]; if (g && from !== to) { goTo(to, g.at, g.got); goTo(from, undefined); } }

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

export function startTimer(file: string, dish: string, label: string, secs: number, step?: number) {
  // post.rs knows the name: the pill says these also when the window is closed.
  const id = `cook-${Date.now()}-${cooking.timers.length}`, end = Date.now() + secs * 1000;
  cooking.now = Date.now();
  cooking.timers.push({ id, file, dish, label, end, done: false, step });
  keep();
  run(cooking.timers[cooking.timers.length - 1]);
}
function run({ id, dish, label, end }: Timer) {
  beat ??= setInterval(look, 250);
  say({ kind: "timer", topic: id, title: `${dish}: ${label} over`.slice(0, 200), page: "/wellbeing/meals", at: end }).then((yes) => { if (yes) took.add(id); });
}
export function stopTimer(id: string) {
  const i = cooking.timers.findIndex((t) => t.id === id);
  if (i < 0) return;
  if (!cooking.timers[i].done) unsay(id);
  took.delete(id);
  cooking.timers.splice(i, 1);
  keep();
  if (cooking.timers.every((t) => t.done)) { clearInterval(beat); beat = undefined; }
}
for (const t of cooking.timers) if (!t.done) run(t);

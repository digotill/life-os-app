// What the bell says about the scan: one for what is in the photos and for who. No imports, so node can test it.

export type Speed = "cool" | "away" | "full";
export const SPEEDS: { v: Speed; label: string; says: string }[] = [
  { v: "cool", label: "Cool", says: "One photo at a time, with rests. You won't notice it." },
  { v: "away", label: "Away", says: "Full speed when nobody has touched the laptop for a minute, and cool while you use it." },
  { v: "full", label: "Full", says: "No rests while you use the laptop, and all it has ten seconds after your last touch. It gets warm." },
];

/** `src-tauri/src/scan.rs` says what each means. */
export type Scan = { todo: number; all: number; fresh: boolean; step: "" | "off" | "get" | "look" | "wait"; of: "" | "things" | "faces"; done: number; sum: number; of_two: boolean; far: number; left: number; away: boolean; why: string; problem: string; mb: number; speed: Speed; auto: boolean };

const num = (n: number) => n.toLocaleString("en-GB");
/** So many take only minutes. The same number stands in scan.rs. */
export const FEW = 500;
export const todoSays = (n: number) => `${num(n)} photo${n === 1 ? "" : "s"} not scanned yet`;
export const sizeSays = (mb: number) => (mb < 1000 ? `${mb} MB` : `${(mb / 1000).toFixed(1)} GB`);
const long = (min: number) => (min < 90 ? `${min} minutes` : min < 48 * 60 ? `${Math.round(min / 60)} hours` : `${Math.round(min / 1440)} days`);
/** The time for both parts. With nobody there it goes many times faster, so it says which of the two it means. */
const leftSays = (s: Scan) => (s.left < 2 ? "" : s.away ? ` About ${long(s.left)} left while nobody uses the laptop.` : s.speed === "cool" ? ` About ${long(s.left)} left.` : ` About ${long(s.left)} left, much less when nobody uses the laptop.`);
const partSays = (s: Scan) => `${s.of === "faces" ? "Who is in them" : "What is in them"}: ${num(s.done)} of ${num(s.sum)}.${s.of_two && s.of === "things" ? " Then who is in them." : ""}`;
const WAITS: Record<string, string> = { battery: "Waiting for the charger.", game: "Waiting until your game or film ends.", busy: "Waiting while other programs need the laptop.", words: "" };

/** It stands still until he presses. Only this counts as a thing that waits for him. */
export const waitsForYou = (s?: Scan) => !!s?.todo && (s.step === "off" || !!s.problem);
/** The bell shows it when it waits for a press, or when it takes long. A few new photos are done by themselves in minutes, so of those it
    only speaks when he pressed the button a moment ago. */
export const inBell = (s: Scan | undefined, pressed: boolean) => !!scanLine(s) && (waitsForYou(s) || s!.todo > FEW || pressed);

/** A long scan that goes on by itself, 0 to 1, for the ring round the closed bell. Undefined: no ring. */
export const ring = (s?: Scan) => (s && s.todo > FEW && scanLine(s) && !waitsForYou(s) ? s.far : undefined);
/** The button on Photos, which is always there. */
export const buttonSays = (s?: Scan) => (!s?.todo || !scanLine(s) ? "Scan" : waitsForYou(s) ? `Scan ${num(s.todo)} photo${s.todo === 1 ? "" : "s"}` : s.step === "look" && s.todo > FEW ? `Scanning, ${Math.floor(s.far * 100)}%` : "Scanning");

/** `head` stands out, `text` follows it. `press`: the main button, `pause`: whether it can be paused. `far`: 0 to 1, for the bar. */
export type Line = { head: string; text: string; press: "" | "Scan it" | "Scan them" | "Scan now" | "Try again"; pause: boolean; far?: number };

export function scanLine(s?: Scan): Line | undefined {
  if (!s?.todo || !s.step) return;
  const head = `${todoSays(s.todo)}.`, few = s.todo <= FEW;
  if (s.problem) return { head, text: s.problem, press: "Try again", pause: false };
  if (s.step === "off") {
    const why = s.fresh ? "A scan finds the people and the things in them, for the search, the groups and People. No photo leaves this laptop." : "The search, the groups and People don't know them yet.";
    return { head, text: `${why}${s.mb ? ` First it downloads what it needs, ${sizeSays(s.mb)}, once.` : ""}`, press: s.todo === 1 ? "Scan it" : "Scan them", pause: false };
  }
  if (s.step === "get") return { head, text: `Downloading what the scan needs, ${s.done}%.`, press: "", pause: true, far: s.done / 100 };
  if (s.step === "look") {
    if (few) return { head: `Scanning ${num(s.todo)} photo${s.todo === 1 ? "" : "s"}.`, text: s.of === "faces" ? "Looking for people." : "Looking at what is in them.", press: "", pause: true };
    return { head: `Scanning your photos, ${Math.floor(s.far * 100)}%.`, text: partSays(s) + leftSays(s), press: "", pause: true, far: s.far };
  }
  // A few can be scanned now, whatever it waits for, but never over a game or a film.
  return { head, text: WAITS[s.why] ?? "It begins by itself in a moment.", press: few && s.why !== "game" ? "Scan now" : "", pause: !few, ...(few ? {} : { far: s.far }) };
}

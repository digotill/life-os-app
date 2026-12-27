// What the page Make shows, worked out from what Rust says (src-tauri/src/make). Types only, so node tests read this file.

export type Version = { n: number; day: string; from: number; wish: string; said: string; points: string[]; bad: string[] };
export type Tool = { name: string; version: number; dollars: number; used: string; versions: Version[] };
export type Step = "writing" | "looking" | "repairing" | "done";
/** The tool that is being made, or the last one that was. */
export type Job = {
  id: number; tool: string; title: string; wish: string; step: Step; letters: number; tail: string; more: number;
  version: number; said: string; look: number; points: string[]; bad: string[]; problem: string; dollars: number;
};

export const STOPPED = "Stopped.";

/** The versions that led to the one that shows, the oldest first. */
export function way(t: Tool): Version[] {
  const all: Version[] = [];
  for (let v = t.versions.find((x) => x.n === t.version); v; ) {
    all.unshift(v);
    const { from, n } = v;
    v = t.versions.find((x) => x.n === from && x.n < n);
  }
  return all;
}
/** The tool that came of a wish, the newest first: a card in the chat knows its words alone, as a tool can get another name. */
export const cameOf = (wish: string, tools: Tool[]) => tools.filter((t) => t.versions[0]?.wish === wish.trim()).sort((a, b) => b.used.localeCompare(a.used))[0];
/** One step back: the version this one was made from. 0 when it is the first. */
export const before = (t: Tool) => { const from = way(t).at(-1)?.from ?? 0; return t.versions.some((v) => v.n === from) ? from : 0; };
/** One step forward: the newest version that was made from this one. 0 when there is none. */
export const after = (t: Tool) => Math.max(0, ...t.versions.filter((v) => v.from === t.version && v.n > t.version).map((v) => v.n));

const letters = (n: number) => (n === 1 ? "1 letter" : `${n.toLocaleString("en-GB")} letters`);
/** What is being done now, in a few words. `quiet`: seconds without any sign. */
export function doing(j: Job, seconds = 0): string {
  if (j.step === "looking") return "Opens it and looks at it";
  if (j.step === "repairing") return j.letters ? `Repairs it, ${letters(j.letters)}` : "Repairs it";
  if (j.more) return `It is long. Going on, ${letters(j.letters)}`;
  if (j.letters) return `Writes, ${letters(j.letters)}`;
  return seconds >= 20 ? `Thinks, ${seconds} seconds. A tool can take a few minutes` : "Thinks";
}

/** The words of a wish that did not become a tool go back in the box, before what was typed since. */
export const giveBack = (wish: string, box: string) => (!box.trim() || box.trim() === wish ? wish : `${wish}\n${box}`);
/** Two messages of one job can come in the wrong order: the answer of a command is older than the events. */
export const newer = (old: Job | null, now: Job) => !old || now.id > old.id || (now.id === old.id && old.step !== "done" && !(now.look < old.look));

/** The kind of a tool's day, for its tile: "Today", "Yesterday", "12 Dec". */
export function lastUsed(used: string, today: string): string {
  const day = used.slice(0, 10);
  if (!/^\d{4}-\d\d-\d\d$/.test(day)) return "";
  const n = Math.round((Date.parse(today) - Date.parse(day)) / 864e5);
  if (n <= 0) return "Today";
  if (n === 1) return "Yesterday";
  const [y, m, d] = day.split("-").map(Number);
  return `${d} ${["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][m - 1]}${y === +today.slice(0, 4) ? "" : ` ${y}`}`;
}

const line = new Map<string, Promise<unknown>>();
/** What is done with the files of one tool happens one after another. A tool can save with every letter: without this an older text could
    land on a newer one, and a tool that is opened again could read before its last words are there. */
export function inTurn<T>(name: string, go: () => Promise<T>): Promise<T> {
  const next = (line.get(name) ?? Promise.resolve()).then(go, go);
  line.set(name, next);
  return next;
}

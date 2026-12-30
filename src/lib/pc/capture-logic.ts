// The Capture page's words, apart from the page so they can be tested.

export type Feature = "shot" | "clip" | "record";
export type CaptureSettings = {
  shot: boolean; clip: boolean; record: boolean; shot_key: string; clip_key: string; record_key: string;
  seconds: number; height: number; fps: number; rate: number; clip_when: "game" | "always";
  /** The picture of a recording is its own. */
  record_height: number; record_fps: number; record_rate: number;
  /** 0: as large as the screen. */
  shot_height: number; shot_kind: "png" | "jpg";
};
export type Saved = { path: string; kind: "shot" | "clip" | "video"; at: number };
export type Live = { taken: string[]; buffer: "off" | "waiting" | "starting" | "on" | "failed"; recording: number | null; problem: string; last: Saved | null; cpu: number | null; mb: number | null };
export type CaptureState = { settings: CaptureSettings; keys: string[]; running: boolean; ffmpeg: boolean; state: Live | null; /** where they stand; new files go to the first. `own`: he chose it */ folders: Record<"shots" | "clips", { path: string; own: boolean }[]>; /** MB while clips are ready, and MB more while one is saved. */ cost: [number, number]; /** MB of a clip, and of a minute of recording */ weight: [number, number] };

export const NAMES: Record<Feature, string> = { shot: "screenshot", clip: "clip", record: "record" };
const FEATURES: Feature[] = ["shot", "clip", "record"];

/** What the last file is called. */
export const KINDS: Record<Saved["kind"], string> = { shot: "Screenshot", clip: "Clip", video: "Recording" };
/** The background writes a path with \\, the list of clips with /. */
export const samePath = (a: string, b: string) => a.replaceAll("\\", "/").toLowerCase() === b.replaceAll("\\", "/").toLowerCase();

/** Why `key` cannot be the key of `feature`: another feature has it. Empty when it is free. */
export function keyClash(s: CaptureSettings, feature: Feature, key: string): string {
  const other = FEATURES.find((f) => f !== feature && s[`${f}_key`] === key);
  return other ? `${key} is already the ${NAMES[other]} key.` : "";
}

/** The line under a switched-on feature's key: the key works, or why it does not. */
export function keyLine(c: CaptureState, feature: Feature): { text: string; bad: boolean } {
  const s = c.settings, key = s[`${feature}_key`];
  if (!s[feature]) return { text: "It works once the switch is on.", bad: false };
  if (!c.running) return { text: "Life OS is not running in the tray, so the key does nothing.", bad: true };
  if (c.state?.taken.includes(key)) return { text: `${key} is used by another program. Pick another key.`, bad: true };
  return { text: "Works in any program, also with this window closed.", bad: false };
}

/** The line of "a part of the screen": Shift and the screenshot key. */
export function partLine(c: CaptureState): { text: string; bad: boolean } {
  const key = `Shift + ${c.settings.shot_key}`;
  if (c.settings.shot && c.running && c.state?.taken.includes(key)) return { text: `${key} is used by another program. Pick another screenshot key.`, bad: true };
  return { text: `${key} for a part of the screen.`, bad: false };
}

/** Only what is not as he would expect: clips wait for a game, or cannot run. */
export function bufferLine(c: CaptureState): string {
  const l = c.state;
  if (!c.settings.clip || !l) return "";
  if (l.buffer === "failed") return "The screen cannot be recorded right now. It tries again by itself.";
  if (l.buffer === "waiting") return "Waits for a game.";
  if (l.buffer !== "on") return "Starting…";
  return l.cpu !== null && l.mb !== null ? `Ready. Now ${l.cpu}% of the processor, ${l.mb} MB.` : "Ready.";
}

/** What each costs, in one line. The 8% was measured at 1080p; memory and file size follow from the picture. */
export function costLine(c: CaptureState, f: Feature): string {
  if (f === "shot") return "Costs a game nothing.";
  if (f === "clip") return `A game runs about 8% slower. ${c.cost[0]} MB of memory. ${c.weight[0]} MB a clip.`;
  return `Like a clip, while it records. ${c.weight[1]} MB a minute.`;
}

/** 75 s as `1:15`. */
export const elapsed = (from: number, now: number) => {
  const s = Math.max(0, Math.floor((now - from) / 1000));
  return `${Math.floor(s / 60)}:${String(s % 60).padStart(2, "0")}`;
};

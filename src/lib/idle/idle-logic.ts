// The rules of the idle screen: when it comes and what ends it. No Tauri or $lib imports, so node can test it.

export const MINUTES = [1, 5, 10, 30] as const;
/** settings.json `idle_minutes`: another number goes to the nearest one, anything else is 5. */
export const minutesOf = (v: unknown): number => (typeof v === "number" && Number.isFinite(v) ? MINUTES.reduce((a, m) => (Math.abs(m - v) < Math.abs(a - v) ? m : a)) : 5);
/** Every scene, in the order Settings shows them. */
export const NAMES = [["waves", "Waves"], ["hole", "Black hole"], ["lava", "Lava"], ["aurora", "Northern lights"], ["jelly", "Jellyfish"], ["storm", "Storm"], ["hills", "Paper hills"]] as const;
export type SceneName = (typeof NAMES)[number][0];
/** After how many minutes the next scene comes. settings.json `idle_every`: anything else is 10, as it was before there was a choice. */
export const EVERY = [5, 10, 15] as const;
export const everyOf = (v: unknown): number => (EVERY.includes(v as never) ? (v as number) : 10);
/** The scenes that were taken out. At least one stays: with all of them out it is as with none. */
export const outOf = (v: unknown): string[] => { const out = Array.isArray(v) ? NAMES.map(([n]) => n as string).filter((n) => v.includes(n)) : []; return out.length < NAMES.length ? out : []; };
/** How often the wait is looked at. */
export const STEP = 10_000;

/** What keeps the idle screen away. Each one also starts the wait again, so it never comes seconds after a film ends. */
export type Now = {
  on: boolean; seen: boolean; playing: boolean; trailer: boolean; picture: boolean; dialog: boolean; form: boolean;
  jarvis: boolean; music: boolean; focus: boolean; morning: boolean; talking: boolean; recording: boolean;
};
/** The reason it may not come now, or "" when it may. A focus session may have its beats on: they are its background. */
export function heldBy(n: Now): string {
  if (!n.on) return "off";
  if (!n.seen) return "hidden";
  if (n.music && !n.focus) return "music";
  return (["playing", "trailer", "picture", "dialog", "form", "jarvis", "morning", "talking", "recording"] as const).find((k) => n[k]) ?? "";
}

/** Counts the time without use. The clock comes from outside, so a test can turn it. */
export class Wait {
  #last: number;
  #tick: number;
  constructor(now: number) { this.#last = this.#tick = now; }
  /** A key, a press, a wheel or a real move. */
  use(now: number) { this.#last = now; }
  /** Call every STEP. True when it is time. A long gap between two calls means the computer slept: the wait starts again. */
  due(now: number, ms: number, held: boolean): boolean {
    if (held || now - this.#tick > 4 * STEP) this.#last = now;
    this.#tick = now;
    return now - this.#last >= ms;
  }
}

/** Only a click or a tap ends it, on its way down. The other buttons, keys, the wheel and a move do not. */
export const endsIt = (e: { type: string; button?: number }) => (e.type === "pointerdown" || e.type === "mousedown") && !e.button;

/** The longest that one scene runs, in seconds: the numbers in it have no room for more (scenes.ts). How long it stays is EVERY. */
export const LAST = 900;
/** Gives one of them at each call, round and round in one mixed order: none comes back before all the others were there. */
export function rounds<T>(all: readonly T[], random = Math.random): () => T {
  const order = all.map((v) => ({ v, at: random() })).sort((a, b) => a.at - b.at);
  let place = 0;
  return () => order[place++ % order.length].v;
}

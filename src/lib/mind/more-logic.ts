// Five things that Jarvis does only after a yes (jarvis_more.rs). Pure, so `npm test` runs it.

/** `pref` is its name in prefs.svelte.ts, `goes` says what leaves the laptop. jarvis_more.rs has the same words for its cards. */
export const MORES = [
  { pref: "jarvisCalendar", name: "Jarvis sees your calendar", goes: "The names and times of your events go to Claude. No place, no note and no picture." },
  { pref: "jarvisPicture", name: "Jarvis looks at a picture", goes: "A picture that you paste goes to Claude. You see it before it leaves. Jarvis never looks by itself." },
  { pref: "jarvisMemory", name: "Jarvis remembers", goes: "The list goes to Claude with your questions. You can read and change it. Jarvis puts nothing about health or people on it: only you can." },
  { pref: "jarvisNow", name: "What now?", goes: "One press shows one task and a first step of five minutes. The text of your to-dos and the times of your events go to Claude." },
  { pref: "jarvisPlan", name: "Plan my day", goes: "2 or 3 to-dos go into the free hours of today. The text of your to-dos, how long such tasks took, and the names and times of your events go to Claude." },
] as const;
export type More = (typeof MORES)[number]["pref"];
export const more = (pref: More) => MORES.find((m) => m.pref === pref)!;

/** The models that can answer in the chat, by name. `id` is what settings.json and `Kind::jarvis` (claude/mod.rs) have, `say` stands under the choice. */
export const MODELS = [
  { id: "fable", name: "Fable 5.2", say: "Fable 5.2 thinks best. An answer costs about twice as much as with Opus." },
  { id: "opus", name: "Opus 5.6", say: "Opus 5.6 is the usual one." },
  { id: "sonnet", name: "Sonnet 5.6", say: "Sonnet 5.6 is quick, and costs half of Opus." },
  { id: "haiku", name: "Haiku 5.5", say: "Haiku 5.5 is the quickest and costs least. It is weak with sums." },
] as const;
export type Model = (typeof MODELS)[number]["id"];
/** The one that was chosen. A file from before has the switch Quick, which was the small one. */
export const modelOf = (s: Record<string, unknown>): Model => MODELS.find((m) => m.id === s.jarvis_model)?.id ?? (s.jarvis_quick === true ? "haiku" : "opus");

/** A to-do with a place in the day, in minutes. `known`: such tasks took that long before. */
export type Put = { text: string; line: number; raw: string; s: number; e: number; known: boolean };

const two = (n: number) => String(n).padStart(2, "0");
export const span = (p: { s: number; e: number }) => [p.s, p.e].map((m) => `${two(Math.floor(m / 60))}:${two(m % 60)}`).join(" to ");

/** A plan that stood too long: its day is over, or one of its times has begun. A few minutes to think are fine. */
export const tooOld = (puts: Put[], made: string, today: string, now: number) => made !== today || puts.some((p) => p.s + 10 < now);

/** The size a picture is sent in: the long side is 1568 at most, as Claude makes a larger one smaller itself. */
export function fit(w: number, h: number, most = 1568) {
  const k = Math.min(1, most / Math.max(w, h));
  return { w: Math.max(1, Math.round(w * k)), h: Math.max(1, Math.round(h * k)) };
}

/** The picture of a paste. Words win: a copy from a text program can bring a picture of its words along. */
export const pictureIn = <F extends { type: string }>(files: Iterable<F>, types: readonly string[]) => (types.includes("text/plain") ? undefined : [...files].find((f) => f.type.startsWith("image/")));

/** How he sounds in a talk (voice/mod.rs). His own voice is a download, and until it is here the one of Windows speaks. */
export const VOICES = [{ id: "man", name: "A man" }, { id: "woman", name: "A woman" }, { id: "windows", name: "The voice of Windows" }, { id: "none", name: "Only words" }] as const;
export type Voice = (typeof VOICES)[number]["id"];
export const voiceOf = (v: unknown): Voice => VOICES.find((x) => x.id === v)?.id ?? "man";

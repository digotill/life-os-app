// The words of a brain dump, without Svelte or Tauri, so `npm test` runs it.

/** Spoken words go after all that stands there: with one space, or on a new line after a long pause. */
export function withSaid(body: string, said: string, fresh: boolean): string {
  if (!said) return body;
  if (fresh || !body.trim() || /[.!?\n]\s*$/.test(body)) said = said.replace(/^\p{Ll}(?!\p{Lu})/u, (c) => c.toUpperCase()); // a sentence begins, "iPhone" stays
  if (!body.trim()) return said;
  return body + (/\n$/.test(body) ? "" : fresh ? "\n" : /\s$/.test(body) ? "" : " ") + said;
}

export const countWords = (body: string) => body.match(/\S+/g)?.length ?? 0;
/** The line that stands for a whole dump in the list. */
export const firstWords = (body: string) => body.split("\n").find((l) => l.trim())?.trim() ?? "";

/** 75 is "1:15", and after an hour "1:02:05". */
export function clockOf(secs: number): string {
  const s = Math.max(0, Math.floor(secs)), two = (n: number) => String(n).padStart(2, "0");
  return s < 3600 ? `${Math.floor(s / 60)}:${two(s % 60)}` : `${Math.floor(s / 3600)}:${two(Math.floor(s / 60) % 60)}:${two(s % 60)}`;
}

/** When a talk began, from its name ("1800000000-812-0"), in ms. */
export const beganAt = (name: string) => (parseInt(name, 10) || 0) * 1000;

/** What to say when it stopped by itself. */
export const WHY: Record<string, string> = {
  quiet: "Nobody talked for 15 minutes, so it stopped listening. All you said is here.",
  mic: "The microphone went away. All you said until then is here.",
  disk: "The disk is full, so it stopped listening. All you said until then is here.",
};

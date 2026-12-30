// How much one paste may put into a field (PasteCap.svelte). Typing is never held back, only a paste or a drop.
/** Words a long text takes before the user is asked, and what one press adds. */
export const WORDS = 5000, STEP = 500;
/** Letters of a field of one line that has no limit of its own. */
export const LINE = 1000;
/** Chinese and the like have no spaces, and one "word" can be a million letters: so many letters count as one word at least. */
const LETTERS = 8;

/** Words in a text. It stops counting at `most`, as a giant one is not worth reading to its end. */
export function words(text: string, most = Infinity): number {
  let n = 0;
  const by = Math.ceil(text.length / LETTERS);
  if (by >= most) return by;
  for (const _ of text.matchAll(/\S+/g)) if (++n >= most) break;
  return Math.max(n, by);
}

/** The first `most` words, with what stands between them, never cut inside a letter. */
export function first(text: string, most: number): string {
  let end = 0, n = 0;
  for (const m of text.matchAll(/\S+/g)) { if (n++ >= most) break; end = m.index + m[0].length; }
  end = Math.min(end, most * LETTERS);
  if (/[\uD800-\uDBFF]/.test(text[end - 1] ?? "")) end--;
  return text.slice(0, end);
}

/** What a field with room for so many letters keeps of a paste, and whether that is all of it. `one`: it has one line. */
export function fits(text: string, room: number, one = true): { part: string; all: boolean } {
  const head = text.slice(0, room * 4 + 1000), line = one ? head.replace(/[\r\n]+/g, " ").trim() : head;
  if (line.length <= room && text.length < room * 4 + 1000) return { part: line, all: true };
  let part = line.slice(0, Math.max(0, room));
  if (/[\uD800-\uDBFF]$/.test(part)) part = part.slice(0, -1);
  return { part, all: false };
}

// The microphone of Jarvis, without Svelte or Tauri, so `npm test` runs it.

/** So many small bars show the loudness, the newest on the right. */
export const BARS = 5;
export const QUIET: number[] = Array(BARS).fill(0);
export const louder = (bars: number[], level: number) => [...bars.slice(1), Math.min(1, Math.max(0, level || 0))];

/** The longest talk in seconds. The microphone itself stops there too (`LONGEST` in ear.rs). */
export const LONGEST = 300;

/** The spoken words go after what the box has, with one space between them. */
export const added = (draft: string, said: string) => (said ? draft + (/\S$/.test(draft) ? " " : "") + said : draft);

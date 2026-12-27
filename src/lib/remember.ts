// A page's last state, so a second visit shows full at once while the files are read again behind it. In memory only.
import { onDestroy } from "svelte";

const box = new Map<string, unknown>();

/** Call while the component starts. Returns what `state` gave when this page was last left, or an empty object on a first visit. */
export function remember<T extends object>(key: string, state: () => T): Partial<T> {
  onDestroy(() => box.set(key, state()));
  return (box.get(key) as Partial<T>) ?? {};
}

const flat = (v: unknown) => JSON.stringify(v instanceof Set ? [...v] : v);
/** The list a page has, when the one just read again says the same: then nothing on the page is drawn again, in the middle of
    its change most of all. Keep the list in `$state.raw`: to compare a deep one takes longer than to draw it. */
export const sameOr = <T>(old: T, next: T): T => (old !== undefined && flat(old) === flat(next) ? old : next);

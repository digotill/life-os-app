// "Take off": a title he gave up leaves "Continue watching" or "Continue reading", and the top of the page. Its places stay. The settings
// keep the place it was taken off at, so it comes back by itself once he is at another one, or opens it again.
import { lastPlace, offAt } from "./lib-logic";
import { prefs, setPref } from "$lib/prefs.svelte";
import { offerBack } from "$lib/undo.svelte";
import { prog } from "./progress.svelte";

type Items = { rel: string }[];
/** Says of the files of a title whether it was taken off. `began`: see lib-logic. */
export const offNow = (began: number) => offAt(prog.map, began, prefs.mediaOff);

const put = (at: string, on: boolean) => setPref("mediaOff", [...prefs.mediaOff.filter((p) => p !== at), ...(on ? [at] : [])].slice(-300));
/** Gives what went wrong, "" for nothing. */
export async function takeOff(name: string, items: Items, began: number) {
  const at = lastPlace(items, prog.map, began);
  if (!at) return "";
  try { await put(at, true); offerBack("Taken off", name, () => put(at, false)); return ""; } catch (e) { return `It was not taken off. ${e}`; }
}
/** He opens it again, maybe at the same place. */
export const backOn = (items: Items, began: number) => { const at = lastPlace(items, prog.map, began); if (prefs.mediaOff.includes(at)) put(at, false).catch(() => {}); };

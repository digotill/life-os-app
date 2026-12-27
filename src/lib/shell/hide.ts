// A right click on a name of the menu or on a tab hides it, a right click beside the names brings one back (TwoPages.svelte).
import { page } from "$app/state";
import { goto } from "$app/navigation";
import type { Act } from "$lib/media/PicMenu.svelte";
import { AREAS } from "$lib/nav";
import { offNow } from "$lib/media/review.svelte";
import { prefs, setPref } from "$lib/prefs.svelte";
import { hiddenAfter, hiddenNames, isOff, visibleAreas } from "$lib/prefs-logic";
import { offerBack, undo } from "$lib/undo.svelte";
import { split } from "./split.svelte";

const save = (hidden: string[]) => setPref("hidden", hidden).catch((e) => { undo.problem = `Not saved. ${e}`; });

/** `what`: the id of a name, or the address of a tab. Overview (its tab Updates can go), the views of the Calendar and Settings always stay. */
export function hideAct(what: string, label: string): Act | undefined {
  const a = AREAS.find((a) => a.id === what || a.subs.some((s) => s.href === what));
  if (!a || what === "overview" || what === "/" || (what !== a.id && (a.one || a.subs.find((s) => s.href === what)?.some))) return;
  return { label: `Hide ${label}`, run: async () => {
    const was = prefs.hidden;
    offerBack("Hidden", label, () => setPref("hidden", was));
    await save(hiddenAfter(AREAS, was, what, true));
    const off = (path: string) => isOff(AREAS, offNow(), path);
    if (split.on && split.at && off(split.at.url.pathname)) await split.close(split.right ? "right" : "left");
    if (off(page.url.pathname)) await goto(visibleAreas([a], offNow())[0]?.subs[0].href ?? "/"); // the page that was hidden is open
  } };
}
/** One line for each hidden name or tab. */
export const hiddenActs = (): Act[] => hiddenNames(AREAS, prefs.hidden).map(({ what, label }) => ({ label: `Show ${label}`, run: () => save(hiddenAfter(AREAS, prefs.hidden, what, false)) }));

// A right click on a name of the menu or on a tab hides it, a right click beside the names brings one back (TwoPages.svelte).
import { page } from "$app/state";
import { goto } from "$app/navigation";
import type { Act } from "$lib/media/PicMenu.svelte";
import { AREAS } from "$lib/nav";
import { prefs, setPref } from "$lib/prefs.svelte";
import { hiddenAfter, hiddenNames, isOff, visibleAreas } from "$lib/prefs-logic";
import { offerBack, undo } from "$lib/undo.svelte";
import { split } from "./split.svelte";

/** What does not stand in the menu: hidden pages, and the ones put away because nobody opened them. A page that is put away works on. */
export const offMenu = () => [...prefs.hidden, ...prefs.away];

const save = (hidden: string[]) => setPref("hidden", hidden).then(() => true, (e) => { undo.problem = `Not saved. ${e}`; return false; });

/** `what`: the id of a name, or the address of a tab. Overview (its tab Updates can go), the views of the Calendar and Settings always stay. */
export function hideAct(what: string, label: string): Act | undefined {
  const a = AREAS.find((a) => a.id === what || a.subs.some((s) => s.href === what));
  if (!a || what === "overview" || what === "/" || (what !== a.id && a.one)) return;
  return { label: `Hide ${label}`, run: async () => {
    const was = prefs.hidden;
    offerBack("Hidden", label, () => setPref("hidden", was));
    if (!(await save(hiddenAfter(AREAS, was, what, true)))) return void (undo.key = ""); // the bar says why, not "Hidden"
    const off = (path: string) => isOff(AREAS, prefs.hidden, path);
    if (split.on && split.at && off(split.at.url.pathname)) await split.close(split.right ? "right" : "left");
    if (off(page.url.pathname)) await goto(visibleAreas([a], offMenu())[0]?.subs[0].href ?? "/"); // the page that was hidden is open
  } };
}
/** Every name and tab that can be hidden, and whether it is: for "hide Music" in the one field. */
export const menuNames = () => {
  const off = hiddenNames(AREAS, prefs.hidden).map((n) => ({ ...n, off: true }));
  const all = AREAS.flatMap((a) => [{ what: a.id, label: a.label }, ...(a.subs.length > 1 ? a.subs.map((s) => ({ what: s.href, label: s.label })) : [])]);
  return [...off, ...all.filter((n) => !off.some((o) => o.what === n.what) && hideAct(n.what, n.label)).map((n) => ({ ...n, off: false }))];
};
export const hideOrShow = (n: { what: string; label: string; off: boolean }) =>
  n.off ? hideAct(n.what, n.label)?.run() : save(hiddenAfter(AREAS, prefs.hidden, n.what, false));
/** One line for each hidden name or tab. */
export const hiddenActs = (): Act[] => hiddenNames(AREAS, offMenu()).map(({ what, label }) => ({ label: `Show ${label}`, run: async () => {
  const away = hiddenAfter(AREAS, prefs.away, what, false), hidden = hiddenAfter(AREAS, prefs.hidden, what, false);
  if (away.length !== prefs.away.length) await setPref("away", away).catch((e) => (undo.problem = `Not saved. ${e}`));
  if (hidden.length !== prefs.hidden.length) await save(hidden);
} }));

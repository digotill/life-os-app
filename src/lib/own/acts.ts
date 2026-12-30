// What can be done with a section from the menu and from its own page.
import { invoke } from "@tauri-apps/api/core";
import { page } from "$app/state";
import { goto } from "$app/navigation";
import type { Act } from "$lib/media/PicMenu.svelte";
import { areaOf, AREAS, HOMES, ownHref } from "$lib/nav";
import { saving } from "$lib/run";
import { offerBack, undo } from "$lib/undo.svelte";
import { loadOwn, own } from "./own.svelte";

export const makeOne = (under = "", name = "") => (own.making = { name, under });

/** Away from the menu with all that is on it. Undo, or PC > Bin, brings it back, Undo with its page when that was open. */
async function away(id: string, name: string) {
  try {
    const at = areaOf(ownHref(id)), kept = await saving(invoke<string>("section_away", { id }));
    const here = page.url.pathname === ownHref(id), next = at?.subs.find((s) => s.href !== ownHref(id))?.href ?? "/";
    offerBack("Removed", name, async () => {
      const file = await saving(invoke<string>("shelf_restore", { file: kept }));
      await loadOwn();
      const to = file.replace(/^.*[\\/]|\.md$/g, "");
      if (here && own.all?.some((s) => s.id === to)) await goto(ownHref(to)); // it was open, so it opens again
    });
    if (here) await goto(next);
    await loadOwn();
  } catch (e) { undo.problem = `Not removed. ${e}`; }
}
export function ownActs(id: string): Act[] {
  const s = own.all?.find((s) => s.id === id);
  return s ? [{ label: "Change name, place or icon", run: () => (own.making = { id, name: s.name, under: s.under }) }, { label: `Remove ${s.name}`, run: () => away(id, s.name) }] : [];
}
/** For a right click on a name of the menu or a tab, by its id or its address. */
export function menuActs(what: string): Act[] {
  const a = AREAS.find((a) => a.id === what || a.subs.some((s) => s.href === what));
  if (!a) return [];
  const mine = what.startsWith("/own/") ? what : what === a.id && a.id.startsWith("own-") && a.subs.length === 1 ? a.subs[0].href : "";
  const adds = what === a.id && (HOMES.includes(a.label) || a.id.startsWith("own-")) ? [{ label: `New section in ${a.label}`, run: () => makeOne(a.label) }] : [];
  return [...adds, ...(mine ? ownActs(decodeURIComponent(mine.slice(5))) : [])];
}

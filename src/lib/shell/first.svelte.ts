// A press on the tab that is already open. Nothing open: nothing happens, no move and no rebuild. A form, a card, a filter or a search
// open: it closes as it closes by hand, and the page stands as it was first. Typed words no button has saved keep the page as it is.
// What anybody can see to be open closes by itself: a button with aria-expanded, a <details>, a search with words in it. A page
// names the rest with `closes`. What is kept on purpose, like "The whole day", has `data-stays`.
import { tick } from "svelte";
import { page as at } from "$app/state";
import { goto } from "$app/navigation";
import { saveAll } from "$lib/mind/autosave";
import { undo } from "$lib/undo.svelte";
import { here, shows as onTop } from "./keep.svelte";
import { stay, unsaved } from "./typed";

type Part = { on: () => boolean; open: () => unknown; close: () => unknown };
const parts = new Set<Part>();

/** In a component: something on it that can be open, and how it closes. */
export function closes(open: () => unknown, close: () => unknown) {
  const page = here();
  $effect(() => {
    const p = { on: () => onTop(page) && !page?.quiet, open, close };
    parts.add(p);
    return () => void parts.delete(p);
  });
}

const shows = (e: HTMLElement) => e.offsetParent !== null && !e.matches("[data-stays]");
const all = <T extends HTMLElement>(q: string) => [...document.querySelectorAll<T>(`.main ${q}`)].filter(shows);
const wide = () => all<HTMLElement>('[aria-expanded="true"]:not(input)');
const lids = () => all<HTMLDetailsElement>("details[open]").filter((d) => !d.parentElement?.closest("details[open]:not([data-stays])"));
const looks = () => all<HTMLInputElement>('input[type="search"]').filter((f) => f.value);

let busy = false;
/** Folds in what is open. True when there was something. */
export async function toFirst(): Promise<boolean> {
  if (busy) return false;
  const named = () => [...parts].filter((p) => p.on() && p.open());
  if (!(at.url.search || named().length || wide().length || lids().length || looks().length || unsaved())) return false;
  busy = true;
  try {
    // A save that failed keeps the page as it is, with its text and the reason.
    if (!(await saveAll())) { undo.problem ||= "Not saved yet"; return true; }
    await tick(); // an open row that was just saved has closed
    if (stay()) return true;
    for (const p of named()) await p.close();
    for (const f of looks()) { f.value = ""; f.dispatchEvent(new Event("input", { bubbles: true })); }
    await tick();
    for (const b of wide()) if (b.isConnected && b.getAttribute("aria-expanded") === "true") { b.click(); await tick(); }
    for (const d of lids()) d.querySelector("summary")?.click();
    if (at.url.search) await goto(at.url.pathname, { replaceState: true });
    document.querySelector(".main")?.scrollTo({ top: 0, behavior: "smooth" });
  } finally { busy = false; }
  return true;
}

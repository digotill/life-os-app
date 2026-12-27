// What a left click on a title does, wherever its cover is: the file of his own when there is one, else the trailer or a web page.
import { invoke } from "@tauri-apps/api/core";
import { goto } from "$app/navigation";
import { onPhone } from "$lib/phone";
import { slug } from "./cover-logic";
import { planAs, searchLink, steamId, videoId } from "./foryou-logic";
import { kindOf } from "./where-logic";
import { titlePage } from "./where.svelte";
import { undo } from "$lib/undo.svelte";
import { onDestroy } from "svelte";
import { leaves } from "$lib/shell/keep.svelte";

/** A title that another page of Media wants to see: the page it lives on opens it (`takes`). `from`: where Back leads. */
export const asked = $state<{ at: { href: string; name: string; from: string } | null }>({ at: null });
/** Opens the page of a title of his own from anywhere in Media. */
export function openPage(href: string, name: string, from = "") { asked.at = { href, name, from }; return goto(href); }
/** Called while the page is made. `open` gives false while its list is not here yet: it is asked again when that changes. */
export function takes(href: string, open: (name: string, from: string) => boolean) {
  $effect(() => { const a = asked.at; if (a?.href === href && open(a.name, a.from)) asked.at = null; });
}

type Own = ReturnType<typeof planAs>["file"];

/** The titles in each plan, as the plan itself last read them: a shelf that says "Planned" asks here. */
export const planned = $state<Partial<Record<Own, string[]>>>({});
export const inPlan = (title: string, kind: string) => !!planned[planAs(kind).file]?.includes(slug(title));

const owned: Partial<Record<Own, (title: string) => boolean>> = {};
/** Called by the part of the page that lists his own files or installed games, while it is made. `open` gives true when it opened one. */
export function owns(file: Own, open: (title: string) => boolean) {
  const put = () => { owned[file] = open; }, off = () => { if (owned[file] === open) delete owned[file]; };
  put();
  leaves(() => { off(); return put; });
  onDestroy(off);
}

/** The trailer on screen. `id` is "" while it is looked for, and `none` says that there is none. */
export const trailer = $state<{ open: { title: string; kind?: string; id: string; link: string; none?: boolean } | null }>({ open: null });

/** Where to watch or read a title: its page with the button "Watch on" or "Read on". */
export const whereTo = (title: string, kind: string) => { titlePage.open = { title, kind, link: searchLink(title, kind) }; };

/** A game in the Steam app, at its page in the shop. Its web page opens when Steam is not on this PC, and a line says so. */
export async function openSteam(title: string, link = "") {
  const id = steamId(link) || (await invoke<string | null>("cover_steam", { title }).catch(() => null)) || "";
  if (!onPhone()) {
    if (id && (await invoke<boolean>("games_store", { id }))) return;
    undo.problem = id ? "Steam is not on this PC. The web page opened." : `No page found in Steam for “${title}”. A search opened on the web.`;
  }
  await invoke("open_link", { url: id ? `https://store.steampowered.com/app/${id}/` : searchLink(title, "game") });
}

export async function openTitle(title: string, kind: string, link = "") {
  const { file } = planAs(kind);
  if (owned[file]?.(title)) return;
  if (file === "games") return openSteam(title, link);
  const web = link || searchLink(title, kind);
  if (kindOf(kind) && (file === "reading" || onPhone())) { titlePage.open = { title, kind, link: web }; return; } // where to read it, or watch it
  if (file !== "watch" || onPhone()) return invoke("open_link", { url: web }); // a phone has its own YouTube app
  const mine = { title, kind, id: videoId(link), link: web };
  trailer.open = mine;
  if (mine.id) return;
  const id = await invoke<string | null>("trailer_find", { title, kind }).catch(() => null);
  if (trailer.open?.title !== title) return; // closed, or another title by now
  if (id) trailer.open = { ...mine, id };
  else if (kindOf(kind)) trailer.open = { ...mine, none: true }; // the button that opens it stays
  else { trailer.open = null; await invoke("open_link", { url: web }); }
}

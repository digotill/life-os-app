// What a press on a title does, wherever its cover is: its page on Watch or Read, and for a game its own page or the shop.
import { invoke } from "@tauri-apps/api/core";
import { onPhone } from "$lib/phone";
import { planAs, planKey, searchLink, steamId, videoId } from "./foryou-logic";
import { kindOf } from "./where-logic";
import { undo } from "$lib/undo.svelte";
import { onDestroy } from "svelte";
import { leaves } from "$lib/shell/keep.svelte";
import type { Game } from "$lib/discover/api";
import { seeGame } from "$lib/discover/see.svelte";

type Own = ReturnType<typeof planAs>["file"];

/** The titles in each plan, as the plan itself last read them: a shelf that says "Planned" asks here. */
export const planned = $state<Partial<Record<Own, string[]>>>({});
export const inPlan = (title: string, kind: string) => !!planned[planAs(kind).file]?.includes(planKey(title, kind));

/** What is known of a title that is pressed. `grow` is the name of its cover, which flies into the page. */
export type Pressed = { title: string; kind: string; link: string; grow: string; /** the picture that is on screen already */ art?: string };
const owned: Partial<Record<Own, (p: Pressed) => boolean>> = {};
/** Called by the page that shows titles, while it is made. `open` gives true when it opened one. */
export function owns(file: Own, open: (p: Pressed) => boolean) {
  const put = () => { owned[file] = open; }, off = () => { if (owned[file] === open) delete owned[file]; };
  put();
  leaves(() => { off(); return put; });
  onDestroy(off);
}

/** The trailer on screen. `id` is "" while it is looked for, and `none` says that there is none. */
export const trailer = $state<{ open: { title: string; kind?: string; id: string; link: string; none?: boolean; /** its film at an address of its own, as Steam has them */ film?: string } | null }>({ open: null });

/** A game in the Steam app, at its page in the shop. Its web page opens when Steam is not on this PC, and a line says so. */
export async function openSteam(title: string, link = "") {
  const id = steamId(link) || (await invoke<string | null>("cover_steam", { title }).catch(() => null)) || "";
  if (!onPhone()) {
    if (id && (await invoke<boolean>("games_store", { id }))) return;
    undo.problem = id ? "Steam is not on this PC. The web page opened." : `No page found in Steam for “${title}”. A search opened on the web.`;
  }
  await invoke("open_link", { url: id ? `https://store.steampowered.com/app/${id}/` : searchLink(title, "game") });
}

export async function openTitle(title: string, kind: string, link = "", grow = "", art = "", /** as Discover knows it */ game?: Game) {
  const { file } = planAs(kind);
  if (owned[file]?.({ title, kind, link, grow, art })) return;
  if (game) return seeGame(game);
  if (file === "games") return openSteam(title, link);
  await invoke("open_link", { url: link || searchLink(title, kind) });
}

/** The trailer, in the app. A phone has its own YouTube app. */
export async function playTrailer(title: string, kind: string, link = "") {
  const web = videoId(link) ? link : searchLink(title, kind);
  if (onPhone()) return invoke("open_link", { url: web });
  const mine = { title, kind, id: videoId(link), link: web };
  trailer.open = mine;
  if (mine.id) return;
  const id = await invoke<string | null>("trailer_find", { title, kind }).catch(() => null);
  if (trailer.open?.title !== title) return; // closed, or another title by now
  if (id) trailer.open = { ...mine, id };
  else if (kindOf(kind)) trailer.open = { ...mine, none: true }; // the button that opens it stays
  else { trailer.open = null; await invoke("open_link", { url: web }); }
}

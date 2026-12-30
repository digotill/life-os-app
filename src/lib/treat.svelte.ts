// A treat behind a to-do: something the user wants anyway, an episode or a game. Ticking the to-do offers it, and one press opens it.
import { goto } from "$app/navigation";
import { invoke } from "@tauri-apps/api/core";
import { openLink } from "$lib/home/home";
import { ask } from "$lib/ahead";
import type { Library } from "$lib/media/library";
import { openSteam } from "$lib/media/open.svelte";
import { onPhone } from "$lib/phone";
import { undo } from "$lib/undo.svelte";
import { findWish, type Wish } from "$lib/treat-logic";

/** The one that waits for its press, after a tick. */
export const treat = $state({ now: "", n: 0, /** nothing in the app has this name, such as "a walk" */ none: false });

/** A to-do was ticked, or its tick was taken back. */
export function ready(it: { treat?: string | null } | undefined, done: boolean) {
  if (!it?.treat) return;
  if (done) { Object.assign(treat, { now: it.treat, none: false }); treat.n++; } else if (treat.now === it.treat) treat.now = "";
}

type Game = { name: string; source: string; id: string };
/** What is there to open: the games on this PC, the films, series and comics the user has, then what is planned. */
async function all(): Promise<Wish[]> {
  const none = () => [], plan = (file: string) => ask<{ title: string }[]>("media_list", { file }).catch(none);
  const [games, lib, watch, read, play] = await Promise.all([
    invoke<Game[]>("games_installed").catch(none), invoke<Library>("library_scan", { part: "" }).catch(() => null), plan("watch"), plan("reading"), plan("games"),
  ]);
  const named = (is: Wish["is"], l: { name: string }[]) => l.map(({ name }) => ({ is, name }));
  return [
    ...games.map(({ name, source, id }) => ({ is: "game" as const, name, source, id })),
    ...(lib ? [...named("watch", [...lib.series, ...lib.anime, ...lib.movies]), ...named("read", [...lib.manga, ...lib.comics])] : []),
    ...watch.map((e) => ({ is: "watch" as const, name: e.title })), ...read.map((e) => ({ is: "read" as const, name: e.title })), ...play.map((e) => ({ is: "shop" as const, name: e.title })),
  ];
}
export const wishes = async () => [...new Set((await all()).map((w) => w.name))];

export async function openTreat(words: string) {
  if (treat.now === words) treat.now = "";
  try {
    if (/^https?:\/\//i.test(words)) return await openLink(words);
    const w = findWish(await all(), words);
    if (!w) { Object.assign(treat, { now: words, none: true }); treat.n++; return; }
    if (w.is === "shop" || (w.is === "game" && onPhone())) await openSteam(w.name); // a phone cannot start a game
    else if (w.is === "game") await invoke("games_launch", { source: w.source, id: w.id });
    else await goto(`/media/${w.is}?title=${encodeURIComponent(w.name)}`);
  } catch (e) { undo.problem = String(e); }
}

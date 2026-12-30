// The way into Discover from other pages: its games by name, out of the saved lists (no shop is asked), and the page of one of them.
import { invoke } from "@tauri-apps/api/core";
import { goto } from "$app/navigation";
import { slug } from "$lib/media/cover-logic";
import { pageOn } from "$lib/overview/overview";
import type { Game } from "./api";

/** The game that Discover opens when it shows. Its Back leads to where he came from. */
export const wanted = $state<{ g?: Game }>({});
export const seeGame = (g: Game) => { wanted.g = g; return goto("/games/discover"); };

export const likeName = (q: string): Promise<Game[]> => (q.trim().length < 2 || !pageOn("/games/discover") ? Promise.resolve([]) : invoke<Game[]>("discover_find", { q }).catch(() => []));
export const named = (title: string) => likeName(title).then((l) => l.find((g) => slug(g.name) === slug(title)));

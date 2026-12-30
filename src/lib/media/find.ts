// The finder that knows what is in a photo (src-tauri/src/things). Where it does not run, or has not begun, there are simply no things.
import { invoke } from "@tauri-apps/api/core";
import { onPhone } from "$lib/phone";
import type { Seen } from "./find-logic";

export type Thing = { name: string; /** a good photo of it */ key: string; n: number };
/** A paired phone never asks: the finder is on the laptop. Anything that goes wrong is no things too. */
const ask = async <T>(cmd: string, args?: Record<string, unknown>): Promise<T[]> => (onPhone() ? [] : invoke<T[]>(cmd, args).catch(() => []));
/** The keys of the photos that show it, the best first. After the first `sure` ones come those that are only like it. */
export const thingsFind = async (words: string): Promise<Seen> => (onPhone() ? undefined : await invoke<Seen>("things_find", { words }).catch(() => undefined)) ?? { keys: [], sure: 0 };
/** Up to eight things that are often in the photos. */
export const thingsTop = () => ask<Thing>("things_top");
/** Every group that the finder made, the largest first. */
export const thingsGroups = () => ask<Thing>("things_groups");
/** Up to four things in one photo. */
export const thingsOf = (key: string) => ask<string>("things_of", { key });

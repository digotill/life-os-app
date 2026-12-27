// The finder that knows what is in a photo (src-tauri/src/things). Where it does not run, or has not begun, there are simply no things.
import { invoke } from "@tauri-apps/api/core";
import { onPhone } from "$lib/phone";

export type Thing = { name: string; /** a good photo of it */ key: string; n: number };
/** A paired phone never asks: the finder is on the laptop. Anything that goes wrong is no things too. */
const ask = async <T>(cmd: string, args?: Record<string, unknown>): Promise<T[]> => (onPhone() ? [] : invoke<T[]>(cmd, args).catch(() => []));
/** The keys of the photos that show it, the best first. */
export const thingsFind = (words: string) => ask<string>("things_find", { words });
/** Up to eight things that are often in the photos. */
export const thingsTop = () => ask<Thing>("things_top");
/** Up to four things in one photo. */
export const thingsOf = (key: string) => ask<string>("things_of", { key });

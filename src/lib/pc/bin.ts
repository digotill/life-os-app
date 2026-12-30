// The way to the bin (src-tauri/src/pc/bin.rs), for its page only. A picture has an address by its key: `bin://` gives one only for a
// thing that is in the list right now, and for a private one only while the PIN is open.
import { convertFileSrc, invoke } from "@tauri-apps/api/core";
import { ask } from "$lib/ahead";
import { look } from "$lib/media/review.svelte";
import type { Back, Binned, Peek, Thing, Windows } from "./bin-logic";

export const ofApp = () => invoke<Binned[]>("bin_list");
export const ofWindows = (seen: string) => ask<Windows>("bin_windows", { seen });
export const secrets = () => invoke<Thing[]>("bin_private");
export const peek = (key: string) => invoke<Peek>("bin_peek", { key });
/** A photo that waited for a look waits again, and its tab in Photos comes back: `look`. */
export const putBack = (keys: string[]) => invoke<Back[]>("bin_back", { keys }).finally(look);
/** Both bins, for good. `left`: so many stay, because another program holds them. */
export const emptyBins = () => invoke<{ left: number; failed: string[] }>("bin_empty").finally(look);
/** The only way back that a phone has. It gives the path it is at now. */
export const restore = (kept: string) => invoke<string>("bin_restore", { kept }).finally(look);

const at = (what: string, key: string) => convertFileSrc(`${what}/${key}`, "bin");
export const small = (t: Thing) => at("small", t.key);
export const large = (t: Thing) => at("large", t.key);
export const film = (t: Thing) => at("film", t.key);
export const page = (t: Thing, n: number) => at(`page/${n}`, t.key);

/** The small pictures that were here once show at once, and those that Windows cannot make are not asked for again. */
export const shown = new Set<string>(), none = new Set<string>();

// Dates that come near, from near.rs, without those of a page that is switched off in Settings.
import { invoke } from "@tauri-apps/api/core";
import { AREAS } from "$lib/nav";
import { isOff } from "$lib/prefs-logic";
import { prefs } from "$lib/prefs.svelte";
import { nearHref, type Near } from "$lib/near-logic";

export const nearDates = () => invoke<Near[]>("near_dates");
export const shownNear = (all: Near[] | undefined) => (all ?? []).filter((n) => !isOff(AREAS, prefs.hidden, nearHref(n)));

// The one page whose cards are being edited (EditCards.svelte), and what is kept of it (settings.json `cards`).
import { prefs, setPref } from "$lib/prefs.svelte";
import { undo } from "$lib/undo.svelte";
import { wordsOf, type Slot } from "./cards-logic";

export const edits = $state({ page: "" });
export const keepCards = (group: string, cols: Slot[][]) => void setPref("cards", { ...prefs.cards, [group]: wordsOf(cols) }).catch((e) => { undo.problem = `Not saved. ${e}`; });
export const cardOff = (group: string, id: string) => !!prefs.cards[group]?.includes(`-${id}`);

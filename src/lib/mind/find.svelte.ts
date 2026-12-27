// The words in the search field of Notes, Lists and Papers: they stay when the tab changes, and go with the pages.
export const find = $state({ q: "" });

/** "Look everywhere" opens the search of the app with these words (routes/+layout.svelte, shell/Search.svelte). */
export const everywhere = $state({ words: "", asked: 0 });
export function lookEverywhere(words: string) { everywhere.words = words; everywhere.asked++; }

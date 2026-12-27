// The opening: the greeting alone on the page's own colour, then the page round it. Where it is now:
// "alone" the greeting only, "in" the cards, the menu and the window buttons glide in, "" it is over or never ran.
// Everything that waits for it stands still in app.css under html[data-opening]; the greeting itself is Opening.svelte.

export const opening = $state<{ at: "" | "alone" | "in" }>({ at: "" });
const root = () => document.documentElement;

let over: (() => void)[] = [];
/** Resolves when no opening runs: work that can wait stays out of its way. */
export const opened = () => new Promise<void>((r) => (opening.at ? over.push(r) : r()));

export function startOpening() {
  opening.at = "alone";
  root().dataset.opening = "alone";
}
export function cardsIn() {
  if (opening.at !== "alone") return;
  opening.at = "in";
  root().dataset.opening = "in";
}
/** The finished page stands at once, also in the middle of it. */
export function endOpening() {
  if (!opening.at) return;
  opening.at = "";
  root().dataset.nav = ""; // no entrance plays from here on
  delete root().dataset.opening;
  for (const r of over.splice(0)) r();
}

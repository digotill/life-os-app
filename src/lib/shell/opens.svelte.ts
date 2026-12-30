// The opening: the greeting alone on the wallpaper, then the page round it. Where it is now:
// "alone" the greeting only, "in" the page comes to be seen in a circle that grows from it, "" it is over or never ran.
// app.css hides all but the wallpaper under html[data-opening="alone"]; the greeting itself is Opening.svelte.

export const opening = $state<{ at: "" | "alone" | "in" }>({ at: "" });
const root = () => document.documentElement;

let over: (() => void)[] = [];
/** Resolves when no opening runs: work that can wait stays out of its way. */
export const opened = () => new Promise<void>((r) => (opening.at ? over.push(r) : r()));

export function startOpening() {
  opening.at = "alone";
  root().dataset.opening = "alone";
  root().dataset.nav = ""; // no part has an entrance of its own: the circle shows a page that stands
}
export function pageIn() {
  if (opening.at !== "alone") return;
  opening.at = "in";
  root().dataset.opening = "in";
}
/** The finished page stands at once, also in the middle of it. */
export function endOpening() {
  if (!opening.at) return;
  opening.at = "";
  delete root().dataset.opening;
  for (const r of over.splice(0)) r();
  hush();
}
/** A bar that has filled can keep its finished animation, and the web view then draws 60 pictures a second for ever, all of them the same. */
const hush = () => setTimeout(() => {
  for (const a of document.getAnimations()) if ((a as CSSAnimation).animationName === "meter" && a.playState === "finished") a.cancel();
}, 2000);
/** No opening ran: the page came in by itself, and a moment later that is over too. */
export function comeIn(ms = 2500) {
  if (!opening.at) setTimeout(() => { if (!opening.at) root().dataset.nav = ""; hush(); }, ms);
}

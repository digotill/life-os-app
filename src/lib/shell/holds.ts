// What the page holds now, as words on <html>: <html data-holds="hero over">. The frame reads them in place of `.shell:has(.hero) .subs`.
// Such a rule on a part that holds the whole page made each thing that comes or goes anywhere cost 5 to 13 ms on the user's laptop: the browser
// then styles again every part that any rule with `:has()` in the middle names, some 340 of them. So: no `:has()` on body, .shell, .room,
// .stage, main or .page with something behind it. Put a line here and write `html[data-holds~="word"]` (tests/holds.test.mjs looks).

/** In the page anywhere: its word. */
export const HOLDS: Record<string, string> = {
  hero: ".hero", // a large picture at the top (media/Hero.svelte)
  hall: ".hall", // the stage of Lyrics
  bare: ".hall.hides", // and the mouse rests
  duo: ".duo",
  jarvis: ".jarvis",
  talk: ".jarvis:not(.start)",
  over: ":is(.film, .reader, .view.told, .view.lot, .view.twins)[aria-modal]",
  lot: ".view.told.lot[aria-modal]",
  cut: ".clipedit",
  trim: ".view .trim",
  modal: "[aria-modal]", // a window over the page: its dark ground goes on under the menu
};

/** One look for all of them: the page has thousands of parts, and those are few. */
const ANY = ".hero, .hall, .duo, .jarvis, .clipedit, .trim, [aria-modal]";
/** Which words are true of these parts. */
export const wordsOf = (parts: Pick<Element, "matches">[]) => Object.keys(HOLDS).filter((k) => parts.some((e) => e.matches(HOLDS[k]))).join(" ");

/** Call once from the layout. It looks once for each picture, right before it is drawn. */
export function tellHolds() {
  const root = document.documentElement;
  let due = 0;
  const say = () => {
    due = 0;
    const now = wordsOf([...document.body.querySelectorAll(ANY)]);
    if (now !== (root.dataset.holds ?? "")) root.dataset.holds = now;
  };
  const mine = ".hall, .jarvis, .view, .stage, [aria-modal]"; // a class of these alone can change a word without a part that comes or goes
  const eye = new MutationObserver((all) => { if (!due && all.some((m) => m.type === "childList" || (m.target as Element).matches(mine))) due = requestAnimationFrame(say); });
  eye.observe(document.body, { childList: true, subtree: true, attributes: true, attributeFilter: ["class", "aria-modal"] });
  say();
}

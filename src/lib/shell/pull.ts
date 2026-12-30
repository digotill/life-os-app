// Every empty bit at the top of the window moves it: the wallpaper around the tabs, the gaps between them, and the head of a page with its
// title. The strip beside the window's buttons and the menu do that by themselves (data-tauri-drag-region); Life has the longest row of tabs,
// so beside it there was hardly any strip left to take hold of.

/** So far down the empty page itself counts as the top. A page's head counts wherever it ends. */
const TOP = 130;
const PRESSED = "a, button, input, select, textarea, label, summary, [contenteditable]:not([contenteditable='false']), [tabindex]:not([tabindex='-1']), [role=button], [role=link], [role=menuitem], [role=tab], [role=checkbox], [role=radio], [role=switch], [role=option], [role=slider], [role=separator]";
/** What only holds others. The rows and cards of a page have a drag of their own. */
const HOLDS = ".chrome, .room, .stage, .main, .page, .page > div, .page > section, .page > div > header";
const HEAD = ".page-head, .page .hello, .page .line.stays";

/** Nothing is drawn there and nothing waits for a press: what is seen is the wallpaper. */
function empty(e: Element) {
  const s = getComputedStyle(e);
  return s.cursor === "auto" && s.backgroundImage === "none" && /^(transparent|rgba\(.*, 0\))$/.test(s.backgroundColor);
}

/** Whether a press here takes the window along. `y`: how far down the window. */
export function pullsWindow(e: Element | null, y: number): boolean {
  if (!e || e.closest(PRESSED)) return false;
  const own = e.closest("[data-tauri-drag-region]");
  if (own) return own.getAttribute("data-tauri-drag-region") === "deep";
  if (e.closest(".subs")) return true;
  if (y < TOP && e.matches(".hall, .hall > canvas")) return true; // the stage of Lyrics is a background too
  if (e.matches("img, video, canvas") || !empty(e)) return false;
  return !!e.closest(HEAD) || (y < TOP && e.matches(HOLDS));
}

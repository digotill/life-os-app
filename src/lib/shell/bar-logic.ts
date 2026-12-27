// The phone's bottom bar: its five names of the menu, and when the bar hides while a page scrolls.
export const BAR = ["overview", "calendar", "plan", "wellbeing", "photos"];

/** A page scrolled from `was` to `to` pixels: the bar hides going down and shows going up or near the top.
    `undefined` for a move too small to tell. */
export function barAway(was: number, to: number): boolean | undefined {
  if (to < 40) return false;
  if (Math.abs(to - was) < 8) return undefined;
  return to > was;
}

/** The window's height changed: the phone's keyboard came (true) or went (false). `undefined` for less, like an address bar. */
export const keyboardCame = (was: number, now: number): boolean | undefined => (Math.abs(now - was) < 120 ? undefined : now < was);

// The day it is now, for a page that stays open past midnight.
import { iso } from "$lib/today";

/** Call it while the page is made. `it.now` is today as YYYY-MM-DD; `turned` runs when the date changes. */
export function dayNow(turned?: () => unknown) {
  let now = $state(iso(new Date()));
  $effect(() => {
    const look = () => {
      const d = iso(new Date());
      if (d === now) return;
      now = d;
      turned?.();
    };
    // A minute is close enough, and it also holds after sleep and over the change to summer time.
    const t = setInterval(look, 60_000);
    window.addEventListener("focus", look);
    document.addEventListener("visibilitychange", look);
    return () => { clearInterval(t); window.removeEventListener("focus", look); document.removeEventListener("visibilitychange", look); };
  });
  return { get now() { return now; } };
}

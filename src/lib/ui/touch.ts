// What fingers and the phone's keyboard need on Android.

/** A swipe that starts this close to the left or right edge is Android's Back: ours leave it alone. */
export const atEdge = (x: number, width = window.innerWidth) => x < 24 || x > width - 24;

/** A short buzz as a hold starts something. Where there is no motor, nothing happens. */
export const buzz = () => void navigator.vibrate?.(12);

let wide = 0, kept = -Infinity;
if (typeof window !== "undefined") {
  wide = innerWidth;
  addEventListener("resize", () => { kept = innerWidth === wide ? performance.now() : -Infinity; wide = innerWidth; });
}
/** True while the phone's keyboard comes or goes: only the height changed, and the page then scrolls to its field.
    A list that closes on a resize or a scroll stays open for that one, and is placed again. */
export const keyboardMoves = () => performance.now() - kept < 1000;

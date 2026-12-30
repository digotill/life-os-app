// One by one in Review: the photo is thrown off the screen like a card, to the left into the bin or to the right to stay. A copy of its
// small picture flies, so the next photo stands there from the same frame and nothing waits for the throw.
import { prefs } from "$lib/prefs.svelte";
import { rateOf } from "$lib/prefs-logic";

export function tossed(el: HTMLElement | null | undefined, way: -1 | 1) {
  const view = el?.closest<HTMLElement>(".view"), pic = el?.querySelector<HTMLImageElement>("img.small") ?? el?.querySelector<HTMLImageElement>("img");
  if (!view || !el || !pic?.naturalWidth) return;
  for (const old of view.querySelectorAll(":scope > .tossed")) old.remove(); // a quick hand: one card in the air is enough
  const b = el.getBoundingClientRect(), v = view.getBoundingClientRect(), card = pic.cloneNode() as HTMLImageElement;
  card.className = "tossed";
  card.alt = "";
  card.style.cssText = `position:absolute;z-index:1;left:${b.left - v.left}px;top:${b.top - v.top}px;width:${b.width}px;height:${b.height}px;max-width:none;max-height:none;object-fit:cover;border-radius:18px;pointer-events:none`;
  view.append(card);
  card.animate([{ transform: "none", opacity: 1 }, { transform: `translateX(${(way * (v.width + b.width)) / 2}px) rotate(${way * 14}deg)`, opacity: 0.4 }], { duration: 360 / rateOf(prefs.speed), easing: "cubic-bezier(0.4, 0, 0.7, 0.6)" }).finished.catch(() => {}).then(() => card.remove());
}

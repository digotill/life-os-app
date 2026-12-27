// What flies on the Focus page: the small clock of the bar, out of the big one and back into it, and the minutes from the clock
// down to today. One number says how far a thing is, 0 at the clock and 1 at its goal, so a turn halfway goes on from where it
// is and with the speed it has (media/unfold.ts). When it is there it is gone, and nothing is drawn any more.
import { flushSync } from "svelte";
import { boxOf } from "$lib/shell/half-place";
import { now, part, run, spring, type Way } from "$lib/media/unfold";

type Look = (x: number) => Keyframe;
type Trip = { el: HTMLElement; look: Look; way?: Way; there?: Promise<void> };

/** The way from the middle of `a` to the middle of `b`, `up` px over the straight line. */
function path(el: HTMLElement, a: DOMRect, b: DOMRect, up: number) {
  const own = el.getBoundingClientRect(), mid = (r: DOMRect) => [r.left + (r.width - own.width) / 2 - own.left, r.top + (r.height - own.height) / 2 - own.top];
  const [x0, y0] = mid(a), [x1, y1] = mid(b);
  return (x: number) => `translate(${(x0 + (x1 - x0) * x).toFixed(1)}px, ${(y0 + (y1 - y0) * x - up * 4 * x * (1 - x)).toFixed(1)}px)`;
}

/** Sends it to 1 or back to 0, with what goes along. */
function send(t: Trip, to: 0 | 1, w: number, along: [HTMLElement, Look][], done: () => void) {
  const at = t.way ? now(t.way) : { x: 1 - to, v: 0 };
  t.way?.runs.forEach((a) => a.cancel());
  const s = spring(at.x, at.v, to, w), runs = run([[t.el, t.look], ...along], s);
  t.way = { spring: s, runs };
  t.there = new Promise((ok) => { runs[0].onfinish = () => { runs.forEach((a) => a.cancel()); done(); ok(); }; });
  return s;
}

const seen = (r: DOMRect) => r.width > 0 && r.top < innerHeight && r.bottom > 0;

let bird: Trip | undefined;
/** Runs `change`, which starts or ends the session. The small clock flies between `clock` and the bar; the menu makes room for it (shell/room.ts). */
export function change(clock: HTMLElement, act: () => void) {
  const slot = document.querySelector<HTMLElement>(".clock-at"), pill = () => slot?.querySelector<HTMLElement>(":scope > .pill");
  const measure = (n: HTMLElement) => ({ el: n.cloneNode(true) as HTMLElement, box: n.getBoundingClientRect(), w: n.offsetWidth, h: n.offsetHeight }); // a new one still grows in its place, so its box is small around the right middle
  const was = pill(), old = was && measure(was);
  flushSync(act);
  const is = pill(), from = boxOf(clock);
  if (!slot || !was === !is || (!bird && !seen(from))) return;
  if (!bird) {
    const { el, box, w, h } = old ?? measure(is!);
    el.setAttribute("aria-hidden", "true");
    el.tabIndex = -1;
    el.style.cssText = `position:fixed;left:0;top:0;z-index:60;width:${w}px;height:${h}px;justify-content:center;animation:none;pointer-events:none;background:linear-gradient(var(--hover),var(--hover)),var(--card);box-shadow:var(--shadow)`;
    document.body.append(el);
    const at = path(el, from, box, 30);
    bird = { el, look: (x) => ({ transform: `${at(x)} scale(${0.8 + 0.2 * x})`, opacity: part(x, 0, 0.12) }) };
  }
  const mine = bird;
  send(mine, is ? 1 : 0, is ? 0.0145 : 0.0175, is ? [[slot, (x) => ({ opacity: x < 1 ? 0 : 1 })]] : [], () => { mine.el.remove(); bird = undefined; });
  clock.animate({ scale: ["1", is ? "1.03" : "0.98", "1"] }, { duration: 260, easing: "ease-out" });
}

let chip: Trip | undefined;
/** Drops `el`, the minutes that were done, out of `clock` into `day`, when the small clock is back. `landed` is called once: as it lands, or at once when it does not fly. */
export async function drop(el: HTMLElement, clock: HTMLElement, day: () => Element | null | undefined, landed: () => void) {
  await Promise.resolve(); // `change` sends the small clock right after the page heard of the end
  await bird?.there;
  const a = clock.getBoundingClientRect(), b = day()?.getBoundingClientRect();
  if (!el.isConnected || !b || !seen(a) || !seen(b)) return landed();
  const at = path(el, a, b, 46);
  const mine: Trip = (chip = { el, look: (x) => ({ transform: `${at(x)} scale(${(0.5 + 0.5 * part(x, 0, 0.12) - 0.38 * part(x, 0.4, 0.9)).toFixed(3)})`, opacity: Math.min(part(x, 0, 0.06), 1 - part(x, 0.86, 0.96)) }) });
  const s = send(mine, 1, 0.0095, [], () => { if (chip === mine) chip = undefined; });
  let ms = 0;
  while (s.at(ms).x < 0.84) ms += 16;
  setTimeout(landed, ms);
}
/** The clock starts again: minutes that still fall go back into it. In the log they stay. */
export function lift() {
  const mine = chip;
  if (mine) send(mine, 0, 0.0175, [], () => { if (chip === mine) chip = undefined; });
}

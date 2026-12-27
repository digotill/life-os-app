// How the parts that float come and go, one family: in fast and slowing down, out in two thirds of that time. Pressed again
// halfway, each turns round from where it is.
import { phone } from "$lib/phone";

type Way = { direction?: "in" | "out" | "both" };
const easing = (t: number) => 1 - (1 - t) ** 4;
const moves = (ms: number, css: (t: number) => string) => ({ direction }: Way = {}) => ({ duration: direction === "out" ? ms * 0.65 : ms, easing, css });

/** `transition:pop`: a menu grows out of its button. The panel's transform-origin in CSS says where the button is. */
export const pop = (_: Element) => moves(170, (t) => `opacity: ${Math.min(1, t * 1.4)}; transform: scale(${0.95 + 0.05 * t})`);

/** `transition:card`: a window in the middle. */
export const card = (_: Element) => moves(180, (t) => `opacity: ${t}; transform: scale(${0.97 + 0.03 * t})`);

/** `transition:sheet`: the same window on a phone comes up from the lower edge. */
export const sheet = (node: Element) => (phone.current ? moves(280, (t) => `transform: translateY(${(1 - t) * 100}%)`) : card(node));

/** `transition:lift`: a bar comes up from the lower edge, such as Undo. */
export const lift = (_: Element) => moves(220, (t) => `opacity: ${Math.min(1, t * 1.4)}; transform: translateY(${(1 - t) * 18}px)`);

/** `transition:from={button}`: a panel in the middle of the window comes out of its button, and goes back into it. The button is asked
    for each time, as it can move. Without one it pops where it stands. In CSS its transform-origin is 50% 30px, the line of its field. */
export const from = (node: Element, button: () => Element | undefined) => (way: Way = {}) => {
  const a = button()?.getBoundingClientRect(), b = node.getBoundingClientRect();
  if (!a?.width) return pop(node)(way);
  const x = a.x + a.width / 2 - b.x - b.width / 2, y = a.y + a.height / 2 - b.y - 30, small = Math.min(1, a.width / b.width);
  return moves(280, (t) => `opacity: ${Math.min(1, t * 1.8)}; transform: translate(${x * (1 - t)}px, ${y * (1 - t)}px) scale(${small + (1 - small) * t})`)(way);
};

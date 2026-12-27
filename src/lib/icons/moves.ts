// The one short move an icon makes when its tab is chosen. Under 250 ms at every animation speed (130 at Quick, 182 at Normal,
// 247 at Calm), only transform, opacity or the length of a line. Percent is of the drawing: 4.2% is one step of its grid of 24.
const TIME = 130;
const turn = (...deg: number[]) => deg.map((d) => ({ transform: `rotate(${d}deg)` }));
const shift = (x: number, y: number) => [{ transform: `translate(${x}%, ${y}%)`, opacity: 0.2 }, { transform: "none", opacity: 1 }];
const nudge = (x: number, y: number) => [{ transform: "none" }, { transform: `translate(${x}%, ${y}%)` }, { transform: "none" }];

export const MOVES: Record<string, Keyframe[]> = {
  pop: [{ transform: "scale(0.4)" }, { transform: "scale(1.2)", offset: 0.7 }, { transform: "none" }],
  hop: nudge(0, -13),
  press: nudge(0, 7),
  right: nudge(12, 0),
  drop: shift(0, -22),
  rise: shift(0, 22),
  slide: shift(-30, 0),
  fly: shift(-22, 22),
  dart: shift(26, -26),
  tilt: turn(0, -13, 9, 0),
  turn: turn(-120, 0),
  spin: turn(-90, 0),
  back: turn(120, 0),
  look: [{ transform: "none" }, { transform: "translateX(-9%)" }, { transform: "translateX(9%)" }, { transform: "none" }],
  blink: [{ transform: "none" }, { transform: "scaleY(0.1)" }, { transform: "none" }],
  draw: [{ strokeDasharray: "1 1", strokeDashoffset: 1 }, { strokeDasharray: "1 1", strokeDashoffset: 0 }], // the paths have pathLength 1
};

/** "c pop 15 16" is: the coloured part, how it moves, and the point it moves around (12 12 when not named). a: all of it, m: its moving lines. */
export function moveOf(go: string) {
  const [part, how, x = "12", y = "12"] = go.split(" ");
  return { part, frames: MOVES[how], origin: `${Math.round(+x / 0.24)}% ${Math.round(+y / 0.24)}%` };
}

// Keys step fast, so what a key chose stands still.
let keyed = false;
if (typeof window !== "undefined") {
  window.addEventListener("keydown", () => (keyed = true), true);
  window.addEventListener("pointerdown", () => (keyed = false), true);
}

export function play(svg: SVGSVGElement, go: string) {
  if (keyed || document.hidden) return;
  const { part, frames, origin } = moveOf(go);
  for (const el of part === "a" ? [svg] : svg.querySelectorAll<SVGElement>(`.${part}`)) {
    el.style.transformOrigin = origin;
    el.animate(frames, { duration: TIME, easing: "cubic-bezier(0.23, 1, 0.32, 1)" });
  }
}

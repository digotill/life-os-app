// The shape of the map, worked out beside the page. In: the notes and links, or one that is held. Out: the places, about sixty times a second
// until it stands still.
import { Graph } from "./graph";

export type In = { n: number; links: Uint32Array; group: Uint16Array; place: Uint16Array; at?: Float32Array; heat: number } | { hold: number; x: number; y: number };
export type Out = { at: Float32Array<ArrayBuffer>; still: boolean };

let g: Graph | undefined, going = false;
function run() {
  going = false;
  if (!g) return;
  const from = performance.now();
  do g.tick(); while (!g.still && performance.now() - from < 12);
  const at = Float32Array.from(g.at);
  postMessage({ at, still: g.still } satisfies Out, { transfer: [at.buffer] });
  if (!g.still) { going = true; setTimeout(run, 2); }
}
addEventListener("message", ({ data }: MessageEvent<In>) => {
  if ("n" in data) { g = new Graph(data.n, data.links, data.group, data.at, data.place); g.heat = data.heat; }
  else if (g) {
    if (data.hold >= 0) { g.at[2 * data.hold] = data.x; g.at[2 * data.hold + 1] = data.y; g.heat = Math.max(g.heat, 0.25); }
    g.held = data.hold;
  }
  if (g && !going && !g.still) { going = true; run(); }
});

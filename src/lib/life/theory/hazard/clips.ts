// The twelve clips of the hazard practice, as data. scene.ts draws them. Seconds, metres, metres a second; how the numbers read is in move.ts.
// A hazard starts to develop at `from`, and at `to` a driver has to act fully. Both match what is seen: tests/theory-hazard.test.mjs.
import type { Kind, Look } from "./shapes";
import type { Bend, Keys, Place, Speed } from "./move";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { brakes, gone, key, place } from "./move.ts";
// @ts-expect-error the same
import { SIZE } from "./shapes.ts";

export type Hazard = { from: number; to: number; /** the ids of what it is, for the ring in the second look */ who: string[] };
type Span = [number, number];
export type Actor = {
  id?: string; kind: Kind; way: [number, number][]; go: Speed; start?: number; look?: Look;
  left?: Span; right?: Span; /** seconds with its brake lamps on, besides when it slows down */ brake?: Span; show?: Span;
  door?: Keys; arm?: Keys; turn?: Keys;
};
/** A row along the road: side, what, from, to, and how far from the middle. */
export type Side = [-1 | 1, "terrace" | "semi" | "shops" | "hedge" | "trees" | "wood" | "wall" | "rail" | "lamps", number, number, number];
/** One thing by itself: what, x, s, and what else it needs. */
export type Spot = ["tree" | "thirty" | "warn" | "beacon" | "lights" | "stop" | "postbox" | "phone" | "bin" | "gate" | "bridge" | "way" | "cones", number, number, (number | string)?];
export type Road = {
  /** its left and right edge */ edge: Span; pave: number; ground: "town" | "green";
  /** x and how it is broken: paint, room (0 room is a full line) */ lines: [number, number, number][];
  /** the other half of a dual carriageway */ other?: Span; /** what lies between the pavement and the houses */ garden?: string;
};
/** A side road: side (0 is both), where its middle is, half its width. */
export type Gap = [-1 | 0 | 1, number, number];
export type Clip = {
  id: string; title: string; what: string; length: number; hazards: Hazard[];
  light: "day" | "bright" | "grey" | "rain" | "gold" | "night"; paint: string;
  road: Road; bends: Bend[]; own: { go: Speed; x: Keys };
  sides: Side[]; gaps: Gap[]; zebras: number[]; spots: Spot[]; signal?: [number, "green" | "amber" | "red"][];
  actors: Actor[];
};

/** Where our own car is, and where an actor is, at second t. */
export const own = (c: Clip, t: number) => ({ s: gone(c.own.go, t), x: key(c.own.x, t), v: (gone(c.own.go, t + 0.02) - gone(c.own.go, t - 0.02)) / 0.04 });
export const where = (a: Actor, t: number): Place => place(a.way, a.go, a.start ?? 0, SIZE[a.kind as Kind][3], t);
export const shows = (a: Actor, t: number) => !a.show || (t >= a.show[0] && t < a.show[1]);
const inside = (s: Span | undefined, t: number) => !!s && t >= s[0] && t < s[1];
export function look(a: Actor, t: number): Look {
  return { ...a.look, left: inside(a.left, t), right: inside(a.right, t), brake: inside(a.brake, t) || (a.kind !== "person" && brakes(a.go, t)), door: a.door ? key(a.door, t) : 0, arm: a.arm ? key(a.arm, t) : 0, turn: a.turn ? key(a.turn, t) : 0 };
}

// ---- Short words for what comes again and again ----
const TOWN: Road = { edge: [-4.9, 4.9], pave: 2.2, ground: "town", lines: [[0, 2, 4]] };
const still = (x: number, s: number, paint: string, back = false, kind: Kind = "car", look: Look = {}): Actor => ({ kind, way: [[x, s], [x, s + (back ? -1 : 1)]], go: 0, look: { paint, ...look } });
/** Parked cars on the left, and on the right with their front to us. */
const left = (list: [number, string, Kind?][]) => list.map(([s, p, k]) => still(k === "van" ? -3.9 : -4, s, p, false, k));
const right = (list: [number, string, Kind?][]) => list.map(([s, p, k]) => still(k === "van" ? 3.9 : 4, s, p, true, k));
/** Someone on the pavement who walks on and on. */
const walk = (x: number, s: number, v: number, look: Look): Actor => ({ kind: "person", way: [[x, s], [x, s + Math.sign(v) * 50]], go: Math.abs(v), look });
const PEOPLE: Record<string, Look> = {
  green: { paint: "#4f7a5b", trousers: "#2f3a4a", hair: "#3b2b20", bag: "#c98a2d" }, red: { paint: "#b8433a", trousers: "#3b3f4a", hair: "#2a211c", skin: "#a8734f", long: true },
  dog: { paint: "#3d5a80", trousers: "#6b5a45", hair: "#8d8a86", dog: true }, pram: { paint: "#c9a3b4", trousers: "#39404f", hair: "#6b3f22", pram: true, seed: 0.999 },
  old: { paint: "#8a7a5c", trousers: "#4a4a50", hair: "#d5d2cc", tall: 1.65 }, blue: { paint: "#3f6a9a", trousers: "#26282e", hair: "#1d1917", skin: "#7d5238" },
  teal: { paint: "#2f7f7a", trousers: "#c2b08e", hair: "#a8622d", tall: 1.7 },
};
const C = { red: "#b93a32", blue: "#3b6690", white: "#e9e8e2", black: "#33353c", silver: "#a9b0b6", green: "#4a6f55", yellow: "#d9a53a", teal: "#2f7f86", plum: "#6d4460", sand: "#c9b593", orange: "#cf6b36" };

type Made = Omit<Clip, "actors" | "spots" | "zebras" | "gaps" | "sides" | "bends"> & Partial<Pick<Clip, "spots" | "zebras" | "gaps" | "sides" | "bends">> & { actors: Actor[] };
/** `D` is the way our own car has done at a second, `meet` a car that comes the other way and passes us at second t. */
function clip(go: Speed, make: (D: (t: number) => number, meet: (t: number, v: number, paint: string, kind?: Kind, x?: number) => Actor) => Omit<Made, "own"> & { x: Keys }): Clip {
  const D = (t: number) => gone(go, t);
  const { x, ...c } = make(D, (t, v, paint, kind = "car", at = 1.65) => ({ kind, way: [[at, D(t) + v * t], [at, D(t) + v * t - 100]], go: v, look: { paint } }));
  return { bends: [], sides: [], gaps: [], zebras: [], spots: [], ...c, own: { go, x } };
}

export const CLIPS: Clip[] = [
  clip([[0, 11.5], [20.3, 11.5], [23.3, 4.5], [25, 5], [29, 9]], (D, meet) => {
    const S = D(18.8) + 44;
    return {
      id: "pull-out", title: "Terraced street", length: 29, light: "day", paint: C.teal, x: -1.55,
      what: "A parked car put its right indicator on and pulled out in front of you. The other parked cars, the person with the dog and the oncoming cars were only potential hazards.",
      hazards: [{ from: 18.8, to: 23, who: ["car"] }],
      road: { ...TOWN, garden: "#a9b58a" }, sides: [[-1, "terrace", -10, 460, 9.2], [1, "terrace", -14, 460, 9.2], [-1, "lamps", 12, 450, 6.6], [1, "lamps", 28, 450, 6.6]],
      spots: [["thirty", -5.4, 34], ["postbox", 5.6, 92], ["bin", -6.8, 60, "#3f6b4b"], ["bin", -6.8, 61, "#4a4f57"], ["tree", 6.6, 130, 0.7], ["tree", -6.7, S + 34, 0.7]],
      actors: [
        ...left([[24, C.silver], [30.5, C.red], [48, C.white, "van"], [78, C.blue], [84, C.black], [102, C.yellow], [130, C.green], [136.5, C.silver], [168, C.sand], [S - 27, C.plum], [S + 18, C.silver], [S + 25, C.red], [S + 58, C.blue]]),
        ...right([[18, C.blue], [42, C.sand], [49, C.black], [96, C.red], [120, C.white], [150, C.teal], [157, C.silver], [S - 20, C.green], [S + 12, C.black], [S + 40, C.yellow]]),
        { id: "car", kind: "car", way: [[-4, S - 3], [-4, S + 1.5], [-1.6, S + 8], [-1.6, S + 300]], start: 3, go: [[20, 0], [23, 4], [27, 9.5], [30, 10.5]], right: [18.8, 24], look: { paint: C.orange } },
        meet(5, 11, C.plum), meet(11.5, 12, C.white, "van"), meet(16.5, 11, C.silver),
        walk(-6.2, 92, 1.2, PEOPLE.dog), walk(6, 74, -1.3, PEOPLE.red), walk(6.1, 215, -1.2, PEOPLE.green), walk(-6, S + 36, -1.3, PEOPLE.teal),
      ],
    };
  }),
  clip([[0, 8.6], [17.9, 8.6], [20.4, 0], [23.6, 0], [26, 5]], (D, meet) => {
    const S = D(17) + 30;
    return {
      id: "ball", title: "Street with children", length: 27, light: "bright", paint: C.red, x: -1.55,
      what: "A ball rolled out from between two parked cars, and a child ran after it. The people on the pavement and the parked cars were only potential hazards.",
      hazards: [{ from: 17.5, to: 20.4, who: ["ball", "child"] }],
      road: { ...TOWN, garden: "#93b36a" }, sides: [[-1, "semi", -8, 330, 12.4], [1, "semi", -4, 330, 12.4], [-1, "lamps", 22, 320, 6.6]],
      spots: [["thirty", -5.4, 20, 20], ["warn", -5.5, 62], ["tree", 6.5, 58, 0.8], ["tree", 6.5, 104, 0.8], ["tree", -6.6, 90, 0.8], ["postbox", 5.7, 128], ["tree", 6.6, S + 26, 0.8]],
      actors: [
        ...left([[34, C.blue], [55, C.sand], [82, C.white, "van"], [112, C.black], [119, C.yellow], [S - 11, C.silver], [S - 4.4, C.green], [S + 4.6, C.blue], [S + 11.4, C.white], [S + 34, C.red]]),
        ...right([[26, C.black], [72, C.red], [79, C.silver], [122, C.teal], [S - 12, C.plum], [S + 14, C.sand]]),
        { id: "ball", kind: "ball", way: [[-6.5, S], [8, S + 1.2]], go: [[16.6, 0], [16.65, 4.4], [19, 3], [21, 1.2], [23, 0]], show: [16.6, 99] },
        { id: "child", kind: "person", way: [[-7, S - 0.6], [-4.6, S - 0.2], [8, S + 0.9]], go: [[17.6, 0], [18, 3.1], [21, 3.1], [22.3, 0]], show: [18.3, 99], look: { tall: 1.15, paint: "#f0b52e", trousers: "#3b6690", hair: "#6b3f22" } },
        { ...walk(-6.6, 70, 1.1, PEOPLE.pram) }, walk(6.1, 118, -1.2, PEOPLE.old), { kind: "person", way: [[5.5, 72.6], [5, 72.6]], go: 0, look: PEOPLE.teal, arm: [[4, 0.6], [4.5, 0.9], [5, 0.6], [5.5, 0.9], [6, 0.6], [6.5, 0.9], [7, 0.6]] },
        meet(9, 8.5, C.silver), meet(14, 9, C.blue),
      ],
    };
  }),
  clip([[0, 10.5], [19.9, 10.5], [23, 0], [27.2, 0], [30, 6]], (D, meet) => {
    const S = D(18.5) + 36.5, Z = 96, HALT: Speed = [[17, 11], [22, 0], [27.5, 0], [31, 5]];
    return {
      id: "zebra", title: "High street", length: 30, light: "day", paint: C.sand, x: -1.55,
      what: "Someone on the pavement turned to the zebra crossing and stepped on it, so you had to stop. The first crossing had nobody near it, and the other walkers stayed on the pavement.",
      hazards: [{ from: 19, to: 21.8, who: ["walker"] }],
      road: { ...TOWN, pave: 4 }, zebras: [Z, S], sides: [[-1, "shops", -12, 420, 8.9], [1, "shops", -16, 420, 8.9], [-1, "lamps", 4, 400, 5.6], [1, "lamps", 18, 400, 5.6]],
      spots: [["beacon", -5.3, Z - 2.2], ["beacon", 5.3, Z + 2.2], ["beacon", -5.3, S - 2.2], ["beacon", 5.3, S + 2.2], ["phone", 6.2, 62], ["postbox", 5.8, 132], ["bin", -5.7, 48, "#33353c"], ["bin", -5.7, 150, "#33353c"], ["tree", -6.2, 128, 0.7], ["tree", 6.3, 164, 0.7], ["tree", -6.2, S + 24, 0.7]],
      actors: [
        ...left([[26, C.white, "van"], [40, C.blue], [56, C.red], [128, C.black], [135, C.silver], [S + 30, C.yellow]]), ...right([[30, C.silver], [64, C.green], [130, C.sand], [150, C.black], [S + 26, C.red]]),
        { id: "walker", kind: "person", way: [[-6.6, S + 12], [-6.6, S + 0.6], [-5, S], [5.6, S], [6.4, S + 6], [6.4, S + 40]], start: 10.6 - 1.4 * 18.9, go: 1.4, look: PEOPLE.red },
        walk(-7, 84, 1.2, PEOPLE.blue), walk(7, 110, -1.3, PEOPLE.green), walk(7.7, 80, 1.1, PEOPLE.pram), walk(-7.3, 176, -1.1, PEOPLE.old), walk(7.4, S - 20, 1, PEOPLE.teal), walk(-7.6, S - 26, -1.2, PEOPLE.dog),
        meet(4, 10, C.plum), meet(8, 10, C.white), { ...meet(15.5, 9, "", "bus", 1.75), look: {} },
        { kind: "car", way: [[1.65, S + 160], [1.65, S - 200]], start: 154 - gone(HALT, 22), go: HALT, look: { paint: C.blue } }, // it stops for the walker too
      ],
    };
  }),
  clip([[0, 9.6], [18.8, 9.6], [22, 5.3], [27, 5.3], [30, 8]], (D, meet) => {
    const S = D(18) + 27;
    return {
      id: "cyclist", title: "Past the park", length: 29, light: "gold", paint: C.green, x: -1.55,
      what: "The cyclist looked back, put an arm out and moved into your lane to pass the parked van. The van itself did nothing, and the person who jogged stayed on the pavement.",
      hazards: [{ from: 18, to: 21.4, who: ["cyclist"] }],
      road: { ...TOWN, garden: "#a3b377" }, sides: [[-1, "wall", -5, 400, 7.2], [-1, "trees", -5, 400, 9.5], [1, "terrace", -8, 400, 9.2], [-1, "lamps", 20, 400, 6.6]],
      spots: [["thirty", -5.4, 26], ["bin", -6.6, 84, "#33353c"], ["postbox", 5.6, 60], ["tree", 6.6, 100, 0.75], ["tree", 6.6, S + 8, 0.75]],
      actors: [
        still(-3.9, S + 25, C.white, false, "van", { bag: "#c9702d" }), still(-4, S + 95, C.blue), still(-4, 46, C.silver),
        { id: "cyclist", kind: "cyclist", way: [[-3.9, 0], [-3.9, S + 8], [-1.95, S + 17], [-1.95, S + 33], [-3.8, S + 43], [-3.8, S + 300]], start: S - 5.5 * 18, go: 5.5, turn: [[17.8, 0], [18.3, 2.1], [19.2, 2.1], [19.7, 0]], arm: [[18.4, 0], [18.9, 1], [20.6, 1], [21.1, 0]], look: { paint: "#d8452f", bag: "#35404f" } },
        ...right([[34, C.black], [41, C.sand], [78, C.red], [110, C.white], [140, C.teal], [S - 24, C.silver], [S + 14, C.plum]]),
        { ...walk(-6.1, 120, -2.9, { paint: "#3f8f8a", trousers: "#26282e", hair: "#2a211c", skin: "#a8734f" }) }, walk(6.1, 60, 1.2, PEOPLE.dog), walk(6, S + 4, -1.2, PEOPLE.old), walk(-6.2, S - 40, 1, PEOPLE.pram),
        meet(6, 11, C.black), meet(12.5, 11, C.yellow), meet(21, 9, C.silver), meet(23.2, 9, C.green),
      ],
    };
  }),
  clip([[0, 12], [19.2, 12], [22, 4.5], [24.5, 6.5], [29, 11]], (D, meet) => {
    const S = D(18.2) + 37, A = D(9) + 14;
    return {
      id: "side-road", title: "Village road", length: 29, light: "day", paint: C.blue, x: -1.6,
      what: "A car came out of the side road on the left without giving way. The first car at a side road waited at its line, so it stayed a potential hazard.",
      hazards: [{ from: 18.2, to: 21.2, who: ["car"] }],
      road: { edge: [-3.7, 3.7], pave: 1.7, ground: "green", lines: [[0, 4, 2]], garden: "#8fae64" }, gaps: [[-1, A, 3.2], [1, 150, 3], [-1, S, 3.2]],
      sides: [[-1, "semi", -8, A - 14, 11], [-1, "semi", A + 12, S - 22, 11], [-1, "hedge", S - 16, S - 5.5, 7.4], [-1, "semi", S + 12, 460, 11], [1, "hedge", -6, 90, 5.9], [1, "trees", -6, 90, 8], [1, "semi", 92, 460, 11], [1, "lamps", 10, 420, 5]],
      spots: [["thirty", -4.2, 30], ["warn", -4.3, S - 62], ["postbox", 4.3, 118], ["tree", -8.5, S + 9, 0.9], ["tree", -9, A - 9, 0.8]],
      actors: [
        { kind: "car", way: [[-6.2, A + 1.6], [-5.2, A + 1.6]], go: 0, right: [0, 30], brake: [0, 30], look: { paint: C.sand } },
        { id: "car", kind: "car", way: [[-30, S + 1.6], [-5.1, S + 1.6], [-1.8, S + 5.6], [-1.8, S + 300]], start: -0.8, go: [[13.9, 0], [14, 9], [16.5, 6], [17.6, 3], [18.2, 2.8], [20, 3.6], [24, 8.5], [27, 11]], show: [13.5, 99], left: [14, 22], look: { paint: C.red } },
        meet(4.5, 12, C.white), meet(12, 12, C.green), meet(16.5, 12, C.silver, "van"), walk(-4.5, 58, 1.2, PEOPLE.old), walk(4.6, 190, -1.2, PEOPLE.dog), walk(4.5, 60, 1.2, PEOPLE.blue),
      ],
    };
  }),
  clip([[0, 11.5], [19.5, 11.5], [22.6, 3], [24, 3.6], [28, 11]], (D, meet) => {
    const S = D(18.5) + 38.5;
    return {
      id: "turns-across", title: "Road past a junction", length: 29, light: "bright", paint: C.plum, x: -1.6,
      what: "The oncoming car that waited in the middle turned right across your path. While it only waited with its indicator on, it was a potential hazard, like the person at the kerb.",
      hazards: [{ from: 18.5, to: 21.4, who: ["car"] }],
      road: { ...TOWN, garden: "#9db377" }, gaps: [[-1, S, 3.4]], sides: [[-1, "terrace", -10, S - 9, 9.2], [-1, "terrace", S + 9, 460, 9.2], [1, "shops", -12, 460, 8.6], [-1, "lamps", 10, 420, 6.6], [1, "lamps", 24, 420, 6.6]],
      spots: [["thirty", -5.4, 28], ["phone", 6.6, 90], ["tree", 6.4, 140, 0.75], ["tree", -6.6, 118, 0.75], ["bin", -6.8, 66, "#3f6b4b"], ["bin", 6.7, 172, "#33353c"]],
      actors: [
        ...left([[36, C.black], [54, C.yellow], [96, C.silver], [103, C.red], [150, C.white, "van"], [S - 40, C.blue], [S + 30, C.green]]), ...right([[46, C.white], [80, C.teal], [87, C.sand], [160, C.black], [S - 30, C.red], [S + 44, C.silver]]),
        { id: "car", kind: "car", way: [[1.35, S + 300], [1.35, S + 6.5], [-0.5, S + 1.2], [-5, S - 1.7], [-60, S - 1.7]], start: 159, go: [[10, 11], [14, 0], [18.4, 0], [20.4, 5.6], [25, 8]], right: [11, 24], look: { paint: C.blue } },
        meet(5.5, 11, C.black), meet(10.5, 11, C.orange), { kind: "person", way: [[-5.6, S - 9], [-5, S - 9]], go: 0, look: PEOPLE.green }, walk(-6.2, 80, 1.2, PEOPLE.teal), walk(6.4, 130, -1.2, PEOPLE.red), walk(6.6, S - 34, 1.2, PEOPLE.pram),
      ],
    };
  }),
  clip([[0, 11], [18.3, 11], [21.8, 4], [24, 4.6], [29, 9]], (D, meet) => {
    const S = D(17) + 49;
    return {
      id: "bus", title: "At the bus stop", length: 29, light: "grey", paint: C.white, x: -1.5,
      what: "The bus at the stop put its right indicator on and moved out. The people at the stop and the parked van were only potential hazards.",
      hazards: [{ from: 17, to: 21, who: ["bus"] }],
      road: { ...TOWN, pave: 3.4, lines: [[0, 4, 2]] }, sides: [[-1, "shops", -12, 440, 8.6], [1, "terrace", -10, 440, 10.4], [1, "lamps", 18, 420, 5.6], [-1, "lamps", 36, 420, 5.6]],
      spots: [["stop", -7.6, S + 6], ["phone", -6.8, 70], ["bin", -5.7, S + 12, "#33353c"], ["tree", 6.2, 90, 0.75], ["tree", 6.2, 136, 0.75], ["tree", 6.2, S + 20, 0.75], ["thirty", -5.4, 24], ["postbox", 5.8, 60]],
      actors: [
        ...left([[34, C.sand], [58, C.blue], [65, C.white, "van"], [110, C.red]]), ...right([[28, C.green], [70, C.black], [100, C.silver], [160, C.plum]]),
        { id: "bus", kind: "bus", way: [[-3.5, S - 10], [-3.5, S + 5], [-1.75, S + 17], [-1.75, S + 300]], start: 10, go: [[18.5, 0], [22, 4.8], [27, 9]], right: [17, 23.5], brake: [0, 16.6] },
        { kind: "person", way: [[-6.4, S - 12], [-6.4, S + 4]], start: -1.25 * 6, go: [[14, 1.25], [17, 0]], look: PEOPLE.blue }, { kind: "person", way: [[-6.9, S + 7], [-6.4, S + 4]], go: 0, look: PEOPLE.old }, { kind: "person", way: [[-6.7, S + 8.4], [-6.2, S + 4]], go: 0, look: PEOPLE.red },
        walk(-6.8, 96, 1.2, PEOPLE.teal), walk(6.4, 100, -1.2, PEOPLE.pram), walk(6.5, 180, -1.2, PEOPLE.dog), meet(5, 11, C.silver), meet(9, 11, C.red), meet(14, 11, C.white, "van"), meet(20.5, 10, C.black), meet(23.5, 10, C.teal),
      ],
    };
  }),
  clip([[0, 15], [12.7, 15], [16.4, 4], [17.6, 3.4], [20.5, 5.5], [24, 11], [26, 14], [30.2, 14], [33.8, 4], [40, 3.8]], (D, meet) => {
    const S = D(11.6) + 58, G = D(29) + 50;
    return {
      id: "country", title: "Country road", length: 39, light: "bright", paint: C.green, x: [[16.2, -1.4], [18.4, 1.2], [21.2, 1.2], [24, -1.4]],
      what: "This clip had two: a horse and rider after the bend, and later a tractor that came out of a field. The bends and the oncoming cars were only potential hazards.",
      hazards: [{ from: 11.6, to: 15.4, who: ["horse"] }, { from: 29.6, to: 33, who: ["tractor"] }],
      road: { edge: [-3, 3], pave: 0, ground: "green", lines: [[0, 4, 2], [-2.85, 1, 0], [2.85, 1, 0]] }, bends: [{ from: 62, to: 118, k: 0.0075 }, { from: 132, to: 205, k: -0.0085 }, { from: 232, to: 284, k: 0.008 }],
      sides: [[-1, "hedge", -6, G - 9, 4.4], [-1, "hedge", G + 5, 640, 4.4], [1, "hedge", -6, 640, 4.4], [-1, "trees", -6, G - 60, 8], [1, "trees", 6, 640, 9], [-1, "trees", G + 14, 640, 8]],
      spots: [["warn", -3.7, 34, "bend"], ["warn", -3.7, 236, "bend"], ["tree", 6.6, S + 14, 1.2], ["tree", 6.8, G - 26, 1.3], ["gate", -4.4, 30]],
      actors: [
        { id: "horse", kind: "horse", way: [[-2.15, S - 20], [-2.15, S + 400]], start: 20 - 1.5 * 11.6, go: 1.5 },
        { id: "tractor", kind: "tractor", way: [[-20, G + 0.6], [-3.6, G + 0.6], [-1.45, G + 5], [-1.45, G + 300]], start: -0.3, go: [[25.4, 0], [26, 4], [28, 3.4], [29, 2.4], [31, 2.6], [36, 4], [40, 4.5]] },
        meet(4.6, 14, C.red, "car", 1.45), meet(8.2, 14, C.silver, "car", 1.45), meet(15.4, 11, C.blue, "car", 1.5), meet(26.5, 14, C.white, "van", 1.45),
      ],
    };
  }),
  clip([[0, 28], [18.4, 28], [22, 21.5], [27, 22], [31, 25]], (D) => {
    const L = (s17: number, v: number, paint: string, kind: Kind = "car", x = -5.5): Actor => ({ kind, way: [[x, 0], [x, 100]], start: D(17) + s17 - v * 17, go: v, look: { paint } });
    const other = (at: number, v: number, paint: string, kind: Kind = "car", x = 8.6): Actor => ({ kind, way: [[x, at], [x, at - 100]], go: v, look: { paint } });
    const S = D(17) + 47;
    return {
      id: "dual", title: "Dual carriageway", length: 28, light: "day", paint: C.black, x: -1.85,
      what: "The lorry came up behind a slower car, put its right indicator on and moved into your lane. The cars that you passed on the left stayed where they were.",
      hazards: [{ from: 17, to: 20.4, who: ["lorry"] }],
      road: { edge: [-7.9, 0.3], pave: 0, ground: "green", lines: [[-3.7, 2, 7], [-7.4, 1, 0], [-0.05, 1, 0], [7, 2, 7], [3.15, 1, 0], [10.8, 1, 0]], other: [2.8, 11.3] }, bends: [{ from: 210, to: 420, k: 0.0011 }, { from: 640, to: 860, k: -0.0012 }],
      sides: [[1, "rail", -8, 1000, 1.1], [-1, "wood", -6, 1000, 13], [1, "wood", -6, 1000, 16]],
      spots: [["way", -10.4, 150], ["bridge", 0, 330], ["way", -10.4, 620], ["cones", -9.2, 250]],
      actors: [
        { id: "lorry", kind: "lorry", way: [[-5.5, 0], [-5.5, S + 32], [-1.9, S + 92], [-1.9, S + 900]], start: S - 23 * 17, go: 23, right: [17, 22.5], look: { paint: "#2f6f8f" } },
        L(47 + 58, 18.3, C.yellow), L(-150, 22.5, C.red), L(-196, 22.5, C.white, "van"),
        other(260, 27, C.silver), other(420, 24, "#b8433a", "lorry"), other(520, 30, C.blue, "car", 5), other(700, 27, C.black), other(840, 30, C.green, "car", 5), other(980, 25, C.white, "van"), other(1120, 27, C.plum), other(1290, 29, C.sand, "car", 5), other(1420, 26, C.red), other(1570, 27, C.silver),
      ],
    };
  }),
  clip([[0, 11.5], [19.2, 11.5], [23.9, 0]], (D, meet) => {
    const S = D(17), car = (gap: number, a: number, b: number, look: Look, kind: Kind = "car", id?: string): Actor => ({ id, kind, way: [[-1.6, 0], [-1.6, 100]], start: S + gap - 11.5 * 17, go: [[a, 11.5], [b, 0]], look: { lamps: true, ...look } });
    return {
      id: "queue", title: "Wet road into town", length: 28, light: "rain", paint: C.silver, x: -1.6,
      what: "The traffic ahead stopped for a red light, and the brake lights far in front came on first. The people with umbrellas and the oncoming cars were only potential hazards.",
      hazards: [{ from: 17, to: 20.4, who: ["q3", "q2"] }],
      road: { ...TOWN, garden: "#7d9068", lines: [[0, 4, 2]] }, bends: [{ from: 70, to: 130, k: 0.004 }, { from: 165, to: 330, k: -0.0062 }],
      sides: [[-1, "terrace", -10, 440, 9.2], [1, "terrace", -12, 440, 9.2], [-1, "lamps", 8, 420, 6.4], [1, "lamps", 22, 420, 6.4]],
      spots: [["thirty", -5.4, 30], ["lights", -5.5, S + 95], ["lights", 5.5, S + 101], ["tree", 6.5, 76, 0.75], ["tree", -6.6, 140, 0.75], ["postbox", 5.7, 150]],
      signal: [[0, "green"], [15.4, "amber"], [17.6, "red"]],
      actors: [
        car(26, 18.4, 22.8, { paint: C.blue }, "car", "q1"), car(46, 17.7, 21.9, { paint: C.yellow }, "car", "q2"), car(66, 17, 21, { paint: C.white }, "van", "q3"),
        ...left([[30, C.black], [62, C.sand], [90, C.red], [97, C.silver]]), ...right([[40, C.teal], [74, C.plum], [120, C.black], [170, C.green]]),
        walk(-6.2, 70, 1.3, { ...PEOPLE.green, umbrella: "#b8433a" }), walk(6.2, 100, -1.3, { ...PEOPLE.blue, umbrella: "#d9a53a" }), walk(-6, 200, 1.3, { ...PEOPLE.teal, umbrella: "#3d5a80" }), walk(6.3, 230, -1.2, { ...PEOPLE.old, umbrella: "#4f7a5b" }),
        ...[meet(6, 11, C.red), meet(10.5, 11, C.silver), meet(16, 11, C.green, "van"), meet(21.5, 10, C.black)].map((a) => ({ ...a, look: { ...a.look, lamps: true } })),
      ],
    };
  }),
  clip([[0, 11], [19.4, 11], [22.2, 1.5], [23.4, 1.5], [27, 9]], (D, meet) => {
    const S = D(17.5) + 50;
    return {
      id: "red-light", title: "Crossroads at night", length: 28, light: "night", paint: C.blue, x: -1.6,
      what: "You had a green light, but a car from the left did not slow down for its red one and drove across. The car on the right waited at its line, and the walkers stayed on the pavement.",
      hazards: [{ from: 18.6, to: 20.9, who: ["runner"] }],
      road: TOWN, gaps: [[0, S, 4]], sides: [[-1, "terrace", -10, S - 46, 9.2], [-1, "wall", S - 44, S - 9, 7.4], [-1, "terrace", S + 10, 460, 9.2], [1, "shops", -12, S - 8, 8.6], [1, "terrace", S + 10, 460, 9.2], [-1, "lamps", 14, 420, 6.4], [1, "lamps", 28, 420, 6.4]],
      spots: [["lights", -5.6, S - 7], ["lights", 5.6, S + 7], ["thirty", -5.4, 30], ["phone", 6.6, 100], ["tree", -10, S - 34, 0.9], ["bin", 6.6, 130, "#33353c"]],
      signal: [[0, "green"]],
      actors: [
        ...left([[26, C.silver], [46, C.red], [80, C.white, "van"], [112, C.blue]]).map((a) => ({ ...a, look: { ...a.look } })), ...right([[34, C.black], [70, C.sand], [128, C.green]]),
        { id: "runner", kind: "car", way: [[-150, S + 1.8], [150, S + 1.8]], start: 130 - 9.5 * 18.5, go: 9.5, look: { paint: C.yellow } },
        { kind: "car", way: [[8.4, S - 1.8], [7, S - 1.8]], go: 0, look: { paint: C.silver } },
        walk(-6.2, 60, 1.2, PEOPLE.teal), walk(6.3, 150, -1.2, PEOPLE.red), walk(6.4, S - 40, 1.1, PEOPLE.dog), meet(5, 11, C.silver), meet(11, 11, C.red), meet(16, 11, C.white, "van"),
      ],
    };
  }),
  clip([[0, 10.5], [18.9, 10.5], [22, 1.6], [24, 1.8], [28, 9]], (D, meet) => {
    const S = D(18) + 35;
    return {
      id: "door", title: "Low sun in the evening", length: 28, light: "gold", paint: C.orange, x: [[21.6, -1.55], [23.6, -0.45], [26, -0.45], [28, -1.5]],
      what: "The driver of a parked car opened the door into your lane and got out. The other parked cars and the person with the pram were only potential hazards.",
      hazards: [{ from: 18.2, to: 21, who: ["car"] }],
      road: { ...TOWN, garden: "#a9b07a" }, sides: [[-1, "shops", -12, 90, 8.6], [-1, "terrace", 92, 420, 9.2], [1, "terrace", -8, 420, 9.2], [1, "lamps", 20, 400, 6.6], [-1, "lamps", 34, 400, 6.6]],
      spots: [["postbox", -5.7, 62], ["tree", 6.5, 60, 0.75], ["tree", 6.5, 112, 0.75], ["tree", -6.6, 128, 0.75], ["thirty", -5.4, 22], ["bin", -6.8, 150, "#3f6b4b"], ["tree", 6.5, S + 14, 0.75]],
      actors: [
        ...left([[30, C.blue], [37, C.white], [70, C.black], [96, C.green, "van"], [118, C.silver], [140, C.sand], [147, C.red], [S - 21, C.teal], [S + 8, C.black], [S + 15, C.white], [S + 40, C.yellow]]), ...right([[24, C.sand], [58, C.silver], [90, C.red], [130, C.black], [137, C.blue], [S - 12, C.white], [S + 24, C.plum]]),
        { ...still(-4, S, C.plum), id: "car", brake: [0, 16.4], door: [[18, 0], [19.1, 1.1], [23, 1.1], [24, 0.1]] },
        { id: "driver", kind: "person", way: [[-3.35, S - 0.2], [-2.75, S - 0.5], [-2.7, S - 1.4], [-2.8, S - 6]], go: [[19.7, 0], [20.2, 0.9], [21.1, 0], [23.3, 0], [23.8, 0.7], [25, 0]], show: [19.6, 99], look: PEOPLE.blue },
        walk(-6.2, 110, 1.1, PEOPLE.pram), walk(6.2, 60, 1.2, PEOPLE.green), walk(6.1, 190, -1.2, PEOPLE.old), walk(-6.3, S + 52, -1.2, PEOPLE.red), meet(6, 10, C.silver), meet(12, 11, C.blue, "van"), meet(20.6, 10, C.red), meet(22, 10, C.black),
      ],
    };
  }),
];

// Draws one square of the map in the colours of the look, and its names on top. The colours come from paper.css of the map (Map.svelte), as
// a canvas knows no variables.
import type { Piece, Shape } from "./pieces";

export type Inks = Record<"ground" | "green" | "town" | "water" | "house" | "path" | "road" | "main" | "rail" | "border" | "word" | "halo" | "wet", string>;
/** A name on the map. Smaller `rank` comes first when two do not fit. `turn`: it lies along its road. */
export type Word = { text: string; x: number; y: number; rank: number; size: number; bold?: boolean; turn?: number; long?: number };

const ROADS: Record<string, [ink: keyof Inks, rank: number, from: number, wide: number]> = {
  motorway: ["main", 0, 4, 7], trunk: ["main", 1, 5, 6.5], primary: ["main", 2, 7, 6], secondary: ["road", 3, 9, 5], tertiary: ["road", 4, 10, 4],
  minor: ["road", 5, 12, 3], service: ["road", 6, 14, 1.6], track: ["path", 7, 14, 1], path: ["path", 8, 14, 0.9], rail: ["rail", 9, 9, 1.2], transit: ["rail", 9, 11, 1.2],
};
const GREEN = new Set(["wood", "grass", "farmland", "wetland", "park", "cemetery", "pitch", "golf_course", "nature_reserve", "national_park", "protected_area"]);

/** `z` is the square, `off` the part of its piece that it shows (a piece ends at 14 and is cut again there), `side` its size in dots. */
export function paint(c: CanvasRenderingContext2D, piece: Piece, inks: Inks, z: number, off: { x: number; y: number; n: number }, side: number, dots: number) {
  const k = side * off.n, dx = -off.x * side, dy = -off.y * side;
  const line = (s: Shape, close = false) => { for (const p of s.parts) { c.moveTo(p[0] * k + dx, p[1] * k + dy); for (let i = 2; i < p.length; i += 2) c.lineTo(p[i] * k + dx, p[i + 1] * k + dy); if (close) c.closePath(); } };
  const fill = (all: Shape[] | undefined, ink: string, ok = (_: Shape) => true) => {
    c.beginPath();
    for (const s of all ?? []) if (s.type === 3 && ok(s)) line(s, true);
    c.fillStyle = ink;
    c.fill("evenodd");
  };
  c.fillStyle = inks.ground;
  c.fillRect(0, 0, side, side);
  if (z >= 9) fill(piece.landuse, inks.town, (s) => /residential|suburb|commercial|retail|university|school|hospital|industrial/.test(String(s.tags.class)));
  fill(piece.landcover, inks.green, (s) => GREEN.has(String(s.tags.class)));
  if (z >= 9) fill(piece.park, inks.green);
  if (z >= 11) fill(piece.landuse, inks.green, (s) => GREEN.has(String(s.tags.class)));
  // Each lake alone: with the holes of one the next would be empty.
  for (const w of piece.water ?? []) { c.beginPath(); line(w, true); c.fillStyle = inks.water; c.fill("evenodd"); }
  c.lineCap = c.lineJoin = "round";
  if (z >= 8) { c.beginPath(); for (const s of piece.waterway ?? []) line(s); c.strokeStyle = inks.water; c.lineWidth = (z >= 13 ? 2.2 : 1.2) * dots; c.stroke(); }
  if (z >= 14) fill(piece.building, inks.house);

  const grown = 2 ** Math.max(-2.2, Math.min(3, z - 14.5)); // a road is as wide as from its height
  const byKind = new Map<string, Shape[]>();
  for (const s of piece.transportation ?? []) if (s.type === 2) { const kind = String(s.tags.class).replace("_construction", ""); if (ROADS[kind] && z >= ROADS[kind][2]) byKind.set(kind, [...(byKind.get(kind) ?? []), s]); }
  for (const [kind, all] of [...byKind].sort((a, b) => ROADS[b[0]][1] - ROADS[a[0]][1])) {
    const [ink, , , wide] = ROADS[kind];
    c.beginPath();
    for (const s of all) line(s);
    c.strokeStyle = inks[ink];
    c.lineWidth = Math.max(0.8, Math.min(wide * 2.6, wide * grown * 1.5)) * dots;
    c.setLineDash(kind === "path" || kind === "track" ? [3 * dots, 3 * dots] : []);
    c.stroke();
  }
  c.setLineDash([]);
  c.beginPath();
  for (const s of piece.boundary ?? []) if (Number(s.tags.admin_level) <= (z >= 6 ? 4 : 2) && !Number(s.tags.maritime)) line(s);
  c.strokeStyle = inks.border; c.lineWidth = dots; c.setLineDash([4 * dots, 3 * dots]); c.stroke(); c.setLineDash([]);
}

const PLACES: Record<string, [rank: number, from: number, to: number, size: number]> = {
  continent: [0, 0, 2, 20], country: [1, 2, 7, 19], state: [6, 5, 8, 16], city: [2, 4, 15, 20], town: [3, 8, 16, 18], village: [4, 11, 17, 17], suburb: [5, 11, 17, 17], quarter: [6, 13, 18, 16], neighbourhood: [7, 14, 18, 16], hamlet: [7, 13, 18, 16], island: [6, 9, 15, 16],
};
const nameOf = (s: Shape) => String(s.tags["name:en"] || s.tags["name:latin"] || s.tags.name || "");

/** The names of one square, their places in parts of it. */
export function wordsOf(piece: Piece, z: number, off: { x: number; y: number; n: number }): Word[] {
  const out: Word[] = [], inside = (x: number, y: number) => x >= 0 && x < 1 && y >= 0 && y < 1;
  for (const s of piece.place ?? []) {
    const k = PLACES[String(s.tags.class)], text = nameOf(s);
    if (!k || !text || !s.parts[0] || z < k[1] || z > k[2]) continue;
    const rank = Number(s.tags.rank) || 10;
    if (s.tags.class === "city" && z < 7 && rank > z) continue; // from far only the large ones
    const x = s.parts[0][0] * off.n - off.x, y = s.parts[0][1] * off.n - off.y;
    if (inside(x, y)) out.push({ text, x, y, rank: k[0] * 20 + rank, size: k[3], bold: k[0] <= 3 });
  }
  if (z >= 14) for (const s of piece.transportation_name ?? []) {
    const text = nameOf(s), road = ROADS[String(s.tags.class)];
    if (!text || !road || road[1] > (z >= 16 ? 6 : z >= 15 ? 5 : 3)) continue;
    // Its longest straight stretch carries the name.
    let best = 0, at: Word | undefined;
    for (const p of s.parts) for (let i = 2; i < p.length; i += 2) {
      const [x0, y0, x1, y1] = [p[i - 2], p[i - 1], p[i], p[i + 1]].map((v, j) => v * off.n - (j % 2 ? off.y : off.x)), long = Math.hypot(x1 - x0, y1 - y0);
      if (long <= best || !inside((x0 + x1) / 2, (y0 + y1) / 2)) continue;
      let turn = Math.atan2(y1 - y0, x1 - x0);
      if (Math.abs(turn) > Math.PI / 2) turn += turn > 0 ? -Math.PI : Math.PI; // never on its head
      best = long; at = { text, x: (x0 + x1) / 2, y: (y0 + y1) / 2, rank: 300 + road[1] * 10, size: 15, turn, long };
    }
    if (at) out.push(at);
  }
  return out;
}

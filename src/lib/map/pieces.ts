// The map's own reader and measures. Pure, so tests/map.test.mjs runs it.
// A piece ("vector tile") is a small file of lines and shapes for one square of the world; 14 is the closest there is.

export type Shape = { kind: number; /** 1 a point, 2 a line, 3 an area */ type: number; parts: Float32Array[]; tags: Record<string, string | number> };
export type Piece = Record<string, Shape[]>;

/** The layers that are drawn, each with the tags that are needed. The rest is skipped unread. */
const WANT: Record<string, string[]> = {
  water: ["class"], waterway: ["class"], landcover: ["class"], landuse: ["class"], park: ["class"], building: [],
  transportation: ["class", "brunnel"], transportation_name: ["name", "name:latin", "class"], boundary: ["admin_level", "maritime"], place: ["name", "name:en", "name:latin", "class", "rank"],
};

const text = new TextDecoder();

/** Reads one piece. Points come in parts of the square, 0 to 1 (a little over at the edges). */
export function readPiece(bytes: Uint8Array): Piece {
  const out: Piece = {}, view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  let p = 0;
  const num = () => { let v = 0, m = 1, b; do { b = bytes[p++]; v += (b & 127) * m; m *= 128; } while (b > 127 && p <= bytes.length); return v; };
  const skip = (w: number) => { if (w === 0) num(); else if (w === 2) { const n = num(); p += n; } else p += w === 1 ? 8 : 4; };
  /** Calls `f` for each field up to `end`; what it does not read is passed over. */
  const fields = (end: number, f: (id: number, wire: number) => boolean) => { while (p < end) { const k = num(); if (!f(k >>> 3, k & 7)) skip(k & 7); } };

  fields(bytes.length, (id, w) => {
    if (id !== 3 || w !== 2) return false;
    const end = num() + p;
    let name = "", size = 4096;
    const keys: string[] = [], vals: (string | number)[] = [], at: [number, number][] = [];
    fields(end, (id, w) => {
      if (id === 1) { const n = num(); name = text.decode(bytes.subarray(p, p += n)); }
      else if (id === 2) { const n = num(); at.push([p, p += n]); }
      else if (id === 3) { const n = num(); keys.push(text.decode(bytes.subarray(p, p += n))); }
      else if (id === 4) {
        const stop = num() + p;
        let v: string | number = "";
        fields(stop, (id, w) => {
          if (id === 1) { const n = num(); v = text.decode(bytes.subarray(p, p += n)); }
          else if (id === 2) { v = view.getFloat32(p, true); p += 4; }
          else if (id === 3) { v = view.getFloat64(p, true); p += 8; }
          else if (id === 6) { const n = num(); v = n % 2 ? -(n + 1) / 2 : n / 2; }
          else if (id === 4 || id === 5 || id === 7) v = num();
          else { skip(w); }
          return true;
        });
        vals.push(v);
      } else if (id === 5) size = num();
      else return false;
      return true;
    });
    const want = WANT[name];
    if (want) out[name] = at.map(([a, b]) => { p = a; return shape(b, size, keys, vals, want); });
    p = end;
    return true;
  });
  return out;

  function shape(end: number, size: number, keys: string[], vals: (string | number)[], want: string[]): Shape {
    const s: Shape = { kind: 0, type: 0, parts: [], tags: {} };
    fields(end, (id) => {
      if (id === 3) s.type = num();
      else if (id === 2) { const stop = num() + p; while (p < stop) { const k = keys[num()], v = vals[num()]; if (want.includes(k)) s.tags[k] = v; } }
      else if (id === 4) {
        const stop = num() + p;
        let x = 0, y = 0, now: number[] = [];
        const flush = () => { if (now.length) s.parts.push(Float32Array.from(now)); now = []; };
        while (p < stop) {
          const c = num(), does = c & 7;
          let n = c >> 3;
          if (does === 7) { if (now.length) now.push(now[0], now[1]); continue; }
          while (n-- > 0) {
            const a = num(), b = num();
            x += (a >>> 1) ^ -(a & 1); y += (b >>> 1) ^ -(b & 1);
            if (does === 1) flush();
            now.push(x / size, y / size);
          }
        }
        flush();
      } else return false;
      return true;
    });
    return s;
  }
}

// ---- Measures. At zoom 0 the whole world is a square of 512 px, and each step is twice as large. ----

export type Spot = { lat: number; lon: number };
export const SIDE = 512, CLOSEST = 14, MAX = 18, MIN = 1.2;
/** A spot on the world square, 0 to 1. */
export const onSquare = (s: Spot) => { const r = Math.sin((Math.max(-85, Math.min(85, s.lat)) * Math.PI) / 180); return { x: s.lon / 360 + 0.5, y: 0.5 - Math.log((1 + r) / (1 - r)) / (4 * Math.PI) }; };
export const offSquare = (x: number, y: number): Spot => ({ lat: (Math.atan(Math.sinh(Math.PI * (1 - 2 * y))) * 180) / Math.PI, lon: (((x % 1) + 1) % 1) * 360 - 180 });

/** Kilometres. */
export function far(a: Spot, b: Spot) {
  const r = Math.PI / 180, dl = ((a.lon - b.lon + 540) % 360) - 180;
  return 6371 * Math.hypot((a.lat - b.lat) * r, dl * r * Math.cos(((a.lat + b.lat) / 2) * r));
}

/** The middle and the zoom that show all of them, with room round them. One alone is shown from close by. */
export function fit(spots: Spot[], width: number, height: number, room = 90, closest = 15): { x: number; y: number; zoom: number } | null {
  if (!spots.length) return null;
  const at = spots.map(onSquare), xs = at.map((p) => p.x), ys = at.map((p) => p.y);
  const [a, b, c, d] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
  const zoom = Math.min(Math.log2(Math.max(40, width - 2 * room) / SIDE / Math.max(b - a, 1e-9)), Math.log2(Math.max(40, height - 2 * room) / SIDE / Math.max(d - c, 1e-9)), closest);
  return { x: (a + b) / 2, y: (c + d) / 2, zoom: Math.max(MIN, zoom) };
}

/** The squares that show, the middle ones first. `z` is how finely it is cut. */
export function squares(x: number, y: number, zoom: number, width: number, height: number, z: number) {
  const n = 2 ** z, side = SIDE * 2 ** (zoom - z), out: { z: number; x: number; y: number; /** where its corner is on the screen */ left: number; top: number; side: number; d: number }[] = [];
  const [x0, y0] = [x * n * side - width / 2, y * n * side - height / 2];
  for (let i = Math.floor(x0 / side); i * side < x0 + width; i++) for (let j = Math.max(0, Math.floor(y0 / side)); j < n && j * side < y0 + height; j++) {
    const left = i * side - x0, top = j * side - y0;
    out.push({ z, x: ((i % n) + n) % n, y: j, left, top, side, d: Math.hypot(left + side / 2 - width / 2, top + side / 2 - height / 2) });
  }
  return out.sort((a, b) => a.d - b.d);
}

/** Pins that would lie on each other become one. `at` is where each stands on the screen. The first of a group keeps the place. */
export function groups<T extends { left: number; top: number }>(pins: T[], near = 44): T[][] {
  const out: T[][] = [];
  for (const p of pins) {
    const g = out.find((g) => Math.hypot(g[0].left - p.left, g[0].top - p.top) < near);
    if (g) g.push(p); else out.push([p]);
  }
  return out;
}

// Reads the small files of scripts/exercises/pack.mjs, which also says how each array was made small.

export type Sex = "male" | "female";
export type Vec3 = [number, number, number];
export interface Framing { center: Vec3; from: Vec3; height: number; width: number; radius?: number }
export interface Header { counts: number[]; colors: number[] }
export interface ClipHeader extends Header {
  rig: string;
  fps: number;
  steps: number[][];
  paths: Record<string, string>;
  offsets?: string[];
  timings?: Record<string, string>;
  overheadSwitch?: string;
  prop?: string;
  propJoints?: string[];
  stationary?: string;
  /** Machines that stand still: name, place, and turn as a quaternion. */
  pieces?: [string, number, number, number, number, number, number, number][];
  /** Machine parts that move as they are. Their places are in `<path>Rigid`. */
  rigid?: string[];
  parts?: number[][];
  /** Height of a water surface. */
  water?: number;
  shadows?: [number, number, number, number][];
  camera: Framing;
  guides?: Record<string, Framing>;
}
export interface RigHeader extends Header { joints: string[] }

type Numbers = Float32Array | Uint16Array | Uint8Array;
/** [kind, values, bytes, width, low, step], see pack.mjs. */
type Code = [string, number, number, number?, number[]?, number[]?];

export class Asset<H extends Header = Header> {
  readonly header: H;
  private readonly arrays: Record<string, Numbers>;
  constructor(header: H, arrays: Record<string, Numbers>) { this.header = header; this.arrays = arrays; }
  has(key: string) { return key in this.arrays; }
  array<T extends Numbers>(key: string, _type: abstract new (...a: never[]) => T): T {
    const a = this.arrays[key];
    if (!a) throw new Error(`Missing part "${key}"`);
    return a as T;
  }
  floats(key: string) { return this.array(key, Float32Array); }
}

/** The rows of whole numbers again, from the differences that stand column by column, low bytes first. */
function unfold(b: Uint8Array, n: number, w: number) {
  const out = new Uint16Array(n), h = n / w;
  for (let c = 0, k = 0; c < w; c++) for (let r = 0, v = 0; r < h; r++, k++) {
    v = (v + b[k] + (b[n + k] << 8)) & 0xffff;
    out[r * w + c] = v;
  }
  return out;
}

export function unpack([kind, n, , w = 1, low = [], step = []]: Code, b: Uint8Array): Numbers {
  if (kind === "d") return unfold(b, n, w);
  if (kind === "q") {
    const i = unfold(b, n, w), out = new Float32Array(n);
    for (let k = 0; k < n; k++) out[k] = low[k % w] + i[k] * step[k % w];
    return out;
  }
  if (kind === "n") {
    const i = new Int8Array(b.buffer, b.byteOffset, n), out = new Float32Array(n), h = n / 3;
    for (let k = 0; k < n; k++) out[k] = i[(k % 3) * h + Math.floor(k / 3)] / 127;
    return out;
  }
  if (kind === "pose") {
    const i = new Int16Array(unfold(b, (n / 12) * 7, 7 * w).buffer), out = new Float32Array(n);
    for (let k = 0, p = 0; k < n; k += 12, p += 7) {
      const s = 1 / Math.hypot(i[p], i[p + 1], i[p + 2], i[p + 3]);
      const x = i[p] * s, y = i[p + 1] * s, z = i[p + 2] * s, q = i[p + 3] * s;
      out[k] = 1 - 2 * (y * y + z * z); out[k + 1] = 2 * (x * y - z * q); out[k + 2] = 2 * (x * z + y * q); out[k + 3] = i[p + 4] / 8192;
      out[k + 4] = 2 * (x * y + z * q); out[k + 5] = 1 - 2 * (x * x + z * z); out[k + 6] = 2 * (y * z - x * q); out[k + 7] = i[p + 5] / 8192;
      out[k + 8] = 2 * (x * z - y * q); out[k + 9] = 2 * (y * z + x * q); out[k + 10] = 1 - 2 * (x * x + y * y); out[k + 11] = i[p + 6] / 8192;
    }
    return out;
  }
  const whole = b.slice().buffer; // a view must start on an even place
  return kind === "f4" ? new Float32Array(whole) : kind === "u2" ? new Uint16Array(whole) : new Uint8Array(whole);
}

type Head = { parts: Record<string, { header: Header; layout: Record<string, Code | string> }> };
export type Get = (file: string) => Promise<Uint8Array>;

async function open<T>(b: Uint8Array): Promise<[T, Uint8Array]> {
  const n = new DataView(b.buffer, b.byteOffset).getUint32(0, true);
  return [JSON.parse(new TextDecoder().decode(b.subarray(4, 4 + n))), b.subarray(4 + n)];
}

/** Fetches exercises, and keeps the bodies and what many exercises share. */
export class Library {
  private readonly shared = new Map<string, Promise<Numbers>>();
  private readonly rigs = new Map<string, Promise<Record<string, Asset>>>();
  private readonly get: Get;
  constructor(get: Get) { this.get = get; }

  /** All parts of one file: "male", "female" and "t:<name>" of an exercise. */
  async parts(id: string) {
    const [head, body] = await open<Head>(await this.get(`${id}.bin`)), out: Record<string, Asset> = {};
    let at = 0;
    const jobs: Promise<void>[] = [];
    for (const [name, { header, layout }] of Object.entries(head.parts)) {
      const arrays: Record<string, Numbers> = {};
      for (const [k, code] of Object.entries(layout)) {
        if (typeof code === "string") jobs.push(this.one(code).then((a) => { arrays[k] = a; }));
        else { arrays[k] = unpack(code, body.subarray(at, at + code[2])); at += code[2]; }
      }
      out[name] = new Asset(header, arrays);
    }
    await Promise.all(jobs);
    return out;
  }
  async rig(name: string) {
    return (await this.once(this.rigs, name, () => this.parts(`rig-${name}`))).rig as Asset<RigHeader>;
  }
  private one(sum: string) {
    return this.once(this.shared, sum, async () => { const [code, b] = await open<Code>(await this.get(`s/${sum}.bin`)); return unpack(code, b); });
  }
  private once<T>(all: Map<string, Promise<T>>, key: string, make: () => Promise<T>) {
    let p = all.get(key);
    if (!p) { p = make(); p.catch(() => all.delete(key)); all.set(key, p); } // one that failed may be tried again
    return p;
  }
}

/** From the app's own files. */
export const web = (base: string): Get => async (file) => {
  const r = await fetch(`${base}/${file}`);
  if (!r.ok || !r.body) throw new Error(`${r.status} for ${file}`);
  return new Uint8Array(await new Response(r.body.pipeThrough(new DecompressionStream("gzip"))).arrayBuffer());
};

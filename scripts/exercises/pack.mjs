// Makes the 3D exercises small: 295 MB of github.com/cihataykas/talktofit-3d-exercises (MIT, commit bb23e63e) become about 35 MB in static/gym,
// and the list of names in src/lib/gym/exercises.json. The app reads them with src/lib/gym/body/asset.ts.
//   git clone https://github.com/cihataykas/talktofit-3d-exercises.git /tmp/x && node scripts/exercises/pack.mjs /tmp/x/data
//
// A file is gzip of: uint32 length of a JSON, the JSON, then its arrays. The JSON is { parts: { name: { header, layout } } }, and `layout` says
// of each array how it was made small: [kind, values, bytes, width, low and step per column]. Arrays that two exercises share stand in a file
// of their own, `s/<sum>.bin`, and the layout holds only its name.
//   raw   as it was, "f4", "u2" or "u1"
//   q     whole numbers of 16 bits between the lowest and the highest of each column
//   pose  joints that only turn and move: a quaternion and a place, 7 numbers in place of 12
//   n     directions, 3 bytes in place of 12
//   d     whole numbers, each as the difference to the one before
import fs from "node:fs";
import path from "node:path";
import { createHash } from "node:crypto";
import { gzipSync } from "node:zlib";

const from = path.resolve(process.argv[2]), root = path.resolve(import.meta.dirname, "../.."), to = path.join(root, "static/gym");
const json = (f) => JSON.parse(fs.readFileSync(path.join(from, f), "utf8"));
const bytes = (f) => { const b = fs.readFileSync(path.join(from, f)); return new Uint8Array(b.buffer.slice(b.byteOffset, b.byteOffset + b.length)); };
const floats = (b) => new Float32Array(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength));

/** The difference to the row above, column by column, first all low bytes and then all high ones: gzip likes that most. */
function fold(rows, w) {
  const n = rows.length, h = n / w, out = new Uint8Array(n * 2);
  for (let c = 0, k = 0; c < w; c++) for (let r = 0, was = 0; r < h; r++, k++) {
    const v = rows[r * w + c], d = (v - was) & 0xffff;
    was = v; out[k] = d & 255; out[n + k] = d >> 8;
  }
  return out;
}
const short = (x) => Number(x.toPrecision(8));
function q(b, w) {
  const a = floats(b), low = Array(w).fill(Infinity), high = Array(w).fill(-Infinity);
  a.forEach((v, i) => { low[i % w] = Math.min(low[i % w], v); high[i % w] = Math.max(high[i % w], v); });
  const step = low.map((l, c) => short((high[c] - l) / 65535 || 1)), lo = low.map((l) => short(l || 0));
  return { code: ["q", a.length, 0, w, a.length ? lo : [], a.length ? step : []], data: fold(Array.from(a, (v, i) => Math.max(0, Math.min(65535, Math.round((v - lo[i % w]) / step[i % w])))), w) };
}
/** Shepperd's way from a turned frame to a quaternion, on the same side as the one before. */
function pose(b, joints) {
  const m = floats(b), n = m.length / 12, rows = new Array(n * 7);
  for (let i = 0; i < n; i++) {
    const [a, d, e, , f, g, h, , k, l, o] = m.subarray(12 * i, 12 * i + 12), t = a + g + o;
    let x, y, z, w;
    if (t > 0) { const s = 2 * Math.sqrt(1 + t); w = s / 4; x = (l - h) / s; y = (e - k) / s; z = (f - d) / s; }
    else if (a > g && a > o) { const s = 2 * Math.sqrt(1 + a - g - o); x = s / 4; w = (l - h) / s; y = (d + f) / s; z = (e + k) / s; }
    else if (g > o) { const s = 2 * Math.sqrt(1 + g - a - o); y = s / 4; w = (e - k) / s; x = (d + f) / s; z = (h + l) / s; }
    else { const s = 2 * Math.sqrt(1 + o - a - g); z = s / 4; w = (f - d) / s; x = (e + k) / s; y = (h + l) / s; }
    const now = [x, y, z, w].map((v) => Math.round(v * 32000)), p = 7 * (i - joints);
    if (p >= 0 && now[0] * rows[p] + now[1] * rows[p + 1] + now[2] * rows[p + 2] + now[3] * rows[p + 3] < 0) for (let c = 0; c < 4; c++) now[c] = -now[c];
    for (let c = 0; c < 4; c++) rows[7 * i + c] = now[c];
    for (let c = 0; c < 3; c++) {
      const v = Math.round(m[12 * i + 4 * c + 3] * 8192);
      if (Math.abs(v) > 32767) throw new Error("a joint is over 4 m away");
      rows[7 * i + 4 + c] = v;
    }
  }
  return { code: ["pose", m.length, 0, joints], data: fold(rows, 7 * joints) };
}
function dirs(b) {
  const a = floats(b), n = a.length, out = new Uint8Array(n);
  a.forEach((v, i) => (out[(i % 3) * (n / 3) + Math.floor(i / 3)] = Math.round(v * 127) & 255));
  return { code: ["n", n, 0], data: out };
}
const diff = (b, w) => { const a = new Uint16Array(b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength)); return { code: ["d", a.length, 0, w], data: fold(a, w) }; };
const raw = (b, type) => ({ code: [type, b.length / +type[1], 0], data: b });

const rigs = Object.fromEntries(fs.readdirSync(path.join(from, "rigs")).filter((f) => f.endsWith(".json")).map((f) => [f.slice(0, -5), json(`rigs/${f}`)]));
function readClip(name) {
  const b = bytes(`clips/${name}.bin`), start = new DataView(b.buffer).getUint32(4, true), header = JSON.parse(new TextDecoder().decode(b.subarray(8, start)));
  const joints = rigs[header.rig].joints.length, paths = new Set(Object.values(header.paths)), offsets = new Set((header.offsets ?? []).flatMap((o) => [o, `${o}Ramp`]));
  const times = new Set(["depth", ...Object.values(header.timings ?? {})]), arrays = {};
  for (const [k, [o, n]] of Object.entries(header.layout)) {
    const part = b.slice(start + o, start + o + n);
    arrays[k] = paths.has(k) ? pose(part, joints) : offsets.has(k) ? q(part, 12 * joints) : times.has(k) ? raw(part, "f4")
      : /^(.*)(Bar|Parts|Rigid)$/.test(k) && paths.has(k.replace(/(Bar|Parts|Rigid)$/, "")) ? q(part, k.endsWith("Bar") ? 3 : k.endsWith("Parts") ? 6 * header.parts.filter((p) => p.length === 4).length : 7 * header.rigid.length)
      : diff(part, 1);
  }
  const { layout, rigHash, ...rest } = header;
  return { header: rest, arrays };
}
function readPair(folder, name, make) {
  const { layout, ...header } = json(`${folder}/${name}.json`), b = bytes(`${folder}/${name}.bin`);
  return { header, arrays: Object.fromEntries(Object.entries(layout).map(([k, [o, n]]) => [k, make(k, b.slice(o, o + n))])) };
}
const tool = (name) => readPair("equipment", name, (k, b) => (k === "positions" ? q(b, 3) : k === "normals" ? dirs(b) : diff(b, 3)));
const rig = (name) => readPair("rigs", name, (k, b) => (k === "bind" ? q(b, 4) : k === "spans" || k === "bones" ? raw(b, "u1") : diff(b, k === "indices" ? 3 : k === "uv" ? 2 : 1)));

const catalog = json("catalog.json"), exercises = [];
const sumOf = (a) => createHash("sha256").update(JSON.stringify(a.code)).update(a.data).digest("hex").slice(0, 12);
for (const e of catalog) {
  const parts = {}, need = new Set();
  for (const sex of ["male", "female"]) {
    const c = (parts[sex] = readClip(`${e.id}-${sex}`)), h = c.header;
    for (const n of [h.prop, h.stationary, ...(h.pieces ?? []).map((p) => p[0]), ...(h.rigid ?? [])]) if (n) need.add(n);
  }
  for (const n of need) parts[`t:${n}`] = tool(n);
  exercises.push([e.id, parts]);
}
for (const n of Object.keys(rigs)) exercises.push([`rig-${n}`, { rig: rig(n) }]);

// What more than one file holds goes out into a file of its own.
const seen = new Map();
for (const [id, parts] of exercises) for (const p of Object.values(parts)) for (const a of Object.values(p.arrays)) {
  a.sum = sumOf(a);
  if (!seen.has(a.sum)) seen.set(a.sum, new Set());
  seen.get(a.sum).add(id);
}
fs.rmSync(to, { recursive: true, force: true });
fs.mkdirSync(path.join(to, "s"), { recursive: true });
let total = 0;
const write = (f, head, datas) => {
  const h = Buffer.from(JSON.stringify(head)), n = Buffer.alloc(4);
  n.writeUInt32LE(h.length);
  const z = gzipSync(Buffer.concat([n, h, ...datas]), { level: 9 });
  z[9] = 255; // no name of the system that made it: the same bytes on each computer
  total += z.length;
  fs.writeFileSync(path.join(to, f), z);
};
const shared = new Set();
for (const [id, parts] of exercises) {
  const head = { parts: {} }, datas = [], own = new Set();
  for (const [name, p] of Object.entries(parts)) {
    const layout = {};
    for (const [k, a] of Object.entries(p.arrays)) {
      const code = [...a.code];
      code[2] = a.data.length;
      const apart = seen.get(a.sum).size > 1 && a.data.length > 1500; // a small one costs more as a file
      if (apart) {
        layout[k] = a.sum;
        if (!shared.has(a.sum)) { shared.add(a.sum); write(`s/${a.sum}.bin`, code, [a.data]); }
      } else { layout[k] = code; datas.push(a.data); }
    }
    head.parts[name] = { header: p.header, layout };
  }
  write(`${id}.bin`, head, datas);
}
for (const s of ["male", "female"]) fs.copyFileSync(path.join(from, "skins", `${s}.jpg`), path.join(to, `${s}.jpg`));
// The list: a name, its muscles by number with how hard they work, and the mistakes. In the order of the library, which goes by kind.
const muscles = [...new Set(catalog.flatMap((e) => e.muscles.map((m) => m.name)))];
fs.writeFileSync(path.join(root, "src/lib/gym/exercises.json"), JSON.stringify({ muscles, all: catalog.map((e) => [e.id, e.name, e.muscles.flatMap((m) => [muscles.indexOf(m.name), m.share]), e.mistakes.map((m) => [m.id, m.region, m.label]), e.set[0]]) }).replace(/\],\["/g, '],\n["') + "\n");
console.log(`${exercises.length} files, ${shared.size} shared parts, ${(total / 1e6).toFixed(1)} MB`);

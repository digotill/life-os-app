// A made-up Google Takeout for the checks of the review: zips with pictures that nobody took. No package: a picture is a PNG of hills under
// a sun, a zip only stores. `hills(seed, w, h, soft)` gives the same picture for the same seed, in any size.
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";

const TABLE = Array.from({ length: 256 }, (_, n) => { for (let k = 0; k < 8; k++) n = n & 1 ? (n >>> 1) ^ 0xedb88320 : n >>> 1; return n >>> 0; });
const crc = (b) => { let c = ~0; for (const x of b) c = TABLE[(c ^ x) & 255] ^ (c >>> 8); return ~c >>> 0; };
const u16 = (...n) => Buffer.from(n.flatMap((x) => [x & 255, (x >> 8) & 255])), u32 = (...n) => Buffer.concat(n.map((x) => { const b = Buffer.alloc(4); b.writeUInt32LE(x >>> 0); return b; }));

/** `soft` 0 is sharp, 1 has no edges. */
export function hills(seed, w = 640, h = 480, soft = 0) {
  const r = (k) => { const x = Math.sin(seed * 12.9898 + k * 78.233) * 43758.5453; return x - Math.floor(x); };
  const sun = [0.2 + r(1) * 0.6, 0.15 + r(2) * 0.25, 0.06 + r(3) * 0.08], edge = 0.004 + soft * 0.12, tint = [0, 1, 2].map((k) => 90 + r(4 + k) * 150);
  const top = (x) => 0.55 + 0.16 * Math.sin(x * (4 + r(7) * 9) + r(8) * 6) + 0.1 * Math.sin(x * (11 + r(9) * 12) + r(10) * 6);
  const raw = Buffer.alloc((w * 3 + 1) * h);
  const step = (d) => Math.min(1, Math.max(0, 0.5 + d / edge));
  for (let y = 0, at = 0; y < h; y++) { at++; for (let x = 0; x < w; x++) {
    const u = x / w, v = y / h, hill = step(v - top(u)), disc = step(sun[2] - Math.hypot(u - sun[0], (v - sun[1]) * 0.75)), grass = soft ? 0 : ((x * 7919 + y * 104729) % 23) - 11;
    for (let k = 0; k < 3; k++) { const sky = tint[k] * (1 - v * 0.4), a = sky + (250 - sky) * disc; raw[at++] = Math.min(255, Math.max(0, a + (tint[(k + 1) % 3] * 0.35 + grass - a) * hill)); }
  } }
  const part = (t, d) => { const b = Buffer.concat([Buffer.from(t), d]), n = Buffer.alloc(4), c = Buffer.alloc(4); n.writeUInt32BE(d.length); c.writeUInt32BE(crc(b)); return Buffer.concat([n, b, c]); };
  const head = Buffer.alloc(13); head.writeUInt32BE(w); head.writeUInt32BE(h, 4); head[8] = 8; head[9] = 2;
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), part("IHDR", head), part("IDAT", zlib.deflateSync(raw, { level: 3 })), part("IEND", Buffer.alloc(0))]);
}
/** The facts beside a picture. `day` is this computer's time. */
export const facts = (title, day) => Buffer.from(JSON.stringify({ title, photoTakenTime: { timestamp: String(new Date(day.replace(" ", "T")).getTime() / 1000), formatted: "" } }));

/** A zip that only stores. All in it are from 31 December 2025, 09:08:06, as Google writes the day of the download. */
export function zip(files) {
  const time = [(9 << 11) | (8 << 5) | 3, ((2025 - 1980) << 9) | (12 << 5) | 31], body = [], list = [];
  let at = 0;
  for (const [name, data] of files) {
    const n = Buffer.from(name), same = [u16(20, 0x800, 0, ...time), u32(crc(data), data.length, data.length), u16(n.length, 0)];
    const head = Buffer.concat([u32(0x04034b50), ...same, n]);
    body.push(head, data);
    list.push(Buffer.concat([u32(0x02014b50), u16(20), ...same, u16(0, 0, 0), u32(0, at), n]));
    at += head.length + data.length;
  }
  const all = Buffer.concat(list);
  return Buffer.concat([...body, all, u32(0x06054b50), u16(0, 0, list.length, list.length), u32(all.length, at), u16(0)]);
}
/** Writes zip number `n` into Downloads. */
export const put = (downloads, n, files) => { fs.mkdirSync(downloads, { recursive: true }); fs.writeFileSync(path.join(downloads, `takeout-20260101T101010Z-1-${String(n).padStart(3, "0")}.zip`), zip(files)); };

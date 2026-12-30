// Is a crackle in the sound file itself? It reads the files, plays nothing and changes nothing.
//   node scripts/dev/sound-check.mjs <folder or file> [ffmpeg]
// Ten pieces of 30 s of each file. "over": samples past full scale, which clip at 100%. "top": the share of samples right at
// full scale; more than a few in 100,000 say it was clipped before it was saved. "clicks": sudden jumps in a minute (a clean piece has about 0, a record player or a fire has many).
// "bass": the share of the power under 150 Hz, which small speakers can't play loud.
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const [at, ff = "ffmpeg"] = process.argv.slice(2);
const RATE = 48000, SECS = 30, PIECES = 10;
const files = fs.statSync(at).isDirectory() ? fs.readdirSync(at).filter((f) => /\.(m4a|mp3|flac|wav|ogg|opus|webm)$/i.test(f)).map((f) => path.join(at, f)) : [at];

/** Counts in one piece: two channels, one after the other, as 32 bit floats. */
export function count(x) {
  const n = x.length >> 1, r = { over: 0, flat: 0, clicks: 0, peak: 0, all: 0, low: 0, n };
  const k = 1 - Math.exp((-2 * Math.PI * 150) / RATE);
  for (const side of [0, 1]) {
    let a = 0, b = 0, typical = 0, last = -1e9;
    for (let i = 2; i < n; i++) {
      const v = x[i * 2 + side], v1 = x[(i - 1) * 2 + side], v2 = x[(i - 2) * 2 + side], m = Math.abs(v);
      if (m > r.peak) r.peak = m;
      if (m > 1) r.over++;
      if (m > 0.97 && m < 1.03) r.flat++;
      a += k * (v - a); b += k * (a - b);
      r.all += v * v; r.low += b * b;
      const jump = Math.abs(v - 2 * v1 + v2); // a jump: far over what is usual in the 20 ms before
      if (i > RATE / 20 && jump > 0.004 && jump > 14 * typical && i - last > RATE / 200) { r.clicks++; last = i; }
      typical += (jump - typical) / (RATE / 50);
    }
  }
  return r;
}

for (const f of files) {
  const info = spawnSync(ff, ["-hide_banner", "-i", f], { encoding: "utf8" }).stderr ?? "";
  const [, h, m, s] = info.match(/Duration: (\d+):(\d+):([\d.]+)/) ?? [0, 0, 0, 0], long = h * 3600 + m * 60 + +s;
  const pieces = long > SECS * PIECES ? PIECES : 1, sum = { over: 0, flat: 0, clicks: 0, peak: 0, all: 0, low: 0, n: 0 }, each = [];
  for (let i = 0; i < pieces; i++) {
    const { stdout } = spawnSync(ff, ["-v", "error", "-ss", String((long * (i + 0.5)) / pieces - (pieces > 1 ? 0 : long / 2)), "-i", f, "-t", String(SECS), "-vn", "-ac", "2", "-ar", String(RATE), "-f", "f32le", "-"], { maxBuffer: 1 << 28 });
    const c = count(new Float32Array(stdout.buffer.slice(stdout.byteOffset, stdout.byteOffset + (stdout.length & ~7))));
    for (const k in sum) sum[k] = k === "peak" ? Math.max(sum.peak, c.peak) : sum[k] + c[k];
    each.push(c.clicks);
  }
  const min = sum.n / RATE / 60, db = (v) => (20 * Math.log10(v || 1e-9)).toFixed(1);
  console.log(`${path.basename(f)}  ${(long / 60).toFixed(0)} min  ${info.match(/Audio: .*/)?.[0] ?? "no sound"}
   peak ${db(sum.peak)} dB, loud ${db(Math.sqrt(sum.all / sum.n / 2))} dB, over ${sum.over}, top ${((1e5 * sum.flat) / sum.n / 2).toFixed(1)} in 100,000, clicks ${(sum.clicks / min).toFixed(0)} a minute (${each}), bass ${Math.round((100 * sum.low) / sum.all)}%`);
}

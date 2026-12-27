// A QR picture of a short text: bytes, error level M, versions 1 to 6, so up to 106 bytes.
// shortcut: always mask 0, pick the best of the 8 masks if a phone ever has trouble reading one.
const EC = [10, 16, 26, 18, 24, 16], BLOCKS = [1, 1, 1, 2, 2, 4], DATA = [16, 28, 44, 64, 86, 108]; // per block, blocks, data bytes
const FORMAT = "101010000010010"; // level M, mask 0

const EXP: number[] = [], LOG: number[] = [];
for (let i = 0, x = 1; i < 255; i++) { EXP[i] = EXP[i + 255] = x; LOG[x] = i; x <<= 1; if (x & 256) x ^= 0x11d; }
const mul = (a: number, b: number) => (a && b ? EXP[LOG[a] + LOG[b]] : 0);

/** The `n` error bytes of a block (Reed-Solomon). */
export function ecc(data: number[], n: number): number[] {
  let gen = [1];
  for (let i = 0; i < n; i++) { const next = [...gen, 0]; gen.forEach((g, j) => (next[j + 1] ^= mul(g, EXP[i]))); gen = next; }
  const r = [...data, ...Array(n).fill(0)];
  for (let i = 0; i < data.length; i++) { const f = r[i]; if (f) gen.forEach((g, j) => (r[i + j] ^= mul(g, f))); }
  return r.slice(data.length);
}

/** Rows of squares, true is dark. null: too long. */
export function qr(text: string): boolean[][] | null {
  const bytes = [...new TextEncoder().encode(text)];
  const v = DATA.findIndex((d) => bytes.length <= d - 2);
  if (v < 0) return null;
  // Mode 4 (bytes), the length, the text, the end mark: everything sits half a byte along.
  const half = [4, bytes.length >> 4, bytes.length & 15, ...bytes.flatMap((b) => [b >> 4, b & 15]), 0];
  const words = Array.from({ length: half.length / 2 }, (_, i) => (half[2 * i] << 4) | half[2 * i + 1]);
  for (let pad = 236; words.length < DATA[v]; pad ^= 236 ^ 17) words.push(pad);
  const per = DATA[v] / BLOCKS[v];
  const blocks = Array.from({ length: BLOCKS[v] }, (_, b) => words.slice(b * per, (b + 1) * per));
  const errors = blocks.map((b) => ecc(b, EC[v]));
  const out = [...Array(per).keys()].flatMap((i) => blocks.map((b) => b[i])).concat([...Array(EC[v]).keys()].flatMap((i) => errors.map((e) => e[i])));

  const size = 21 + 4 * v;
  const m: (boolean | undefined)[][] = Array.from({ length: size }, () => Array(size));
  const square = (row: number, col: number, r: number, light: number[]) => { // rings around a middle
    for (let y = -r; y <= r; y++) for (let x = -r; x <= r; x++) if (m[row + y] && col + x >= 0 && col + x < size) m[row + y][col + x] = !light.includes(Math.max(Math.abs(x), Math.abs(y)));
  };
  for (let i = 0; i < size; i++) m[6][i] = m[i][6] = i % 2 === 0;
  for (const [r, c] of [[3, 3], [3, size - 4], [size - 4, 3]]) square(r, c, 4, [2, 4]);
  if (v) square(size - 7, size - 7, 2, [1]);
  for (let i = 0; i < 15; i++) { // the format, twice, highest bit first
    const on = FORMAT[i] === "1";
    if (i < 8) m[8][i < 6 ? i : i + 1] = on; else m[i === 8 ? 7 : 14 - i][8] = on;
    if (i < 7) m[size - 1 - i][8] = on; else m[8][size - 15 + i] = on;
  }
  m[size - 8][8] = true;

  let bit = 0, up = true;
  for (let right = size - 1; right > 0; right -= 2, up = !up) {
    if (right === 6) right = 5;
    for (let i = 0; i < size; i++) for (const col of [right, right - 1]) {
      const row = up ? size - 1 - i : i;
      if (m[row][col] !== undefined) continue;
      const on = (((out[bit >> 3] ?? 0) >> (7 - (bit & 7))) & 1) === 1;
      m[row][col] = on !== ((row + col) % 2 === 0);
      bit++;
    }
  }
  return m as boolean[][];
}

/** The dark squares as one SVG path, `size` squares wide. */
export function qrPath(text: string): { size: number; d: string } | null {
  const m = qr(text);
  return m && { size: m.length, d: m.flatMap((row, y) => row.map((on, x) => (on ? `M${x} ${y}h1v1h-1z` : ""))).join("") };
}

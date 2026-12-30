// The stage of Music > Lyrics: it draws one picture for a second of the song. It keeps nothing of the picture before, so a pause, a jump
// in the song and a film of it are the same work.
import type { Colour } from "../tint-logic";
import { looks, rgb, type Look } from "./colours";
import { back, cornersOf, follow, hold, jointOf, kindsOf, legible, put as join, RIM, sceneOf, WIDTHS, type Cam, type Face, type Hole, type Joint, type Kind, type Put, type Rim, type Scene, type Spot, type Tools } from "./scene";
import { FX, pose, smooth, wayOf, type Letter, type Pose } from "./motion";
import { FULL, GROUND, LETTER, PIECE } from "./shade";
import { chance, lineAt, type Line } from "./words";

const FAMILY = { heavy: `"Lyrics Heavy"`, soft: `"Instrument Serif"` }, REST = `, "Segoe UI", "Yu Gothic UI", "Malgun Gothic", "Microsoft YaHei UI", system-ui, sans-serif`;
const font = (f: Face, px: number) => (f.kind === "heavy" ? `${f.weight} ${WIDTHS[f.wide]} ${px}px ${FAMILY.heavy}${REST}` : `italic 400 ${px}px ${FAMILY.soft}${REST}`);
/** What has to be read before the first line can be drawn. */
export const FACES = [`900 40px ${FAMILY.heavy}`, `italic 400 40px ${FAMILY.soft}`];

const FLOATS = 24, MOST = 1100, BROAD = 2048;
type Glyph = Letter & { u: number[]; hw: number; hh: number; /** the size of its letters in the picture */ px: number; spot: Spot };
type Shown = { glyphs: Glyph[]; pic: WebGLTexture };

export type Player = { lines: Line[]; colours: readonly [Colour, Colour]; calm: boolean; /** only these ways to stand, and how often it dives: for a film */ only?: Kind[]; dive?: number };

export function stage(canvas: HTMLCanvasElement) {
  const gl = canvas.getContext("webgl2", { alpha: false, antialias: false, depth: false, stencil: false, powerPreference: "low-power", desynchronized: false });
  if (!gl) return;
  const G = gl, ink = new OffscreenCanvas(8, 8), pen = ink.getContext("2d")!;
  let now: Player = { lines: [], colours: [{ l: 0.4, c: 0.12, h: 9 }, { l: 0.5, c: 0.1, h: 70 }], calm: false };
  let palettes = looks(now.colours), was = palettes, changed = -9, dyed = false, kept = new Map<number, Shown>(), W = 1, H = 1, /** so much of the height is in sight */ F = 1, rim = RIM, beside = 0, menu = 0, ticked = 0, room = 1, stopped = false;
  let P: Record<"ground" | "piece", { p: WebGLProgram; u: (n: string) => WebGLUniformLocation | null }>, buffer: WebGLBuffer, none: WebGLVertexArrayObject, pieces: WebGLVertexArrayObject;
  const data = new Float32Array(FLOATS * MOST);

  function program(v: string, f: string) {
    const p = G.createProgram()!;
    for (const [kind, text] of [[G.VERTEX_SHADER, v], [G.FRAGMENT_SHADER, f]] as const) { const s = G.createShader(kind)!; G.shaderSource(s, text); G.compileShader(s); G.attachShader(p, s); }
    G.linkProgram(p);
    if (!G.getProgramParameter(p, G.LINK_STATUS) && !G.isContextLost()) throw new Error(G.getAttachedShaders(p)!.map((s) => G.getShaderInfoLog(s)).join("\n") + G.getProgramInfoLog(p));
    const at = new Map<string, WebGLUniformLocation | null>();
    return { p, u: (n: string) => { if (!at.has(n)) at.set(n, G.getUniformLocation(p, n)); return at.get(n)!; } };
  }
  const picture = (filter: number, small_: number) => {
    const t = G.createTexture()!;
    G.bindTexture(G.TEXTURE_2D, t);
    for (const [k, v] of [[G.TEXTURE_WRAP_S, G.CLAMP_TO_EDGE], [G.TEXTURE_WRAP_T, G.CLAMP_TO_EDGE], [G.TEXTURE_MAG_FILTER, filter], [G.TEXTURE_MIN_FILTER, small_]]) G.texParameteri(G.TEXTURE_2D, k, v);
    return t;
  };
  function begin() {
    P = { ground: program(FULL, GROUND), piece: program(PIECE, LETTER) };
    none = G.createVertexArray()!; pieces = G.createVertexArray()!; buffer = G.createBuffer()!;
    G.bindVertexArray(pieces); G.bindBuffer(G.ARRAY_BUFFER, buffer); G.bufferData(G.ARRAY_BUFFER, data.byteLength, G.DYNAMIC_DRAW);
    for (let i = 0; i < 6; i++) { G.enableVertexAttribArray(i); G.vertexAttribPointer(i, 4, G.FLOAT, false, FLOATS * 4, i * 16); G.vertexAttribDivisor(i, 1); }
    G.pixelStorei(G.UNPACK_ALIGNMENT, 1);
    kept = new Map();
  }
  begin();
  // The graphics chip can lose everything, such as after sleep. All of it is made again.
  const lost = (e: Event) => e.preventDefault(), again = () => { if (!stopped) begin(); };
  canvas.addEventListener("webglcontextlost", lost);
  canvas.addEventListener("webglcontextrestored", again);

  const measure = (text: string, f: Face) => { pen.font = font(f, 100); return pen.measureText(text).width / 100; };
  /** The largest round hole of each letter, found in a small picture of it: what cannot be reached from outside, and how far its middle is from its edge. */
  const holes = new Map<string, Hole | null>();
  function holeOf(g: string, f: Face): Hole | null {
    const key = `${g}${f.kind}${f.wide}${f.weight}`, had = holes.get(key);
    if (had !== undefined) return had;
    const n = 150, c = new OffscreenCanvas(n, n), p = c.getContext("2d", { willReadFrequently: true })!;
    p.font = font(f, 100); p.fillText(g, 20, 105);
    const d = p.getImageData(0, 0, n, n).data, open = new Uint8Array(n * n), todo = [0];
    open[0] = 1;
    while (todo.length) { const i = todo.pop()!, x = i % n; for (const j of [x ? i - 1 : -1, x < n - 1 ? i + 1 : -1, i - n, i + n]) if (j >= 0 && j < n * n && !open[j] && d[j * 4 + 3] < 128) { open[j] = 1; todo.push(j); } }
    const far = new Float32Array(n * n);
    for (let i = n; i < n * n - n; i++) far[i] = open[i] || d[i * 4 + 3] >= 128 ? 0 : 1e3;
    for (let i = n + 1; i < n * n; i++) far[i] = Math.min(far[i], far[i - 1] + 1, far[i - n] + 1, far[i - n - 1] + 1.41, far[i - n + 1] + 1.41);
    let best = 0;
    for (let i = n * n - n - 2; i >= n; i--) { far[i] = Math.min(far[i], far[i + 1] + 1, far[i + n] + 1, far[i + n + 1] + 1.41, far[i + n - 1] + 1.41); if (far[i] > far[best]) best = i; }
    const h = far[best] > 3 ? { x: (best % n + 0.5 - 20) / 100, y: (Math.floor(best / n) + 0.5 - 105) / 100, r: far[best] / 100 } : null;
    holes.set(key, h);
    return h;
  }
  const tools: Tools = {
    measure,
    hole(text, f) {
      let best: Hole | undefined;
      letters(text).forEach((g, k, all) => { const h = /[abdegopqABDOPQR04689]/.test(g) ? holeOf(g, f) : null; if (h && (!best || h.r > best.r)) best = { x: h.x + measure(all.slice(0, k + 1).join(""), f) - measure(g, f), y: h.y, r: h.r, k }; });
      return best;
    },
  };
  const letters = (text: string) => {
    if (/[\p{Script=Arabic}\p{Script=Hebrew}\p{Script=Devanagari}\p{Script=Bengali}\p{Script=Tamil}\p{Script=Thai}]/u.test(text)) return [text]; // their letters hang together
    return typeof Intl.Segmenter === "undefined" ? [...text] : [...new Intl.Segmenter().segment(text)].map((s) => s.segment);
  };

  // ---- The world: the lines, each with its own place seen from the one before ----

  let kinds: Kind[] = [], scenes: (Scene | undefined)[] = [], joints: (Joint | undefined)[] = [];
  const bare = () => { for (const s of kept.values()) G.deleteTexture(s.pic); kept.clear(); }, empty = () => { bare(); scenes = []; joints = []; };
  /** A line that is too long for the way it should stand on a stage of this shape stands in rows, where its letters are larger. */
  const LEAST = 0.046;
  function laid(l: Line, kind: Kind): Scene {
    const of = (k: Kind) => sceneOf(l, k, W / F, tools, now.calm, rim), s = of(kind);
    return legible(s) >= LEAST ? s : [s, of("stack"), of("poster")].reduce((a, b) => (legible(b) > legible(a) ? b : a));
  }
  function scene(i: number): Scene {
    if (scenes[i]) return scenes[i]!;
    const l = now.lines[i], s = laid(l, now.calm ? "poster" : kinds[i]), v = s.views[0], before = now.lines[i - 1];
    // It sets off as soon as the last word of the line before was read.
    v.at = i ? Math.min(v.at, Math.max(l.words[0].at - 0.66, before.words.at(-1)!.at + 0.24)) : l.from - 1;
    v.dur = now.calm ? 1.6 : i ? 0.95 : 0.5;
    return (scenes[i] = s);
  }
  /** Where line `i + 1` lies, seen from line `i`. */
  function joint(i: number): Joint {
    if (joints[i]) return joints[i]!;
    const l = now.lines[i + 1], dive = now.lines[i].name && i ? 0 : now.dive ?? (l.bright && !now.lines[i].bright ? 0.9 : i && joints[i - 1]?.dive ? 0 : 0.45);
    const j = jointOf(scene(i), scene(i + 1), l.words.map((w) => w.text).join(" ") + i, tools, { dive, calm: now.calm });
    if (!j.dive && !now.calm) scene(i + 1).views[0].hop = 0.22;
    return (joints[i] = j);
  }
  function from(i: number, j: number): Put {
    let p: Put = { x: 0, y: 0, a: 0, s: 1 };
    for (let k = Math.min(i, j); k < Math.max(i, j); k++) p = join(p, joint(k));
    return j < i ? back(p) : p;
  }
  function camera(t: number, i: number): Cam {
    const all = [];
    for (let j = Math.max(0, i - 2); j <= i; j++) { const p = from(i, j); for (const v of scene(j).views) all.push({ ...join(p, { x: v.x, y: v.y, a: v.a, s: 1 }), h: v.h * p.s, at: v.at, dur: v.dur, hop: v.hop }); }
    let c = follow(all, t);
    // It is held by a hand, and each word that lands gives it a small push.
    if (!now.calm) {
      c.x += c.h * 0.009 * Math.sin(t * 0.53); c.y += c.h * 0.008 * Math.sin(t * 0.71 + 1); c.a += 0.007 * Math.sin(t * 0.37 + 2);
      for (const l of [now.lines[i - 1], now.lines[i]]) for (const w of l?.words ?? []) { const u = t - w.at; if (u > 0 && u < 0.7) c.h *= 1 - (w.mean === "loud" ? 0.1 : w.small ? 0.012 : 0.026) * Math.min(1, u / 0.06) * Math.exp(-7 * u); }
    }
    // Whatever the camera does, the words that were sung stay whole in sight, until it sets off to the next line. A word pulls at it softly.
    for (let j = Math.max(0, i - 1); j <= i; j++) {
      const p = from(i, j), next = j < i ? scene(i).views[0] : undefined, stays = next ? 1 - smooth((t - next.at) / (next.dur * 0.4)) : 1, seen: [number, number][] = [];
      if (stays <= 0) continue;
      for (const s of scene(j).spots) {
        const u = stays * smooth((t - s.word.at + 0.3) / 0.36);
        if (u <= 0) continue;
        for (const [x, y] of cornersOf(s)) { const q = join(p, { x, y, a: 0, s: 1 }); seen.push([q.x, q.y]); }
        const to = hold(c, seen, W / F, { ...rim, left: beside });
        c = { ...c, x: c.x + (to.x - c.x) * u, y: c.y + (to.y - c.y) * u, h: c.h + (to.h - c.h) * u };
      }
    }
    // The picture may go on under what is in sight, while the line between two halves moves.
    if (H > F) { const h = (c.h * H) / F, low = (h - c.h) / 2; c = { ...c, x: c.x - low * Math.sin(c.a), y: c.y + low * Math.cos(c.a), h }; }
    return c;
  }

  /** The picture with the letters of a line. Made once, a moment before it is needed. */
  function make(i: number): Shown {
    const had = kept.get(i);
    if (had) { kept.delete(i); kept.set(i, had); return had; }
    const { spots, views } = scene(i), dive = i + 1 < now.lines.length ? joint(i).dive : undefined;
    type Cell = { g: string; face: Face; px: number; pad: number; w: number; up: number; down: number; left: number; x: number; y: number };
    const cells = new Map<string, Cell>(), want: { c: Cell; s: Spot; x: number; i: number; n: number; scale: number }[] = [];
    let shrink = 1;
    for (;;) {
      cells.clear(); want.length = 0;
      let x = 0, y = 0, high = 0;
      for (const s of spots) {
        const seen = views.filter((v) => Math.hypot(v.x - s.x, v.y - s.y) < v.w + s.w), near = Math.min(...(seen.length ? seen : views).map((v) => v.h));
        const large = Math.max(40, Math.min(440, (s.size / near) * F * 1.05)), all = letters(s.text);
        let before = "";
        all.forEach((g, k) => {
          const px = Math.round((dive?.spot === s && dive.hole.k === k ? 900 : large) * shrink), scale = s.size / px, key = `${g}|${s.face.kind}${s.face.wide}${s.face.weight}|${px}`;
          pen.font = font(s.face, px); pen.fontKerning = "normal";
          const left0 = pen.measureText(before + g).width - pen.measureText(g).width; // with its kerning
          before += g;
          let c = cells.get(key);
          if (!c) {
            const m = pen.measureText(g), pad = Math.ceil(px * 0.13);
            c = { g, face: s.face, px, pad, left: Math.ceil(m.actualBoundingBoxLeft) + pad, up: Math.ceil(m.actualBoundingBoxAscent) + pad, down: Math.ceil(m.actualBoundingBoxDescent) + pad, w: 0, x: 0, y: 0 };
            c.w = c.left + Math.ceil(m.actualBoundingBoxRight) + pad;
            if (x + c.w > BROAD) { x = 0; y += high; high = 0; }
            c.x = x; c.y = y; x += c.w; high = Math.max(high, c.up + c.down);
            cells.set(key, c);
          }
          want.push({ c, s, x: left0 * scale, i: k, n: all.length, scale });
        });
      }
      const full = y + high;
      if (full <= BROAD || shrink < 0.2) { ink.width = BROAD; ink.height = Math.max(8, Math.min(BROAD, full)); break; }
      shrink *= 0.85;
    }
    pen.fillStyle = "#000"; pen.fillRect(0, 0, ink.width, ink.height); pen.fillStyle = "#fff"; pen.textBaseline = "alphabetic";
    for (const c of cells.values()) { pen.font = font(c.face, c.px); pen.fillText(c.g, c.x + c.left, c.y + c.up); }
    const pic = picture(G.LINEAR, G.LINEAR_MIPMAP_LINEAR);
    G.texImage2D(G.TEXTURE_2D, 0, G.R8, G.RED, G.UNSIGNED_BYTE, ink);
    G.generateMipmap(G.TEXTURE_2D);
    const glyphs = want.map(({ c, s, x, i: k, n, scale }): Glyph => {
      const h = c.up + c.down, own = `${s.text}${s.x}`;
      return {
        word: s.word, spot: s, px: c.px, size: s.size, i: k, n, cx: s.w / 2, cy: -s.size * 0.35, r: [0, 1, 2, 3].map((q) => chance(own, k * 4 + q)),
        x: x + (c.w / 2 - c.left) * scale, y: -(c.up - h / 2) * scale, hw: (c.w / 2) * scale, hh: (h / 2) * scale,
        u: [(c.x + c.w / 2) / ink.width, (c.y + h / 2) / ink.height, c.w / 2 / ink.width, h / 2 / ink.height],
      };
    });
    glyphs.sort((p, q) => +(q.word.mean === "fire") - +(p.word.mean === "fire")); // the flames stand behind the row above
    const made = { glyphs, pic };
    kept.set(i, made);
    for (const [k, old] of kept) { if (kept.size <= 5) break; G.deleteTexture(old.pic); kept.delete(k); }
    return made;
  }

  let count = 0;
  const put = (...v: number[]) => { if (count < MOST) data.set(v, count++ * FLOATS); };
  const a: Pose = {} as Pose, b: Pose = {} as Pose;

  /** From the world to the stage: px from its middle. */
  const onto = (c: Cam, p: Put): Put => join(back({ x: c.x, y: c.y, a: c.a, s: c.h / H }), p);
  const mix = (p: readonly number[], q: readonly number[], k: number) => p.map((v, i) => v + (q[i] - v) * k);
  type Rgb = Record<keyof Look, number[]>;

  /** `gone`: how far the line is a memory, only its edges. `leave`: how far it is gone from the world. */
  function piecesOf(i: number, t: number, cam: Put, was: Put, look: Rgb, gone: number, leave: number) {
    const line = now.lines[i], s = make(i), calm = now.calm, way = calm ? "fade" : wayOf(line), show = 1 - leave;
    /** Something small and round, such as an ember. In px. */
    const dot = (x: number, y: number, r: number, c: number[], alpha: number, kind = 9, turn = 0) => { if (alpha > 0.004 && r < H * 0.09 && Math.abs(x) < W / 2 + r && Math.abs(y) < H / 2 + r) put(x, y, r, r, Math.cos(turn), Math.sin(turn), -Math.sin(turn), Math.cos(turn), 0, 0, 0, 0, c[0] * alpha, c[1] * alpha, c[2] * alpha, alpha * (kind === 8 ? 0.2 : c[3] ?? 1), kind, 0, 0, 0, 0, 0, 0, 0); };
    const life = show * (1 - gone);
    if (!calm && life > 0) for (const spot of scene(i).spots) {
      const w = spot.word, since = t - w.at, id = w.text + w.at, p = join(cam, { x: spot.x, y: spot.y, a: spot.turn, s: 1 }), z = spot.size * p.s;
      if (since < -0.1) continue;
      const spark = (x: number, y: number, r: number, c: number[], alpha: number, kind = 9, turn = 0) => { const q = join(p, { x, y, a: 0, s: 1 }); dot(q.x, q.y, r, c, alpha, kind, turn); };
      if (w.mean === "cold") for (let n = 0; n < 70; n++) { // snow, near and far
        const r = [0, 1, 2, 3].map((q) => chance(id, n * 4 + q)), near = 0.3 + r[2] * r[2], y = ((r[1] + t * 0.07 * (0.6 + near)) % 1) * 1.1 - 0.55;
        dot(((r[0] + 0.02 * Math.sin(t * 0.8 + n) + t * 0.012) % 1 - 0.5) * W * 1.05, y * H, H * 0.0085 * near + 1, [0.92, 0.97, 1], life * smooth(since / 0.9) * (0.35 + 0.6 * r[3]));
      }
      if (w.mean === "fire") for (let n = 0; n < 44; n++) { // embers
        const r = [0, 1, 2, 3].map((q) => chance(id, n * 4 + q)), pace = 0.35 + r[3] * 0.4, age = (since * pace + r[1] * 3) % 1;
        if (since - age / pace < -0.1) continue;
        spark(spot.w * r[0] + (Math.sin(age * 7 + n) * 0.12 + (r[2] - 0.5) * age) * spot.size, -spot.size * (0.4 + age * 2.2), z * (0.008 + 0.014 * r[2]) * (1 - age * 0.6), age < 0.4 ? [1, 0.8, 0.35, 0.3] : [1, 0.42, 0.1, 0.4], life * (1 - age) * smooth(age * 9));
      }
      if (w.mean === "shine") for (let n = 0; n < 14; n++) { // sparks
        const r = [0, 1, 2].map((q) => chance(id, n * 3 + q)), beat = since * 0.7 + r[2] * 2, turn = Math.floor(beat), ph = beat - turn, q = chance(id, n * 31 + turn * 7 + 500), v = chance(id, n * 17 + turn * 11 + 900);
        if (since > ph / 0.7) spark(spot.w * (q * 1.16 - 0.08), -spot.size * (v * 1.05 - 0.15), z * (0.07 + 0.17 * r[0]) * Math.sin(Math.PI * ph), [1, 1, 1], life * Math.sin(Math.PI * ph), 8, 0.2 * (r[1] - 0.5));
      }
    }
    // A line that was sung stays as an edge in the dark, but only the words of it that are whole: a piece of a letter at the side looks like a fault.
    const whole = new Map<Spot, number>();
    if (gone > 0) for (const spot of scene(i).spots) {
      let over = 0;
      for (const [x, y] of cornersOf(spot)) { const q = join(cam, { x, y, a: 0, s: 1 }); over = Math.max(over, Math.abs(q.x) - W / 2, Math.abs(q.y) - H / 2); }
      whole.set(spot, 1 - smooth(over / (W * 0.04)));
    }
    for (const g of s.glyphs) {
      pose(g, line, t, way, calm, a);
      if (a.alpha < 0.004) continue;
      pose(g, line, t - 0.011, way, calm, b);
      const { spot } = g, at = { x: spot.x, y: spot.y, a: spot.turn, s: 1 }, p = join(cam, at), q = join(was, at), one_ = join(p, { x: a.x, y: a.y, a: a.turn, s: 1 }), two = join(q, { x: b.x, y: b.y, a: b.turn, s: 1 });
      const x = one_.x, y = one_.y, z = p.s, hw = g.hw * z, hh = g.hh * z, em = g.size * z * Math.max(0.3, Math.abs(a.sy)), reach = Math.hypot(hw * a.sx, hh * a.sy) * 1.7;
      if (Math.abs(x) - reach > W / 2 || Math.abs(y) - reach * (g.word.mean === "fire" ? 1.6 : 1) > H / 2 || em < 1.5) continue;
      const c = Math.cos(one_.a), n = Math.sin(one_.a), ux = c * a.sx, uy = n * a.sx, vx = -n * a.sy, vy = c * a.sy;
      // The way it came since the last moment, along its own sides: the shader draws all of it.
      let mx = 0, my = 0;
      // Of a letter that fills the stage it is the part in the middle that counts: the camera goes into it, and there it stands.
      const near = back(one_), px = Math.max(-g.hw, Math.min(g.hw, near.x)), py = Math.max(-g.hh, Math.min(g.hh, near.y)), p0 = join(one_, { x: px, y: py, a: 0, s: 1 }), p1 = join(two, { x: px, y: py, a: 0, s: 1 });
      const dx = (p0.x - p1.x) * 0.9, dy = (p0.y - p1.y) * 0.9, det = ux * vy - uy * vx;
      if (!calm && Math.hypot(dx, dy) > H * 0.005 && Math.abs(det) > 0.02) { const most = (v: number) => Math.max(-1.4, Math.min(1.4, v)); mx = most((dx * vy - dy * vx) / det / hw); my = most((dy * ux - dx * uy) / det / hh); }
      const key = spot.look === "key", rest = key ? look.lit : look.ink, large = smooth((em / H - 0.95) / 1.5); // a letter that fills the stage gets darker, or it would flash
      const col = mix(mix(rest, look.lit, a.lit), look.light, large), lod0 = Math.log2(g.px / em), lod = Math.max(0, lod0) + a.lod, sharp = a.lod < 0.1 ? Math.max(1, 1 / 2 ** lod0) : 1, uv = g.u as [number, number, number, number];
      const edge = (alpha: number, wide: number, z2 = 1, ex = x, ey = y) => put(ex, ey, hw, hh, ux * z2, uy * z2, vx * z2, vy * z2, ...uv, col[0] * alpha, col[1] * alpha, col[2] * alpha, alpha, 5, 0, 0, Math.max(0, lod0 + wide) + a.lod, 0, 0, 0, 1);
      const thin = Math.log2(Math.max(1.6, em * 0.02)), solid = spot.look === "edge" ? a.lit : 1, al = a.alpha * show * solid * (1 - gone), line_ = a.alpha * show * Math.max((1 - solid) * (1 - gone), gone * 0.17 * (whole.get(spot) ?? 1));
      if (line_ > 0.004 && em < H * 2.5) edge(line_, thin);
      if (al < 0.004) continue;
      if (g.word.mean === "loud" && !calm) for (let e = 1; e <= 3; e++) { // its echo
        const tau = t - g.word.at - e * 0.07;
        if (tau <= 0 || tau > 0.75) continue;
        const z2 = 1 + tau * (0.35 + e * 0.12), o = join(p, { x: g.cx + (a.x - g.cx) * z2, y: g.cy + (a.y - g.cy) * z2, a: 0, s: 1 });
        edge(al * (1 - tau / 0.75) ** 1.5 * 0.7, thin, z2, o.x, o.y);
      }
      const kind = calm ? 0 : a.fx || (key && !line.name ? 6 : 0), amount = a.fx ? a.amount * (1 - large) : (1 - large) * (0.55 + 0.45 * Math.exp(-3 * Math.max(0, t - g.word.at)));
      const one = (ox: number, oy: number, half: number, more: number) => {
        const cc = Math.cos(more), ss = Math.sin(more);
        put(x + ox * c - oy * n, y + ox * n + oy * c, hw, hh, ux * cc - uy * ss, ux * ss + uy * cc, vx * cc - vy * ss, vx * ss + vy * cc, ...uv, col[0] * al, col[1] * al, col[2] * al, al, kind, amount, g.r[0], lod, mx, my, half, sharp);
      };
      if (a.split > 0) { const d = a.split * g.size * z; one(-d * 0.035 * (0.5 + g.r[2]), -d * 0.05, -1, -0.09 * a.split * g.r[3]); one(d * 0.05 * (0.5 + g.r[2]), d * 0.055, 1, 0.12 * a.split * g.r[1]); }
      else one(0, 0, 0, 0);
    }
  }

  /** The lines go from one light to the other, a few at a time, and what comes back in the song has the second one. */
  const lightOf = (i: number, set: [Look, Look]) => { const l = now.lines[i]; return set[!l || l.name ? 0 : l.bright ? +(i % 4 !== 3) : +(i % 3 === 2)]; };
  function lookOf(i: number, k: number): Rgb {
    const p = lightOf(i, was), q = lightOf(i, palettes), m = (n: keyof Look) => rgb(mix(p[n], q[n], k) as Look["ink"]);
    return { base: m("base"), light: m("light"), ink: m("ink"), lit: m("lit") };
  }

  /** One picture. `t`: the second of the song. `flow`: the second of the ground, which goes on by itself. */
  function draw(t: number, flow: number) {
    if (stopped || G.isContextLost()) return;
    if (beside !== menu) { const u = Math.max(0, Math.min(0.1, flow - ticked)) * 3; beside = Math.abs(menu - beside) <= u * 0.4 ? menu : beside + Math.sign(menu - beside) * u * 0.4; }
    ticked = flow;
    const { lines } = now, i = Math.max(0, lineAt(lines, t + 0.9)), k = smooth((flow - changed) / 1.4), there = lines.length > 0;
    const c0 = there ? camera(t, i) : { x: 0, y: 0, a: 0, h: 1 }, c1 = there ? camera(t - 0.011, i) : c0, nowAt = lineAt(lines, t + 0.3);
    const mine = lookOf(nowAt, k), old = lookOf(nowAt - 1, k), turned = nowAt > 0 ? smooth((t - lines[nowAt].from + 0.3) / 0.9) : 1;
    const look: Rgb = { base: mix(old.base, mine.base, turned), light: mix(old.light, mine.light, turned), ink: mine.ink, lit: mine.lit };

    // The light goes to the word that is sung, a little late, and swells when it lands.
    let lx = 0, ly = 0, on = 0, strong = 0.5, first = true;
    if (there) for (const j of [i - 1, i]) {
      if (j < 0) continue;
      const p = onto(c0, from(i, j)), l = lines[j];
      for (const s of scene(j).spots) {
        const u = t - s.word.at + 0.12;
        if (u < 0) continue;
        const q = join(p, join({ x: s.x, y: s.y, a: s.turn, s: 1 }, { x: s.w / 2, y: -s.size * 0.35, a: 0, s: 1 })), e = first ? 1 : 1 - (1 - Math.min(1, u / 1.1)) ** 2.4, far = Math.max(1, Math.hypot(q.x / W, q.y / H) * 1.8);
        lx += (q.x / far - lx) * e; ly += (q.y / far - ly) * e; first = false;
        if (!now.calm) on += (s.look === "key" ? 0.5 : s.word.small ? 0.12 : 0.26) * smooth(u / 0.16) * Math.exp(-2.6 * u);
      }
      strong = (l.bright ? 0.88 : 0.74) * (1 - 0.6 * smooth((t - l.words.at(-1)!.last - 0.6) / 1.6));
    }
    const breath = 1 + 0.05 * Math.sin(flow * 0.9);

    G.disable(G.BLEND); G.bindVertexArray(none); G.viewport(0, 0, W, H);
    G.useProgram(P.ground.p);
    G.uniform1f(P.ground.u("time"), flow % 600); G.uniform1f(P.ground.u("shape"), W / H);
    G.uniform4f(P.ground.u("spot"), lx / H, ly / H, 0.62 * breath + on * 0.12, Math.min(1.05, strong + on));
    G.uniform4f(P.ground.u("far"), 0.5 * (W / H) * Math.cos(flow * 0.05 + 1), 0.45 * Math.sin(flow * 0.07), 0.7, 0.3);
    G.uniform3fv(P.ground.u("base"), look.base); G.uniform3fv(P.ground.u("light"), look.light); G.uniform3fv(P.ground.u("tint"), lookOther(k, nowAt));
    G.drawArrays(G.TRIANGLES, 0, 3);
    if (!there) return;

    G.enable(G.BLEND); G.blendFunc(G.ONE, G.ONE_MINUS_SRC_ALPHA);
    G.useProgram(P.piece.p); G.bindVertexArray(pieces); G.bindBuffer(G.ARRAY_BUFFER, buffer);
    G.uniform2f(P.piece.u("stage"), W, H); G.uniform1f(P.piece.u("time"), t % 600); G.uniform1f(P.piece.u("unit"), W);
    room = 0;
    for (let j = Math.max(0, i - 3); j <= i; j++) {
      const l = lines[j], next = lines[j + 1];
      if (t < l.words[0].at - 0.5) continue;
      // After a dive the room before is gone. Any other line stays where it was, as an edge in the dark, and fades with time.
      let gone = 0, leave = 0;
      for (let q = j; q < i; q++) if (joint(q).dive) { const v = scene(q + 1).views[0]; leave = Math.max(leave, smooth((t - v.at - v.dur * 0.72) / 0.22)); }
      if (next && !(joint(j).dive && j < i)) gone = smooth((t - (scene(j + 1).views[0].at + 0.15)) / 0.6);
      else if (!next) leave = smooth((t - l.to) / 1.2);
      if (now.calm) { leave = Math.max(leave, gone); gone = 0; }
      leave = Math.max(leave, smooth((t - l.to - 5) / 3));
      if (leave > 0.996) continue;
      const p = from(i, j), own = lookOf(j, k), shown = make(j);
      count = 0;
      piecesOf(j, t, onto(c0, p), onto(c1, p), own, gone, leave);
      if (!count) continue;
      room += count;
      G.bufferSubData(G.ARRAY_BUFFER, 0, data, 0, count * FLOATS);
      G.bindTexture(G.TEXTURE_2D, shown.pic);
      G.uniform1f(P.piece.u("dark"), 1); G.uniform3fv(P.piece.u("lit"), own.lit);
      G.drawArraysInstanced(G.TRIANGLE_STRIP, 0, 4, count);
    }
  }
  /** The other light of the song, far away in the dark. */
  const lookOther = (k: number, i: number) => { const o = lightOf(i, palettes) === palettes[0] ? 1 : 0; return rgb(mix(was[o].light, palettes[o].light, k) as Look["light"]); };

  return {
    /** Another song, other colours, another look. The colours glide from the ones before. */
    set(p: Partial<Player>, flow: number) {
      const colours = p.colours && JSON.stringify(p.colours) !== JSON.stringify(now.colours), other = (p.lines && p.lines !== now.lines) || (p.calm !== undefined && p.calm !== now.calm);
      now = { ...now, ...p };
      if (colours) { const to = looks(now.colours); was = dyed ? palettes : to; palettes = to; changed = flow; }
      dyed ||= !!p.colours; // the first ones are there at once
      if (other || p.only) { kinds = kindsOf(now.lines, now.only); empty(); }
    },
    /** `seen`: so much of the height is in sight. `top`, `foot`: what lies over it there. All in points of the picture. What stands on the stage
        at the second `t` stays as it is and only the camera steps back, so nothing jumps. The lines after it are laid out for the new shape. */
    size(w: number, h: number, seen = h, top = 0, foot = 0, t?: number) {
      seen = Math.min(h, Math.max(2, seen));
      if (w === W && h === H && seen === F) return;
      if (w !== W || h !== H) { canvas.width = W = w; canvas.height = H = h; bare(); }
      F = seen;
      rim = { ...RIM, up: Math.max(0.34, 0.5 - top / F), down: Math.max(0.27, 0.5 - foot / F) };
      const stays = t === undefined ? 0 : Math.max(0, lineAt(now.lines, t + 0.9)) + 1;
      for (const k of kept.keys()) if (k >= stays - 1) { G.deleteTexture(kept.get(k)!.pic); kept.delete(k); } // it may be in the hole of a letter of the next line
      scenes.length = Math.min(scenes.length, stays); joints.length = Math.min(joints.length, Math.max(0, stays - 1));
    },
    draw,
    /** The menu covers this part of the width at the left, or goes: the words that were sung step aside in the next pictures. */
    clear(part: number) { menu = part; },
    /** The fonts are here now: what was drawn with others is made again. */
    fresh() { holes.clear(); empty(); },
    /** The next line is made ready once the present one stands. True when there was work. */
    ready(t: number) { const i = lineAt(now.lines, t + 0.9) + 1; if ((i > 0 && t < now.lines[i - 1].from + 0.7) || stopped || i >= now.lines.length || kept.has(i) || G.isContextLost()) return false; make(i); return true; },
    /** Does something move fast in the next moment? Then each picture of the screen counts. */
    lively(t: number) { const i = lineAt(now.lines, t + 0.9), l = now.lines[i]; return !!l && (t < scene(i).views.at(-1)!.at + 0.6 || t > l.to - 0.8 || l.words.some((w) => w.mean)); },
    pieces: () => room,
    kinds: () => kinds,
    stop() { stopped = true; canvas.removeEventListener("webglcontextlost", lost); canvas.removeEventListener("webglcontextrestored", again); G.getExtension("WEBGL_lose_context")?.loseContext(); },
  };
}

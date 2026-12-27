// What the photo editor draws over the picture and around it. The same code for the screen and for the file that is saved.
import { around, at, back, boxOf, LINE, mounted, times, zoomOf, type Edit, type Font, type Mark, type Mat, type Mount } from "./edit-logic";

const FONTS: Record<Font, string> = { sans: '600 100px "Segoe UI", system-ui, sans-serif', hand: '700 100px Gaegu, sans-serif', serif: 'italic 400 100px "Instrument Serif", Georgia, serif' };
export const fontOf = (f: Font = "sans", size = 100) => FONTS[f].replace("100px", `${size}px`);
export const fontsReady = () => Promise.all(Object.values(FONTS).map((f) => document.fonts.load(f, "Aã").catch(() => [])));

const pen = document.createElement("canvas").getContext("2d")!;
/** How wide a text is, in its own px. */
export function wideOf(k: Mark) {
  if (k.kind !== "text") return 0;
  pen.font = fontOf(k.font);
  return (Math.max(...(k.text ?? "").split("\n").map((l) => pen.measureText(l).width)) * k.size) / 100;
}

/** White or black, whichever can be read on this colour. */
export function inkOn(hex: string) {
  const v = parseInt(hex.slice(1), 16), f = (n: number) => (((v >> n) & 255) / 255) ** 2.2;
  return 0.2126 * f(16) + 0.7152 * f(8) + 0.0722 * f(0) > 0.36 ? "#1b1013" : "#ffffff";
}
const small = document.createElement("canvas"), mid = document.createElement("canvas");

/** Covers a part of the picture. The part is first made so small that the words in it are gone, then drawn over the old place. */
function hide(g: CanvasRenderingContext2D, k: Mark, way: Mat, base: CanvasImageSource) {
  const b = around(k.pts);
  if (b.w < 1 || b.h < 1) return;
  if (k.hide === "black") { g.fillStyle = k.color; g.fillRect(b.x, b.y, b.w, b.h); return; }
  const cell = Math.max(k.size, Math.min(b.w, b.h) / 24), w = Math.max(1, Math.ceil(b.w / cell)), h = Math.max(1, Math.ceil(b.h / cell));
  small.width = w; small.height = h;
  const s = small.getContext("2d")!, to = times([w / b.w, 0, 0, h / b.h, (-b.x * w) / b.w, (-b.y * h) / b.h], back(way));
  s.imageSmoothingQuality = "high";
  s.setTransform(...to);
  s.drawImage(base, 0, 0);
  if (k.hide !== "blur") { g.imageSmoothingEnabled = false; g.drawImage(small, b.x, b.y, b.w, b.h); g.imageSmoothingEnabled = true; return; }
  mid.width = w * 4; mid.height = h * 4;
  const m = mid.getContext("2d")!;
  m.drawImage(small, 0, 0, w * 4, h * 4);
  m.filter = "blur(4px)";
  m.drawImage(small, 0, 0, w * 4, h * 4);
  g.drawImage(mid, b.x, b.y, b.w, b.h);
}

function mark(g: CanvasRenderingContext2D, k: Mark, way: Mat, base: CanvasImageSource) {
  const m = times(way, k.m), [first] = k.pts;
  g.save();
  g.setTransform(...m);
  if (m[0] * m[3] - m[1] * m[2] < 0 && (k.kind === "text" || k.kind === "step")) { const b = boxOf(k, wideOf(k)); g.transform(-1, 0, 0, 1, 2 * b.x + b.w, 0); } // words are read from the left, also after the picture was mirrored
  g.strokeStyle = g.fillStyle = k.color;
  g.lineWidth = k.size; g.lineCap = g.lineJoin = "round";
  if (k.kind === "hide") hide(g, k, m, base);
  else if (k.kind === "pen" || k.kind === "marker") {
    if (k.kind === "marker") { g.globalAlpha = 0.42; g.lineCap = "butt"; }
    g.beginPath(); g.moveTo(...first);
    if (k.pts.length === 1) { g.lineCap = "round"; g.lineTo(first[0] + 0.01, first[1]); }
    for (let i = 1; i < k.pts.length - 1; i++) { const [x, y] = k.pts[i], [u, v] = k.pts[i + 1]; g.quadraticCurveTo(x, y, (x + u) / 2, (y + v) / 2); }
    if (k.pts.length > 1) g.lineTo(...k.pts.at(-1)!);
    g.stroke();
  } else if (k.kind === "line" || k.kind === "arrow") {
    const [a, b] = k.pts, long = Math.hypot(b[0] - a[0], b[1] - a[1]), turn = Math.atan2(b[1] - a[1], b[0] - a[0]);
    g.translate(...a); g.rotate(turn);
    if (k.kind === "line") { g.beginPath(); g.moveTo(0, 0); g.lineTo(long, 0); g.stroke(); }
    else { // thin at its tail, with a full head
      const s = k.size, head = Math.min(long, s * 4.2), h = head / 4.2;
      g.beginPath(); g.moveTo(0, -h * 0.22); g.lineTo(long - head * 0.86, -h * 0.62); g.lineTo(long - head, -h * 1.75); g.lineTo(long, 0); g.lineTo(long - head, h * 1.75); g.lineTo(long - head * 0.86, h * 0.62); g.lineTo(0, h * 0.22); g.closePath();
      g.lineWidth = h * 0.4; g.fill(); g.stroke();
    }
  } else if (k.kind === "box" || k.kind === "oval") {
    const b = around(k.pts);
    g.beginPath();
    if (k.kind === "box") g.roundRect(b.x, b.y, b.w, b.h, Math.min(k.size * 1.4, b.w / 2, b.h / 2)); else g.ellipse(b.x + b.w / 2, b.y + b.h / 2, b.w / 2, b.h / 2, 0, 0, 7);
    if (k.full) g.fill(); else g.stroke();
  } else if (k.kind === "step") {
    g.beginPath(); g.arc(first[0], first[1], k.size, 0, 7); g.fill();
    g.lineWidth = k.size * 0.12; g.strokeStyle = inkOn(k.color); g.beginPath(); g.arc(first[0], first[1], k.size * 0.94, 0, 7); g.stroke();
    g.fillStyle = inkOn(k.color); g.font = fontOf("sans", k.size * ((k.text ?? "").length > 1 ? 0.95 : 1.2)); g.textAlign = "center"; g.textBaseline = "alphabetic";
    const t = g.measureText(k.text ?? "");
    g.fillText(k.text ?? "", first[0], first[1] + (t.actualBoundingBoxAscent - t.actualBoundingBoxDescent) / 2);
  } else if (k.kind === "text") {
    const lines = (k.text ?? "").split("\n"), b = boxOf(k, wideOf(k));
    g.font = fontOf(k.font, k.size); g.textBaseline = "alphabetic";
    if (k.full) { const p = k.size * 0.3; g.beginPath(); g.roundRect(b.x - p, b.y - p * 0.5, b.w + 2 * p, b.h + p, k.size * 0.28); g.fill(); g.fillStyle = inkOn(k.color); }
    else if (inkOn(k.color) !== "#ffffff") { g.shadowColor = "rgb(0 0 0 / 0.5)"; g.shadowBlur = k.size * 0.12 * zoomOf(m); }
    lines.forEach((l, i) => g.fillText(l, b.x, b.y + k.size * (LINE * i + 0.95)));
  }
  g.restore();
}

/** All marks. `base` is the picture under them, `way` leads from it, uncut, to the canvas. `not`: the one that is being typed. */
export function drawMarks(g: CanvasRenderingContext2D, marks: Mark[], way: Mat, base: CanvasImageSource, not?: number) {
  // The parts to hide take their pixels from the canvas under them, so the way there is from that canvas.
  for (const k of marks) if (k.id !== not) mark(g, k, way, base);
}

export const BACKS: Record<Exclude<Mount["back"], "none" | "own">, string[]> = { white: ["#ffffff"], black: ["#141012"], dawn: ["#f6b98b", "#d9657a", "#7c3a63"], sea: ["#a9dbd6", "#4b8fb0", "#2b4a7d"], leaf: ["#e3e2ae", "#8fb07c", "#3f6b5c"], plum: ["#d8b4d8", "#8a5aa3", "#3d2a5c"] };

/** The mount under a picture of w x h, with the shade that the picture throws. `own`: the picture itself, large and soft. */
export function drawMount(g: CanvasRenderingContext2D, w: number, h: number, m: Mount, pic: CanvasImageSource) {
  const s = mounted(w, h, m), long = Math.max(w, h);
  if (m.back === "own") {
    const k = 48 / Math.max(s.w, s.h), c = document.createElement("canvas");
    c.width = Math.max(4, Math.round(s.w * k)); c.height = Math.max(4, Math.round(s.h * k));
    const t = c.getContext("2d")!, fill = Math.max(c.width / w, c.height / h) * 1.15;
    const put = () => t.drawImage(pic, (c.width - w * fill) / 2, (c.height - h * fill) / 2, w * fill, h * fill);
    t.imageSmoothingQuality = "high"; put(); t.filter = "blur(4px) saturate(1.3)"; put();
    g.imageSmoothingQuality = "high"; g.drawImage(c, 0, 0, s.w, s.h);
  } else if (m.back !== "none") {
    const l = BACKS[m.back], fill = g.createLinearGradient(0, 0, s.w, s.h);
    l.forEach((c, i) => fill.addColorStop(l.length > 1 ? i / (l.length - 1) : 0, c));
    g.fillStyle = fill; g.fillRect(0, 0, s.w, s.h);
  }
  if (m.shade) {
    g.save();
    g.shadowColor = `rgb(0 0 0 / ${(0.65 * m.shade) / 100})`; g.shadowBlur = long * 0.035; g.shadowOffsetY = long * 0.012;
    g.beginPath(); g.roundRect(s.x + 1, s.y + 1, w - 2, h - 2, roundOf(w, h, m)); g.fillStyle = "#000"; g.fill();
    g.restore();
  }
}
export const roundOf = (w: number, h: number, m: Mount) => (m.back === "none" ? 0 : (Math.min(w, h) * m.round) / 400);

/** The finished picture: `lit` is the cut one with its light, `way` the way onto it. */
export function finish(lit: HTMLCanvasElement, w: number, h: number, way: Mat, e: Edit): HTMLCanvasElement {
  const out = document.createElement("canvas"), g = out.getContext("2d")!, s = mounted(w, h, e.mount);
  if (e.mount.back === "none" && !e.marks.length) { out.width = w; out.height = h; g.drawImage(lit, 0, 0); return out; }
  const pic = document.createElement("canvas"), p = pic.getContext("2d")!;
  pic.width = w; pic.height = h;
  p.drawImage(lit, 0, 0);
  drawMarks(p, e.marks, way, lit);
  if (e.mount.back === "none") return pic;
  out.width = s.w; out.height = s.h;
  drawMount(g, w, h, e.mount, pic);
  g.beginPath(); g.roundRect(s.x, s.y, w, h, roundOf(w, h, e.mount)); g.clip();
  g.drawImage(pic, s.x, s.y);
  return out;
}

/** The colours to draw with. A picture has its own colours, so these are the same in every palette of the app. */
export const INKS: [string, string][] = [["#e5383b", "Red"], ["#f4802a", "Orange"], ["#ffd23f", "Yellow"], ["#3fae5a", "Green"], ["#2f7de1", "Blue"], ["#8a4fd3", "Violet"], ["#ffffff", "White"], ["#1b1013", "Black"]];

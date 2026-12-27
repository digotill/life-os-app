// Liquid glass: near the edge of a pane the picture behind it bends, as in a thick piece of glass. Each size of pane needs a map of its own, a
// small picture that says for each point where to look. The maps are kept by size, and only the panes on the screen have one.
// What a pane is stands in look.css, and `PANES` is the same list.
export const PANES = ".card, .stat, .pane, .subs, .winbar .controls, .shell:not(.side) .chrome > .top, .shell.side .chrome";
const K = 0.5, MOST = 1500; // how fine a map is, and the longest side that gets one: a longer pane is only blurred
const maps = new Map<string, string>();

/** Red says how far to the side, green how far up or down. 128 is no bend. `rim`: how wide the edge is that bends. */
export function bend(w: number, h: number, r: number, rim: number, put: (d: Uint8ClampedArray, w: number, h: number) => string): string {
  const W = Math.ceil(w * K), H = Math.ceil(h * K), d = new Uint8ClampedArray(W * H * 4);
  for (let y = 0; y < H; y++) for (let x = 0; x < W; x++) {
    const px = (x + 0.5) / K - w / 2, py = (y + 0.5) / K - h / 2, i = (y * W + x) * 4, qx = Math.abs(px) - (w / 2 - r), qy = Math.abs(py) - (h / 2 - r);
    let nx = 0, ny = 0, inside: number;
    if (qx > 0 && qy > 0) { const l = Math.hypot(qx, qy) || 1; inside = r - l; nx = qx / l; ny = qy / l; } else if (qx > qy) { inside = r - qx; nx = 1; } else { inside = r - qy; ny = 1; }
    const m = Math.max(0, 1 - Math.max(0, inside) / rim) ** 3;
    d[i] = 128 - Math.sign(px) * nx * m * 127; d[i + 1] = 128 - Math.sign(py) * ny * m * 127; d[i + 2] = 128; d[i + 3] = 255;
  }
  return put(d, W, H);
}
const draw = (d: Uint8ClampedArray, w: number, h: number) => {
  const c = Object.assign(document.createElement("canvas"), { width: w, height: h }), g = c.getContext("2d")!, im = g.createImageData(w, h);
  im.data.set(d); g.putImageData(im, 0, 0);
  return c.toDataURL();
};

const NS = "http://www.w3.org/2000/svg";
const make = (n: string, o: Record<string, string | number>) => { const e = document.createElementNS(NS, n); for (const k in o) e.setAttribute(k, String(o[k])); return e; };

/** Gives every pane on the screen its bend while `on`. Returns how to stop. */
export function lenses(on: boolean): (() => void) | undefined {
  if (!on) return;
  const svg = make("svg", { width: 0, height: 0, "aria-hidden": "true" }), sizes = new Map<string, string>(), seen = new Set<HTMLElement>();
  Object.assign(svg.style, { position: "absolute" });
  document.body.append(svg);
  const lensOf = (e: HTMLElement) => {
    const w = e.offsetWidth, h = e.offsetHeight;
    if (w < 20 || h < 20 || Math.max(w, h) > MOST) return "";
    const own = e.matches(".chrome") ? 20 : parseFloat(getComputedStyle(e).borderTopLeftRadius) || 20, r = Math.min(own, w / 2, h / 2), key = `${w} ${h} ${Math.round(r)}`;
    if (!sizes.has(key)) {
      const rim = Math.min(34, h * 0.42), id = `lens${sizes.size}`;
      if (!maps.has(key)) maps.set(key, bend(w, h, r, rim, draw));
      const f = make("filter", { id, filterUnits: "userSpaceOnUse", primitiveUnits: "userSpaceOnUse", x: 0, y: 0, width: w, height: h, "color-interpolation-filters": "sRGB" });
      f.append(make("feImage", { href: maps.get(key)!, x: 0, y: 0, width: w, height: h, preserveAspectRatio: "none", result: "m" }), make("feDisplacementMap", { in: "SourceGraphic", in2: "m", scale: 90, xChannelSelector: "R", yChannelSelector: "G" }));
      svg.append(f); sizes.set(key, `url(#${id})`);
    }
    return sizes.get(key)!;
  };
  // The size of a pane that grows changes in every frame. The bend comes back when it stands.
  let timer: ReturnType<typeof setTimeout> | undefined, stop = false;
  const wants = new Set<HTMLElement>();
  const lay = () => {
    for (const e of wants) {
      if (!e.isConnected) continue;
      const l = lensOf(e);
      if (l) e.style.setProperty("--lens", l); else e.style.removeProperty("--lens");
    }
    wants.clear();
    if (maps.size > 200) maps.clear();
  };
  const ask = (e: HTMLElement) => { wants.add(e); clearTimeout(timer); timer = setTimeout(lay, 90); };
  const ro = new ResizeObserver((all) => { for (const { target: e } of all) if ((e as HTMLElement).dataset.near) { (e as HTMLElement).style.removeProperty("--lens"); ask(e as HTMLElement); } });
  const io = new IntersectionObserver((all) => { for (const { target, isIntersecting: near } of all) { const e = target as HTMLElement; if (near) { e.dataset.near = "1"; ask(e); } else { delete e.dataset.near; e.style.removeProperty("--lens"); } } }, { rootMargin: "120px" });
  let frame = 0;
  const find = () => {
    frame = 0;
    if (stop) return;
    for (const e of seen) if (!e.isConnected) { seen.delete(e); ro.unobserve(e); io.unobserve(e); }
    for (const e of document.querySelectorAll<HTMLElement>(PANES)) if (!seen.has(e) && !e.parentElement?.closest(".card, .stat, .pane, .float")) { seen.add(e); ro.observe(e); io.observe(e); }
  };
  const mo = new MutationObserver(() => (frame ||= requestAnimationFrame(find)));
  mo.observe(document.body, { childList: true, subtree: true });
  find();
  return () => {
    stop = true; clearTimeout(timer); mo.disconnect(); ro.disconnect(); io.disconnect(); svg.remove();
    for (const e of seen) { e.style.removeProperty("--lens"); delete e.dataset.near; }
  };
}

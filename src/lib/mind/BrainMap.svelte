<script module lang="ts">
  /** Where each note stood last time, so the map is the same when he comes back, and where he looked. */
  const stood = new Map<string, [number, number]>();
  let view = { x: 0, y: 0, zoom: 0 };
</script>

<!-- The map of the notes: a dot for each, larger the more notes lead to it, in the colour of its folder, and a line for each link. Pull to
     move it, turn the wheel to come closer, press a dot to read it. The shape is worked out beside the page (graph.worker.ts) and drawn on
     the graphics card (graph-draw.ts). Nothing is drawn while nothing moves. -->
<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { moving, whenStill } from "$lib/motion";
  import { schemeIsDark, theme } from "$lib/theme.svelte";
  import { drawer } from "./graph-draw";
  import type { In, Out } from "./graph.worker";
  import { groupOf, nameOf, namesOf, type Page } from "./brain-logic";

  let { pages, links, lit = null, chosen = "", cover = 0, onpick }: { pages: Page[]; /** by their place in `pages` */ links: [number, number][]; /** only these files are bright */ lit?: Set<string> | null; /** the open note */ chosen?: string; /** so many pixels at the right lie under the note */ cover?: number; onpick: (file: string) => void } = $props();

  let box = $state<HTMLElement>(), glass = $state<HTMLCanvasElement>(), ink = $state<HTMLCanvasElement>();
  let bad = $state(false), over = $state(-1);
  let pen: ReturnType<typeof drawer> = null, worker: Worker | undefined, gone = false, ready = $state(false);
  let w = 0, h = 0, dots = 1, family = "sans-serif";

  // ---- The notes, as numbers ----
  let n = 0, at = new Float32Array(0), goal = new Float32Array(0), ends = new Float32Array(0), size = new Float32Array(0), glow = new Float32Array(0), dotInk = new Float32Array(0), lineInk = new Float32Array(0);
  let by = new Map<string, number>(), near: number[][] = [], order: number[] = [], group: number[] = [], groups: { name: string; all: number[]; ink: number }[] = [];
  let settles = false, touched = view.zoom > 0, seen = 0;

  function take() {
    for (let i = 0; i < n; i++) stood.set(names[i], [goal[2 * i], goal[2 * i + 1]]);
    n = pages.length; names = pages.map((p) => p.file); by = new Map(names.map((f, i) => [f, i]));
    const folders = new Map<string, number>(), old = new Float32Array(2 * n), folder = new Uint16Array(n);
    let fresh = 0;
    pages.forEach((p, i) => {
      if (!folders.has(p.folder)) folders.set(p.folder, folders.size);
      folder[i] = folders.get(p.folder)!;
      const s = stood.get(p.file); if (!s) fresh++;
      old[2 * i] = s?.[0] ?? NaN; old[2 * i + 1] = s?.[1] ?? NaN;
    });
    near = pages.map(() => []);
    for (const [a, b] of links) { near[a].push(b); near[b].push(a); }
    size = Float32Array.from(near, (l, i) => (names[i].startsWith("Jarvis/") ? 5 : 3.4) + Math.min(9, Math.sqrt(l.length) * 1.7));
    order = near.map((_, i) => i).sort((a, b) => size[b] - size[a]);
    const map = new Map<string, number>(); groups = [];
    group = pages.map((p, i) => { const k = groupOf(p.folder); let g = map.get(k); if (g === undefined) { map.set(k, (g = groups.length)); groups.push({ name: nameOf(k).replace(/^_/, ""), all: [], ink: g }); } groups[g].all.push(i); return g; });
    glow = new Float32Array(n).fill(1); dotInk = new Float32Array(4 * n); lineInk = new Float32Array(4 * links.length); ends = new Float32Array(4 * links.length);
    at = old.slice(); goal = old.slice();
    ready = false; seen = 0; settles = true;
    worker ??= Object.assign(new Worker(new URL("./graph.worker.ts", import.meta.url), { type: "module" }), { onmessage: ({ data }: MessageEvent<Out>) => came(data) });
    const flat = new Uint32Array(links.flat());
    const places: string[] = [], place = Uint16Array.from(folders.keys(), (f) => { const p = f.split("/")[0]; if (!places.includes(p)) places.push(p); return places.indexOf(p); });
    send({ n, links: flat, group: folder, place, at: fresh < n ? old : undefined, heat: fresh === n ? 1 : fresh ? 0.2 : 0.004 });
  }
  let names: string[] = [];
  const send = (m: In) => worker?.postMessage(m);
  function came(d: Out) {
    if (gone || d.at.length !== 2 * n) return;
    goal = d.at; settles = !d.still;
    if (!seen++) at = goal.slice();
    ready = true;
    if (!touched) whole();
    again();
  }

  // ---- The colours of the look ----
  let inks: number[][] = [], word = "", halo = "", soft = "", ring: string = "";
  function colours() {
    if (!box) return;
    const c = document.createElement("canvas").getContext("2d", { willReadFrequently: true })!, probe = document.createElement("i");
    c.canvas.width = c.canvas.height = 1;
    box.append(probe);
    const read = (css: string) => { probe.style.color = css; const s = getComputedStyle(probe).color; c.clearRect(0, 0, 1, 1); c.fillStyle = s; c.fillRect(0, 0, 1, 1); return [...c.getImageData(0, 0, 1, 1).data]; };
    const dark = document.documentElement.dataset.scheme === "dark";
    // One family of colours, turned round from the accent of the palette. The memory files have the accent itself.
    inks = Array.from({ length: 9 }, (_, i) => read(i ? `oklch(from var(--accent) ${dark ? 0.76 : 0.58} 0.12 calc(h + ${i * 47}))` : "var(--accent)").slice(0, 3).map((v) => v / 255));
    inks.push(read("var(--ink-soft)").slice(0, 3).map((v) => v / 255));
    const rgb = (css: string, a = 1) => { const [r, g, b] = read(css); return `rgb(${r} ${g} ${b} / ${a})`; };
    word = rgb("var(--ink)"); soft = rgb("var(--ink-soft)"); halo = rgb("var(--card)", 0.85); ring = rgb("var(--accent)");
    family = getComputedStyle(box).fontFamily;
    probe.remove();
  }
  const inkOf = (g: number) => inks[groups[g].name === "Jarvis" ? 0 : (g % 8) + 1];

  // ---- Where he looks ----
  let cam = { ...view }, to = { ...view };
  const mid = () => (w - cover) / 2;
  const sx = (x: number) => (x - cam.x) * cam.zoom + mid(), sy = (y: number) => (y - cam.y) * cam.zoom + h / 2;
  const mx = (x: number) => (x - mid()) / cam.zoom + cam.x, my = (y: number) => (y - h / 2) / cam.zoom + cam.y;
  const hold = (z: number) => Math.max(0.06, Math.min(5, z));
  function whole(some?: number[]) {
    let l = Infinity, t = Infinity, r = -Infinity, b = -Infinity;
    const all = some ?? order;
    // One note far out must not make all the others small: the outer hundredth may stand over the edge.
    const xs = all.map((i) => goal[2 * i]).sort((a, b) => a - b), ys = all.map((i) => goal[2 * i + 1]).sort((a, b) => a - b), cut = Math.floor(all.length / 120);
    l = xs[cut]; r = xs[xs.length - 1 - cut]; t = ys[cut]; b = ys[ys.length - 1 - cut];
    if (!Number.isFinite(l)) return;
    to = { x: (l + r) / 2, y: (t + b) / 2, zoom: hold(Math.min((w - cover - 90) / Math.max(r - l, 60), (h - 90) / Math.max(b - t, 60), some ? 2.2 : 1.8)) };
    again();
  }
  export function fit() { touched = false; whole(); }
  export function zoom(by: number, x = mid(), y = h / 2) {
    touched = true;
    const z = hold(to.zoom * by), px = (x - mid()) / to.zoom + to.x, py = (y - h / 2) / to.zoom + to.y;
    to = { zoom: z, x: px - (x - mid()) / z, y: py - (y - h / 2) / z };
    again();
  }
  /** These notes in the middle, such as those of a folder. */
  export function show(files: string[]) { const some = files.map((f) => by.get(f)).filter((i) => i !== undefined); if (some.length && ready) { touched = true; whole(some); } }

  // ---- One picture ----
  let asked = false, last = 0;
  const again = () => { if (!asked && !gone) { asked = true; requestAnimationFrame(frame); } };
  function frame(now: number) {
    asked = false;
    if (gone || !pen || !w || !ready) return;
    if (moving()) return again(); // a page changes: the map stands still
    if (pen.gone()) { bad = true; return; }
    const ms = Math.min(48, now - last), ease = 1 - Math.exp(-ms / 70);
    last = now;
    let more = settles;
    let off = 0;
    for (let i = 0; i < 2 * n; i++) { const d = goal[i] - at[i]; if (d) { at[i] += Math.abs(d) < 0.02 ? d : d * ease; off = Math.max(off, Math.abs(d)); } }
    if (off > 0.02 || !drew) {
      for (let l = 0; l < links.length; l++) { const [a, b] = links[l]; ends[4 * l] = at[2 * a]; ends[4 * l + 1] = at[2 * a + 1]; ends[4 * l + 2] = at[2 * b]; ends[4 * l + 3] = at[2 * b + 1]; }
      pen.places(at, ends);
      more = true;
    }
    if (!drew && !cam.zoom) cam = { ...to };
    const dz = Math.log(to.zoom / cam.zoom), dx = to.x - cam.x, dy = to.y - cam.y;
    if (Math.abs(dz) > 0.001 || Math.hypot(dx, dy) * cam.zoom > 0.2) { const k = 1 - Math.exp(-ms / 80); cam = { zoom: cam.zoom * Math.exp(dz * k), x: cam.x + dx * k, y: cam.y + dy * k }; more = true; } else cam = { ...to };
    view = { ...to };
    // What he points at, what is open and what was found stand out: the others go pale.
    const main = over >= 0 ? over : by.get(chosen) ?? -1, on = lit && over < 0 ? null : main >= 0 ? new Set([main, ...near[main]]) : null;
    let fades = !drew;
    for (let i = 0; i < n; i++) {
      const want = on ? (on.has(i) ? 1 : 0.16) : lit ? (lit.has(names[i]) ? 1 : 0.16) : 1, d = want - glow[i];
      if (d) { glow[i] = Math.abs(d) < 0.01 ? want : glow[i] + d * (1 - Math.exp(-ms / 60)); fades = true; }
    }
    const grow = Math.max(0.55, Math.min(cam.zoom, 1.2 + cam.zoom * 0.35)), px = new Float32Array(n);
    for (let i = 0; i < n; i++) {
      px[i] = Math.max(2.2, 2 * size[i] * grow) * (i === main ? 1.35 : 1);
      const c = inkOf(group[i]); dotInk[4 * i] = c[0]; dotInk[4 * i + 1] = c[1]; dotInk[4 * i + 2] = c[2]; dotInk[4 * i + 3] = glow[i];
    }
    const grey = inks[9], thin = Math.max(0.13, Math.min(0.42, 0.2 + cam.zoom * 0.12) * Math.min(1, Math.sqrt(2500 / Math.max(links.length, 1)) + 0.35));
    for (let l = 0; l < links.length; l++) {
      const [a, b] = links[l], own = a === main || b === main, c = own ? inks[0] : grey, s = own ? 0.85 : thin * Math.min(glow[a], glow[b]);
      lineInk[4 * l] = c[0]; lineInk[4 * l + 1] = c[1]; lineInk[4 * l + 2] = c[2]; lineInk[4 * l + 3] = s;
    }
    pen.inks(px, dotInk, lineInk);
    pen.draw({ x: cam.x + cover / 2 / cam.zoom, y: cam.y, zoom: cam.zoom, w, h, dots }, n, links.length);
    words(main, on, px);
    drew = true;
    if (more || fades) again();
  }
  let drew = false;

  const wide = new Map<string, number>();
  /** The names: of the folders from far away, of the notes from near, the ones that count most first. None lies on another. */
  function words(main: number, on: Set<number> | null, px: Float32Array) {
    const c = ink?.getContext("2d");
    if (!c) return;
    c.setTransform(dots, 0, 0, dots, 0, 0); c.clearRect(0, 0, w, h);
    c.textAlign = "center"; c.textBaseline = "middle"; c.lineJoin = "round";
    const taken: number[][] = [];
    const say = (t: string, x: number, y: number, px: number, bold: boolean, a: number, ink = word) => {
      if (a < 0.05 || x < -20 || x > w + 20 || y < -10 || y > h + 10) return false;
      const font = `${bold ? 700 : 400} ${px}px ${family}`, key = font + t;
      c.font = font;
      let long = wide.get(key);
      if (long === undefined) { if (wide.size > 4000) wide.clear(); wide.set(key, (long = c.measureText(t).width)); }
      x = Math.max(long / 2 + 6, Math.min(w - long / 2 - 6, x)); // a word at the edge stays whole
      const l = x - long / 2 - 4, r = x + long / 2 + 4, top = y - px * 0.62, b = y + px * 0.62;
      if (taken.some((o) => l < o[2] && r > o[0] && top < o[3] && b > o[1])) return false;
      taken.push([l, top, r, b]);
      c.globalAlpha = a; c.strokeStyle = halo; c.lineWidth = 3.5; c.strokeText(t, x, y); c.fillStyle = ink; c.fillText(t, x, y);
      return true;
    };
    const short = (t: string) => (t.length > 34 ? t.slice(0, 32).trimEnd() + "…" : t);
    const under = (i: number, a: number, bold = false) => say(short(namesOf(names[i])), sx(at[2 * i]), sy(at[2 * i + 1]) + px[i] / 2 + 12, 16, bold, a);
    if (main >= 0) under(main, 1, true);
    if (on) { let k = 0; for (const i of [...on].sort((a, b) => size[b] - size[a])) if (i !== main && k < 60 && under(i, 1)) k++; }
    else if (lit) { let k = 0; for (const i of order) if (lit.has(names[i]) && k < 60 && under(i, 1)) k++; }
    const far = Math.max(0, Math.min(1, (1.15 - cam.zoom) / 0.35)) * (on || lit ? 0.35 : 1);
    if (far > 0 && groups.length > 1) for (const g of [...groups].sort((a, b) => b.all.length - a.all.length)) {
      let x = 0, y = Infinity; for (const i of g.all) { x += at[2 * i]; y = Math.min(y, at[2 * i + 1]); }
      if (g.all.length > 2) say(g.name, sx(x / g.all.length), Math.max(14, sy(y) - 14), 19, true, far, soft);
    }
    if (!on && !lit) { let k = 0; for (const i of order) { const a = Math.min(1, (cam.zoom * (size[i] + 2.5) - 6.2) / 3); if (a <= 0 || k > 90) break; if (under(i, a)) k++; } }
    c.globalAlpha = 1;
    const open = by.get(chosen);
    if (open !== undefined) { c.strokeStyle = ring; c.lineWidth = 2; c.beginPath(); c.arc(sx(at[2 * open]), sy(at[2 * open + 1]), px[open] / 2 + 4, 0, 7); c.stroke(); }
  }

  // ---- The hand ----
  const under = (x: number, y: number) => {
    let best = -1, d = Infinity;
    const grow = Math.max(0.55, Math.min(cam.zoom, 1.2 + cam.zoom * 0.35));
    for (let i = 0; i < n; i++) { const e = Math.hypot(sx(at[2 * i]) - x, sy(at[2 * i + 1]) - y) - size[i] * grow; if (e < 7 && e < d) { d = e; best = i; } }
    return best;
  };
  const fingers = new Map<number, { x: number; y: number }>();
  let grabs = -1, from = { x: 0, y: 0 }, pulled = false;
  const spot = (e: MouseEvent) => ({ x: e.offsetX, y: e.offsetY });
  function down(e: PointerEvent) {
    if (e.button || !ready) return;
    const p = spot(e);
    fingers.set(e.pointerId, p); (e.currentTarget as Element).setPointerCapture(e.pointerId);
    if (fingers.size === 1) { from = p; pulled = false; grabs = under(p.x, p.y); } else { letGo(); pulled = true; }
  }
  const letGo = () => { if (grabs >= 0 && pulled) send({ hold: -1, x: 0, y: 0 }); grabs = -1; };
  function move(e: PointerEvent) {
    if (!ready) return;
    const p = spot(e), was = fingers.get(e.pointerId);
    if (!was) { if (e.pointerType === "mouse") { const o = under(p.x, p.y); if (o !== over) { over = o; again(); } } return; }
    if (fingers.size === 2) {
      const other = [...fingers].find(([id]) => id !== e.pointerId)![1], before = Math.hypot(was.x - other.x, was.y - other.y), now = Math.hypot(p.x - other.x, p.y - other.y);
      if (before > 1) zoom(now / before, (p.x + other.x) / 2, (p.y + other.y) / 2);
      slide((p.x - was.x) / 2, (p.y - was.y) / 2);
    } else {
      if (!pulled && Math.hypot(p.x - from.x, p.y - from.y) < 4) return;
      pulled = true;
      if (grabs >= 0) { touched = true; const x = mx(p.x), y = my(p.y); goal[2 * grabs] = at[2 * grabs] = x; goal[2 * grabs + 1] = at[2 * grabs + 1] = y; settles = true; send({ hold: grabs, x, y }); }
      else slide(p.x - was.x, p.y - was.y);
    }
    fingers.set(e.pointerId, p);
    again();
  }
  function slide(x: number, y: number) { touched = true; to.x -= x / to.zoom; to.y -= y / to.zoom; cam.x -= x / cam.zoom; cam.y -= y / cam.zoom; }
  function up(e: PointerEvent) {
    if (!fingers.delete(e.pointerId)) return;
    if (e.type === "pointerup" && !pulled && grabs >= 0) onpick(names[grabs]);
    letGo();
    again();
  }
  function wheel(e: WheelEvent) { e.preventDefault(); const p = spot(e); zoom(Math.exp(-(e.deltaMode ? e.deltaY * 33 : e.deltaY) * 0.0016), p.x, p.y); }
  function keys(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    const far = e.shiftKey ? 180 : 60, way = ({ ArrowLeft: [1, 0], ArrowRight: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] } as Record<string, number[]>)[e.key];
    if (way) { touched = true; to = { ...to, x: to.x - (way[0] * far) / to.zoom, y: to.y - (way[1] * far) / to.zoom }; again(); }
    else if (e.key === "+" || e.key === "=") zoom(1.35);
    else if (e.key === "-") zoom(1 / 1.35);
    else if (e.key === "0") fit();
    else return;
    e.preventDefault(); e.stopPropagation();
  }

  // ---- Its room, its look, its notes ----
  function measure() {
    if (!box || !glass || !ink) return;
    w = box.clientWidth; h = box.clientHeight; dots = Math.min(3, devicePixelRatio || 1);
    for (const c of [glass, ink]) { c.width = Math.round(w * dots); c.height = Math.round(h * dots); }
    drew = false;
    if (!touched && ready) whole();
    again();
  }
  onMount(() => {
    pen = drawer(glass!);
    if (!pen) { bad = true; return; }
    colours();
    const size = new ResizeObserver(measure); size.observe(box!);
    glass!.parentElement!.addEventListener("wheel", wheel, { passive: false });
    void document.fonts?.ready.then(() => { colours(); wide.clear(); again(); });
    const lost = () => { bad = true; };
    glass!.addEventListener("webglcontextlost", lost);
    return () => {
      gone = true; size.disconnect(); worker?.terminate(); glass?.removeEventListener("webglcontextlost", lost); pen?.free();
      if (ready) for (let i = 0; i < n; i++) stood.set(names[i], [goal[2 * i], goal[2 * i + 1]]);
    };
  });
  $effect(() => { pages; links; return untrack(() => whenStill(() => { if (!gone && pen) { drew = false; take(); } })); });
  $effect(() => { theme.palette; schemeIsDark(); untrack(() => { requestAnimationFrame(() => { if (!gone && pen) { colours(); drew = false; again(); } }); }); });
  $effect(() => { lit; over; chosen; untrack(again); });
  // A note opens over the right side: the map makes room, and its dot comes into the middle of what is left.
  $effect(() => { chosen; cover; untrack(() => {
    const i = by.get(chosen);
    if (i === undefined || !ready) { if (!touched && ready) whole(); return again(); }
    const x = (goal[2 * i] - to.x) * to.zoom + mid(), y = (goal[2 * i + 1] - to.y) * to.zoom + h / 2;
    if (x < 70 || x > w - cover - 70 || y < 60 || y > h - 60) { touched = true; to = { ...to, x: goal[2 * i], y: goal[2 * i + 1], zoom: Math.max(to.zoom, 0.8) }; }
    again();
  }); });
</script>

<div class="map" bind:this={box}>
  {#if bad}<p>The map cannot be drawn on this PC right now. The list beside it has all notes.</p>{/if}
  <canvas bind:this={glass} class:ready aria-hidden="true"></canvas>
  <canvas bind:this={ink} class:ready aria-hidden="true"></canvas>
  <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
  <div class="hand" class:over={over >= 0} role="application" tabindex="0" aria-label="The map of your notes. The arrow keys move it, plus and minus zoom, and the list beside it opens a note." onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={up} onpointerleave={() => { if (over >= 0) { over = -1; again(); } }} ondblclick={(e) => { const p = spot(e); if (under(p.x, p.y) < 0) zoom(1.8, p.x, p.y); }} onkeydown={keys}></div>
</div>

<style>
  .map { position: absolute; inset: 0; overflow: hidden; border-radius: inherit; }
  canvas, .hand { position: absolute; inset: 0; width: 100%; height: 100%; }
  canvas { opacity: 0; transition: opacity 420ms var(--ease-out); font-size-adjust: none; }
  canvas.ready { opacity: 1; }
  .hand { touch-action: none; cursor: grab; border-radius: inherit; outline-offset: -3px; }
  .hand:active { cursor: grabbing; }
  .hand.over { cursor: pointer; }
  p { position: absolute; inset: 0; display: grid; place-content: center; margin: 0; padding: 30px; text-align: center; color: var(--ink-soft); }
</style>

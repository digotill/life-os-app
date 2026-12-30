<!-- The map of Life: drawn here in the colours of the look, out of the free pieces of OpenFreeMap (places.rs brings and keeps them).
     A drag moves it, the wheel or two fingers bring it nearer, and what stands on it are real buttons. Nothing runs while it stands still. -->
<script lang="ts" module>
  import type { Spot } from "./pieces";
  /** `n`: how many events are there. `home`: it is drawn as a house. */
  export type Pin = Spot & { name: string; n: number; home?: boolean };
</script>

<script lang="ts">
  import { onMount, tick, untrack } from "svelte";
  import { moving } from "$lib/motion";
  import { invoke } from "@tauri-apps/api/core";
  import { CLOSEST, MAX, MIN, SIDE, far, fit, groups, offSquare, onSquare, readPiece, squares, type Piece } from "./pieces";
  import { paint, wordsOf, type Inks, type Word } from "./paint";

  let { pins, me = null, draft = null, chosen = "", label, onpick, onspot }: {
    pins: Pin[]; me?: Spot | null; /** a spot that is not saved yet */ draft?: Spot | null; chosen?: string; label: string;
    onpick: (name: string) => void; /** a press on the map itself */ onspot?: (s: Spot) => void;
  } = $props();

  let box = $state<HTMLDivElement>(), canvas = $state<HTMLCanvasElement>(), probe = $state<HTMLDivElement>();
  let blank = $state(false); // no piece could be had
  let w = 0, h = 0, dots = 1;
  let x = 0.5, y = 0.34, zoom = 2; // the middle, on the world square
  let goal: { x: number; y: number; zoom: number } | null = null;
  /** While the wheel turns, this spot stays under the mouse. */
  let hold: { left: number; top: number; x: number; y: number } | null = null;
  let drift: { x: number; y: number } | null = null; // px in one ms, after the hand let go
  let inks: Inks | undefined, family = "";
  let ready = false, asked = false, last = 0;

  // ---- The pieces ----

  const pieces = new Map<string, Piece | "wait" | number>(); // a number: it failed, and when
  const drawn = new Map<string, { pic: HTMLCanvasElement; words: Word[] }>();
  const KEEP = 44, AGAIN = 15_000;
  let going = 0, gone = false;
  const key = (z: number, x: number, y: number) => `${z}/${x}/${y}`;
  /** The piece a square is cut from: itself, or the closest one there is. */
  const source = (q: { z: number; x: number; y: number }) => { const d = Math.max(0, q.z - CLOSEST), n = 2 ** d, X = Math.floor(q.x / n), Y = Math.floor(q.y / n); return { z: q.z - d, x: X, y: Y, off: { x: q.x - X * n, y: q.y - Y * n, n } }; };

  async function bring(z: number, x: number, y: number) {
    const k = key(z, x, y), had = pieces.get(k);
    if (going >= 6 || had === "wait" || (typeof had === "number" && Date.now() - had < AGAIN) || (had && typeof had === "object")) return;
    pieces.set(k, "wait"); going++;
    try {
      const b = await invoke<ArrayBuffer>("map_piece", { z, x, y });
      pieces.set(k, readPiece(new Uint8Array(b)));
      blank = false;
    } catch {
      pieces.set(k, Date.now());
      if (!drawn.size) blank = true;
    }
    going--;
    for (const old of pieces.keys()) { if (pieces.size <= 80) break; if (typeof pieces.get(old) === "object") pieces.delete(old); }
    if (!gone) again();
  }

  /** Draws one square into its own picture. */
  function make(q: { z: number; x: number; y: number }, piece: Piece, off: { x: number; y: number; n: number }) {
    const side = Math.round(SIDE * dots), pic = document.createElement("canvas");
    pic.width = pic.height = side;
    const c = pic.getContext("2d", { alpha: false });
    if (!c || !inks) return;
    paint(c, piece, inks, q.z, off, side, dots);
    drawn.set(key(q.z, q.x, q.y), { pic, words: wordsOf(piece, q.z, off) });
    for (const old of drawn.keys()) { if (drawn.size <= KEEP) break; drawn.delete(old); }
  }

  // ---- One picture ----

  const again = () => { if (!asked && ready) { asked = true; requestAnimationFrame(frame); } };
  function frame(now: number) {
    asked = false;
    if (moving()) return again(); // a page changes: the map stands still
    if (gone || !canvas?.isConnected || !w || !h) return;
    const ms = Math.min(48, now - last); last = now;
    move(ms);
    const c = canvas.getContext("2d", { alpha: false });
    if (!c || !inks) return;
    const z = Math.max(0, Math.min(17, Math.floor(zoom + 0.35))), all = squares(x, y, zoom, w, h, z);
    c.setTransform(dots, 0, 0, dots, 0, 0);
    c.fillStyle = inks.ground;
    c.fillRect(0, 0, w, h);
    let made = false, words: (Word & { left: number; top: number; side: number })[] = [];
    for (const q of all) {
      const k = key(q.z, q.x, q.y);
      let d = drawn.get(k);
      if (!d) {
        const s = source(q), piece = pieces.get(key(s.z, s.x, s.y));
        if (piece && typeof piece === "object") { if (made) again(); else { make(q, piece, s.off); made = true; d = drawn.get(k); } }
        else void bring(s.z, s.x, s.y);
      }
      if (d) { drawn.delete(k); drawn.set(k, d); c.drawImage(d.pic, q.left, q.top, q.side + 0.6, q.side + 0.6); for (const t of d.words) words.push({ ...t, left: q.left, top: q.top, side: q.side }); }
      else older(c, q);
    }
    write(c, words);
    stand();
    if (made || goal || drift || hold) again();
  }
  /** Until a square is there, the one it lies in stands in its place, larger. */
  function older(c: CanvasRenderingContext2D, q: { z: number; x: number; y: number; left: number; top: number; side: number }) {
    for (let up = 1; up <= Math.min(5, q.z); up++) {
      const n = 2 ** up, d = drawn.get(key(q.z - up, Math.floor(q.x / n), Math.floor(q.y / n)));
      if (!d) continue;
      const s = d.pic.width / n;
      return c.drawImage(d.pic, (q.x % n) * s, (q.y % n) * s, s, s, q.left, q.top, q.side + 0.6, q.side + 0.6);
    }
  }

  const wide = new Map<string, number>();
  function write(c: CanvasRenderingContext2D, words: (Word & { left: number; top: number; side: number })[]) {
    const taken: { l: number; t: number; r: number; b: number; text: string }[] = [];
    c.textAlign = "center"; c.textBaseline = "middle"; c.lineJoin = "round";
    for (const t of words.sort((a, b) => a.rank - b.rank)) {
      const px = t.left + t.x * t.side, py = t.top + t.y * t.side;
      if (px < -60 || py < -20 || px > w + 60 || py > h + 20) continue;
      const font = `${t.bold ? 700 : 400} ${t.size}px ${family}`, k = font + t.text;
      c.font = font;
      let long = wide.get(k);
      if (long === undefined) wide.set(k, (long = c.measureText(t.text).width));
      if (t.turn !== undefined && long > t.long! * t.side * 1.15) continue; // the road is shorter than its name
      const [cos, sin] = [Math.abs(Math.cos(t.turn ?? 0)), Math.abs(Math.sin(t.turn ?? 0))], bw = (long * cos + t.size * sin) / 2 + 6, bh = (long * sin + t.size * cos) / 2 + 4;
      const b = { l: px - bw, r: px + bw, t: py - bh, b: py + bh, text: t.text };
      if (taken.some((o) => (b.l < o.r && o.l < b.r && b.t < o.b && o.t < b.b) || (o.text === b.text && Math.hypot(o.l - b.l, o.t - b.t) < 320))) continue;
      taken.push(b);
      c.save();
      c.translate(px, py);
      if (t.turn !== undefined) c.rotate(t.turn);
      c.strokeStyle = inks!.halo; c.lineWidth = 3.5; c.strokeText(t.text, 0, 0);
      c.fillStyle = inks!.word; c.fillText(t.text, 0, 0);
      c.restore();
    }
  }

  // ---- What moves it ----

  const px = () => SIDE * 2 ** zoom; // the whole world in px
  function keep() { zoom = Math.max(MIN, Math.min(MAX, zoom)); x = ((x % 1) + 1) % 1; const half = Math.min(0.5, h / 2 / px()); y = Math.max(half, Math.min(1 - half, y)); }
  function move(ms: number) {
    if (goal) {
      const t = 1 - Math.exp(-ms / (hold ? 70 : 150));
      zoom += (goal.zoom - zoom) * t;
      if (hold) { x = hold.x - (hold.left - w / 2) / px(); y = hold.y - (hold.top - h / 2) / px(); }
      else { x += (goal.x - x) * t; y += (goal.y - y) * t; }
      if (Math.abs(goal.zoom - zoom) < 0.002 && (hold || Math.hypot(goal.x - x, goal.y - y) * px() < 0.4)) { if (!hold) ({ x, y } = goal); zoom = goal.zoom; goal = hold = null; }
    }
    if (drift) {
      x -= (drift.x * ms) / px(); y -= (drift.y * ms) / px();
      const slow = Math.exp(-ms / 240);
      drift = Math.hypot(drift.x, drift.y) < 0.02 ? null : { x: drift.x * slow, y: drift.y * slow };
    }
    keep();
  }
  /** Shows all of these. From far away it is there at once: a flight over an ocean would only show holes. */
  export function show(spots: Spot[], now = false, closest = 15) {
    if (!spots.length) return;
    seen = { spots, closest };
    if (!ready) return;
    const to = fit(spots, w, h, 90, closest)!;
    const off = Math.hypot(to.x - x, to.y - y) * SIDE * 2 ** Math.min(zoom, to.zoom);
    drift = hold = null;
    if (now || off > 4 * Math.max(w, h)) { ({ x, y, zoom } = to); goal = null; } else goal = to;
    again();
  }
  /** What was shown last, until a hand moves the map: it is shown again when the map gets another size. */
  let seen: { spots: Spot[]; closest: number } | null = null;
  export function nearer(by: number, left = w / 2, top = h / 2) {
    drift = seen = null;
    const p = px();
    hold = { left, top, x: x + (left - w / 2) / p, y: y + (top - h / 2) / p };
    goal = { x, y, zoom: Math.max(MIN, Math.min(MAX, (goal?.zoom ?? zoom) + by)) };
    again();
  }
  const at = (e: MouseEvent) => { const r = box!.getBoundingClientRect(); return { left: e.clientX - r.left, top: e.clientY - r.top }; };
  function wheel(e: WheelEvent) {
    e.preventDefault();
    const p = at(e), by = e.deltaMode ? e.deltaY * 30 : e.deltaY;
    nearer(Math.max(-1.2, Math.min(1.2, -by / (e.ctrlKey ? 60 : 240))), p.left, p.top);
  }
  let hand: { id: number; left: number; top: number; went: number; t: number; vx: number; vy: number } | null = null;
  let held = $state(false);
  function down(e: PointerEvent) {
    if (e.button || (e.target as HTMLElement).closest("button, a")) return;
    box!.setPointerCapture(e.pointerId);
    hand = { id: e.pointerId, left: e.clientX, top: e.clientY, went: 0, t: e.timeStamp, vx: 0, vy: 0 };
    goal = hold = drift = null; held = true;
  }
  function drag(e: PointerEvent) {
    if (hand?.id !== e.pointerId) return;
    const dx = e.clientX - hand.left, dy = e.clientY - hand.top, ms = Math.max(1, e.timeStamp - hand.t);
    x -= dx / px(); y -= dy / px();
    Object.assign(hand, { left: e.clientX, top: e.clientY, went: hand.went + Math.hypot(dx, dy), t: e.timeStamp, vx: hand.vx * 0.6 + (dx / ms) * 0.4, vy: hand.vy * 0.6 + (dy / ms) * 0.4 });
    if (hand.went >= 4) seen = null;
    again();
  }
  function up(e: PointerEvent) {
    if (hand?.id !== e.pointerId) return;
    const h0 = hand; hand = null; held = false;
    if (h0.went < 4) { const p = at(e); if (e.type === "pointerup") onspot?.(offSquare(x + (p.left - w / 2) / px(), y + (p.top - h / 2) / px())); }
    else if (e.timeStamp - h0.t < 60 && Math.hypot(h0.vx, h0.vy) > 0.1) drift = { x: h0.vx, y: h0.vy };
    again();
  }
  function keys(e: KeyboardEvent) {
    if (e.target !== box) return;
    const by = { ArrowLeft: [-120, 0], ArrowRight: [120, 0], ArrowUp: [0, -120], ArrowDown: [0, 120] }[e.key];
    if (by) { drift = hold = seen = null; const from = goal ?? { x, y, zoom }; goal = { x: from.x + by[0] / px(), y: from.y + by[1] / px(), zoom: from.zoom }; again(); }
    else if (e.key === "+" || e.key === "=") nearer(0.7);
    else if (e.key === "-") nearer(-0.7);
    else return;
    e.preventDefault();
  }

  // ---- What stands on it ----

  type Set = { key: string; pins: Pin[]; x: number; y: number };
  let sets = $state.raw<Set[]>([]);
  const flags = new Map<HTMLElement, () => Spot | null>();
  /** Keeps an element over its spot. */
  function over(node: HTMLElement, spot: () => Spot | null) { flags.set(node, spot); again(); return { update: (s: () => Spot | null) => { flags.set(node, s); again(); }, destroy: () => { flags.delete(node); } }; }
  const place = (s: Spot) => { const p = onSquare(s); let dx = p.x - x; dx -= Math.round(dx); return { left: dx * px() + w / 2, top: (p.y - y) * px() + h / 2 }; };
  function stand() {
    const next = groups(pins.map((p) => ({ ...place(p), pin: p }))).map((g) => { const all = g.map((o) => o.pin), lead = all.find((p) => p.name === chosen) ?? all[0]; return { key: lead.name, pins: all, ...onSquare(lead) }; });
    if (next.length !== sets.length || next.some((s, i) => s.key !== sets[i].key || s.pins.length !== sets[i].pins.length || s.pins.some((p, j) => p !== sets[i].pins[j]))) { sets = next; void tick().then(again); }
    for (const [node, spot] of flags) {
      const s = spot(), p = s && place(s);
      node.style.transform = p ? `translate(${p.left.toFixed(1)}px, ${p.top.toFixed(1)}px)` : "translate(-999px, 0)";
    }
  }
  $effect(() => { void pins; void chosen; void me; void draft; untrack(again); });
  const pick = (s: Set) => { if (s.pins.length === 1) onpick(s.pins[0].name); else if (Math.max(...s.pins.map((p) => far(p, s.pins[0]))) < 0.05) onpick(s.key); else show(s.pins, false, 17); };

  // ---- Its size and its colours ----

  function colours() {
    if (!probe) return;
    inks = Object.fromEntries([...probe.children].map((e) => [(e as HTMLElement).dataset.ink, getComputedStyle(e).color])) as Inks;
    family = getComputedStyle(probe).fontFamily;
    drawn.clear(); wide.clear();
    again();
  }
  onMount(() => {
    const size = new ResizeObserver(([e]) => {
      const { width, height } = e.contentRect;
      if (!width || !height || !canvas) return;
      [w, h] = [width, height];
      dots = Math.min(2, Math.max(1, devicePixelRatio || 1));
      canvas.width = Math.round(w * dots); canvas.height = Math.round(h * dots);
      if (!ready) { ready = true; colours(); }
      if (seen) show(seen.spots, true, seen.closest);
      frame(performance.now()); // now, or it would be empty for one picture
    });
    size.observe(box!);
    const look = new MutationObserver(() => setTimeout(colours, 0));
    look.observe(document.documentElement, { attributes: true, attributeFilter: ["data-scheme", "data-palette", "data-font", "style"] });
    void document.fonts?.ready.then(() => { wide.clear(); again(); });
    box!.addEventListener("wheel", wheel, { passive: false });
    return () => { gone = true; size.disconnect(); look.disconnect(); };
  });
  const INKS = ["ground", "green", "town", "water", "house", "path", "road", "main", "rail", "border", "word", "halo", "wet"];
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div class="map" class:held class:aim={!!onspot} bind:this={box} role="application" aria-label={label} tabindex="0" data-still onpointerdown={down} onpointermove={drag} onpointerup={up} onpointercancel={up} onkeydown={keys}>
  <canvas bind:this={canvas} aria-hidden="true"></canvas>
  <div class="inks" bind:this={probe} aria-hidden="true">{#each INKS as k (k)}<i data-ink={k}></i>{/each}</div>
  {#if me}<span class="me" use:over={() => me}><b></b></span>{/if}
  {#each sets as s (s.key)}
    {@const n = s.pins.reduce((a, p) => a + p.n, 0)}
    <span class="at" class:top={s.key === chosen} use:over={() => s.pins.find((p) => p.name === s.key) ?? s.pins[0]}>
      <button type="button" class="pin" class:on={s.key === chosen} aria-pressed={s.key === chosen} aria-label={s.pins.length > 1 ? `${s.pins.length} places: ${s.pins.map((p) => p.name).join(", ")}` : `${s.key}${n ? `, ${n} ${n === 1 ? "event" : "events"}` : ""}`} onclick={() => pick(s)}>
        {#if s.pins.length > 1}<em>{s.pins.length} places</em>
        {:else}
          {#if s.pins[0].home}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.5 7.6L8 3l5.5 4.6M4 6.8V13h8V6.8" /></svg>{/if}
          <em>{s.key}</em>
        {/if}
        {#if n}<b>{n}</b>{/if}
      </button>
    </span>
  {/each}
  {#if draft}<span class="at top" use:over={() => draft}><span class="pin on new"><em>Here</em></span></span>{/if}
  {#if blank}<p class="blank float">The map needs the internet once. Your places still stand on it.</p>{/if}
  <small class="from">© OpenStreetMap, OpenMapTiles, OpenFreeMap</small>
</div>

<style>
  .map { position: relative; overflow: hidden; width: 100%; height: 100%; border-radius: inherit; background: var(--card); cursor: grab; touch-action: none; user-select: none; }
  .map.aim { cursor: crosshair; }
  .map.held { cursor: grabbing; }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; font-size-adjust: none; }

  /* The colours of the map come from the look: the paper is the page, the roads are its ink, the parks and the water keep a breath of their own. */
  .inks { position: absolute; visibility: hidden; pointer-events: none; }
  [data-ink="ground"] { color: color-mix(in oklab, var(--bg) 98%, var(--ink) 2%); }
  [data-ink="town"] { color: color-mix(in oklab, var(--bg) 95%, var(--ink) 5%); }
  [data-ink="green"] { color: color-mix(in oklab, var(--bg) 82%, oklch(0.62 0.09 145)); }
  [data-ink="water"] { color: color-mix(in oklab, var(--bg) 66%, oklch(0.6 0.07 235)); }
  [data-ink="house"] { color: color-mix(in oklab, var(--bg) 89%, var(--ink) 11%); }
  [data-ink="path"] { color: color-mix(in oklab, var(--bg) 72%, var(--ink) 28%); }
  [data-ink="road"] { color: color-mix(in oklab, var(--bg) 82%, var(--ink) 18%); }
  [data-ink="main"] { color: color-mix(in oklab, var(--bg) 55%, var(--gold) 45%); }
  [data-ink="rail"] { color: color-mix(in oklab, var(--bg) 70%, var(--ink) 30%); }
  [data-ink="border"] { color: color-mix(in oklab, var(--bg) 50%, var(--ink) 50%); }
  [data-ink="word"], [data-ink="wet"] { color: var(--ink-soft); }
  [data-ink="halo"] { color: var(--bg); }

  .at, .me { position: absolute; left: 0; top: 0; width: 0; height: 0; will-change: transform; }
  .at.top { z-index: 2; }
  :global([data-scheme="light"]) .pin:not(.on) { background: var(--card); }
  .pin {
    position: absolute; left: 0; bottom: 9px; translate: -50% 0;
    display: flex; align-items: center; gap: 7px; min-height: 34px; max-width: 220px; padding: 4px 13px;
    border-radius: 999px; background: color-mix(in oklab, var(--card) 88%, var(--ink) 12%); color: var(--ink); border: 1px solid color-mix(in srgb, var(--ink) 16%, transparent); box-shadow: var(--shadow-float);
    font-size: 14px; font-weight: 600; white-space: nowrap; cursor: pointer;
    transition: scale 120ms var(--ease-out);
  }
  .pin::after { content: ""; position: absolute; left: 50%; bottom: -5px; width: 9px; height: 9px; margin-left: -4.5px; rotate: 45deg; border-radius: 0 0 3px; background: inherit; }
  .pin::before { content: ""; position: absolute; inset: -5px -2px -9px; }
  .pin:active { scale: 0.97; }
  .pin em { overflow: hidden; text-overflow: ellipsis; font-style: normal; }
  .pin b { min-width: 21px; padding: 1px 6px; border-radius: 999px; background: var(--accent); color: var(--accent-ink); font-size: 12.5px; text-align: center; font-variant-numeric: tabular-nums; }
  .pin.on { background: var(--accent); color: var(--accent-ink); border-color: var(--accent); }
  .pin.on b { background: var(--accent-ink); color: var(--accent); }
  .pin svg { flex: none; width: 15px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .new { pointer-events: none; }
  .me b { position: absolute; left: -8px; top: -8px; width: 16px; height: 16px; border-radius: 50%; background: var(--good); border: 3px solid var(--card); box-shadow: 0 0 0 9px color-mix(in srgb, var(--good) 26%, transparent), var(--shadow); }

  .blank { position: absolute; left: 50%; bottom: 40px; translate: -50% 0; width: max-content; max-width: calc(100% - 40px); margin: 0; padding: 10px 16px; border-radius: 14px; font-size: 14px; }
  .from { position: absolute; right: 10px; bottom: 6px; padding: 1px 7px; border-radius: 999px; background: color-mix(in srgb, var(--bg) 78%, transparent); color: var(--ink-soft); font-size: 11.5px; pointer-events: none; }
</style>

<!-- PC > Storage: what is in a folder, as blocks whose size is their share. A press on one opens it out of its place: it grows until
     it is the whole picture, its neighbours go out of the view, and what is in it comes with it. The way back is the same move the
     other way round. All of it follows one number on a spring (media/unfold.ts), so a press halfway turns it with its speed.
     Each block is a cut out of the whole picture (clip-path), so its corners stay round and its words are never stretched. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { now, part, run, spring, type Way } from "$lib/media/unfold";
  import { tip } from "$lib/viz/tip";
  import { phone } from "$lib/phone";
  import { room } from "./activity-logic";
  import { BLOCKS, SMALL, columns, cut, holds, hole, inner, nameOf, next, outer, picture, share, type Cell, type Item, type Line, type Open, type Rect } from "./storage-logic";

  let { disk, open, live = false, onopen, onitem, onfew, onup, onnear }: {
    disk: string; open: Open; /** a look goes on: the blocks grow */ live?: boolean; onopen: (i: Item) => void; /** a press on a file, or a right click on anything */ onitem: (i: Item, at: HTMLElement, point?: { x: number; y: number }) => void;
    onfew: (few: Item[], at: HTMLElement, point: { x: number; y: number }) => void; onup: () => void; /** it may be opened in a moment */ onnear: (i: Item) => void;
  } = $props();

  type Layer = { key: string; chain: string; total: number; top: boolean; cells: Cell[]; gone: Cell[]; lines: Line[]; few: Item[] };
  let w = $state(0), h = $state(0);
  /** One picture, and while it moves two: the outer one first. */
  let layers = $state.raw<Layer[]>([]);
  let here = $state("");
  let quick = $state(false); // the window has another size: the blocks stand there at once
  let box = $state<HTMLElement>();
  let ring = $state(""); // the block with the focus: its own frame would be cut away with the rest of it
  let way: Way | undefined, from: Rect | undefined; // the block it opens out of

  function build(o: Open, old?: Layer): Layer {
    const last = o.way.at(-1)!, top = o.way.length === 1;
    // The big blocks of the disk all stay: the smallest has room for a finger.
    const p = picture(o, w, h, phone.current ? 47 : 30, top ? (live ? 0.03 : phone.current ? 0.026 : 0.016) : 0, live ? (top ? columns(w, h) : old?.lines) : undefined, live && top);
    const gone = (old?.cells ?? []).filter((c) => !p.cells.some((n) => n.key === c.key)).map((c) => ({ ...c, rect: { x: c.rect.x + c.rect.w / 2, y: c.rect.y + c.rect.h / 2, w: 0, h: 0 } }));
    return { key: `${disk}:${last.chain}`, chain: last.chain, total: o.size, top, gone, ...p };
  }

  let clean = 0;
  $effect(() => {
    const o = open, size = [w, h];
    untrack(() => { if (size[0] && size[1]) show(o); });
  });
  let was = "";
  function show(o: Open) {
    const key = `${disk}:${o.way.at(-1)!.chain}`, cur = layers.find((l) => l.key === here), size = `${w}x${h}`;
    const resized = size !== was;
    was = size;
    if (!cur || resized) { stop(); quick = true; layers = [build(o)]; here = key;  tick().then(() => requestAnimationFrame(() => (quick = false))); return; }
    if (key === here) {
      const l = build(o, cur);
      layers = layers.map((x) => (x === cur ? l : x));
      clearTimeout(clean);
      if (l.gone.length) clean = window.setTimeout(() => { layers = layers.map((x) => (x.gone.length ? { ...x, gone: [] } : x)); }, 700);
      return;
    }
    const to = key.slice(disk.length + 1), same = cur.key.startsWith(`${disk}:`), deeper = holds(cur.chain, to);
    if (!same || (!deeper && !holds(to, cur.chain))) { stop(); swaps = true; layers = [build(o)]; here = key; tick().then(() => (swaps = false)); return; } // another disk: nothing to grow out of
    move(o, key, deeper, cur);
  }
  const stop = () => { for (const a of way?.runs ?? []) a.cancel(); way = undefined; };

  async function move(o: Open, key: string, deeper: boolean, cur: Layer) {
    const back = way && layers.find((l) => l.key === key); // a second press on the way: it turns round where it is
    const { x, v } = back ? now(way!) : { x: deeper ? 0 : 1, v: 0 };
    const had = box?.contains(document.activeElement);
    if (!back) {
      const l = build(o);
      layers = deeper ? [cur, l] : [l, cur];
      from = hole(layers[0].cells, layers[1].chain, w, h);
    }
    here = key; 
    await tick();
    if (here !== key || !box || layers.length < 2 || !from) return;
    stop();
    const s = spring(x, v, deeper ? 1 : 0), at = from, [out, into] = layers, parts: [HTMLElement, (k: number) => Keyframe][] = [];
    const move = (r: Rect) => `translate(${r.x.toFixed(2)}px, ${r.y.toFixed(2)}px)`;
    for (const el of box.querySelectorAll<HTMLElement>(".cell")) {
      const l = el.dataset.of === out.key ? out : el.dataset.of === into.key ? into : null, c = l?.cells.find((c) => c.key === el.dataset.key);
      if (!l || !c) continue;
      const words = el.firstElementChild as HTMLElement, me = l === out && c.rect === at, place = l === out ? outer : inner;
      parts.push([el, (k) => ({ clipPath: cut(place(c.rect, at, w, h, k), w, h), opacity: l === into ? part(k, 0.05, 0.5) : me ? 1 - part(k, 0.6, 1) : 1 - part(k, 0.1, 0.8) })]);
      if (words) parts.push([words, (k) => ({ transform: move(place(c.rect, at, w, h, k)), opacity: l === into ? part(k, 0.35, 0.85) : 1 - part(k, 0, me ? 0.3 : 0.6) })]);
    }
    if (!parts.length) { layers = layers.filter((l) => l.key === here); return; }
    const mine = (way = { spring: s, runs: run(parts, s) });
    mine.runs[0].onfinish = () => { if (way !== mine) return; layers = layers.filter((l) => l.key === here); tick().then(() => { if (way === mine) stop(); }); };
    // The keys go on where the eye is: in the first block, or on the one that just closed.
    if (had) { const k = deeper ? into.cells[0]?.key : out.cells.find((c) => c.rect === at)?.key; cell(k)?.focus({ preventScroll: true }); }
  }
  /** A picture with nothing to grow out of comes softly. */
  const appear = (el: HTMLElement) => fade(el, { duration: way || layers.length > 1 ? 0 : 200 });
  let swaps = false;
  /** The one of the other disk goes as the new one comes. */
  const leave = (el: HTMLElement) => fade(el, { duration: swaps ? 200 : 0 });
  const cell = (key?: string | null) => [...(box?.querySelectorAll<HTMLElement>(".cell") ?? [])].find((e) => e.dataset.of === here && e.dataset.key === key);

  /** Where a pop-up opens: at the mouse, else on the block. The button itself is as large as the whole picture. */
  function spot(c: Cell, e: MouseEvent) {
    if (e.clientX || e.clientY) return { x: e.clientX, y: e.clientY };
    const b = box!.getBoundingClientRect();
    return { x: b.left + c.rect.x + Math.min(40, c.rect.w / 2), y: b.top + c.rect.y + Math.min(40, c.rect.h / 2) };
  }
  function press(l: Layer, c: Cell, e: MouseEvent & { currentTarget: HTMLElement }) {
    if (!c.item) onfew(l.few, e.currentTarget, spot(c, e));
    else if (c.item.chain !== null && !c.item.closed) onopen(c.item);
    else onitem(c.item, e.currentTarget, spot(c, e));
  }
  function key(e: KeyboardEvent) {
    if (e.key === "Backspace" || (e.key === "Escape" && !layers.find((l) => l.key === here)?.top)) { e.preventDefault(); e.stopPropagation(); onup(); return; }
    const [dx, dy] = { ArrowRight: [1, 0], ArrowLeft: [-1, 0], ArrowDown: [0, 1], ArrowUp: [0, -1] }[e.key] ?? [0, 0];
    if (!dx && !dy) return;
    e.preventDefault();
    const l = layers.find((l) => l.key === here), k = (e.target as HTMLElement).dataset.key;
    if (l && k) cell(next(l.cells, k, dx, dy))?.focus({ preventScroll: true });
  }
  const framed = $derived(layers.length === 1 && ring ? layers[0].cells.find((c) => c.key === ring)?.rect : undefined);
  /** What fits on a block: the size in large letters, a line with it, the name alone, or nothing. */
  const fit = (r: Rect) => (r.w > 150 && r.h > 92 ? "l" : r.w > 88 && r.h > 50 ? "m" : r.w > 58 && r.h > 28 ? "s" : "");
  const deep = (l: Layer, i: number) => (l.top ? 46 : 54 - (30 * i) / Math.max(6, l.cells.length));
  const says = (l: Layer, c: Cell) => `${c.item ? nameOf(c.item) : "Smaller things"}, ${room(c.size)}, ${share(c.size, l.total)}`;
  const color = (l: Layer, c: Cell) => BLOCKS[c.item?.block ?? l.cells[0]?.item?.block ?? "rest"].color;
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="map" class:live class:quick role="group" aria-label="What takes the room" bind:this={box} bind:clientWidth={w} bind:clientHeight={h} onkeydown={key} data-still>
  {#each layers as l (l.key)}
    <div class="layer" inert={l.key !== here} in:appear out:leave>
      {#each [...l.cells, ...l.gone] as c, i (c.key)}
        {@const size = fit(c.rect)}
        <button class="cell" class:few={c.key === SMALL} data-of={l.key} data-key={c.key} style:clip-path={cut(c.rect, w, h)} style:--c={color(l, c)} style:--m="{c.key === SMALL ? 14 : deep(l, i)}%" in:fade={{ duration: 260, delay: live ? 800 : 0 }}
          aria-label={says(l, c)} aria-haspopup={c.item?.chain ? undefined : "dialog"}
          onpointerdown={() => c.item?.chain && onnear(c.item)} onclick={(e) => press(l, c, e)}
          oncontextmenu={(e) => { if (!c.item) return; e.preventDefault(); onitem(c.item, e.currentTarget, spot(c, e)); }}
          onfocus={() => (ring = c.key)} onblur={() => (ring = "")}>
          <span class="words {size}" use:tip={size === "l" || size === "m" ? "" : says(l, c)} style:transform="translate({c.rect.x.toFixed(2)}px, {c.rect.y.toFixed(2)}px)" style:width="{Math.max(0, c.rect.w)}px" style:height="{Math.max(0, c.rect.h)}px">
            {#if size}<b>{c.item ? nameOf(c.item) : "Smaller things"}</b>{#if size !== "s"}<i>{room(c.size)}</i>{/if}{/if}
          </span>
        </button>
      {/each}
    </div>
  {/each}
  {#if framed}<span class="ring" style:left="{framed.x + 1.5}px" style:top="{framed.y + 1.5}px" style:width="{framed.w - 3}px" style:height="{framed.h - 3}px"></span>{/if}
</div>

<style>
  .map { position: relative; height: clamp(340px, 50vh, 560px); overflow: hidden; border-radius: 12px; }
  .layer { position: absolute; inset: 0; }
  .cell { position: absolute; inset: 0; width: 100%; height: 100%; padding: 0; text-align: left; color: var(--ink); background: color-mix(in oklab, var(--c) var(--m), var(--card)); transition: clip-path 520ms var(--ease-out); outline: none; }
  .cell::before { content: ""; position: absolute; inset: 0; background: var(--ink); opacity: 0; transition: opacity 120ms var(--ease-out); }
  .cell:active::before { opacity: 0.12; }
  @media (hover: hover) and (pointer: fine) { .cell:hover::before { opacity: 0.06; } .cell:active::before { opacity: 0.12; } }
  .words { position: absolute; left: 0; top: 0; display: flex; flex-direction: column; justify-content: space-between; padding: 12px 14px; overflow: hidden; transition: transform 520ms var(--ease-out); }
  b { flex: none; font-size: 14.5px; font-weight: 700; line-height: 1.3; overflow: hidden; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow-wrap: anywhere; }
  i { font-style: normal; font-size: 13px; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .l b { font-size: 16px; }
  .l i { font-family: var(--serif); font-size-adjust: none; font-size: 30px; line-height: 1; }
  .m { padding: 9px 11px; justify-content: flex-start; }
  .m b, .s b { display: block; white-space: nowrap; text-overflow: ellipsis; }
  .s { padding: 5px 8px; justify-content: center; }
  .s b { font-size: 12.5px; }
  /* While a look goes on, one step runs into the next. */
  .live .cell, .live .words { transition-duration: 800ms; transition-timing-function: linear; }
  .quick .cell, .quick .words { transition: none; }
  .ring { position: absolute; display: none; border-radius: 9px; box-shadow: inset 0 0 0 2px var(--focus), inset 0 0 0 4px var(--card); pointer-events: none; }
  :global(html[data-tab]) .ring { display: block; }
  @media (max-width: 720px) { .map { height: clamp(360px, 58dvh, 520px); } .words { padding: 10px 11px; } .l i { font-size: 26px; } }
</style>

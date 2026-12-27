<!-- Justified rows (like Google Photos): every row fills the width, each tile keeps its ratio. Only the rows near the screen are in the DOM.
     The shape of a picture may be a guess until it is there. Once he scrolled, a row on the screen never changes for that: the rows above and below it do,
     and the page is scrolled by what those above grew.
     A very tall or wide picture gets a clamped tile; the tile shows it whole, letterboxed. `even` makes an even grid: every tile has that shape and one size. -->
<script lang="ts" generics="T">
  import type { Snippet } from "svelte";
  import { here } from "$lib/shell/keep.svelte";
  import { stack, tileRatio, type Block } from "./justify";
  import { untrack } from "svelte";
  import type { Ratios } from "./ratios.svelte";
  import { Slowly } from "$lib/ui/slowly.svelte";
  import Waiting from "$lib/ui/Waiting.svelte";
  import { read } from "./read";

  type Group = { key: string; items: T[]; head?: number }; // head: height in px of the label above the group, 0 for none
  let { groups, ratios, def, target, gap = 4, even = 0, id, rkey = id, tile, label, first = $bindable(0) }: {
    groups: Group[]; ratios: Ratios; def: number; target: number; gap?: number; even?: number;
    id: (item: T) => string;
    rkey?: (item: T) => string; // the key its ratio is saved under, when not `id`
    tile: Snippet<[T, number, number, number, number]>; // item, global index, x, width, height
    label?: Snippet<[Group]>;
    first?: number; // the first item on the screen
  } = $props();

  const AFTER = 14; // space below a group
  let el = $state<HTMLElement>();
  let width = $state(0);
  let vTop = $state(0); // where the screen starts, in this element's own pixels
  let vH = $state(1000);
  let scroller: HTMLElement | undefined;
  const mine = here();

  // New ratios wait until the scroll rests: laying out 24,000 tiles again mid-scroll drops frames. While the time bar is held they wait
  // too: a page that gets longer under it would run on.
  let ver = $state(0), bumps = 0, scrolled = 0;
  $effect(() => {
    void ratios.ver;
    let t: ReturnType<typeof setTimeout>;
    const apply = () => { if (performance.now() - scrolled < 200 || scroller?.dataset.pulled !== undefined) t = setTimeout(apply, 200); else ver = ++bumps; };
    apply();
    return () => clearTimeout(t);
  });

  type Lay = { blocks: Block[]; total: number; groups: Group[]; how: string; /** where the page must be scrolled to, so that what is on the screen stands still */ to?: number };
  let was: Lay | undefined; // the wall that is on the page now
  const lay = $derived.by((): Lay => {
    void ver;
    const how = [width, target, gap, even].join(), old = was;
    // Where the page is now, before anything of this is drawn.
    const at = scroller?.scrollTop ?? 0, top = old?.blocks.length && el?.isConnected && scroller ? above() : undefined, h = scroller?.clientHeight ?? 0;
    // At the very top nobody scrolled yet: a new picture takes its true shape there as soon as it is known.
    const keep = old && top !== undefined && at >= 2 && old.how === how ? kept(old, top, h) : [];
    const ratio = (k: number, i: number) => tileRatio(ratios.get(rkey(groups[k].items[i])), def);
    const l: Lay = { ...stack(groups.map((g) => ({ n: g.items.length, head: g.head })), ratio, width, target, gap, AFTER, keep.map((x) => x.now), even), groups, how };
    if (!old || top === undefined || at < 2) return l;
    const a = keep[0]?.was ?? old.blocks[near(old.blocks, top)], n = keep[0]?.now.first ?? a?.first, b = a?.cells && l.blocks.find((x) => x.cells && x.first <= n && n <= x.last);
    if (!b) return l;
    l.to = at + b.top - a.top;
    // Near the end the page may get shorter than what is on the screen: that would be pushed down.
    if (keep.length && top + h <= old.total) l.total = Math.max(l.total, top + h + b.top - a.top);
    return l;
  });

  /** The rows on the screen, as they are and with their place in the list of now. Another list may have more or fewer pictures around them. */
  function kept({ blocks, groups: from }: Lay, top: number, h: number) {
    const rows: Block[] = [];
    for (let i = near(blocks, top); i < blocks.length && blocks[i].top < top + h; i++) if (blocks[i].cells) rows.push(blocks[i]);
    if (from === groups) return rows.map((b) => ({ was: b, now: b }));
    const names = (b: Block) => b.cells!.map((c) => id(from[b.k].items[c.i])), starts = new Map(rows.map((b) => [names(b)[0], b]));
    const out: { was: Block; now: Block }[] = [];
    let gi = 0;
    for (const [k, g] of groups.entries()) {
      for (let i = 0; i < g.items.length && starts.size; i++) {
        const b = starts.get(id(g.items[i]));
        if (!b || (out.length && gi + i !== out[out.length - 1].now.last + 1)) continue;
        if (!names(b).every((n, j) => i + j < g.items.length && n === id(g.items[i + j]))) continue;
        starts.delete(names(b)[0]);
        out.push({ was: b, now: { ...b, k, first: gi + i, last: gi + i + b.cells!.length - 1, cells: b.cells!.map((c, j) => ({ ...c, i: i + j })) } });
      }
      gi += g.items.length;
    }
    return out;
  }

  const near = (blocks: Block[], y: number) => { // the first block that ends below y
    let lo = 0, hi = blocks.length;
    while (lo < hi) { const m = (lo + hi) >> 1; if (blocks[m].top + blocks[m].h < y) lo = m + 1; else hi = m; }
    return lo;
  };
  const slowly = new Slowly(900, 400, () => soon()); // px of rows above and below the screen
  const tileKey = (b: Block, c: { i: number }) => `${b.k}:${id(groups[b.k].items[c.i])}`;
  const nameOf = (b: Block) => (b.cells ? tileKey(b, b.cells[0]) : `h${b.k}`);
  const waits = (b: Block, c: { i: number }) => slowly.plain.has(tileKey(b, c));
  const rows = $derived.by(() => {
    const b = lay.blocks, from = near(b, vTop - slowly.over);
    let to = from;
    while (to < b.length && b[to].top < vTop + vH + slowly.over) to++;
    return b.slice(from, to);
  });
  const tiles = () => rows.flatMap((b) => (b.cells ?? []).map((c) => ({ key: tileKey(b, c), top: b.top, bottom: b.top + b.h })));
  const shown = $derived(slowly.plain.size ? rows.filter((b) => !b.cells?.every((c) => waits(b, c))) : rows);
  const plain = $derived(slowly.plain.size ? rows.map((b) => ({ ...b, cells: b.cells?.filter((c) => waits(b, c)) ?? [] })).filter((b) => b.cells.length) : []);

  $effect(() => { first = lay.blocks[near(lay.blocks, vTop)]?.first ?? 0; });

  /** Scrolls only when tile `n` is not on the screen: it comes to the middle. */
  export function show(n: number) {
    const b = lay.blocks.find((x) => x.cells && x.first <= n && n <= x.last);
    if (!b || !scroller || !el) return;
    const top = el.getBoundingClientRect().top - scroller.getBoundingClientRect().top + b.top;
    if (top >= 0 && top + b.h <= scroller.clientHeight) return;
    scroller.scrollTop += top - (scroller.clientHeight - b.h) / 2;
    slowly.whole();
    measure(); // so the tile is built now, and can get the focus
  }

  /** How much of the wall is above the screen, in px. */
  const above = () => scroller!.getBoundingClientRect().top - el!.getBoundingClientRect().top;
  function measure() {
    if (!el?.isConnected || !scroller) return; // left while it still moved: a page that is away has no place
    vTop = above();
    vH = scroller.clientHeight;
    slowly.build(scroller, tiles, vTop, vH);
  }
  const onScroll = () => { scrolled = performance.now(); slowly.scrolled(tiles); soon(); };
  const soon = () => read(measure);

  const fit = () => { if (el?.isConnected) width = Math.floor(el.clientWidth); };
  $effect(() => {
    if (!el) return;
    void mine?.moved; // the page went to the other half: its box is another one
    let p = el.parentElement;
    while (p && !/(auto|scroll)/.test(getComputedStyle(p).overflowY)) p = p.parentElement;
    scroller = p ?? document.documentElement;
    const ro = new ResizeObserver(() => { fit(); soon(); });
    ro.observe(el); ro.observe(scroller);
    scroller.addEventListener("scroll", onScroll, { passive: true });
    fit();
    untrack(measure);
    return () => { ro.disconnect(); scroller!.removeEventListener("scroll", onScroll); read(measure)(); };
  });

  // Before the next picture of the window: the page goes along with the rows that stay.
  $effect(() => {
    const { to } = (was = lay);
    if (to === undefined || !scroller) return;
    if (Math.abs(scroller.scrollTop - to) >= 0.5) scroller.scrollTop = to;
    untrack(measure);
  });
</script>

<!-- data-still: the page's glides (ui/glides.ts) would take a row that keeps its place in the window for one that moved. -->
<div class="jg" data-still bind:this={el} style:height="{lay.total}px">
  {#each shown as b (nameOf(b))}
    {#if b.cells}
      <div class="row" style:top="{b.top}px" style:height="{b.h}px">
        {#each b.cells as c (id(groups[b.k].items[c.i]))}
          {#if !waits(b, c)}
            {@render tile(groups[b.k].items[c.i], b.first + (c.i - b.cells[0].i), c.x, c.w, b.h)}
          {/if}
        {/each}
      </div>
    {:else if label}
      <div class="lab" style:top="{b.top}px" style:height="{b.h}px">{@render label(groups[b.k])}</div>
    {/if}
  {/each}
  <Waiting rows={plain} />
</div>

<style>
  .jg { position: relative; width: 100%; }
  .row, .lab { position: absolute; left: 0; right: 0; }
  .lab { display: flex; flex-direction: column; justify-content: flex-end; }
</style>

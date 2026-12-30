<!-- One kind on a media page, as on a streaming app: a heading with its Add button, then the covers.
     They wrap over as many rows as they need; `row` keeps them on one line that scrolls sideways, until "Show all" opens the wall.
     On Watch and Read (the context "round") a row has no "Show all" and no end: after its last cover comes the first again, big arrows stand at its
     two edges while the mouse is over it, and its name opens the wall or the whole list. -->
<script module lang="ts">
  // What each row looked like when he left it, so going into a title and back changes nothing.
  const kept = new Map<string, { all: boolean; x: number }>();
  const tall = new Map<string, number>(); // how high each row was
  let wideLast = 0; // how wide the last row was: the next one is built right at once, and not a second time when it is measured
  let pressed = -Infinity;
  if (typeof window !== "undefined") for (const t of ["pointerdown", "keydown"]) addEventListener(t, () => (pressed = performance.now()), { capture: true, passive: true });
</script>

<script lang="ts" generics="T">
  import type { Snippet } from "svelte";
  import { getContext, tick, untrack } from "svelte";
  import { near } from "./near";
  import { onPhone, phone } from "$lib/phone";
  import { afterSwap, moving } from "$lib/motion";
  import { grab } from "$lib/ui/dragscroll";
  import { restsUnder } from "./rests";
  import { LAPS, built as builtOf, goesRound, near0, placeFor } from "./round-logic";

  let { title, it = "", keep = title, items, id, tile, add, onall, plain = false, still = false, empty = "", row = false, wide = false, square = false, wait = 0, d = 0 }: {
    title: string; /** the word after it in the other letter */ it?: string; /** its name in memory, where two pages have a shelf of this title */ keep?: string; /** "Show all" opens something else than the wall */ onall?: () => void; /** in a row that goes round: its name opens nothing */ plain?: boolean; /** as tall with nothing in it as with covers */ still?: boolean; items: T[] | undefined; /** what stays the same when the list is read again, so no cover is drawn twice */ id: (it: T) => string; tile: Snippet<[T]>; add?: Snippet; empty?: string; row?: boolean; /** pictures of 270 px, or of as many as it says */ wide?: boolean | number;
    /** square covers */ square?: boolean; /** how many places to hold while the list is not here yet */ wait?: number; d?: number;
  } = $props();
  const flat = getContext<boolean>("flat") ?? false; // no card behind it
  let shown = $state(60); // a wall builds more as you come near its end
  let built = $state(false); // until the page change ends, only the covers that can be seen
  afterSwap().then(() => (built = true));
  const FIRST = 28; // so many of a wall can be in view
  // svelte-ignore state_referenced_locally
  let all = $state(kept.get(keep)?.all ?? false);
  // svelte-ignore state_referenced_locally
  let x = $state(kept.get(keep)?.x ?? 0);
  let el = $state<HTMLElement>();
  const round = getContext<boolean>("round") ?? false;
  let size = $state<DOMRectReadOnly>(); // told after the layout, never asked for while the page is built
  const width = $derived(size?.width || (round ? wideLast : 0));
  $effect(() => { if (round && line && size?.width) wideLast = size.width; });
  const line = $derived(row && !all);
  const gap = $derived(phone.current ? 12 : 16), step = $derived((phone.current ? (wide ? (typeof wide === "number" ? Math.min(wide, 260) : 260) : 140) : wide ? (typeof wide === "number" ? wide : flat ? 326 : 270) : square || flat ? 178 : 152) + gap); // a place and its gap, as in the CSS
  const long = $derived((items?.length ?? 0) * step - gap); // the width of the whole row
  const more = $derived(row && width > 0 && long > width + 1); // the box of the row, without its own room at both ends
  // A row has the covers up to the end of the window, then one window more. It builds on as it moves and never takes one away.
  let far = $state(0);
  const reach = $derived(Math.ceil((x + (width || innerWidth) * (built ? 2 : 1)) / step) + 1);
  $effect.pre(() => { if (reach > untrack(() => far)) far = reach; });
  const cells = $derived(line ? Math.max(far, reach) : built ? shown : FIRST);
  // One that goes round builds what is near the window, and leaves the rest of the line empty.
  const loop = $derived(round && line && !!items && goesRound(items.length, step, width));
  const marks = $derived.by(() => { const had = new Set<string>(); return loop ? items!.map((it, i) => { const k = id(it), n = had.has(k) ? `${k} ${i}` : k; had.add(k); return n; }) : []; }); // each place keeps its cover while others come and go
  const span = $derived(builtOf(x, width, step, items?.length ?? 0)), from = $derived(span[0]), to = $derived(built ? span[1] : Math.min(span[1], reach));
  const door = $derived(round && row && !plain && (more || all || !!onall));
  $effect(() => { if (row) kept.set(keep, { all, x: loop ? near0(x, step, items!.length) : x }); });
  $effect(() => { if (el && line) untrack(() => { if (x) el!.scrollLeft = x; }); });

  // A cover that comes or goes after a press: the ones beside it glide to their new place. The glides of the app only follow what goes up or down.
  let held: Map<Element, DOMRect> | undefined, was: T[] | undefined;
  $effect.pre(() => {
    const now = items, box = untrack(() => el);
    if (now === was) return;
    const before = was;
    was = now;
    held = undefined;
    if (!before || !now || !box || before.length === now.length || moving() || performance.now() - pressed > 1500) return;
    held = new Map([...box.children].filter((c) => !c.matches(".gap, .more, [data-gone]")).map((c) => [c, c.getBoundingClientRect()]));
  });
  $effect(() => {
    void items;
    const h = held;
    held = undefined;
    if (!h) return;
    const ways = [...h].filter(([c]) => c.isConnected).map(([c, a]) => { const b = c.getBoundingClientRect(); return [c, a.left - b.left, a.top - b.top, b] as const; });
    for (const [c, x, y, b] of ways) if ((x || y) && b.top < innerHeight && b.bottom > 0 && b.left < innerWidth && b.right > 0) c.animate({ transform: [`translate(${x}px, ${y}px)`, "none"] }, { duration: 260, easing: "cubic-bezier(0.23, 1, 0.32, 1)" });
  });

  // The covers take the places that were held for them at once: with the glides of the app the places went first, and the row was empty for a moment.
  let waited = $state(false);
  $effect(() => { if (!items) waited = true; else if (untrack(() => waited)) { const t = setTimeout(() => (waited = false), 60); return () => clearTimeout(t); } });

  /** Its height is written on it: the browser forgets it while the page waits behind another one, and the page came back at another place. */
  const rests = restsUnder();
  function holds(node: HTMLElement) {
    if (!flat) return;
    const off = onPhone() ? undefined : rests(node);
    let was = tall.get(keep) ?? (wide || square ? 301 : 385); // one never seen yet: a row of this kind
    node.style.containIntrinsicHeight = `auto ${was}px`;
    const ro = new ResizeObserver(([e]) => { const h = Math.round(e.contentRect.height * 10) / 10; if (h && h !== was) node.style.containIntrinsicHeight = `auto ${(was = h)}px`; if (h) tall.set(keep, h); });
    ro.observe(node);
    return { destroy: () => { ro.disconnect(); off?.(); } };
  }
  /** The arrows beside a row scroll it by most of its width. */
  const slide = (dir: number) => { el?.classList.remove("free"); el?.scrollBy({ left: dir * el.clientWidth * 0.8, behavior: "smooth" }); };
  /** Left and Right go from cover to cover, Home and End to the first and last. */
  async function keys(e: KeyboardEvent) {
    if (loop) return turn(e);
    const covers = [...(el?.querySelectorAll<HTMLElement>(".open") ?? [])], i = covers.indexOf(e.target as HTMLElement);
    if (!line || i < 0 || e.ctrlKey || e.altKey || e.shiftKey) return;
    const to = ({ ArrowLeft: i - 1, ArrowRight: i + 1, Home: 0, End: covers.length - 1 } as Record<string, number>)[e.key];
    if (to === undefined) return;
    e.preventDefault();
    if (e.key !== "End") return covers[to]?.focus();
    far = items!.length;
    await tick();
    [...el!.querySelectorAll<HTMLElement>(".open")].at(-1)?.focus();
  }
  /** The same in a row that goes round: the cover may have to be built first. */
  async function turn(e: KeyboardEvent) {
    const cells = [...el!.children].filter((c) => !c.matches(".gap")), i = cells.findIndex((c) => c.contains(e.target as Node));
    if (i < 0 || !(e.target as Element).matches(".open") || e.ctrlKey || e.altKey || e.shiftKey) return;
    const place = placeFor(e.key, from + i, items!.length);
    if (place === undefined) return;
    e.preventDefault();
    if (place < from || place >= to) { el!.scrollTo({ left: Math.max(0, place * step - width / 2), behavior: "instant" }); x = el!.scrollLeft; await tick(); }
    [...el!.children].filter((c) => !c.matches(".gap"))[place - from]?.querySelector<HTMLElement>(".open")?.focus();
  }
</script>

{#snippet covers()}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="posters" class:row={line} class:loop class:wide={!!wide} class:square style:--col={typeof wide === "number" ? `${step - gap}px` : undefined} aria-busy={!items} data-still={waited ? "" : undefined} bind:this={el} use:grab bind:contentRect={size} onscroll={() => line && (x = el!.scrollLeft)} onkeydown={keys}>
    {#if items && loop}
      <i class="gap" style:width="{from * step}px"></i>
      {#each { length: Math.max(0, to - from) } as _, i (`${Math.floor((from + i) / items.length)}:${marks[(from + i) % items.length]}`)}{@render tile(items[(from + i) % items.length])}{/each}
      <i class="gap" style:width="{(items.length * LAPS - to) * step}px"></i>
    {:else if items}
      {#each items.slice(0, cells) as it (id(it))}{@render tile(it)}{/each}
      {#if !line && built && items.length > shown}{#key shown}<span class="more" use:near={() => (shown += 60)}></span>{/key}{/if}
    {:else}
      {#each { length: Math.min(wait, cells) } as _}<span class="hold"><span class="skel"></span><i></i></span>{/each}
    {/if}
  </div>
{/snippet}

<section use:holds class="shelf rise" class:card={!flat} class:flat class:still style="--d: {d}ms" aria-label={it ? `${title} ${it}` : title}>
  <div class="sh">
    <h2 class="media-h">{#if door}<button class="door" class:all aria-expanded={onall ? undefined : all} aria-label={onall ? `Show all of ${title.toLowerCase()} ${it}`.trim() : `${all ? "Show less of" : "Show all of"} ${title}`} onclick={onall ?? (() => (all = !all))}>{title}{#if it}&nbsp;{it}{/if}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5L10.5 8 6 12.5" /></svg></button>{:else}{title}{#if it}&nbsp;{it}{/if}{/if}{#if round ? !plain && door && !!items?.length : still || items?.length || (items && !row)}<span class="n">{items?.length || ""}</span>{/if}</h2>
    {@render add?.()}
    {#if !round && (more || onall)}
      <span class="tools">
        {#if line && more}
          <span class="arrows">
            <button class="arr" aria-label="Scroll {title} back" disabled={x < 2} onclick={() => slide(-1)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg></button>
            <button class="arr" aria-label="Scroll {title} on" disabled={x + width > long - 2} onclick={() => slide(1)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5L10.5 8 6 12.5" /></svg></button>
          </span>
        {/if}
        {#if onall}<button class="btn sm" aria-label="Show all of {title.toLowerCase()} {it}" onclick={onall}>Show all</button>
        {:else}<button class="btn sm" aria-expanded={all} aria-label="{all ? "Show less of" : "Show all of"} {title}" onclick={() => (all = !all)}>{all ? "Show less" : "Show all"}</button>{/if}
      </span>
    {/if}
  </div>
  {#if items?.length || (!items && wait)}
    {#if round && row}
      <div class="rim">
        {@render covers()}
        {#if line && more}
          <button class="edge" class:none={x < 2} aria-label="Scroll {title} back" disabled={x < 2} onclick={() => slide(-1)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg></button>
          <button class="edge on" class:none={!loop && x + width > long - 2} aria-label="Scroll {title} on" disabled={!loop && x + width > long - 2} onclick={() => slide(1)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5L10.5 8 6 12.5" /></svg></button>
        {/if}
      </div>
    {:else}{@render covers()}{/if}
  {:else if items && empty}<p class="empty">{onPhone() ? empty.replace(/\. .*/, ".") : empty}</p>{/if}
</section>

<style>
  .shelf { --in: 20px; margin: 0 0 16px; padding: 18px var(--in) 20px; }
  /* On the wallpaper: larger covers, and a row that runs to both edges of the page. */
  /* A row out of the window is not laid out: the wall came back with a thousand parts, worked out several times before a page could move.
     What it holds is cut at its box then, so the box reaches as far as the row. */
  .flat { --in: 24px; margin: -8px calc(-1 * var(--in)) 22px; padding: 8px var(--in) 12px; content-visibility: auto; contain-intrinsic-size: auto 385px; }
  .flat .posters { --col: 178px; }
  .flat .posters.wide { --col: 326px; }
  .flat .wide :global(.cap) { min-height: calc(15px * 1.4 + 13px * 1.35); } /* wide enough for most names on one line */
  .flat .wide .hold i { height: calc(8px + 15px * 1.4 + 13px * 1.35); }
  .flat .sh { margin-bottom: 12px; }
  .flat .media-h { font-size: 23px; }
  :global(html[data-bg="pic"]) .flat :is(:global(.note:not(.bad)), .empty) { color: var(--ink); } /* the soft one is lost on a dark spot of the picture */
  .sh { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; min-height: 36px; margin-bottom: 14px; }
  .n { margin-left: 8px; font-size: 15px; font-weight: 400; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  :global(html[data-bg="pic"][data-scheme="light"]) .flat :is(.n, :global(.note)) { font-weight: 600; } /* thin letters get lost in a light wallpaper; Gaegu has nothing between 400 and 700 */
  /* The row and the wall use the same column width, so "Show all" leaves every cover where it stood. */
  .posters { --col: 152px; display: grid; grid-template-columns: repeat(auto-fill, var(--col)); gap: 24px 16px; align-items: start; }
  .posters.wide { --col: 270px; }
  .posters.square { --col: 178px; }
  /* One line. overflow-y is hidden, not auto: a mouse wheel then always goes on to the page. Shift and the wheel, or a trackpad, move the row. */
  .posters.row { grid-template-columns: none; grid-auto-flow: column; grid-auto-columns: var(--col); justify-content: start; user-select: none; overflow: auto hidden; overscroll-behavior-x: contain; margin: -6px calc(-1 * var(--in)) -10px; padding: 6px var(--in) 12px; scroll-snap-type: x proximity; scroll-padding: var(--in); } /* it runs out at the edges of its card */
  .posters.row:global(.free) { scroll-snap-type: none; }
  .posters.row:global(.grabbing), .posters.row:global(.grabbing) :global(*) { cursor: grabbing; }
  /* One that goes round: a line of places, the ones far from the window empty. */
  .posters.loop { display: flex; gap: 0; }
  .posters.loop > :global(*) { flex: 0 0 var(--col); margin-right: 16px; }
  .posters.loop > .gap { flex: none; margin: 0; }
  .rim { position: relative; }
  /* The arrows at its edges, as tall as the covers, while the mouse is over the row or they have the focus. */
  .edge { position: absolute; z-index: 1; top: 6px; left: calc(-1 * var(--in)); display: grid; place-items: center; width: 48px; height: calc(var(--col) * var(--as)); padding: 0; border-radius: 0 12px 12px 0; color: var(--ink); background: color-mix(in srgb, var(--card) 82%, transparent); opacity: 0; transition: opacity 160ms var(--ease-out); }
  .edge.on { left: auto; right: calc(-1 * var(--in)); border-radius: 12px 0 0 12px; }
  .edge svg { width: 26px; height: 26px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 160ms var(--ease-out); }
  .rim { --col: 178px; --as: 1.5; }
  .rim:has(> .wide) { --col: 326px; --as: 0.5625; }
  .rim:has(> .square) { --as: 1; }
  .edge:focus-visible { opacity: 1; }
  @media (hover: hover) and (pointer: fine) {
    .rim:hover > .edge:not(.none) { opacity: 1; }
    .edge:hover svg { transform: scale(1.3); }
  }
  .edge.none { pointer-events: none; }
  /* Its name opens the wall, or the whole list. */
  .door { display: inline-flex; align-items: center; gap: 4px; margin: -6px -10px; padding: 6px 10px; border-radius: 12px; font: inherit; color: inherit; letter-spacing: inherit; }
  .door svg { width: 17px; height: 17px; margin-top: 2px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; opacity: 0.65; transition: transform 160ms var(--ease-out), opacity 160ms var(--ease-out); }
  .door.all svg { transform: rotate(90deg); }
  @media (hover: hover) and (pointer: fine) { .door:hover svg { opacity: 1; transform: translateX(3px); } .door.all:hover svg { transform: rotate(90deg); } }
  .tools { display: flex; align-items: center; gap: 10px; margin-left: auto; }
  .arrows { display: flex; gap: 6px; order: 1; }
  .arr { display: grid; place-items: center; width: 36px; height: 36px; border-radius: 50%; background: var(--glass-solid); border: 1px solid var(--card-line); }
  .arr svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .arr:active { transform: scale(0.94); }
  .arr:disabled { opacity: 0.35; cursor: default; }
  .posters.row::-webkit-scrollbar { height: 0; } /* the cut cover at the edge and the arrows say there is more */
  .hold { display: grid; }
  .hold .skel { display: block; aspect-ratio: 2 / 3; border-radius: 12px; }
  .wide .hold .skel { aspect-ratio: 16 / 9; }
  .square .hold .skel { aspect-ratio: 1; }
  .hold i { height: calc(8px + 2 * 15px * 1.4 + 13px * 1.35); } /* the name and the line under it, as in Tile */
  /* A row that keeps its height: room for two lines of name and two under it, whatever stands in it. */
  .still { --cap: calc(2 * 15px * 1.4 + 2 * 13px * 1.35); }
  .still > .posters.row, .still > .empty { min-height: calc(var(--col, 152px) * 1.5 + 8px + var(--cap) + 18px); }
  .still > .empty { margin: -6px 0 -10px; padding-top: 14px; }
  .still > .sh .n { display: inline-block; min-width: 3ch; } /* so what stands beside it does not move with the number */
  .still > .posters :global(.note.bad) { -webkit-line-clamp: 2; line-clamp: 2; }

  .more { width: 1px; height: 1px; }
  .empty { margin: 0; color: var(--ink-faint); }
  /* Phone: two covers across, and a finger moves a row, so the arrows go. */
  @media (max-width: 720px) {
    .posters { --col: 140px; grid-template-columns: repeat(auto-fill, minmax(var(--col), 1fr)); gap: 20px 12px; }
    .posters.square { --col: 140px; }
    .posters.wide { --col: 260px; grid-template-columns: repeat(auto-fill, minmax(var(--col), 1fr)); }
    .posters.row { grid-template-columns: none; }
    .arrows, .edge { display: none; }
    .posters.loop > :global(*) { margin-right: 12px; }
    .posters.loop > .gap { margin: 0; }
    .door { min-height: 44px; margin-block: 0; padding-block: 0; }
    /* The name and Show all on one line, what adds to the shelf under them. */
    .sh > :global(*) { order: 2; }
    .sh > .media-h { order: 0; flex: 1 1 50%; }
    .sh > .tools { order: 1; margin-left: 0; }
    .shelf { --in: 14px; margin-bottom: 12px; padding-block: 14px 16px; }
    .flat { --in: 14px; margin: 0 0 26px; padding: 0; content-visibility: visible; }
    .flat .media-h { font-size: 20px; }
    .flat .posters { --col: 140px; }
    .flat .posters.wide { --col: 260px; }
    .still > .empty { --col: 140px; }
    .still > .sh { gap: 8px 10px; }
    .still > .sh > .media-h { flex: 1 1 0; min-height: 44px; display: flex; align-items: center; }
    .still > .sh .n { display: none; } /* the name, the time played and Show all share one line */
    .still > .sh > :global(.time) { order: 1; margin: 0; }
  }
</style>

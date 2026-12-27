<!-- One kind on a media page, as on a streaming app: a heading with its Add button, then the covers.
     They wrap over as many rows as they need; `row` keeps them on one line that scrolls sideways, until "Show all" opens the wall. -->
<script module lang="ts">
  // What each row looked like when he left it, so going into a title and back changes nothing.
  const kept = new Map<string, { all: boolean; x: number }>();
</script>

<script lang="ts" generics="T">
  import type { Snippet } from "svelte";
  import { tick, untrack } from "svelte";
  import { near } from "./near";
  import { onPhone, phone } from "$lib/phone";
  import { afterSwap } from "$lib/motion";
  import { grab } from "$lib/ui/dragscroll";

  let { title, it = "", keep = title, tell, items, id, tile, add, onall, still = false, empty = "", row = false, wide = false, square = false, wait = 0, d = 0 }: {
    title: string; /** the word after it in the other letter */ it?: string; /** its name in memory, where two pages have a shelf of this title */ keep?: string; /** "Show all" opens something else than the wall */ onall?: () => void; /** as tall with nothing in it as with covers */ still?: boolean; /** the tutorial's sentence */ tell?: string; items: T[] | undefined; /** what stays the same when the list is read again, so no cover is drawn twice */ id: (it: T) => string; tile: Snippet<[T]>; add?: Snippet; empty?: string; row?: boolean; wide?: boolean;
    /** square covers */ square?: boolean; /** how many places to hold while the list is not here yet */ wait?: number; d?: number;
  } = $props();
  let shown = $state(60); // a wall builds more as you come near its end
  let built = $state(false); // until the page change ends, only the covers that can be seen
  afterSwap().then(() => (built = true));
  const FIRST = 28; // so many of a wall can be in view
  // svelte-ignore state_referenced_locally
  let all = $state(kept.get(keep)?.all ?? false);
  // svelte-ignore state_referenced_locally
  let x = $state(kept.get(keep)?.x ?? 0);
  let el = $state<HTMLElement>();
  let size = $state<DOMRectReadOnly>(); // told after the layout, never asked for while the page is built
  const width = $derived(size?.width ?? 0);
  const line = $derived(row && !all);
  const gap = $derived(phone.current ? 12 : 16), step = $derived((phone.current ? (wide ? 260 : 140) : wide ? 270 : square ? 178 : 152) + gap); // a place and its gap, as in the CSS
  const long = $derived((items?.length ?? 0) * step - gap); // the width of the whole row
  const more = $derived(row && width > 0 && long > width + 1); // the box of the row, without its own room at both ends
  // A row has the covers up to the end of the window, then one window more. It builds on as it moves and never takes one away.
  let far = $state(0);
  const reach = $derived(Math.ceil((x + (width || innerWidth) * (built ? 2 : 1)) / step) + 1);
  $effect.pre(() => { if (reach > untrack(() => far)) far = reach; });
  const cells = $derived(line ? Math.max(far, reach) : built ? shown : FIRST);
  $effect(() => { if (row) kept.set(keep, { all, x }); });
  $effect(() => { if (el && line) untrack(() => { if (x) el!.scrollLeft = x; }); });

  /** The arrows beside a row scroll it by most of its width. */
  const slide = (dir: number) => { el?.classList.remove("free"); el?.scrollBy({ left: dir * el.clientWidth * 0.8, behavior: "smooth" }); };
  /** Left and Right go from cover to cover, Home and End to the first and last. */
  async function keys(e: KeyboardEvent) {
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
</script>

<section class="shelf card rise" class:still data-tell={tell} style="--d: {d}ms" aria-label={it ? `${title} ${it}` : title}>
  <div class="sh">
    <h2 class="media-h">{title}{#if it}&nbsp;{it}{/if}{#if still || items?.length || (items && !row)}<span class="n">{items?.length || ""}</span>{/if}</h2>
    {@render add?.()}
    {#if more || onall}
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
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="posters" class:row={line} class:wide class:square aria-busy={!items} bind:this={el} use:grab bind:contentRect={size} onscroll={() => line && (x = el!.scrollLeft)} onkeydown={keys}>
      {#if items}
        {#each items.slice(0, cells) as it (id(it))}{@render tile(it)}{/each}
        {#if !line && built && items.length > shown}{#key shown}<span class="more" use:near={() => (shown += 60)}></span>{/key}{/if}
      {:else}
        {#each { length: Math.min(wait, cells) } as _}<span class="hold"><span class="skel"></span><i></i></span>{/each}
      {/if}
    </div>
  {:else if items && empty}<p class="empty">{onPhone() ? empty.replace(/\. .*/, ".") : empty}</p>{/if}
</section>

<style>
  .shelf { --in: 20px; margin: 0 0 16px; padding: 18px var(--in) 20px; }
  .sh { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; min-height: 36px; margin-bottom: 14px; }
  .n { margin-left: 8px; font-size: 15px; font-weight: 400; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  /* The row and the wall use the same column width, so "Show all" leaves every cover where it stood. */
  .posters { --col: 152px; display: grid; grid-template-columns: repeat(auto-fill, var(--col)); gap: 24px 16px; align-items: start; }
  .posters.wide { --col: 270px; }
  .posters.square { --col: 178px; }
  /* One line. overflow-y is hidden, not auto: a mouse wheel then always goes on to the page. Shift and the wheel, or a trackpad, move the row. */
  .posters.row { grid-template-columns: none; grid-auto-flow: column; grid-auto-columns: var(--col); justify-content: start; user-select: none; overflow: auto hidden; overscroll-behavior-x: contain; margin: -6px calc(-1 * var(--in)) -10px; padding: 6px var(--in) 12px; scroll-snap-type: x proximity; scroll-padding: var(--in); } /* it runs out at the edges of its card */
  .posters.row:global(.free) { scroll-snap-type: none; }
  .posters.row:global(.grabbing), .posters.row:global(.grabbing) :global(*) { cursor: grabbing; }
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
    .arrows { display: none; }
    /* The name and Show all on one line, what adds to the shelf under them. */
    .sh > :global(*) { order: 2; }
    .sh > .media-h { order: 0; flex: 1 1 50%; }
    .sh > .tools { order: 1; margin-left: 0; }
    .shelf { --in: 14px; margin-bottom: 12px; padding-block: 14px 16px; }
    .still > .empty { --col: 140px; }
    .still > .sh { gap: 8px 10px; }
    .still > .sh > .media-h { flex: 1 1 0; min-height: 44px; display: flex; align-items: center; }
    .still > .sh .n { display: none; } /* the name, the time played and Show all share one line */
    .still > .sh > :global(.time) { order: 1; margin: 0; }
  }
</style>

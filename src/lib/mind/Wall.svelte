<!-- Cards in fixed columns, each right under the one above it, the pinned ones in a part of their own. A card keeps its column for
     as long as the page is open. Only those near the view are built, the rest in quiet moments. -->
<script lang="ts" generics="T extends { file: string; pinned: boolean }">
  import { untrack, type Snippet } from "svelte";
  import { grow } from "$lib/pc/grow";
  import { phone, wider } from "$lib/phone";
  import { go, seen, type Seen } from "./move";
  import { seats, type Seats } from "./notes-logic";

  /** `about` is what the cards are for now: other words deal them anew, and so does another `visit`. */
  let { of, about = "", visit = 0, tile }: { of: T[]; about?: string; visit?: number; /** its place in the order of reading, and if it comes in with the page */ tile: Snippet<[T, number, boolean]> } = $props();

  const START = 24, STEP = 6;
  const four = wider(1701), three = wider(980);
  const cols = $derived(phone.current ? 1 : four.current ? 4 : three.current ? 3 : 2);
  let built = $state(START);
  $effect.pre(() => { void about; built = START; });

  const byFile = $derived(new Map(of.map((x) => [x.file, x])));
  let dealt = "", held: Record<"on" | "off", Seats | null> = { on: null, off: null };
  const parts = $derived.by(() => {
    const deal = `${cols}|${visit}|${about}`;
    if (deal !== dealt) { dealt = deal; held = { on: null, off: null }; }
    const on = of.filter((x) => x.pinned).map((x) => x.file), off = of.filter((x) => !x.pinned).map((x) => x.file);
    held = { on: seats(held.on, on, cols, false), off: seats(held.off, off, cols, true) };
    return [{ name: "Pinned", n: on.length, cols: held.on!.cols }, { name: on.length ? "Others" : "", n: off.length, cols: held.off!.cols }].filter((p) => p.n);
  });
  const rows = $derived(Math.ceil(built / cols));

  // A change of the same cards moves them. Other words, another width or more cards further down do not.
  let root = $state<HTMLElement>(), was: Seen = new Map(), same = "", focus = ""; // the card whose pin has the keys: it is built anew in its new part
  $effect.pre(() => { void parts; untrack(() => { was = same === dealt ? seen(root) : new Map(); same = dealt; focus = root?.querySelector<HTMLElement>("[data-file]:has(.pin:focus)")?.dataset.file ?? ""; }); });
  $effect(() => { void parts; untrack(() => { go(root, was); if (focus) root?.querySelector<HTMLElement>(`[data-file="${CSS.escape(focus)}"] .pin`)?.focus({ preventScroll: true }); }); });
  const page = { stands: false }; // the first cards come in one by one, those of a later change at once
  $effect(() => { if (parts.length) page.stands = true; });
</script>

<div class="parts" data-still data-wall bind:this={root}>
  {#each parts as p (p.name === "Pinned")}
    <section aria-label={p.name || undefined}>
      {#if p.name}<h2 data-moves=":{p.name}">{p.name}</h2>{/if}
      <div class="wall" style:--cols={cols}>
        {#each p.cols as col, c (c)}
          <div class="col">{#each col.slice(0, rows) as file, i (file)}{@const x = byFile.get(file)}{#if x}{@render tile(x, i * cols + c, !page.stands)}{/if}{/each}</div>
        {/each}
      </div>
    </section>
  {/each}
</div>
{#if of.length > built}<span class="next" use:grow={() => (built += STEP)}></span>{/if}

<style>
  section + section { margin-top: 26px; }
  h2 { position: relative; margin: 0 0 10px 2px; font-size: 14.5px; font-weight: 700; color: var(--ink-soft); }
  .parts { margin-bottom: 14px; }
  .wall { display: grid; grid-template-columns: repeat(var(--cols), minmax(0, 1fr)); gap: 14px; align-items: start; }
  .col { display: grid; grid-template-columns: minmax(0, 1fr); gap: 14px; }
  .next { display: block; height: 1px; }
  @media (max-width: 720px) { .wall, .col { gap: 10px; } section + section { margin-top: 20px; } }
</style>

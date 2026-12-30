<!-- Cards in columns, each in the one that is the shortest by then, the pinned ones in a part of their own. A card keeps its column for
     as long as the page is open. Only those near the view are built, the rest in quiet moments. -->
<script lang="ts" generics="T extends { file: string; pinned: boolean }">
  import { untrack, type Snippet } from "svelte";
  import { grow } from "$lib/pc/grow";
  import { phone, wider } from "$lib/phone";
  import { go, seen, type Seen } from "./move";
  import { seats, type Seats } from "./notes-logic";

  /** `about` is what the cards are for now: other words deal them anew, and so does another `visit`. */
  let { of, about = "", visit = 0, tall, tile }: { of: T[]; about?: string; visit?: number; /** about how high a card is in a column of that width */ tall: (x: T, room: number) => number; /** its place in the order of reading, if it comes in with the page, and its height */ tile: Snippet<[T, number, boolean, number]> } = $props();

  const START = 24, STEP = 6, GAP = 14;
  const four = wider(1701), three = wider(980);
  const cols = $derived(phone.current ? 1 : four.current ? 4 : three.current ? 3 : 2);
  let built = $state(START);
  $effect.pre(() => { void about; built = START; });

  const byFile = $derived(new Map(of.map((x) => [x.file, x])));
  let dealt = "", held: Record<"on" | "off", Seats | null> = { on: null, off: null };
  let root = $state<HTMLElement>();
  let there = $state(false); // the cards are dealt when the width of the wall is known, before the first picture
  $effect.pre(() => { if (root) there = true; });
  const parts = $derived.by(() => {
    if (!there) return [];
    const deal = `${cols}|${visit}|${about}`;
    if (deal !== dealt) { dealt = deal; held = { on: null, off: null }; }
    const on = of.filter((x) => x.pinned).map((x) => x.file), off = of.filter((x) => !x.pinned).map((x) => x.file);
    const high = new Map<string, number>();
    if (cols > 1) untrack(() => {
      const room = ((root?.clientWidth || innerWidth - 60) - GAP * (cols - 1)) / cols;
      for (const x of of) high.set(x.file, Math.round(tall(x, room)));
    });
    const by = (f: string) => (high.get(f) ?? 180) + GAP;
    held = { on: seats(held.on, on, cols, false, by), off: seats(held.off, off, cols, true, by) };
    return [{ name: "Pinned", n: on.length, cols: held.on!.cols, high }, { name: on.length ? "Others" : "", n: off.length, cols: held.off!.cols, high }].filter((p) => p.n);
  });
  const rows = $derived(Math.ceil(built / cols));
  const more = $derived(parts.some((p) => p.cols.some((c) => c.length > rows))); // columns can differ much in their number of cards

  // A change of the same cards moves them. Other words, another width or more cards further down do not.
  let was: Seen = new Map(), same = "", focus = ""; // the card whose pin has the keys: it is built anew in its new part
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
          <div class="col">{#each col.slice(0, rows) as file, i (file)}{@const x = byFile.get(file)}{#if x}{@render tile(x, i * cols + c, !page.stands, p.high.get(file) ?? 180)}{/if}{/each}</div>
        {/each}
      </div>
    </section>
  {/each}
</div>
{#if more}<span class="next" use:grow={() => (built += STEP)}></span>{/if}

<style>
  section + section { margin-top: 26px; }
  h2 { position: relative; margin: 0 0 10px 2px; font-size: 14.5px; font-weight: 700; color: var(--ink-soft); }
  .parts { margin-bottom: 14px; }
  .wall { display: grid; grid-template-columns: repeat(var(--cols), minmax(0, 1fr)); gap: 14px; align-items: start; }
  .col { display: grid; grid-template-columns: minmax(0, 1fr); gap: 14px; }
  .next { display: block; height: 1px; }
  @media (max-width: 720px) { .wall, .col { gap: 10px; } section + section { margin-top: 20px; } }
</style>

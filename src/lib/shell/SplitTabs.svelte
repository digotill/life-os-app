<!-- With two pages open each half has its own row of tabs at its right end, the right one beside the window's buttons. Both stand at one
     height and have one size. A press on one opens in that half. -->
<script lang="ts">
  import HalfTabs from "./HalfTabs.svelte";
  import { EDGE, endOf, rowScale, type Place, type Side } from "./split-logic";
  import { split, tabsFor } from "./split.svelte";

  // Not asked again in each frame of a move: a new list has the row measure itself.
  const left = $derived(tabsFor(split.of("left").url.pathname)), right = $derived(tabsFor(split.of("right").url.pathname));
  const top = $derived(split.bar === 64), z = $derived(split.places ? rowScale(split.places, top) : 1);
  // The menu itself starts 10 px from the top. The rows stand around the line of the window's buttons, or under the top bar.
  const y = $derived(top ? 54 + 10 * z : 20 - 20 * z);

  // While the line moves a row keeps the width it had, and only its place and its scale change, as for the pages: nothing is laid out.
  // What sticks out over the other half is cut off. Not a state: it is read right after it is written.
  const stood: Partial<Record<Side, { w: number; end: number }>> = {};
  function rowAt(s: Side, p: Place) {
    const end = endOf(p, s, split.room, split.corner), foot = p.x + p.w * p.z - end; // where the last tab ends
    const own = split.held && stood[s] ? stood[s] : (stood[s] = { w: (p.w * p.z) / z, end: end / z });
    const x = foot - (own.w - own.end) * z, under = (p.under * p.z) / z;
    const l = (p.x - x) / z + (s === "right" ? under : 0), r = own.end - end / z + (s === "left" ? under : 0);
    return { ...own, x, cut: l > 1 || r > 1 ? `inset(-20px ${r > 1 ? r : -20}px -20px ${l > 1 ? l : -20}px)` : undefined };
  }
</script>

{#each ["left", "right"] as const as s (s)}
  {@const kept = split.kept(s)}
  {@const row = s === "left" ? left : right}
  {@const p = split.places?.[s]}
  {#if kept && row && p}
    {@const at = rowAt(s, p)}
    {#key kept}
      {#key row.area.id}
        <div class="halftabs" data-half={(s === "right") === split.right ? 2 : 1} style:translate="{split.left + at.x - 12}px {y}px" style:width="{at.w}px" style:scale={z} style:will-change={split.held ? "translate, scale" : undefined} style:clip-path={at.cut} style:opacity={split.going === s ? 0.3 : undefined}><i style:min-width="{EDGE}px"></i><HalfTabs page={kept} {row} /><b style:width="{at.end}px"></b></div>
      {/key}
    {/key}
  {/if}
{/each}

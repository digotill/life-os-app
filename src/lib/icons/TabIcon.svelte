<!-- The small drawing in front of a tab's name. `of` names the tab: an area ("media"), a page ("/photos/clips") or a tab inside
     a page ("/settings#look"). A screen reader hears only the name.
     The row may set --ic for the size, --ic-m for the room around it, and --ic-lit for the detail on a filled pill. -->
<script lang="ts" module>
  import { DRAWN, type Drawing } from "./drawings";

  // Search builds forty of these at once: the lines are made one time and copied, which is twice as fast as a template with an if for each part.
  const made = new Map<Drawing, DocumentFragment>();
  function lines(a: Drawing) {
    let f = made.get(a);
    if (!f) {
      f = document.createDocumentFragment();
      for (const [d, part] of [[a.d], [a.m, "m"], [a.c, "c"], [a.l, "c l"]]) {
        if (!d) continue;
        const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
        path.setAttribute("d", d);
        if (part) path.setAttribute("class", part);
        if (part === "m" || part === "c l") path.setAttribute("pathLength", "1"); // for the move that draws a line
        f.append(path);
      }
      made.set(a, f);
    }
    return f.cloneNode(true);
  }
</script>

<script lang="ts">
  import { areaOfIcon, drawnOf } from "./logic";
  import { play } from "./moves";
  import { ICONS } from "$lib/own/icons";
  import { own } from "$lib/own/own.svelte";
  import { areaOf, AREAS } from "$lib/nav";

  const { of, on }: {
    of: string;
    /** the tab is the chosen one */ on?: boolean;
  } = $props();
  /** A section of one's own has the drawing that was chosen for it, in the colour of the name it stands under. */
  const mine = $derived.by(() => { own.n; const href = of.startsWith("own-") ? AREAS.find((a) => a.id === of)?.subs[0].href : of.startsWith("/own/") ? of : ""; return href ? { a: ICONS[own.icons[decodeURIComponent(href.slice(5))] ?? "box"], area: areaOf(href)?.id ?? "" } : undefined; });
  const a = $derived(mine?.a ?? drawnOf(DRAWN, of));
  const draw = (a: Drawing) => (svg: SVGSVGElement) => {
    svg.replaceChildren(lines(a));
    let was: boolean | undefined; // the first look is no choice: nothing moves
    $effect(() => { if (on && was === false) play(svg, a.go); was = on; });
  };
</script>

{#if a}
  <svg class="ti" viewBox="0 0 24 24" aria-hidden="true" style="--c: var(--ic-lit, var(--area-{mine ? (mine.area.startsWith('own-') ? 'own' : mine.area) : areaOfIcon(of)}, var(--area-settings)))" {@attach draw(a)}></svg>
{/if}

<style>
  .ti { display: inline-block; flex: none; width: var(--ic, 18px); height: var(--ic, 18px); margin: var(--ic-m, -4px 6px 0 0); vertical-align: middle; overflow: visible; }
  .ti > :global(path) { fill: none; stroke: currentColor; stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; transform-box: view-box; }
  .ti > :global(.c) { stroke: var(--c); } /* no fade of the colour: the page would be painted again for each picture of its own change */
  .ti > :global(.c:not(.l)) { fill: var(--c); stroke-width: 1; }
</style>

<!-- The paper scene of a trip: the first letters of its city, large, between layers that fit the kind of place (art/trips/). The layers stand
     50 px apart and `tilt` turns them all, as a pop-up card in the hand. `flat` is the picture on a stamp. -->
<script module lang="ts">
  import "$lib/art/art.css";
  const files = import.meta.glob<string>("$lib/art/trips/*.svg", { query: "?raw", import: "default", eager: true });
  /** Each scene as its layers, the sky first. In a file `s="4 3"` on a piece is its shadow, so far to the right and down. */
  const SCENES = Object.fromEntries(Object.entries(files).map(([f, svg]) => [f.replace(/^.*\/|\.svg$/g, ""),
    svg.replace(/<path s="(\S+) (\S+)"([^>]*?) d="([^"]*)"/g, '<path fill="var(--art-s)" transform="translate($1 $2)" d="$4"/><path$3 d="$4"').split('<g class="l">').slice(1).map((l) => l.slice(0, l.lastIndexOf("</g>")))]));
  /** The same rule as the covers of Media: a name always gets the same look. */
  export const lookOf = (name: string) => [...name].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7) % 6;
</script>

<script lang="ts">
  import CutWord from "$lib/art/CutWord.svelte";
  import { cut, initials } from "$lib/art/letters";
  import { placeIn } from "$lib/media/cover-logic";
  import { sceneOf } from "./scene";
  import type { Trip } from "./life";

  let { t, flat = false, tilt = "" }: { t: Trip; flat?: boolean; tilt?: string } = $props();
  const kind = $derived(sceneOf(t)), layers = $derived(SCENES[kind]);
  const word = $derived(initials(placeIn(t.name) || t.name)), size = $derived(cut(word));
  // The feet of the letters stand at y = 270 of the 340.
  const w = $derived(size.w + 12), h = $derived(size.marked ? 144 : 118), k = $derived(Math.min(1.8, (flat ? 410 : 510) / w));
  const PAPERS = ["var(--art-b)", "var(--art-e)", "var(--art-q4)"];
</script>

{#snippet letters()}
  {#if word}<svg x={500 - (w * k) / 2} y={270 - (h - 10) * k} width={w * k} height={h * k}><CutWord text={word} paints={PAPERS} rim /></svg>{/if}
{/snippet}

{#if flat}
  <svg class="art place v{lookOf(t.name)} still" viewBox="273 0 454 340" data-scene={kind} aria-hidden="true">
    {#each layers as l, i (i)}{#if i === 2}<g class="m" style="--y: -7px">{@render letters()}</g>{/if}<g>{@html l}</g>{/each}
  </svg>
{:else}
  <div class="art place v{lookOf(t.name)} card3" data-scene={kind} aria-hidden="true">
    <div class="stage" style:transform={tilt || undefined}>
      {#each layers as l, i (i)}
        {#if i === 2}<svg class="lay" style="--n: 2" viewBox="0 0 1000 340" preserveAspectRatio="xMidYMax slice">{@render letters()}</svg>{/if}
        <svg class="lay" style="--n: {i < 2 ? i : i + 1}" viewBox="0 0 1000 340" preserveAspectRatio="xMidYMax slice">{@html l}</svg>
      {/each}
    </div>
  </div>
{/if}

<style>
  .still { display: block; width: 100%; background: var(--art-sky); }
  .still, .lay { stroke-linecap: round; stroke-linejoin: round; }
  .card3 { position: absolute; inset: 0; overflow: hidden; background: var(--art-sky); perspective: 1400px; }
  .stage { position: absolute; inset: 0; transform-style: preserve-3d; transition: transform 180ms var(--ease-out); }
  /* A layer that stands nearer is drawn smaller by as much, so at rest the scene is as it was drawn. Each one folds up from its lower edge,
     the last first, when the card comes into the page. */
  .lay {
    --z: calc(var(--n) * 50px);
    position: absolute; inset: 0; width: 100%; height: 100%; overflow: visible;
    transform: translateZ(var(--z)) scale(calc(1 - var(--n) * 50 / 1400)) translateY(50%) rotateX(0deg) translateY(-50%);
    transition: transform 720ms cubic-bezier(0.22, 1.2, 0.36, 1) calc(var(--n) * 70ms);
  }
  @starting-style { .lay:not(:first-child) { transform: translateZ(0) scale(1) translateY(50%) rotateX(-88deg) translateY(-50%); } }
</style>

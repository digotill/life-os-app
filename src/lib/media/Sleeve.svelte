<!-- The square cover of music: its own picture, else a cut-paper one (paper.ts) with its first letter, in a look picked by the name.
     It takes the width of its parent. With another `src` the old picture stays until the new one is there. Unlike Cover it never looks for a picture. -->
<script lang="ts">
  import { drawings, SQUARE, type Square } from "./paper";

  let { name, like = "record", src = "", grow }: { name: string; like?: Square; src?: string; /** see Cover */ grow?: string } = $props();
  const look = $derived([...name].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7) % 6);
  const letter = $derived((name.match(/[\p{L}\p{N}]/u)?.[0] ?? "").toUpperCase());
  let broken = $state(""), ready = $state("");
  const drawn = $derived(!src || broken === src);
  $effect.pre(() => { if (drawn) { drawings(); ready = ""; } });
  const here = (i: HTMLImageElement) => { if (i.complete && i.naturalWidth) ready = i.getAttribute("src") ?? ""; };
  const srcOf = (e: Event) => (e.currentTarget as HTMLImageElement).getAttribute("src") ?? "";
</script>

<span class="sleeve" data-grow={grow} aria-hidden="true">
  {#if drawn}
    <svg class="art v{look}" viewBox="0 0 200 200"><use href="#cover-{like}" /><text x={SQUARE[like][0]} y={SQUARE[like][1]} font-size={SQUARE[like][2]} text-anchor="middle">{letter}</text></svg>
  {:else}
    <img {@attach here} class:in={!!ready} {src} alt="" draggable="false" decoding="async" loading="lazy" onload={(e) => (ready = srcOf(e))} onerror={(e) => (broken = srcOf(e))} />
  {/if}
</span>

<style>
  .sleeve { position: relative; display: block; width: 100%; aspect-ratio: 1; border-radius: inherit; overflow: hidden; background: var(--hover); }
  .art, img { position: absolute; inset: 0; width: 100%; height: 100%; }
  .art text { fill: var(--art-5); }
  img { object-fit: cover; pointer-events: none; opacity: 0; transition: opacity 220ms var(--ease-out); }
  img.in { opacity: 1; }
</style>

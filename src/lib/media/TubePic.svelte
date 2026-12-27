<!-- The picture of a YouTube video, wide, with its length in the corner and how far he is along the edge.
     Without a picture it shows the first letter of the title. -->
<script lang="ts">
  import { clock } from "./lib-logic";
  let { src, title, secs = 0, at = -1, grow }: { src: string; title: string; secs?: number; /** 0 to 1, -1 for none */ at?: number; /** see Cover */ grow?: string } = $props();
  let ready = $state(""), broken = $state("");
  const here = (i: HTMLImageElement) => { if (i.complete && i.naturalWidth) ready = i.src; };
</script>

<span class="thumb" data-grow={grow}>
  {#if src && broken !== src}<img {@attach here} {src} alt="" class:in={!!ready} loading="lazy" decoding="async" draggable="false" onload={() => (ready = src)} onerror={() => (broken = src)} />
  {:else if !grow}<span class="ini" aria-hidden="true">{(title.match(/[\p{L}\p{N}]/u)?.[0] ?? "·").toUpperCase()}</span>{/if}
  {#if secs && !grow}<span class="len">{clock(secs)}</span>{/if}
  {#if at >= 0}<span class="pg"><span style:transform="scaleX({Math.min(1, at)})"></span></span>{/if}
</span>

<style>
  .thumb { position: relative; display: grid; place-items: center; width: 100%; aspect-ratio: 16 / 9; border-radius: 12px; overflow: hidden; container-type: inline-size; background: linear-gradient(160deg, color-mix(in srgb, var(--accent) 55%, var(--gold)), color-mix(in srgb, var(--accent) 70%, var(--ink))); }
  .thumb img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; opacity: 0; transition: opacity 220ms var(--ease-out); }
  .thumb img.in { opacity: 1; }
  .ini { font-family: var(--serif); font-style: italic; font-size-adjust: none; font-size: 30cqw; line-height: 1; color: var(--accent-ink); }
  .len { position: absolute; right: 6px; bottom: 6px; padding: 1px 6px; border-radius: 6px; font-size: 12px; font-weight: 600; line-height: 1.4; font-variant-numeric: tabular-nums; background: rgb(0 0 0 / 0.74); color: #fff; }
  .pg { position: absolute; left: 0; right: 0; bottom: 0; height: 4px; background: rgb(255 255 255 / 0.4); }
  .pg span { position: absolute; inset: 0; background: var(--accent); transform-origin: left; }
</style>

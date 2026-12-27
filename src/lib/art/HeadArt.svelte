<!-- The small drawing at the right end of a page's title row, 75 px high, clear of the tabs over it, its feet on the first card. Last in the head:
     <header class="page-head">…<HeadArt name="empty/money" fact={0.4} /></header>. It takes its own room, so it covers no button. With no
     room for it in the row it falls to a second line, which has no height, and there it is not drawn.
     `fact`: 0 to 1, what one piece of the drawing shows (--fact in the svg). `--under`: how far under the row the first card starts. -->
<script lang="ts">
  import Art from "./Art.svelte";
  let { name, fact }: { name: string; fact?: number } = $props();
</script>

<span class="head-art art-host" style:--fact={fact}><span class="stands"><Art {name} width={100} /></span></span>

<style>
  .head-art { flex: none; align-self: stretch; position: relative; width: 100px; margin-left: -4px; container: head-art / size; }
  .stands { display: none; position: absolute; right: 0; bottom: calc(-1 * var(--under, 20px) - 6px); width: 100px; pointer-events: none; } /* the floor of a drawing is 6 px over its lower edge */
  @container head-art (min-height: 30px) { .stands { display: block; } }
  @media (max-width: 720px) { .head-art { display: none; } }
</style>

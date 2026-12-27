<!-- A cut-paper picture from this folder: <Art name="empty/today" />. Its colours come from the look of the app (art.css). -->
<script module lang="ts">
  import "./art.css";
  const files = import.meta.glob<string>("./*/*.svg", { query: "?raw", import: "default" });
</script>

<script lang="ts">
  let { name, width = 200 }: { name: string; width?: number } = $props();
  const id = $props.id();
  let svg = $state("");
  // Each copy gets its own clip names, or two on one page cut each other.
  $effect(() => { files[`./${name}.svg`]?.().then((s) => (svg = s.replace(/(id="|url\(#)/g, `$1${id}-`))); });
</script>

<span class="art" aria-hidden="true" style:width="{width}px">{@html svg}</span>

<style>
  .art { max-width: 100%; aspect-ratio: 4 / 3; margin-inline: auto; }
  .art :global(svg) { display: block; width: 100%; overflow: visible; }
</style>

<!-- A cut-paper cover for a thing without a picture: <Paper kind="recipe" name="Pancakes" />. The name picks one of the six looks
     and gives its first letter. A piece of clothes has the colour of its name instead (names.ts); `many` is for a cover that stands for
     more than one. It fills its box. Pieces of it move when it, or a parent with the class `art-host`, is touched. -->
<script module lang="ts">
  import "./art.css";
  import { clothes } from "./names";
  const covers = Object.fromEntries(Object.entries(import.meta.glob<string>("./covers/{recipe,recipe-*,wear-*,thing,grocery}.svg", { query: "?raw", import: "default", eager: true })).map(([f, svg]) => [f.slice(9, -4), svg]));
  const lookOf = (name: string) => [...name].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7) % 6; // the same rule as the covers of Media
</script>

<script lang="ts">
  let { kind, name, many = false }: { kind: string; name: string; many?: boolean } = $props();
  const id = $props.id(); // each copy cuts with its own clip
  // The letter is one letter or number and nothing else, so no text of a file becomes markup.
  const svg = $derived(covers[kind].replace(/(id="|url\(#)/g, `$1${id}-`).replace("<svg ", '<svg preserveAspectRatio="xMidYMid slice" ').replace(">A</text>", `>${(name.match(/[\p{L}\p{N}]/u)?.[0] ?? "").toUpperCase()}</text>`));
</script>

<span class="art paper {kind.startsWith("wear-") && !many ? clothes(name) : `v${lookOf(name)}`}" aria-hidden="true">{@html svg}</span>

<style>
  .paper { width: 100%; height: 100%; overflow: hidden; }
  .paper:not(.striped) :global(.stripes) { display: none; }
  .paper :global(svg) { display: block; width: 100%; height: 100%; }
</style>

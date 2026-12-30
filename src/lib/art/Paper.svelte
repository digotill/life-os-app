<!-- A cut-paper cover for a thing without a picture: <Paper kind="recipe" name="Pancakes" />. The name picks one of the six looks
     and gives its first letter. A piece of clothes has the colour of its name instead (names.ts); `many` is for a cover that stands for
     more than one. In a box that is wider than high, `whole` shows all of it, with its ground and rail on to both sides. It fills its box. Pieces of it move when it, or a parent with the class `art-host`, is touched. -->
<script module lang="ts">
  import "./art.css";
  import { clothes } from "./names";
  const covers = Object.fromEntries(Object.entries(import.meta.glob<string>("./covers/{recipe,recipe-*,wear-*,shop-*,course-*,thing,grocery}.svg", { query: "?raw", import: "default", eager: true })).map(([f, svg]) => [f.slice(9, -4), svg]));
  const lookOf = (name: string) => [...name].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7) % 6; // the same rule as the covers of Media
</script>

<script lang="ts">
  let { kind, name, many = false, whole = false }: { kind: string; name: string; many?: boolean; whole?: boolean } = $props();
  const id = $props.id(); // each copy cuts with its own clip
  const cloth = [0, 1, 2, 3].flatMap((y) => Array.from({ length: 12 }, (_, x) => `M${x * 96 - 480 + (y % 2) * 48} ${y * 45}h48v45h-48z`)).join(""); // the table under a dish, on to both sides
  const wide = (svg: string) => svg.replace('d="M0 0h180v240H0z"', 'd="M-400-40h980v320h-980z"').replace(/M-2 (\d+)c52-6 132-6 184 0v\d+h-184z/, "M-400 $1c250-9 730-9 980 0v90h-980z").replace("M-6 26h192", "M-400 26h980").replace('d="M0 0h240v180H0z"', 'd="M-480 0h1200v180h-1200z"').replace(/d="M0 0h48v45h-48z[^"]*"/, `d="${cloth}"`).replace('viewBox="0 0 180 240"', 'viewBox="0 14 180 200"');
  // The letter is one letter or number and nothing else, so no text of a file becomes markup.
  const svg = $derived((whole ? wide(covers[kind]) : covers[kind]).replace(/(id="|url\(#)/g, `$1${id}-`).replace("<svg ", `<svg preserveAspectRatio="xMidYMid ${whole ? "meet" : "slice"}" `).replace(">A</text>", `>${(name.match(/[\p{L}\p{N}]/u)?.[0] ?? "").toUpperCase()}</text>`));
</script>

<span class:whole class="art paper {kind.startsWith("wear-") && !many ? clothes(name) : `v${lookOf(name)}`}" aria-hidden="true">{@html svg}</span>

<style>
  .paper { width: 100%; height: 100%; overflow: hidden; }
  .paper:not(.striped) :global(.stripes) { display: none; }
  .paper :global(svg) { display: block; width: 100%; height: 100%; }
</style>

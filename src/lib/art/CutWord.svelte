<!-- Words cut out of paper, letter by letter: <CutWord text="Calm" />. Each letter has its own paper and is turned a little.
     The height is that of the box around it. `rows` breaks between words, `paints` are the papers in their order. -->
<script lang="ts">
  import "./art.css";
  import { cut } from "./letters";

  let { text, rim = false, rows = [text], paints = ["var(--art-b)", "var(--art-g2)", "var(--ring-4)", "var(--art-e)", "var(--art-l)"], from = 0 }: { text: string; /** an edge of white paper round each letter */ rim?: boolean; rows?: string[]; paints?: string[]; /** the paper of the first letter */ from?: number } = $props();
  const TURN = [-3.5, 2.5, -1.5, 4, -2.5, 1.5, -4], DROP = [0, 4, -2, 3, 1, -3, 2];
  const lines = $derived(rows.map((r) => cut(r)));
  const wide = $derived(Math.max(40, ...lines.map((l) => l.w)) + 12);
  const high = $derived(lines.reduce((a, l) => a + (l.marked ? 26 : 0) + 118, 0));
  const top = (k: number) => lines.slice(0, k).reduce((a, l) => a + (l.marked ? 26 : 0) + 118, 0) + (lines[k].marked ? 26 : 0) + 8;
  const before = (k: number) => lines.slice(0, k).reduce((a, l) => a + l.pieces.length, 0);
</script>

<svg class="art" class:rim viewBox="0 0 {wide} {high}" role="img" aria-label={text}>
  {#each lines as l, k (k)}{#each l.pieces as p, i (i)}{@const n = i + before(k)}
    <g transform="translate({p.x + 5} {top(k) + DROP[n % 7]}) rotate({TURN[(n + from) % 7]} {p.w / 2} 50)">
      {#if p.d}
        <path class="under" d={p.d} />{#if rim}<path class="edge" d={p.d} />{/if}<path style:fill={paints[(n + from) % paints.length]} d={p.d} />
        {#if p.mark}<g transform="translate({p.w / 2} 0)"><path class="under" d={p.mark} />{#if rim}<path class="edge" d={p.mark} />{/if}<path style:fill={paints[(n + from) % paints.length]} d={p.mark} /></g>{/if}
      {:else}<text x={p.w / 2} y="92" text-anchor="middle" style:fill={paints[(n + from) % paints.length]}>{p.ch}</text>{/if}
    </g>
  {/each}{/each}
</svg>

<style>
  svg { display: block; width: 100%; height: 100%; overflow: visible; }
  path { fill-rule: evenodd; }
  .under { fill: var(--art-s); transform: translate(2.5px, 4px); }
  .rim .under { stroke: var(--art-s); }
  .edge { fill: var(--art-w); stroke: var(--art-w); }
  .rim text { stroke: var(--art-w); stroke-width: 9; paint-order: stroke; stroke-linejoin: round; }
  .edge, .rim .under { stroke-width: 7; stroke-linejoin: round; }
  .art text { font-family: var(--sans); font-style: normal; font-weight: 700; font-size: 112px; }
</style>

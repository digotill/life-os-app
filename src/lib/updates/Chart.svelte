<!-- The next 12 hours: one line for the temperature, and a soft band over the hours with rain. The numbers stand beside the line, a pointer on an hour tells the rest. -->
<script lang="ts">
  import { tip } from "$lib/viz/tip";
  import { chartSays, clockOf, curve, points, wetRuns } from "./logic";
  import { DROP } from "./icons";
  import type { Hour } from "./types";

  let { hours, zone }: { hours: Hour[]; zone: string } = $props();
  let box = $state<DOMRectReadOnly>();
  const width = $derived(box?.width ?? 0);
  const TOP = 28, LINE = 66, LOW = 124, PAD = 22; // the line's upper edge and height, and the axis
  const at = $derived(points(hours, Math.max(0, width - 2 * PAD), LINE).map(([x, y]): [number, number] => [x + PAD, y + TOP]));
  const step = $derived(at.length > 1 ? at[1][0] - at[0][0] : 0);
  const left = (i: number) => Math.max(0, at[i][0] - step / 2), right = (i: number) => Math.min(width, at[i][0] + step / 2);
  const deg = (h: Hour) => `${Math.round(h.t)}°`;
</script>

<div class="chart" bind:contentRect={box}>
  {#if width && at.length > 1}
    <svg {width} height={LOW + 22} role="img" aria-label={chartSays(hours)}>
      {#each wetRuns(hours) as [a, b] (a)}
        <rect class="wet" x={left(a)} y="0" width={right(b) - left(a)} height={LOW} rx="10" />
        <g class="rain" transform="translate({left(a) + 8} {LOW - 21})"><path d={DROP} transform="scale(0.6)" />{#if right(b) - left(a) > 62}<text x="17" y="11.5">Rain</text>{/if}</g>
      {/each}
      <line class="base" x1="0" x2={width} y1={LOW} y2={LOW} />
      <path class="line" d={curve(at)} />
      {#each hours as h, i (h.at)}
        <g class="hour">
          <!-- No Tab stop: 12 nameless ones stood between two buttons, and the label of the line says it all. -->
          <rect class="hit" tabindex="-1" x={left(i)} y="0" width={Math.max(0, right(i) - left(i))} height={LOW + 22} use:tip={`${clockOf(h.at, zone)}: ${deg(h)}, rain ${Math.round(h.rain)}%`} />
          <circle cx={at[i][0]} cy={at[i][1]} r="4.5" class:always={i === 0} />
          {#if i % 3 === 0}
            <text class="t" x={at[i][0]} y={at[i][1] - 11}>{deg(h)}</text>
            <text class="h" x={at[i][0]} y={LOW + 17}>{i ? clockOf(h.at, zone) : "Now"}</text>
          {/if}
        </g>
      {/each}
    </svg>
  {/if}
</div>

<style>
  .chart { height: 146px; min-width: 0; }
  svg { display: block; overflow: visible; }
  .line { fill: none; stroke: var(--updates); stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; pointer-events: none; }
  .base { stroke: var(--card-line); stroke-width: 1; }
  .wet { fill: color-mix(in oklab, var(--updates) 15%, transparent); }
  .rain { pointer-events: none; }
  .rain path { fill: var(--updates); }
  text { font-size: 13px; fill: var(--ink-soft); font-variant-numeric: tabular-nums; pointer-events: none; }
  .rain text { fill: var(--ink); font-weight: 600; }
  .t, .h { text-anchor: middle; }
  .t { fill: var(--ink); font-weight: 700; font-size: 14px; }
  .hit { fill: transparent; }
  circle { fill: var(--updates); stroke: var(--card); stroke-width: 2; opacity: 0; transition: opacity 120ms var(--ease-out); pointer-events: none; }
  circle.always, .hour:hover circle { opacity: 1; }
  @media (prefers-reduced-motion: reduce) { circle { transition: none; } }
</style>

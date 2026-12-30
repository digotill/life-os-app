<!-- The month as a curve: what was spent by each day, the plan as a line over it, and a normal month as dots. Bills stand apart from all three. -->
<script lang="ts">
  import { tip } from "$lib/viz/tip";
  import { money } from "./money-logic";

  let { spent, usual, plan, bills, length, monthName }: { /** by the end of each day, up to the last one known */ spent: number[]; usual: number[] | null; /** 0 without one */ plan: number; /** there are bills, which none of this has */ bills: boolean; length: number; monthName: string } = $props();
  let W = $state(620);
  const H = 212, TOP = 26, FOOT = 26;
  const top = $derived(Math.max(plan, ...spent, ...(usual ?? []), 1)), low = $derived(Math.min(0, ...spent, ...(usual ?? []))); // money back can take it under 0
  const x = (day: number) => 6 + ((day - 1) / (length - 1)) * (W - 12);
  const y = (v: number) => TOP + (1 - (v - low) / (top - low)) * (H - TOP - FOOT);
  const path = (l: number[]) => l.map((v, i) => `${i ? "L" : "M"}${x(i + 1).toFixed(1)} ${y(v).toFixed(1)}`).join("");
  const now = $derived(spent.length), end = $derived(spent.at(-1) ?? 0), left = $derived(now > length * 0.45);
  // The sum stands over the end of the curve, as the curve comes from below. With no room under the line of the plan it stands over that one,
  // and early in the month under the curve.
  const sumY = $derived(end > plan || y(end) - 16 - (plan ? y(plan) : 0) > 16 ? y(end) - 16 : left ? y(plan) - 10 : y(end) + 38);
  const planY = $derived(left && y(plan) - sumY >= 0 && y(plan) - sumY < 30 ? y(plan) + 19 : y(plan) - 8); // beside the sum it goes under its line
</script>

<div class="curve" bind:clientWidth={W}>
  <svg viewBox="0 0 {W} {H}" role="img" aria-label="{money(end)} spent by day {now}{plan ? `, of a plan of ${money(plan)}` : ''}{usual ? `. A normal month has ${money(usual[now - 1])} by then` : ''}">
    <path class="ground" d="{path(spent)}L{x(now)} {y(low)}L{x(1)} {y(low)}z" />
    {#if plan}<line class="plan" x1="0" x2={W} y1={y(plan)} y2={y(plan)} /><text x="4" y={planY}>Plan {money(plan)}</text>{/if}
    {#if usual}<path class="was" d={path(usual)} />{/if}
    <path class="is" d={path(spent)} />
    <circle cx={x(now)} cy={y(end)} r="5.5" />
    <text class="sum" x={x(now) + (left ? -10 : 12)} y={sumY} text-anchor={left ? "end" : "start"}>{money(end)} {bills ? "without bills" : "spent"}</text>
    {#each [1, 8, 15, 22, length] as d (d)}<text x={x(d)} y={H - 4} text-anchor={d === 1 ? "start" : d === length ? "end" : "middle"}>{d}</text>{/each}
    {#each { length: now } as _, i (i)}<rect class="hit" x={x(i + 1) - W / length / 2} y="0" width={W / length} height={H - FOOT} use:tip={`${i + 1} ${monthName}: ${money(spent[i])}`} />{/each}
  </svg>
  <p><span><i></i>This month</span>{#if usual}<span><i class="dots"></i>A normal month</span>{/if}</p>
</div>

<style>
  .curve { min-width: 0; }
  svg { display: block; width: 100%; height: 212px; overflow: visible; }
  text { font-size: 13.5px; fill: currentColor; }
  path, line { fill: none; stroke: currentColor; stroke-linejoin: round; stroke-linecap: round; }
  .is { stroke: var(--fill-label); stroke-width: 3; }
  circle { fill: var(--fill-label); }
  .was { stroke-width: 1.8; stroke-dasharray: 1 6; opacity: 0.85; }
  .plan { stroke-width: 1; opacity: 0.45; }
  .ground { fill: var(--fill-label); stroke: none; opacity: 0.12; }
  .sum { font-size: 16px; font-weight: 700; }
  .hit { fill: transparent; }
  p { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 4px 20px; margin: 8px 0 0; font-size: 13px; }
  span { display: flex; align-items: center; gap: 8px; }
  i { width: 20px; border-top: 3px solid var(--fill-label); }
  .dots { border-top: 2px dotted currentColor; }
</style>

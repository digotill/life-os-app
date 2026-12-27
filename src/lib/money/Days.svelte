<!-- The month as a line: a step for each day, the month before as a thin line, and what the plan still expects as a dashed one. -->
<script lang="ts">
  import { tip } from "$lib/viz/tip";
  import type { Due, Step } from "./books";
  import { place } from "./books";
  import { kindName, money, pounds, refundFor } from "./money-logic";

  let { steps, before, beforeName, length, today, coming, from, endName }: {
    steps: Step[]; before: Step[]; beforeName: string; length: number; /** its day, 0 in another month */ today: number;
    coming: Due[]; /** what there is today, where the dashed line starts */ from: number; endName: string;
  } = $props();
  let W = $state(560);
  const H = 214, L = 4, TOP = 24, FOOT = 24;
  const x = (day: number) => L + ((day - 1) / (length - 1)) * (W - 2 * L);
  const later = $derived(coming.reduce<Step[]>((l, c) => [...l, { day: c.day, value: (l.at(-1)?.value ?? from) + c.amount, tx: null }], []));
  const all = $derived([...steps, ...before, ...later].map((s) => s.value));
  const lo = $derived(Math.min(...all)), hi = $derived(Math.max(...all));
  const y = (v: number) => TOP + (1 - (v - lo) / (hi - lo || 1)) * (H - TOP - FOOT - 10);
  const path = (l: Step[]) => l.map((s, i) => (i ? `H${x(Math.min(s.day, length)).toFixed(1)}V${y(s.value).toFixed(1)}` : `M${x(s.day).toFixed(1)} ${y(s.value).toFixed(1)}`)).join("");
  const end = $derived(steps.at(-1));
  const last = $derived(later.at(-1)?.value ?? from);
  const name = (s: Step) => refundFor(s.tx!.cat) || (s.tx!.cat ? kindName(s.tx!.cat, s.tx!.amount) : place(s.tx!.desc));
  // The largest steps say what they were, beside the top of the step, clear of the month before and of today where that can be. One without
  // free room stays without words.
  /** A line of steps goes through the words at this place. */
  const crossed = (l: Step[], m: { left: number; y: number }, wide: number) => l.some((o, i) => x(o.day + 1) > m.left && x(o.day) < m.left + wide && y(o.value) > m.y - 13 && y(o.value) < m.y + 4
    || i > 0 && x(o.day) > m.left && x(o.day) < m.left + wide && Math.max(y(o.value), y(l[i - 1].value)) > m.y - 11 && Math.min(y(o.value), y(l[i - 1].value)) < m.y + 3);
  const marks = $derived.by(() => {
    const out: { left: number; wide: number; y: number; text: string; end?: boolean }[] = [];
    for (const s of steps.filter((s) => s.tx && s.day > 1).toSorted((a, b) => Math.abs(b.tx!.amount) - Math.abs(a.tx!.amount)).slice(0, 8)) {
      const text = `${name(s)} ${pounds(Math.round(s.tx!.amount))}`, wide = text.length * 8.2, at = x(s.day), up = s.tx!.amount > 0;
      const tops = [{ left: up ? at - 6 - wide : at + 6, end: up, y: y(up ? s.value : steps[s.day - 2].value) + 4 }, { left: at + 6, y: y(s.value) - 7 }, { left: at - 6 - wide, end: true, y: y(s.value) + 16 }];
      const clear = (m: { left: number; y: number }) => !(today && x(today) > m.left - 4 && x(today) < m.left + wide + 4) && !crossed(before, m, wide);
      const free = tops.filter((m) => m.left > 0 && m.left + wide < W
        && !out.some((o) => Math.abs(o.y - m.y) < 14 && m.left < o.left + o.wide + 8 && o.left < m.left + wide + 8)
        && !crossed(steps, m, wide)).sort((a, b) => Number(clear(b)) - Number(clear(a)))[0];
      if (free) out.push({ ...free, wide, text });
    }
    return out.slice(0, 3);
  });
  const ticks = $derived([1, 8, 15, 22, length].filter((d) => !today || d === today || Math.abs(x(d) - x(today)) > 40));
</script>

<div class="days" bind:clientWidth={W}>
  <svg viewBox="0 0 {W} {H}" role="img" aria-label="Day by day, from {money(steps[0]?.value ?? 0)} to {money(end?.value ?? 0)}">
    {#if today}<path class="today" d="M{x(today).toFixed(1)} {TOP - 14}V{H - FOOT + 4}" />{/if}
    {#if before.length}<path class="was" d={path(before)} />{/if}
    <path class="is" d={path(steps)} />
    {#if later.length && today}
      <path class="next" d="M{x(end?.day ?? 1)} {y(end?.value ?? from)}H{x(today)}V{y(from)}{later.map((s) => `H${x(s.day)}V${y(s.value)}`).join("")}H{x(length)}" />
      {#each later as s, i (i)}<circle class="ring" cx={x(s.day)} cy={y(s.value)} r="3.5" />{/each}
    {/if}
    {#if end}<circle class="dot" cx={x(end.day)} cy={y(end.value)} r="4" />{/if}
    {#each marks as m (m.text + m.left)}<text class="mark" x={m.end ? m.left + m.wide : m.left} y={m.y} text-anchor={m.end ? "end" : "start"}>{m.text}</text>{/each}
    {#each ticks as d (d)}<text x={x(d)} y={H - 4} text-anchor={d === 1 ? "start" : d === length ? "end" : "middle"}>{d === today ? "Today" : d}</text>{/each}
    {#if today && !ticks.includes(today)}<text x={x(today)} y={H - 4} text-anchor={today < 3 ? "start" : today > length - 2 ? "end" : "middle"}>Today</text>{/if}
    {#each steps as s (s.day)}<rect class="hit" x={x(s.day) - (W / length) / 2} y="0" width={W / length} height={H - FOOT} use:tip={`${s.day} ${endName}: ${money(s.value)}`} />{/each}
  </svg>
  <p class="foot">
    {#if before.length}<span><i></i>{beforeName}</span>{/if}
    {#if later.length && today}<span><i class="dash"></i>{money(last)} on {length} {endName}, after {coming.map((c) => (c.late ? `${c.name} (due)` : c.name)).filter((n, i, a) => a.indexOf(n) === i).join(", ")}</span>{/if}
  </p>
</div>

<style>
  .days { min-width: 0; }
  svg { display: block; width: 100%; height: 214px; overflow: visible; }
  path { fill: none; stroke: var(--viz); stroke-linejoin: round; stroke-linecap: round; }
  .is { stroke-width: 2.4; }
  .was { stroke-width: 1.2; opacity: 0.5; }
  .next { stroke-width: 1.8; stroke-dasharray: 3 5; }
  .today { stroke-width: 1; opacity: 0.45; }
  .dot { fill: var(--viz); }
  .ring { fill: var(--accent); stroke: var(--viz); stroke-width: 1.8; }
  text { font-size: 13px; fill: color-mix(in srgb, var(--accent-ink) 85%, var(--fill)); }
  .mark { font-weight: 600; fill: var(--accent-ink); stroke: color-mix(in oklab, var(--fill), var(--fill-2)); stroke-width: 6px; stroke-linejoin: round; paint-order: stroke; } /* the words have the ground of the card: no line runs through them */
  .hit { fill: transparent; }
  .foot { display: flex; flex-wrap: wrap; gap: 4px 16px; margin: 6px 0 0; font-size: 12.5px; min-height: 18px; }
  .foot span { display: flex; align-items: center; gap: 6px; }
  .foot i { flex: none; width: 16px; border-top: 1.5px solid currentColor; opacity: 0.6; }
  .foot .dash { border-top: 2px dashed currentColor; opacity: 1; }
</style>

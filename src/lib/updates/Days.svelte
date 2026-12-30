<!-- The next days as bars: from the coldest to the warmest hour of each, on one scale. `full`: with the drawings of the sky and the chance of rain. -->
<script lang="ts">
  import { dayName, daySays, ranges, skyOf } from "./logic";
  import { DROP, SKY } from "./icons";
  import type { Day } from "./types";

  let { days, today, full = false }: { days: Day[]; /** the day that is called so */ today: string; full?: boolean } = $props();
  const bars = $derived(ranges(days));
  const rain = $derived(full && days.some((d) => d.rain != null));
</script>

<!-- In the button on the page everything has to be a span. -->
<span class="days" class:full role="list" aria-label="The next days">
  {#each days as d, i (d.date)}
    <span class="day" class:now={d.date === today} role="listitem" aria-label={daySays(d)}>
      <span class="name">{d.date === today ? "Today" : dayName(d.date)}</span>
      {#if full}<svg viewBox="0 0 24 24" aria-hidden="true"><path d={SKY[skyOf(d.icon)]} /></svg>{/if}
      <span class="range"><span class="bar" style:top="{bars[i].top * 100}%" style:height="{bars[i].size * 100}%"><b>{Math.round(d.max)}°</b><i>{Math.round(d.min)}°</i></span></span>
      {#if rain}<span class="rain" class:wet={(d.rain ?? 0) >= 50}><svg viewBox="0 0 24 24" aria-hidden="true"><path d={DROP} /></svg>{Math.round(d.rain ?? 0)}%</span>{/if}
    </span>
  {/each}
</span>

<style>
  .days { display: grid; grid-auto-flow: column; grid-auto-columns: minmax(min-content, 1fr); gap: 7px; font-size: 14px; font-variant-numeric: tabular-nums; }
  .day { display: grid; justify-items: center; gap: 4px; min-width: 0; }
  .name { font-weight: 600; opacity: 0.85; }
  .now .name { font-weight: 700; opacity: 1; }
  .range { position: relative; width: 10px; height: var(--range, 58px); margin: 20px 0; }
  .bar { position: absolute; left: 0; width: 100%; border-radius: 5px; background: currentColor; }
  b, i { position: absolute; left: 50%; transform: translateX(-46%); font-style: normal; line-height: 1; }
  b { bottom: calc(100% + 5px); }
  i { top: calc(100% + 5px); font-weight: 500; opacity: 0.85; }
  .full { gap: 8px; font-size: 15px; }
  .full .range { width: 12px; height: 92px; margin: 22px 0; }
  .full .bar { border-radius: 6px; background: var(--updates); }
  .full .name { color: var(--ink-soft); opacity: 1; }
  .full .now .name { color: var(--ink); }
  .full i { color: var(--ink-soft); opacity: 1; }
  svg { width: 30px; height: 30px; fill: none; stroke: var(--updates); stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .rain { display: flex; align-items: center; gap: 3px; color: var(--ink-soft); font-size: 14px; }
  .rain svg { width: 14px; height: 14px; stroke-width: 2; }
  .wet { color: var(--ink); font-weight: 700; }
  .wet svg { fill: var(--updates); }
  @media (max-width: 720px) { .full { gap: 2px; font-size: 14px; } .full svg { width: 24px; height: 24px; } .full .rain { font-size: 13px; } .full .rain svg { width: 11px; height: 11px; } }
</style>

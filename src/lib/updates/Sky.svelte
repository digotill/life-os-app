<!-- The weather beside the big story: the town, the degrees, one sentence, a warning when there is one, and the next days as bars. A press opens the hours, the days and the other cities. -->
<script lang="ts">
  import { up, canMake } from "./updates.svelte";
  import { daysLeft, nowDegrees, oldSky, skyOf, todayIn } from "./logic";
  import { SKY } from "./icons";
  import type { Edition } from "./types";
  import Days from "./Days.svelte";

  let { warning, now, onopen }: { warning?: Edition["warning"]; now: Date; onopen: () => void } = $props();
  const w = $derived(up.weather?.find((c) => c.here) ?? up.weather?.[0]);
  const days = $derived(w ? daysLeft(w, now, 5) : []);
  const old = $derived(w ? oldSky(w, now) : "");
</script>

<div class="hold">
<button class="card fill sky" class:warned={!!warning} onclick={onopen}>
  {#if w}
    <span class="where"><b>{w.name}</b><svg viewBox="0 0 24 24" aria-hidden="true"><path d={SKY[skyOf(w.icon)]} /></svg></span>
    <span class="deg">{nowDegrees(w, now)}°</span>
    <span class="say">{old || w.rain}</span>
    {#if warning}<span class="warn">{warning.line}</span>{/if}
    {#if days.length > 2}<span class="next"><Days {days} today={todayIn(w.zone, now)} /></span>{/if}
  {:else}
    <span class="where"><b>Weather</b></span>
    <span class="say">{up.weather === undefined ? "Looking" : up.cities.length ? "It comes with the internet." : canMake() ? "Add your city." : "Add your city on the laptop."}</span>
  {/if}
</button>
</div>

<style>
  .hold { min-width: 0; min-height: 0; height: 100%; }
  .sky { display: flex; flex-direction: column; width: 100%; height: 100%; min-width: 0; min-height: 0; padding: 20px 24px 22px; border-radius: 26px; overflow: hidden; text-align: left; }
  .where { display: flex; align-items: center; justify-content: space-between; gap: 10px; font-size: 18px; }
  .where b { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  svg { flex: none; width: 36px; height: 36px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .deg { margin: auto 0 8px -3px; font-family: var(--serif); font-size-adjust: none; font-size: clamp(56px, 12vh, 120px); line-height: 0.9; letter-spacing: -0.03em; font-variant-numeric: tabular-nums; }
  .say, .warn { flex: none; }
  .say { font-size: 20px; font-weight: 700; line-height: 1.2; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; overflow: hidden; }
  .where + .say { margin-top: auto; }
  .warn { margin-top: 12px; padding-top: 10px; border-top: 1px solid color-mix(in srgb, currentColor 30%, transparent); font-size: 15px; line-height: 1.3; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .next { flex: none; margin-top: 14px; padding-top: 12px; border-top: 1px solid color-mix(in srgb, currentColor 30%, transparent); }
/* A low card: the days stay as long as there is room for them, and the words give way first. */
  @media (min-width: 721px) {
    .hold { container: sky / size; }
    @container sky (max-height: 400px) {
      .sky { padding: 14px 20px 14px; }
      .deg { font-size: 50px; }
      .say { font-size: 16px; line-height: 1.35; }
      .warn { margin-top: 8px; padding-top: 7px; font-size: 14px; }
      .next { margin-top: 8px; padding-top: 7px; --range: 30px; }
    }
    @container sky (max-height: 315px) { .say { -webkit-line-clamp: 2; line-clamp: 2; } .warn { -webkit-line-clamp: 1; line-clamp: 1; } }
    @container sky (max-height: 300px) { .warned .next { display: none; } }
    @container sky (max-height: 250px) { .next { display: none; } }
  }
  @container paper (max-width: 860px) { .sky { padding: 16px 20px 18px; } .deg { font-size: 60px; } }
  @media (max-width: 720px) { .sky { padding: 16px 18px; border-radius: 22px; } .deg { margin-top: 6px; font-size: 76px; } }
</style>

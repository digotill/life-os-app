<!-- The week as seven days to press, with arrows to other weeks. -->
<script lang="ts">
  import { fly } from "svelte/transition";
  import { quintOut } from "svelte/easing";
  import { fmtDate } from "$lib/fmt";
  import { monday, parse, plus, between } from "$lib/plan-logic";
  import Glide from "$lib/ui/Glide.svelte";

  let { date, today, onpick }: { date: string; today: string; onpick: (day: string) => void } = $props();
  // svelte-ignore state_referenced_locally
  let shift = $state(between(monday(today), monday(date)) / 7); // weeks from this one
  const week = $derived(Array.from({ length: 7 }, (_, i) => plus(monday(today), shift * 7 + i)));
  // The new week slides in from the side it comes from; a key press moves it at once.
  let slide = $state({ x: 0, ms: 0 });
  function to(by: number, e: MouseEvent) { slide = { x: by * 16, ms: e.detail ? 220 : 0 }; shift += by; }
</script>

<section class="card week" data-tell="The week; press a day to see its plan." aria-label="Week">
  <button class="arrow" aria-label="Previous week" onclick={(e) => to(-1, e)}><svg viewBox="0 0 16 16"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg></button>
  {#key shift}
    <div class="days" in:fly={{ x: slide.x, duration: slide.ms, easing: quintOut }}>
      <Glide at=".num" />
      {#each week as d (d)}
        <button class="day" class:today={d === today} class:picked={d === date} aria-pressed={d === date} aria-label={fmtDate(parse(d), { weekday: "long", day: "numeric", month: "long" })} onclick={() => onpick(d)}>
          <span class="dow">{fmtDate(parse(d), { weekday: "short" }).slice(0, 2).toUpperCase()}</span>
          <span class="num">{parse(d).getDate()}</span>
        </button>
      {/each}
    </div>
  {/key}
  <button class="arrow" aria-label="Next week" onclick={(e) => to(1, e)}><svg viewBox="0 0 16 16"><path d="M6 3.5L10.5 8 6 12.5" /></svg></button>
</section>

<style>
  .week { display: grid; grid-template-columns: 36px 1fr 36px; align-items: center; padding: 10px 14px; gap: 4px; }
  .days { display: grid; grid-template-columns: repeat(7, 1fr); gap: 4px; --glide: var(--accent); --glide-shadow: 0 0 0 1px var(--accent); --glide-z: 0; }
  .arrow { width: 32px; height: 32px; border-radius: 50%; display: grid; place-items: center; background: var(--hover); color: var(--ink-soft); transition: transform 160ms var(--ease-out); }
  .arrow:active { transform: scale(0.92); }
  .arrow svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .day { display: grid; justify-items: center; gap: 6px; padding: 8px 0; border-radius: 14px; transition: background-color 150ms var(--ease-out), transform 160ms var(--ease-out); }
  .day:active { transform: scale(0.97); }
  @media (hover: hover) and (pointer: fine) { .day:hover { background: var(--hover); } }
  .dow { font-size: 11px; color: var(--ink-faint); font-weight: 600; letter-spacing: 0.06em; }
  .num {
    position: relative; /* above the marker */
    width: 36px; height: 36px; border-radius: 50%; display: grid; place-items: center;
    font-size: 17px; font-weight: 500; font-variant-numeric: tabular-nums; transition: color 200ms var(--ease-out);
  }
  .day.today .num { color: var(--accent); font-weight: 700; }
  .day.picked .num { color: var(--accent-ink); }
  @media (max-width: 720px) {
    .week { grid-template-columns: 32px minmax(0, 1fr) 32px; padding: 6px; gap: 2px; }
    .days { gap: 0; }
    .arrow { height: 44px; border-radius: 999px; }
  }
</style>

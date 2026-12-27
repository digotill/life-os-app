<!-- The long things of one day as cards: the name in its full colour, and where the day stands in it. A click opens the event. -->
<script lang="ts">
  import { dayCount, type Run } from "../calendar-time";
  import type { CalendarStore, Ev } from "./store.svelte";
  import "./bar.css";

  let {
    cal,
    runs,
    day,
    today,
    open = null,
    onopen,
  }: { cal: CalendarStore; runs: Run<Ev>[]; day: Date; today: Date; open?: string | null; onopen: (r: Run<Ev>, el: Element) => void } = $props();

  const MAX = 6;
  let all = $state(false);
</script>

{#each all ? runs : runs.slice(0, MAX) as r (r.key)}
  {@const c = dayCount(r.from, r.to, day, today)}
  <button class="card daycard planned" class:open={r.events.some((e) => e.id === open)} style:--cal={cal.runColor(r)} onclick={(e) => onopen(r, e.currentTarget)}>
    <b class="name">{r.name}</b>
    <span class="count">{c.text}</span>
    {#if c.part}<span class="meter" aria-hidden="true"><i style:transform="scaleX({c.part})"></i></span>{/if}
  </button>
{/each}
{#if runs.length > MAX}
  <button class="more daycard" onclick={() => (all = !all)}>{all ? "Show less" : `+${runs.length - MAX} more`}</button>
{/if}

<style>
  .daycard { text-align: left; color: var(--ink); transition: transform 160ms var(--ease-out); }
  .daycard:active { transform: scale(0.98); }
  .card { display: flex; flex-direction: column; gap: 4px; min-width: 0; padding: 12px 14px; }
  .open { outline: 1.5px solid var(--cal, var(--accent)); outline-offset: -1.5px; }
  .daycard:focus-visible { outline-offset: -2px; }
  .name { min-width: 0; font-size: 14px; overflow-wrap: anywhere; }
  .count { font-size: 12px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .meter { display: block; height: 4px; margin-top: 2px; border-radius: 999px; overflow: hidden; background: color-mix(in oklab, var(--cal) 30%, transparent); }
  .meter i { display: block; height: 100%; background: var(--cal); transform-origin: left; }
  .more { align-self: flex-start; min-height: 28px; padding: 0 10px; border-radius: 999px; font-size: 12px; font-weight: 600; color: var(--ink-soft); background: var(--hover); }
  @media (max-width: 720px) {
    .card { padding: 8px 12px; min-height: 44px; justify-content: center; }
    .name { font-size: 13px; }
    .meter { display: none; }
    .more { min-height: 44px; text-align: center; }
  }
</style>

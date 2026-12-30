<!-- One alarm, open: its time, its name, its days, and how many rings come before it. `want` is what is being written; nothing is in the file before Save. -->
<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { flip } from "svelte/animate";
  import { alarms } from "./store.svelte";
  import { APART, at, BEFORE, DAYS, dayWord, daysWord, dueOf, rings, until, type Alarm, type Want } from "./logic";
  import Wheel from "./Wheel.svelte";

  let { want = $bindable(), alarm, changed, onsave, oncancel, ondelete }: { want: Want; /** none: a new one */ alarm: Alarm | null; changed: boolean; onsave: () => void; oncancel: () => void; ondelete: () => void } = $props();
  const id = $props.id();
  const hm = $derived(want.time.split(":").map(Number));
  const all = $derived(rings(want.time, want.before, want.gap));
  const due = $derived.by(() => { alarms.data; return !changed && alarm ? alarm.due : dueOf(want, Date.now()); });
  const first = $derived(due && due - want.before * want.gap * 60_000);
  const says = $derived(!due ? "Off" : `${dayWord(due, Date.now())}, first ring ${until(Math.max(first!, Date.now()), Date.now())}`);
  const day = (n: number) => (want.days = want.days.includes(n) ? want.days.filter((d) => d !== n) : [...want.days, n].sort((a, b) => a - b));
</script>

{#snippet count(label: string, value: number, min: number, max: number, set: (n: number) => void)}
  <div class="count" role="group" aria-label={label}>
    <span class="what">{label}</span>
    <button type="button" class="pm" aria-label="{label}, less" disabled={value <= min} onclick={() => set(value - 1)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8h9" /></svg></button>
    {#key value}<b class="n" aria-live="polite">{value}</b>{/key}
    <button type="button" class="pm" aria-label="{label}, more" disabled={value >= max} onclick={() => set(value + 1)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8h9M8 3.5v9" /></svg></button>
  </div>
{/snippet}

<form class="ed" onsubmit={(e) => { e.preventDefault(); onsave(); }}>
  <div class="top">
    <div class="wheels" role="group" aria-label="Time">
      <Wheel value={hm[0]} max={23} label="Hour" onchange={(v) => (want.time = at(v, hm[1]))} onenter={onsave} />
      <i aria-hidden="true">:</i>
      <Wheel value={hm[1]} max={59} label="Minute" onchange={(v) => (want.time = at(hm[0], v))} onenter={onsave} />
    </div>
    <p class="says" role="status">{says}</p>
  </div>

  <div class="rest">
    <label class="name"><span class="what">Name</span><input class="field" id="{id}-n" maxlength="80" placeholder="Alarm" autocomplete="off" bind:value={want.name} /></label>
    <div class="days" role="group" aria-label="Days">
      {#each DAYS as d, n (d)}<button type="button" aria-pressed={want.days.includes(n)} aria-label={d} onclick={() => day(n)}>{d[0]}</button>{/each}
      <span class="which">{want.days.length ? daysWord(want.days) : "Once"}</span>
    </div>
    <div class="early">
      {@render count("Alarms before", want.before, 0, BEFORE, (n) => (want.before = n))}
      {#if want.before}{@render count("Minutes apart", want.gap, 1, APART, (n) => (want.gap = n))}{/if}
    </div>
    <ol class="strip" aria-label="It rings at">
      {#each all as t, i (all.length - i)}<li class:it={i === all.length - 1} animate:flip={{ duration: 200, easing: cubicOut }}><i aria-hidden="true"></i>{t}</li>{/each}
    </ol>
    <div class="foot">
      {#if alarm}<button type="button" class="btn" onclick={ondelete}>Delete</button>{/if}
      {#if alarm && !changed && alarm.on && alarm.days.length}<button type="button" class="btn" onclick={() => alarms.skip(alarm, !alarm.skip)}>{alarm.skip ? "Don't skip" : "Skip next time"}</button>{/if}
      <span class="gap"></span>
      {#if changed || !alarm}<button type="button" class="btn" onclick={oncancel}>Cancel</button>{/if}
      {#if changed || !alarm}<button class="btn pri">Save</button>{/if}
    </div>
  </div>
</form>

<style>
  .ed { display: grid; gap: 18px; }
  .top { display: grid; justify-items: center; gap: 4px; }
  .wheels { display: flex; font-size: 92px; color: var(--ink); }
  .wheels i { height: 2.7em; font: 400 1em/2.55em var(--serif-clock); font-size-adjust: none; opacity: 0.6; }
  .says { margin: 0; font-weight: 600; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .rest { display: grid; gap: 16px; }
  .what { font-weight: 600; color: var(--ink-soft); }
  .name { display: grid; grid-template-columns: 116px minmax(0, 1fr); align-items: center; }
  .name .field { min-height: 44px; font-size: 17px; font-weight: 600; }
  .days { display: flex; flex-wrap: wrap; align-items: center; gap: 6px; }
  .days button { display: grid; place-items: center; width: 40px; height: 40px; border-radius: 50%; background: var(--field); font-weight: 700; color: var(--ink-soft); transition: transform 140ms var(--ease-out), background-color 140ms var(--ease-out), color 140ms var(--ease-out); }
  .days button[aria-pressed="true"] { background: var(--accent); color: var(--accent-ink); }
  .days button:active { transform: scale(0.92); }
  .which { margin-left: 8px; font-weight: 600; color: var(--ink-soft); }
  .early { display: flex; flex-wrap: wrap; gap: 10px 28px; min-height: 40px; }
  .count { display: flex; align-items: center; gap: 6px; }
  .count .what { margin-right: 4px; white-space: nowrap; }
  .pm { display: grid; place-items: center; width: 40px; height: 40px; border-radius: 50%; background: var(--field); color: var(--ink); transition: transform 140ms var(--ease-out), opacity 140ms var(--ease-out); }
  .pm:active:not(:disabled) { transform: scale(0.92); }
  .pm:disabled { opacity: 0.35; cursor: default; }
  .pm svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 1.9; stroke-linecap: round; }
  .n { min-width: 1.6em; font-size: 20px; text-align: center; font-variant-numeric: tabular-nums; animation: n 160ms var(--ease-out); }
  @keyframes n { from { opacity: 0.3; transform: translateY(4px); } }
  .strip { position: relative; overflow-x: clip; display: flex; flex-wrap: wrap; gap: 8px 0; margin: 0; padding: 0; list-style: none; font-variant-numeric: tabular-nums; }
  .strip li { position: relative; display: grid; justify-items: center; gap: 6px; flex: 1 1 58px; max-width: 120px; font-size: 14.5px; font-weight: 600; color: var(--ink-soft); animation: n 200ms var(--ease-out); }
  .strip li::before { content: ""; position: absolute; top: 9px; left: 50%; width: 100%; height: 2px; background: var(--card-line); }
  .strip li:last-child::before { display: none; }
  .strip li i { position: relative; width: 10px; height: 10px; margin: 5px 0; border-radius: 50%; background: var(--accent); opacity: 0.55; }
  .strip li.it { font-weight: 700; color: var(--ink); }
  .strip li.it i { width: 20px; height: 20px; margin: 0; opacity: 1; }
  .foot { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; min-height: 40px; }
  .foot .gap { flex: 1; }
  @media (hover: hover) and (pointer: fine) { .pm:hover:not(:disabled), .days button:not([aria-pressed="true"]):hover { background: var(--soft); } }
  @media (max-width: 720px) {
    .wheels { font-size: 84px; }
    .name { grid-template-columns: 1fr; gap: 4px; }
    .days { gap: 6px 0; justify-content: space-between; } .days button { width: 42px; height: 44px; } .which { flex: 1 0 100%; margin: 0; }
    .pm { width: 44px; height: 44px; } .count { flex: 1 0 100%; } .count .what { flex: 1; }
    .early { min-height: 0; }
  }
</style>

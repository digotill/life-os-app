<!-- While a focus session or a timer runs this takes the place of the words "Life OS": the time left, in a ring that empties. A press opens Focus or Clock, where Stop is.
     It moves once a second and is still between: three bars that danced to the music drew the bar 60 times a second for the whole session.
     On the Focus page it flies out of the big clock (routes/plan/focus/flight.ts), anywhere else it grows in its place. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { focus, music } from "$lib/focus.svelte";
  import { alarms } from "$lib/alarms/store.svelte";
  import { clockOf } from "$lib/alarms/logic";

  const c = 2 * Math.PI * 8;
  const f = $derived(focus.running); // never both (alarms/store.svelte.ts)
  const secs = $derived(f ? Math.ceil(focus.left / 1000) : alarms.left), paused = $derived(!f && alarms.timer?.ends === null);
  const gone = $derived(1 - Math.min(1, secs / (f ? focus.minutes * 60 : (alarms.timer?.secs ?? 1)))); // the ring moves with the seconds: gliding all the time it drew the bar 60 times a second
  const clock = $derived(f ? `${Math.floor(secs / 60)}:${String(secs % 60).padStart(2, "0")}` : clockOf(secs));
</script>

<button class="pill" class:paused aria-label="{f ? "Focus" : paused ? "Timer, paused" : "Timer"}, {clock} left. Open it" onclick={() => goto(f ? "/plan/focus" : "/plan/clock?side=timer")}>
  <svg viewBox="0 0 20 20" aria-hidden="true">
    <circle class="track" cx="10" cy="10" r="8" />
    <circle class="fill" cx="10" cy="10" r="8" stroke-dasharray={c} stroke-dashoffset={c * gone} />
  </svg>
  <span class="clock">{clock}</span>
  {#if f && music.playing}<span class="eq" aria-hidden="true"><i></i><i></i><i></i></span>{/if}
</button>

<style>
  .pill {
    display: flex; align-items: center; gap: 8px;
    height: 36px; padding: 0 14px 0 10px; border-radius: 999px;
    background: var(--hover); color: var(--ink); font-weight: 700;
    animation: in 260ms var(--spring) backwards;
    transition: transform 120ms var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) { .pill:hover { background: var(--soft); } }
  .pill:active { transform: scale(0.95); }
  svg { width: 20px; flex: none; transform: rotate(-90deg); }
  circle { fill: none; stroke: var(--accent); stroke-width: 2.4; }
  .track { opacity: 0.25; }
  .fill { stroke-linecap: round; }
  .clock { font-variant-numeric: tabular-nums; min-width: 3.2ch; }
  .paused .clock, .paused svg { opacity: 0.55; }
  .eq { display: flex; align-items: flex-end; gap: 2px; height: 12px; }
  .eq i { width: 2.5px; height: 100%; border-radius: 2px; background: var(--accent); transform-origin: bottom; transform: scaleY(0.55); }
  .eq i:nth-child(2) { transform: none; }
  .eq i:nth-child(3) { transform: scaleY(0.75); }
  @keyframes in { from { opacity: 0; transform: scale(0.8); } }
  :global(.side) .pill { gap: 9px; padding: 0 16px 0 12px; font-size: 18px; }
  /* The top bar has little room (see the layout). */
  @media (max-width: 2181px) { :global(.shell:not(.side)) .eq { display: none; } }
  @media (max-width: 1440px) {
    :global(.shell:not(.side)) .pill { gap: 5px; padding: 0 10px 0 8px; font-size: 13px; }
    :global(.shell:not(.side)) svg { width: 18px; }
  }
  @media (max-width: 1260px) { :global(.shell:not(.side)) .pill { padding: 0 10px; } :global(.shell:not(.side)) svg { display: none; } }
  /* On the phone the time says it all: the ring's room goes to the row of pages beside it. */
  @media (max-width: 720px) {
    .pill { height: 44px; padding: 0 11px; font-size: 14px; }
    svg { display: none; }
  }
</style>

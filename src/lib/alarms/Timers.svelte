<!-- The tab Timers: three numbers to set, the three used last, and one large button. While it runs a ring empties round the time that is left.
     The numbers and the ring stand in the same place, so nothing moves when it starts. The small clock flies into the bar as that of Focus does. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { fmtDate } from "$lib/fmt";
  import { change } from "../../routes/plan/focus/flight";
  import { alarms, askTimer } from "./store.svelte";
  import { clockOf, parts, short } from "./logic";
  import Wheel from "./Wheel.svelte";

  const t = $derived(alarms.timer), on = $derived(alarms.on), paused = $derived(on && t?.ends === null);
  const last = $derived(alarms.data?.last ?? [600, 900, 1800]);
  let set = $state<[number, number, number]>(untrack(() => parts(t?.secs ?? last[0])));
  const secs = $derived(set[0] * 3600 + set[1] * 60 + set[2]);
  let face = $state<HTMLElement>();
  const c = 2 * Math.PI * 47;
  const gone = $derived(t ? 1 - Math.min(1, alarms.left / t.secs) : 0);
  const long = $derived(alarms.left >= 3600);

  const flies = (act: () => void) => (face ? change(face, act) : act());
  // The second press of a double click falls on the button that took the place of the first: it does nothing.
  const once = (go: () => void) => (e: MouseEvent) => { if (e.detail < 2) go(); };
  const start = () => { if (secs) askTimer(() => flies(() => void alarms.start(secs))); };
  const again = () => askTimer(() => void alarms.go());
</script>

<section class="card fill one rise" data-tell="A timer that also rings when the window is shut">
  <span class="label" role="status">{on ? (paused ? "Paused" : `Until ${fmtDate(new Date(t!.ends!), { hour: "2-digit", minute: "2-digit" })}`) : alarms.done ? (alarms.done === "Timer" ? "Time is up" : `${alarms.done}: time is up`) : "How long?"}</span>

  <div class="face" bind:this={face}>
    {#if on}
      <div class="ring" class:paused in:scale={{ start: 0.86, duration: 320 }} out:fade={{ duration: 120 }}>
        <svg viewBox="0 0 100 100" aria-hidden="true"><circle class="track" cx="50" cy="50" r="47" /><circle class="fillc" cx="50" cy="50" r="47" stroke-dasharray={c} stroke-dashoffset={c * gone} /></svg>
        <div class="left" class:long role="timer" aria-live="off">{clockOf(alarms.left)}</div>
        {#if t && t.name !== "Timer"}<b class="name">{t.name}</b>{/if}
      </div>
    {:else}
      <div class="wheels" role="group" aria-label="Length of the timer" in:fade={{ duration: 200, delay: 60 }} out:fade={{ duration: 120 }}>
        <div class="col"><Wheel value={set[0]} max={99} label="Hours" onchange={(v) => (set[0] = v)} onenter={start} /><span>hours</span></div>
        <i aria-hidden="true">:</i>
        <div class="col"><Wheel value={set[1]} max={59} label="Minutes" onchange={(v) => (set[1] = v)} onenter={start} /><span>minutes</span></div>
        <i aria-hidden="true">:</i>
        <div class="col"><Wheel value={set[2]} max={59} label="Seconds" onchange={(v) => (set[2] = v)} onenter={start} /><span>seconds</span></div>
      </div>
    {/if}
  </div>

  <div class="mid">
    {#if on}
      <button class="chip" onclick={() => alarms.more(60)} in:fade={{ duration: 160 }}>+1 min</button>
      <button class="chip" onclick={() => alarms.more(300)} in:fade={{ duration: 160 }}>+5 min</button>
    {:else}
      {#each last as n (n)}<button class="chip" aria-pressed={secs === n} aria-label="Last used: {short(n)}" onclick={() => (set = parts(n))} in:fade={{ duration: 160 }}>{short(n)}</button>{/each}
    {/if}
  </div>

  <!-- The first button is the same one in every state, so the keyboard stays on it. -->
  <div class="acts" class:on>
    <button class="b" disabled={!on && !secs} onclick={once(() => (!on ? start() : paused ? again() : void alarms.pause()))}>
      {#key `${on}${paused}`}<span class="roll">
        {#if on && !paused}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.4 3h2.6v10H4.4zM9 3h2.6v10H9z" /></svg>Pause{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.4v9.2l7.4-4.6z" /></svg>{on ? "Go on" : "Start"}{/if}
      </span>{/key}
    </button>
    {#if on}<button class="b quiet" onclick={once(() => flies(() => void alarms.stop()))} in:fade={{ duration: 160 }}>Stop</button>{/if}
  </div>
</section>

<style>
  .one { display: grid; justify-items: center; align-content: center; min-height: min(660px, 100dvh - 310px); padding: 28px 30px 26px; text-align: center; }
  .label { font-size: 20px; font-weight: 700; color: var(--fill-label); font-variant-numeric: tabular-nums; }
  .face { display: grid; place-items: center; width: 100%; height: 340px; margin: 6px 0 10px; }
  .face > * { grid-area: 1 / 1; }
  .wheels { display: flex; align-items: flex-start; font-size: clamp(76px, 9.5cqi, 112px); }
  .wheels i { height: 2.7em; font: 400 1em/2.55em var(--serif-clock); font-size-adjust: none; opacity: 0.5; }
  .col { display: grid; justify-items: center; }
  .col span { font-size: 15px; font-weight: 600; color: var(--fill-label); }
  .ring { position: relative; display: grid; place-content: center; justify-items: center; width: 330px; height: 330px; }
  .ring svg { position: absolute; inset: 0; transform: rotate(-90deg); }
  circle { fill: none; stroke: currentColor; stroke-width: 2.6; }
  .track { opacity: 0.18; }
  .fillc { stroke: var(--fill-label); stroke-linecap: round; }
  .left { font: 400 104px/1 var(--serif-clock); font-size-adjust: none; font-variant-numeric: tabular-nums; letter-spacing: -0.02em; transition: opacity 160ms var(--ease-out); }
  .left.long { font-size: 74px; }
  .paused .left { opacity: 0.55; }
  .name { max-width: 220px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .mid { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; min-height: 44px; margin-bottom: 20px; }
  .chip { min-width: 104px; min-height: 44px; padding: 4px 18px; border-radius: 999px; background: color-mix(in srgb, var(--accent-ink) 14%, transparent); color: inherit; font-weight: 700; white-space: nowrap; transition: transform 140ms var(--ease-out), background-color 140ms var(--ease-out); }
  .chip[aria-pressed="true"] { background: color-mix(in srgb, var(--accent-ink) 30%, transparent); }
  .chip:active { transform: scale(0.96); }
  .acts { display: flex; gap: 10px; }
  .b { display: grid; place-items: center; min-width: 210px; min-height: 60px; padding: 6px 30px; border-radius: 999px; font-size: 20px; font-weight: 700; background: var(--accent-ink); color: var(--accent); transition: transform 160ms var(--ease-out), opacity 160ms var(--ease-out); }
  .on .b { min-width: 160px; }
  .b:disabled { opacity: 0.45; cursor: default; }
  .b.quiet { background: color-mix(in srgb, var(--accent-ink) 14%, transparent); color: inherit; }
  .b:not(:disabled):active { transform: scale(0.96); }
  .b svg { width: 16px; fill: currentColor; }
  .roll { display: inline-flex; align-items: center; gap: 9px; animation: roll 140ms var(--ease-out); }
  @keyframes roll { from { opacity: 0.4; transform: translateY(4px); } }
  @media (hover: hover) and (pointer: fine) { .chip:hover { background: color-mix(in srgb, var(--accent-ink) 24%, transparent); } }
  @media (max-width: 720px) {
    .one { min-height: 0; padding: 18px 14px 16px; }
    .face { height: 238px; margin: 2px 0 8px; }
    .wheels { font-size: 74px; }
    .ring { width: 234px; height: 234px; }
    .left { font-size: 78px; } .left.long { font-size: 56px; }
    .chip { min-width: 88px; padding: 4px 12px; }
    .acts { width: 100%; } .b, .on .b { flex: 1; min-width: 0; padding-inline: 12px; }
  }
</style>

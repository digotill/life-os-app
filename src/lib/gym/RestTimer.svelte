<!-- The countdown of a rest, or of a set that is held for a time: a ring that empties, then a note without a sound. -->
<script lang="ts">
  import { fly } from "svelte/transition";
  import { phone } from "$lib/phone";
  import { say, unsay } from "$lib/pill";
  import { clock } from "./live";

  let { end = $bindable(), total = $bindable(), next = "", hold = "", ondone }: {
    end: number; total: number; /** what comes after the rest */ next?: string; /** the exercise that is held now, "" in a rest */ hold?: string; /** The held set is over, by the clock or by a press. */ ondone?: () => void;
  } = $props();

  let now = $state(Date.now());
  $effect(() => {
    if (!end) return;
    now = Date.now();
    if (end <= now) return; // over: nothing is left to count
    const t = setInterval(() => { now = Date.now(); if (now >= end) clearInterval(t); }, 200);
    // The phone buzzes when the rest runs out, not for a rest that was already over when the page opened.
    const rest = end - Date.now();
    const buzz = setTimeout(() => { navigator.vibrate?.([300, 150, 300]); if (hold) ondone?.(); }, rest);
    return () => { clearInterval(t); clearTimeout(buzz); };
  });
  // The pill says the end, so it also comes on another page or with the window minimised. +15 s plans it again.
  // Never a sound: the topics that begin with "gym-" have none (pill/note.rs).
  let told = "";
  $effect(() => {
    const topic = hold ? "gym-set" : "gym-rest";
    if (told && (told !== topic || !end)) { if (told === "gym-rest" || !end) unsay(told); told = ""; }
    if (end > Date.now()) { told = topic; say({ kind: "timer", topic, title: hold ? "Time is up" : "Rest over", line: hold || next || "Next set", page: "/fitness", at: end }); }
  });
  const left = $derived(Math.max(0, end - now));
  const secs = $derived(Math.ceil(left / 1000));
  const r = 20;
  const c = 2 * Math.PI * r;
  // On a rest that is over, more time counts from now.
  const add = (s: number) => { const over = end <= Date.now(); total = over ? s : total + s; end = (over ? Date.now() : end) + s * 1000; };
</script>

{#if end}
  <div class="rest" class:float={phone.current} class:over={!left} transition:fly={{ y: phone.current ? 16 : 0, x: phone.current ? 0 : 16, duration: 220 }} role="timer" aria-live="off">
    <svg viewBox="0 0 48 48" aria-hidden="true">
      <circle class="track" cx="24" cy="24" {r} />
      <circle class="fill" cx="24" cy="24" {r} stroke-dasharray={c} stroke-dashoffset={c * (1 - left / (total * 1000))} />
    </svg>
    <div class="txt">
      <span class="label">{hold || (left ? "Rest" : "Rest done")}</span>
      <span class="time">{left ? clock(secs) : "Next set"}</span>
    </div>
    <button onclick={() => add(15)} aria-label="Add 15 seconds">+15s</button>
    {#if hold}<button onclick={() => { unsay("gym-set"); ondone?.(); }} aria-label="Stop the time of {hold}">Stop</button>{:else}<button onclick={() => (end = 0)} aria-label="Close rest timer">{left ? "Skip" : "Close"}</button>{/if}
  </div>
{/if}

<style>
  .rest {
    flex: none; display: flex; align-items: center; gap: 10px;
    padding: 6px 10px 6px 8px;
    background: var(--hover);
    border-radius: 999px;
  }
  svg { width: 44px; height: 44px; transform: rotate(-90deg); }
  circle { fill: none; stroke-width: 4; }
  .track { stroke: var(--card-line); }
  .fill { stroke: var(--accent); stroke-linecap: round; transition: stroke-dashoffset 200ms linear; }
  .over .fill { opacity: 0; transition: opacity 300ms var(--ease-out); }
  .txt { display: grid; min-width: 74px; }
  .label { max-width: 130px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 12px; color: var(--ink-faint); }
  .time { font-size: 22px; font-family: var(--serif-clock); font-size-adjust: none; font-variant-numeric: tabular-nums; line-height: 1.1; }
  .over .time { font-size: 17px; color: var(--accent); }
  button {
    min-height: 32px; padding: 0 12px; border-radius: 999px;
    background: var(--card); font-size: 12px; font-weight: 500;
    transition: transform 160ms var(--ease-out);
  }
  button:active { transform: scale(0.97); }
  /* Phone: a full-width bar in the workout's own dock. */
  @media (max-width: 720px) {
    .rest { margin-bottom: 6px; padding: 5px 6px 5px 10px; gap: 10px; }
    svg { width: 36px; height: 36px; }
    .txt { flex: 1; grid-auto-flow: column; justify-content: start; align-items: baseline; gap: 8px; }
    .time { font-size: 28px; }
    button { min-height: 44px; padding: 0 18px; font-size: 15px; }
  }
</style>

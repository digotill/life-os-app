<!-- Cooking without touching the laptop: one step as large as the window, and it listens to "next", "back" and "timer" for as long as it is
     open. What it hears is thrown away. Each word has its button too, so it works without a microphone. -->
<script lang="ts">
  import { fade } from "svelte/transition";
  import { dialog, stands } from "$lib/media/dialog";
  import { portal } from "$lib/media/portal";
  import { onBack } from "$lib/ui/back";
  import { leaves } from "$lib/shell/keep.svelte";
  import CookTimer from "./CookTimer.svelte";
  import { cookEar } from "./cook-ear.svelte";
  import type { Timer } from "./cooking.svelte";

  type Piece = { text: string; secs: number };
  let { name, at, last, step, needs, timers, onnext, onback, ontimer, onclose }: {
    name: string; /** 0 is to collect what it needs */ at: number; last: number; step: Piece[]; needs: string[]; timers: Timer[];
    onnext: () => void; /** none at the first */ onback?: () => void; ontimer: (x: Piece) => void; onclose: () => void;
  } = $props();

  const times = $derived(step.filter((x) => x.secs));
  let heard = $state(""), cannot = $state({ at: -1, why: "" }); // why a word did nothing: only for that step
  function said(w: "next" | "back" | "timer") {
    cannot = { at, why: w === "timer" && !times.length ? "There is no time in this step." : w === "back" && !onback ? "This is the first step." : "" };
    heard = cannot.why ? "" : `Heard: ${w}`;
    if (w === "next") onnext(); else if (w === "back") onback?.(); else if (times.length) ontimer(times.find((x) => !timers.some((t) => t.step === at && t.label === x.text && !t.done)) ?? times[0]);
  }
  const ear = cookEar((w) => said(w));
  leaves(() => onclose());
  $effect(() => onBack(onclose));
  function key(e: KeyboardEvent) {
    if (e.defaultPrevented) return;
    if (e.key === "Escape") { e.preventDefault(); onclose(); }
    if (e.key === "ArrowRight") onnext();
    if (e.key === "ArrowLeft") onback?.();
  }
</script>

<svelte:window onkeydown={key} />

<div class="hands" use:portal use:stands={false} use:dialog role="dialog" aria-modal="true" aria-label="{name}, hands free" transition:fade={{ duration: 160 }}>
  <header>
    <p><b>{name}</b><span>{at ? `Step ${at} of ${last}` : "Before you start"}</span></p>
    <button class="btn" onclick={onclose}>Close</button>
  </header>
  <div class="step scrolls" aria-live="polite">
    {#key at}
      {#if at}<p in:fade={{ duration: 160 }} class:long={step.reduce((n, x) => n + x.text.length, 0) > 150}>{#each step as x}{#if x.secs}<strong>{x.text}</strong>{:else}{x.text}{/if}{/each}</p>
      {:else}<div in:fade={{ duration: 160 }}><h2>Collect the ingredients</h2><ul>{#each needs as n}<li>{n}</li>{/each}</ul></div>{/if}
    {/key}
  </div>
  {#if timers.length}<div class="timers">{#each timers as t (t.id)}<CookTimer {t} />{/each}</div>{/if}
  <footer>
    <button class="btn" disabled={!onback} onclick={() => onback?.()}>Back</button>
    <button class="btn pri" onclick={onnext}>{at === last ? "Finish" : "Next"}</button>
    {#each times as x}<button class="btn" onclick={() => ontimer(x)}>Start {x.text}</button>{/each}
    <p role="status" class:off={!ear.on}>{#if ear.on}<i aria-hidden="true"></i>{/if}{ear.problem || (ear.on ? (cannot.at === at && cannot.why) || heard || `Say ${["next", onback ? "back" : "", times.length ? "timer" : ""].filter(Boolean).join(", ").replace(/, (\w+)$/, " or $1")}.` : "It does not listen.")}</p>
    <button class="btn sm" onclick={() => { heard = cannot.why = ""; if (ear.on) ear.stop(); else ear.start(); }}>{ear.on ? "Stop listening" : "Listen"}</button>
  </footer>
</div>

<style>
  .hands { position: fixed; inset: 0; z-index: 50; display: grid; grid-template-rows: auto minmax(0, 1fr) auto auto; gap: 16px; padding: 28px 44px 32px; background: var(--bg); box-shadow: var(--over) var(--bg); outline: none; }
  header { display: flex; align-items: center; justify-content: space-between; gap: 20px; }
  header p { display: flex; flex-wrap: wrap; gap: 2px 18px; min-width: 0; margin: 0; font-size: 19px; overflow-wrap: anywhere; }
  header span { color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .step { display: grid; align-items: center; min-height: 0; overflow-y: auto; }
  .step > * { grid-area: 1 / 1; max-width: 26em; margin: 0 auto; width: 100%; }
  .step > div { max-width: 1100px; }
  .step p { font-size: clamp(30px, 4.6vw, 76px); font-weight: 600; line-height: 1.22; text-wrap: balance; overflow-wrap: anywhere; }
  .step p.long { font-size: clamp(26px, 3.1vw, 52px); }
  strong { color: var(--accent); font-weight: 700; }
  h2 { margin: 0 0 14px; font-size: clamp(28px, 3.4vw, 54px); font-weight: 700; }
  ul { margin: 0; padding: 0; list-style: none; columns: 2 300px; column-gap: 48px; font-size: clamp(20px, 1.8vw, 30px); line-height: 1.5; }
  li { break-inside: avoid; overflow-wrap: anywhere; }
  .timers { display: flex; flex-wrap: wrap; gap: 10px; }
  .timers :global(.left) { font-size: 40px; line-height: 1; }
  footer { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
  footer .btn:not(.sm) { min-height: 56px; padding-inline: 28px; border-radius: 18px; font-size: 19px; }
  footer p { display: flex; align-items: center; gap: 10px; flex: 1 1 200px; justify-content: flex-end; margin: 0; font-size: 16px; }
  .off { color: var(--ink-soft); }
  i { flex: none; width: 10px; height: 10px; border-radius: 50%; background: var(--accent); }
  @media (max-width: 720px) { .hands { padding: 14px 16px; } }
</style>

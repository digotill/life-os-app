<!-- One running timer of Cook view: what it is for, what is left, and Stop. -->
<script lang="ts">
  import { fly } from "svelte/transition";
  import { cooking, stopTimer, type Timer } from "./cooking.svelte";
  import { clock } from "./meals-logic";

  let { t, dish = false }: { t: Timer; dish?: boolean } = $props();
</script>

<div class="timer" class:over={t.done} in:fly={{ y: 10, duration: 200 }}>
  <span class="for">{dish ? `${t.dish}, ` : ""}{t.label}</span>
  <span class="left" role={t.done ? "alert" : "timer"} aria-live={t.done ? "assertive" : "off"}>{t.done ? "Time is up" : clock(t.end - cooking.now)}</span>
  <button class="btn sm" aria-label="{t.done ? 'Close' : 'Stop'} the timer: {t.label}" onclick={() => stopTimer(t.id)}>{t.done ? "Close" : "Stop"}</button>
</div>

<style>
  .timer { display: flex; align-items: center; gap: 14px; min-height: 52px; padding: 6px 8px 6px 20px; border: 1px solid var(--card-line); border-radius: 999px; background: var(--glass); max-width: 100%; }
  .for { min-width: 0; font-size: 15px; color: var(--ink-soft); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .left { flex: none; font-family: var(--serif-clock); font-size-adjust: none; font-size: 26px; font-variant-numeric: tabular-nums; line-height: 1; }
  .over { background: var(--accent); border-color: transparent; color: var(--accent-ink); text-shadow: none; } /* on a light picture the page puts a light glow round bare words */
  .over .for { color: inherit; }
  .over .left { font-family: inherit; font-size: 18px; font-weight: 700; }
</style>

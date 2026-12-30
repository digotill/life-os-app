<!-- A small window with one question about some files: from which game they are, or from which day. What is typed stays when it is not saved. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { onBack } from "$lib/ui/back";
  import Combo from "$lib/ui/Combo.svelte";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import { dialog } from "./dialog";
  import { portal } from "./portal";

  let { ask, value, games = [], onsave, onclose }: { ask: "game" | "day"; value: string; games?: string[]; /** throws the words that say why not */ onsave: (value: string) => Promise<unknown>; onclose: () => void } = $props();
  let now = $state(untrack(() => value)), problem = $state(""), busy = $state(false);
  $effect(() => onBack(onclose));
  const T = $derived(ask === "game" ? "Which game?" : "Which day?");
  async function save(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    const v = now.trim();
    if (!v) return void (problem = ask === "game" ? "Type the name of the game." : "Pick a day.");
    if (v === value) return onclose();
    busy = true; problem = "";
    try { await onsave(v); onclose(); } catch (x) { problem = String(x); }
    busy = false;
  }
  const key = (e: KeyboardEvent) => { if (e.key === "Escape" && !e.defaultPrevented) { e.preventDefault(); e.stopPropagation(); onclose(); } };
</script>

<svelte:window onkeydown={key} />

<div class="scrim" use:portal transition:fade={{ duration: 140 }} role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="panel float" role="dialog" aria-modal="true" aria-label={T} use:dialog in:scale={{ start: 0.97, duration: 180 }}>
  <form onsubmit={save} aria-busy={busy}>
    <h2>{T}</h2>
    <!-- svelte-ignore a11y_autofocus -->
    {#if ask === "game"}<input class="field" autofocus data-combo="file-games" bind:value={now} onfocus={(e) => e.currentTarget.select()} aria-label="Game" maxlength="80" autocomplete="off" /><Combo id="file-games" options={games} />
    {:else}<input class="field" data-date use:dateField={[now, (d) => (now = d)]} aria-label="Day" />{/if}
    {#if problem}<p role="alert">{problem}</p>{/if}
    <div class="end"><button type="button" class="btn" onclick={onclose}>Cancel</button><button class="btn pri" disabled={busy}>Save</button></div>
  </form>
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; display: grid; place-items: start center; --from: 14vh; padding-top: 14vh; }
  form { display: grid; gap: 14px; }
  .panel { width: min(420px, calc(100vw - 32px)); padding: 22px 26px; border-radius: 22px; }
  h2 { margin: 0; font-size: 24px; font-weight: 700; letter-spacing: -0.02em; }
  .field { width: 100%; min-height: 42px; padding: 6px 16px; border-radius: 999px; }
  p { margin: 0; font-size: 14px; color: var(--accent); overflow-wrap: anywhere; }
  .end { display: flex; justify-content: flex-end; gap: 10px; }
  .end .btn { min-height: 42px; }
</style>

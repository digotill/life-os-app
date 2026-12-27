<!-- Settings > Wallpapers > When you are away: which slow scenes play, after how long, and how long each one stays. The scene that is pressed
     plays behind the page (Backdrop.svelte). -->
<script lang="ts">
  import { EVERY, MINUTES, NAMES, type SceneName } from "$lib/idle/idle-logic";
  import { open } from "$lib/idle/away.svelte";
  import { prefs } from "$lib/prefs.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import { wall } from "./wall.svelte";

  let { part, save, onsay }: { part: "scenes" | "rows"; save: (k: "idle" | "idleMinutes" | "idleEvery" | "idleOut", v: never) => unknown; onsay: (text: string) => void } = $props();
  const NEVER = "0";
  const waits = [{ v: NEVER, label: "Never" }, ...MINUTES.map((m) => ({ v: String(m), label: String(m) }))], every = EVERY.map((m) => ({ v: String(m), label: String(m) }));
  /** The file holds an on or off and the minutes: Never keeps the minutes. */
  function choose(v: string) {
    if (v !== NEVER) save("idleMinutes", Number(v) as never);
    if (prefs.idle !== (v !== NEVER)) save("idle", (v !== NEVER) as never);
  }
  function tick(name: SceneName) {
    const out = prefs.idleOut.includes(name) ? prefs.idleOut.filter((n) => n !== name) : [...prefs.idleOut, name];
    if (out.length === NAMES.length) return onsay("Keep one, or choose Never.");
    save("idleOut", out as never);
  }
</script>

{#if part === "scenes"}
  {#each NAMES as [name, label] (name)}
    {@const on = !prefs.idleOut.includes(name)}
    <div class="one" class:out={!on}>
      <button class="tile" aria-pressed={wall.scene === name} onclick={() => (wall.scene = name)}><i style:background-image="url('/wall/scene-{name}.jpg')"></i><span>{label}</span></button>
      <button class="in" aria-pressed={on} aria-label="Use {label}" onclick={() => tick(name)}><i><svg viewBox="0 0 16 16" aria-hidden="true"><path d={on ? "M3.5 8.5l3 3 6-7" : "M8 3.5v9M3.5 8h9"} /></svg></i></button>
    </div>
  {/each}
{:else}
  <h2>Slow scenes</h2>
  <p>They play when you have not used Life OS for a while. A click brings your page back.</p>
  <h2>Start after, in minutes</h2>
  <Segmented label="Slow scenes come after" options={waits} value={prefs.idle ? String(prefs.idleMinutes) : NEVER} onchange={choose} />
  {#if prefs.idle}
    <h2>Next scene every, in minutes</h2>
    <Segmented label="Next scene every" options={every} value={String(prefs.idleEvery)} onchange={(v) => save("idleEvery", Number(v) as never)} />
    <h2>{NAMES.length - prefs.idleOut.length} of {NAMES.length} scenes</h2>
    <p>Tick the ones you want. Press a picture to see it move.</p>
  {/if}
  <button class="btn foot" onclick={() => open(wall.scene as SceneName)}>Show it on the whole window</button>
{/if}

<style>
  h2 { margin: 20px 0 8px; font-size: 17px; font-weight: 700; }
  h2:first-child { margin-top: 0; }
  p { margin: 8px 0 0; font-size: 14px; color: var(--ink-soft); }
  .foot { margin-top: 18px; }
  .one { position: relative; min-width: 0; }
  .one .tile { display: block; width: 100%; }
  .out .tile i { filter: grayscale(1) brightness(0.55); }
  .in { position: absolute; top: 0; right: 0; width: 34px; height: 34px; display: grid; place-items: center; } /* not larger: the middle of a small picture plays it */
  @media (max-width: 720px) { .in { width: 44px; height: 44px; } }
  .in i { display: grid; place-items: center; width: 28px; height: 28px; border-radius: 50%; border: 1px solid rgb(255 255 255 / 0.5); background: rgb(0 0 0 / 0.65); color: #fff; }
  .in[aria-pressed="true"] i { border-color: transparent; background: var(--accent); color: var(--accent-ink); }
  .in svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
</style>

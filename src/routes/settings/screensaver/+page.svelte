<!-- Settings > Screensaver: which slow scenes play when nobody is here, after how long, and how long each one stays. The scene that is pressed
     plays in a card over the pictures: from the wallpaper in use, over the way it comes, to the scene (Scene.svelte). -->
<script lang="ts">
  import { open } from "$lib/idle/away.svelte";
  import { MINUTES, NAMES, type SceneName } from "$lib/idle/idle-logic";
  import Board from "$lib/look/Board.svelte";
  import Scene from "$lib/look/Scene.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import { whileShown } from "$lib/shell/keep.svelte";
  import { untrack } from "svelte";

  let said = $state(""), hush: ReturnType<typeof setTimeout> | undefined;
  const say = (text: string) => { said = text; clearTimeout(hush); hush = setTimeout(() => (said = ""), 4000); };
  const save = (k: "idle" | "idleMinutes" | "idleEvery" | "idleOut", v: never) => setPref(k, v).catch((e) => say(String(e)));
  let scene = $state<string>(untrack(() => NAMES.find(([n]) => !prefs.idleOut.includes(n))![0]));
  let turn = $state(0); // each press plays it from the start, also of the one that plays
  let shown = $state(false); // behind another page the scene stands still by itself (Scene.svelte)
  whileShown(() => { shown = true; return () => { shown = false; }; });
  $effect(() => () => clearTimeout(hush));

  const NEVER = "0";
  const waits = [{ v: NEVER, label: "Never" }, ...MINUTES.map((m) => ({ v: String(m), label: String(m) }))];
  /** The file holds an on or off and the minutes: Never keeps the minutes. */
  function choose(v: string) {
    if (v !== NEVER) save("idleMinutes", Number(v) as never);
    if (prefs.idle !== (v !== NEVER)) save("idle", (v !== NEVER) as never);
  }
  function tick(name: SceneName) {
    const out = prefs.idleOut.includes(name) ? prefs.idleOut.filter((n) => n !== name) : [...prefs.idleOut, name];
    if (out.length === NAMES.length) return say("Keep one, or choose Never.");
    save("idleOut", out as never);
  }
  function keys(e: KeyboardEvent) {
    const by = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!by || !shown || e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey || e.shiftKey || (e.target as Element).closest?.("input, textarea, [role=radiogroup], .subs, .areas, .rail, [role=dialog]")) return;
    e.preventDefault();
    scene = NAMES[(NAMES.findIndex(([n]) => n === scene) + by + NAMES.length) % NAMES.length][0];
  }
</script>

<svelte:window onkeydown={keys} />

<Board name={NAMES.find(([n]) => n === scene)![1]} away {said}>
  <Scene name={scene as SceneName} label={NAMES.find(([n]) => n === scene)![1]} {turn} plays={shown} />
  <section class="card gal nobar" aria-label="Screensaver">
    {#each NAMES as [name, label] (name)}
      {@const on = !prefs.idleOut.includes(name)}
      <div class="one" class:out={!on}>
        <button class="tile" aria-pressed={scene === name} onclick={() => { scene = name; turn++; }}><i style:background-image="url('/wall/scene-{name}.jpg')"></i><span>{label}</span></button>
        <button class="in" aria-pressed={on} aria-label="Use {label}" onclick={() => tick(name)}><i><svg viewBox="0 0 16 16" aria-hidden="true"><path d={on ? "M3.5 8.5l3 3 6-7" : "M8 3.5v9M3.5 8h9"} /></svg></i></button>
      </div>
    {/each}
  </section>
  <section class="card ed nobar" aria-label="When they play">
    <h2>Screensaver</h2>
    <p>They play when you have not used Life OS for a while. A click brings your page back.</p>
    <h2>Start after, in minutes</h2>
    <Segmented label="The screensaver comes after" options={waits} value={prefs.idle ? String(prefs.idleMinutes) : NEVER} onchange={choose} />
    {#if prefs.idle}
      <h2>{NAMES.length - prefs.idleOut.length} of {NAMES.length} scenes</h2>
      <p>Tick the ones you want. Press a picture to see it move.</p>
    {/if}
    <button class="btn foot" onclick={() => open(scene as SceneName)}>Show it on the whole window</button>
  </section>
</Board>

<style>
  p { margin: 8px 0 0; font-size: 14px; color: var(--ink-soft); }
  .one { position: relative; min-width: 0; }
  .one .tile { display: block; width: 100%; }
  .out .tile i { filter: grayscale(1) brightness(0.55); }
  .in { position: absolute; top: 0; right: 0; width: 34px; height: 34px; display: grid; place-items: center; } /* not larger: the middle of a small picture plays it */
  @media (max-width: 720px) { .in { width: 44px; height: 44px; } }
  .in i { display: grid; place-items: center; width: 28px; height: 28px; border-radius: 50%; border: 1px solid rgb(255 255 255 / 0.5); background: rgb(0 0 0 / 0.65); color: #fff; }
  .in[aria-pressed="true"] i { border-color: transparent; background: var(--accent); color: var(--accent-ink); }
  .in svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
</style>

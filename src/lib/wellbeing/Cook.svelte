<!-- Cook view: one step of a recipe at a time, in big letters. The screen stays on while it is open, and a time in the text starts a timer.
     The app's own idle screen knows it by the class `cook`. -->
<script lang="ts">
  import { fade } from "svelte/transition";
  import { dialog, stands } from "$lib/media/dialog";
  import { portal } from "$lib/media/portal";
  import { onBack } from "$lib/ui/back";
  import { whileShown } from "$lib/shell/keep.svelte";
  import { stayAwake } from "./awake";
  import CookTimer from "./CookTimer.svelte";
  import { cooking, startTimer, steps } from "./cooking.svelte";
  import { timesIn } from "./meals-logic";
  import type { Recipe } from "./wellbeing";

  let { recipe, onclose, ondone }: { recipe: Recipe; onclose: () => void; /** The last step is done. */ ondone: () => void } = $props();

  const last = $derived(recipe.method.length - 1);
  // svelte-ignore state_referenced_locally
  let at = $state(steps.get(recipe.file) ?? 0);
  const step = $derived(Math.max(0, Math.min(at, last))); // the file may have lost a step meanwhile
  let things = $state(false); // the ingredients, over the step
  let awake = $state(true);
  const text = $derived(recipe.method[step] ?? "");

  whileShown(() => stayAwake((on) => (awake = on)));
  $effect(() => onBack(onclose));

  const go = (n: number) => { things = false; at = Math.max(0, Math.min(step + n, last)); steps.set(recipe.file, at); };
  const next = () => { if (step < last) return go(1); steps.delete(recipe.file); onclose(); ondone(); };
  /** The recipe that opened it is gone, so its card has the keyboard again. */
  const card = () => [...document.querySelectorAll<HTMLElement>("button[data-file]")].find((e) => e.dataset.file === recipe.file && e.checkVisibility());
  function key(e: KeyboardEvent) {
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    if (e.key === "Escape") { e.stopPropagation(); things ? (things = false) : onclose(); }
    else if (e.key === "ArrowRight" || e.key === "PageDown") go(1);
    else if (e.key === "ArrowLeft" || e.key === "PageUp") go(-1);
    else return;
    e.preventDefault();
  }
</script>

<svelte:window onkeydowncapture={key} />

<div class="cook" use:portal use:stands use:dialog={card} role="dialog" aria-modal="true" aria-label="Cook {recipe.name}" tabindex="-1" transition:fade={{ duration: 160 }}>
  <header>
    <span class="serif-i name">{recipe.name}</span>
    <button class="btn" aria-pressed={things} onclick={() => (things = !things)}>Ingredients</button>
    <button class="btn" onclick={onclose}>Close</button>
  </header>
  <div class="stage scrolls">
    {#if things}
      <ul in:fade={{ duration: 140 }}>{#each recipe.ingredients as i}<li>{i.text}</li>{:else}<li>This recipe has no ingredients yet.</li>{/each}</ul>
    {:else}
      {#key step}
        <div class="step" in:fade={{ duration: 160 }}>
          <p class="count">Step {step + 1} of {last + 1}</p>
          <p class="text" class:long={text.length > 130} class:longer={text.length > 320} aria-live="polite">{#each timesIn(text) as p}{#if p.secs}<button class="time" onclick={() => startTimer(recipe.file, recipe.name, p.text, p.secs)}><svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="9" r="5" /><path d="M8 6.4V9l1.8 1.2M6.4 1.8h3.2" /></svg>{p.text}</button>{:else}{p.text}{/if}{/each}</p>
        </div>
      {/key}
    {/if}
  </div>
  {#if cooking.timers.length}<div class="timers">{#each cooking.timers as t (t.id)}<CookTimer {t} dish={t.file !== recipe.file} />{/each}</div>{/if}
  <footer>
    <button class="btn big" disabled={step === 0} onclick={() => go(-1)}>Back</button>
    <div class="dots" aria-hidden="true">{#if last < 24}{#each recipe.method as _, i}<i class:on={i < step} class:now={i === step}></i>{/each}{/if}</div>
    <button class="btn big pri" onclick={next}>{step < last ? "Next" : "Done"}</button>
  </footer>
  <p class="awake">{awake ? "The screen stays on." : "The screen may turn off by itself."}</p>
</div>

<style>
  .cook { position: fixed; inset: 0; z-index: 70; display: flex; flex-direction: column; gap: 14px; padding: 22px var(--edge) 14px; --edge: clamp(22px, 5vw, 80px); background: var(--bg); box-shadow: var(--over) var(--bg); }
  header { display: flex; align-items: center; gap: 8px; }
  .name { flex: 1; min-width: 0; font-size: 30px; line-height: 1.2; color: var(--accent); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .stage { flex: 1; min-height: 0; overflow-y: auto; display: grid; align-items: center; }
  .step { max-width: 1200px; padding: 10px 0; }
  .count { margin: 0 0 14px; font-size: 18px; font-weight: 600; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .text { margin: 0; font-size: clamp(34px, 5.4vw, 76px); font-weight: 650; line-height: 1.2; letter-spacing: -0.02em; text-wrap: pretty; overflow-wrap: anywhere; }
  .long { font-size: clamp(28px, 3.8vw, 54px); }
  .longer { font-size: clamp(22px, 2.6vw, 36px); letter-spacing: 0; }
  .time { display: inline-flex; align-items: center; gap: 0.25em; padding: 0 0.35em; border-radius: 0.35em; background: var(--gold-soft); color: inherit; font: inherit; letter-spacing: inherit; transition: transform 160ms var(--ease-out); }
  .time:active { transform: scale(0.97); }
  .time svg { flex: none; width: 0.62em; height: 0.62em; fill: none; stroke: var(--accent); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  ul { margin: 0; padding: 0; list-style: none; columns: 2 320px; column-gap: 48px; font-size: clamp(21px, 2.4vw, 32px); font-weight: 600; line-height: 1.3; }
  li { padding: 8px 0; break-inside: avoid; overflow-wrap: anywhere; }
  .timers { display: flex; flex-wrap: wrap; gap: 8px; max-height: 34%; overflow-y: auto; padding: 4px; margin: 0 -4px; }
  footer { display: flex; align-items: center; justify-content: space-between; gap: 14px; }
  .big { min-width: 132px; min-height: 60px; font-size: 20px; }
  .dots { display: flex; flex-wrap: wrap; justify-content: center; gap: 8px; }
  .dots i { width: 9px; height: 9px; border-radius: 50%; background: var(--card-line); }
  .dots .on { background: var(--ink-faint); }
  .dots .now { background: var(--accent); transform: scale(1.4); }
  .awake { margin: 0; text-align: center; font-size: 12.5px; color: var(--ink-soft); }
  @media (max-width: 720px) {
    .cook { gap: 10px; padding: calc(10px + env(safe-area-inset-top, 0px)) 16px calc(10px + env(safe-area-inset-bottom, 0px)); --edge: 16px; }
    header { flex-wrap: wrap; }
    .name { flex: 1 1 100%; font-size: 25px; }
    .big { min-width: 112px; }
    .dots { gap: 6px; }
    .dots i { width: 7px; height: 7px; }
  }
</style>

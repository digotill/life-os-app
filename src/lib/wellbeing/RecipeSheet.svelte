<!-- One recipe over the Meals page: its cover, what is at home and what is not, and its steps. -->
<script lang="ts">
  import { fade, scale } from "svelte/transition";
  import { quintOut } from "svelte/easing";
  import { keptAs } from "$lib/media/cover-logic";
  import { pickCover } from "$lib/media/covers.svelte";
  import { onPhone } from "$lib/phone";
  import Dish from "./Dish.svelte";
  import { dialog } from "$lib/media/dialog";
  import { portal } from "$lib/media/portal";
  import { grows } from "$lib/shell/plate";
  import { Sure } from "$lib/sure.svelte";
  import { onBack } from "$lib/ui/back";
  import { atHome, missing, sameKey, type Grocery } from "./meals-logic";
  import type { Recipe } from "./wellbeing";

  let { recipe, food, list, problem = "", onbuy, oncook, onmade, onedit, onremove, onclose }: {
    recipe: Recipe; food: Grocery[]; list: Grocery[]; problem?: string;
    onbuy: (items: { text: string; aisle: string }[]) => Promise<boolean>; oncook: () => void; onmade: () => void; onedit: () => void; onremove: () => void; onclose: () => void;
  } = $props();

  const sure = new Sure();
  let all = $state(false); // "Add all of them", for one who does not write down what is in the house
  const needs = $derived(new Set(missing(recipe, atHome(food)).map((i) => sameKey(i.text))));
  const onList = $derived(new Set(list.map((g) => sameKey(g.text))));
  const rows = $derived(recipe.ingredients.map((i) => { const k = sameKey(i.text); return { ...i, needed: needs.has(k), listed: onList.has(k) }; }));
  const buy = $derived(rows.filter((r) => !r.listed && (all || r.needed)));
  let note = $state("");
  async function add() {
    const n = buy.length;
    if (await onbuy(buy.map(({ text, aisle }) => ({ text, aisle })))) note = `${n} ${n === 1 ? "thing is" : "things are"} on your list now.`;
  }
  $effect(() => onBack(onclose));
  function key(e: KeyboardEvent) { if (e.key === "Escape" && !e.defaultPrevented) { e.preventDefault(); e.stopPropagation(); onclose(); } }
</script>

<svelte:window onkeydown={key} />

<div class="scrim" use:portal transition:fade|global={{ duration: 140 }} role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="panel scrolls whole detail float" use:dialog role="dialog" aria-modal="true" aria-label={recipe.name} tabindex="-1" in:scale|global={{ start: 0.97, duration: 180, easing: quintOut }}>
    <div class="cov" data-pic><Dish file={recipe.file} name={recipe.name} /></div>
    <div class="top" use:grows={recipe.file}>
      <h2 class="serif-i">{recipe.name}</h2>
      <p class="meta">{[recipe.time ? `${recipe.time} minutes` : "", recipe.tags.join(", ")].filter(Boolean).join(", ")}</p>
      <div class="acts">
        {#if recipe.method.length}<button class="btn pri" onclick={oncook}>Cook</button>{/if}
        <button class="btn" onclick={onmade}>I made it</button>
        <button class="btn" onclick={onedit}>Edit</button>
        {#if !onPhone()}<button class="btn" onclick={() => pickCover(keptAs("recipe", recipe.file), "recipe", true, recipe.name)}>Picture</button>{/if}
        <button class="btn" onclick={() => sure.hit("recipe", onremove)} onblur={() => (sure.key = "")}>{sure.key ? "Delete it?" : "Delete"}</button>
        <button class="btn" onclick={onclose}>Close</button>
      </div>
      {#if problem}<p class="problem" role="alert">Not saved. {problem}</p>{/if}
    </div>
    <div class="cols">
      <section>
        <h3>What it needs</h3>
        <ul>{#each rows as r}<li><span>{r.text}</span><i class:miss={r.needed && !r.listed}>{r.listed ? "on your list" : r.needed ? "missing" : "you have it"}</i></li>{:else}<li>No ingredients yet.</li>{/each}</ul>
        {#if buy.length}<button class="btn" onclick={add}>{all ? "Add all to my list" : `Add ${buy.length} to my list`}</button>
        {:else if rows.some((r) => !r.listed)}<button class="plain" onclick={() => (all = true)}>Buy it all the same</button>{/if}
        {#if note}<p class="meta" role="status">{note}</p>{/if}
      </section>
      <section>
        <h3>How to make it</h3>
        <ol>{#each recipe.method as m}<li>{m}</li>{:else}<li>No steps yet.</li>{/each}</ol>
      </section>
    </div>
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 55; display: grid; place-items: center; } /* under the Undo bar */
  .panel { display: grid; grid-template-columns: clamp(170px, 100% - 634px, 250px) minmax(0, 1fr); align-content: start; gap: 22px 28px; width: min(940px, calc(100vw - 64px)); max-height: calc(100dvh - 64px); padding: 26px 28px; --edge: 28px; overflow-y: auto; border-radius: 22px; }
  .cov { aspect-ratio: 3 / 2; border-radius: 16px; overflow: hidden; }
  .top { min-width: 0; align-self: center; }
  h2 { margin: 0; font-size: 42px; line-height: 1.08; color: var(--accent); overflow-wrap: anywhere; }
  .meta { margin: 6px 0 0; font-size: 15px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 16px; }
  .cols { grid-column: 1 / -1; display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 32px; }
  h3 { margin: 0 0 8px; font-size: 18px; font-weight: 700; }
  ul, ol { margin: 0 0 14px; padding: 0; list-style: none; overflow-wrap: anywhere; }
  ul li { display: flex; justify-content: space-between; gap: 14px; padding: 9px 0; border-bottom: 1px solid var(--card-line); }
  ul span { min-width: 0; }
  ul i { flex: none; font-size: 14px; font-style: normal; color: var(--ink-soft); }
  ul .miss { color: var(--accent); font-weight: 600; }
  ol { counter-reset: s; }
  ol li { counter-increment: s; position: relative; padding: 0 0 14px 36px; line-height: 1.5; }
  ol li::before { content: counter(s); position: absolute; left: 0; top: 0; font-family: var(--serif); font-size-adjust: none; font-style: italic; font-size: 25px; line-height: 1.1; color: var(--accent); }
  .plain { min-height: 32px; padding: 0; font-size: 14px; color: var(--ink-soft); text-decoration: underline; text-decoration-thickness: 1px; text-underline-offset: 3px; }
  .problem { margin: 10px 0 0; font-size: 14px; color: var(--accent); }
  @media (max-width: 720px) {
    .scrim { place-items: end stretch; }
    .panel { grid-template-columns: minmax(0, 1fr); gap: 16px; width: 100%; max-height: calc(100dvh - 48px); padding: 16px 16px max(20px, env(safe-area-inset-bottom, 0px)); --edge: 16px; border-radius: 28px 28px 0 0; }
    .cov { aspect-ratio: 2 / 1; }
    h2 { font-size: 32px; }
    .cols { grid-template-columns: minmax(0, 1fr); gap: 20px; }
    .plain { min-height: 44px; }
  }
</style>

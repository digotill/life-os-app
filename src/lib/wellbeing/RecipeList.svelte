<!-- The recipe book at the left of Meals: search, an order, and every own recipe with its picture. Favourites stand on top. Up and Down go through it. -->
<script lang="ts">
  import { tick } from "svelte";
  import { near } from "$lib/media/near";
  import Select from "$lib/ui/Select.svelte";
  import Dish from "./Dish.svelte";
  import { ORDERS, inBook, needText, type By, type Grocery } from "./meals-logic";
  import type { Recipe } from "./wellbeing";

  let { recipes, food, list: toBuy, loaded, wait, at, writing, by = $bindable(), q = $bindable(), moves, onpick, onnew }: {
    recipes: Recipe[]; food: Grocery[]; list: Grocery[]; loaded: boolean; /** how many there were last time */ wait: number; /** the file of the chosen one */ at: string; /** the form of a new one is open */ writing: boolean; by: By; q: string;
    /** its page stands beside the list: the arrow keys choose, and the chosen one is marked */ moves: boolean; onpick: (r: Recipe) => void; onnew: () => void;
  } = $props();
  const list = $derived(inBook(recipes, food, by, q));
  let shown = $state(40), box = $state<HTMLElement>();
  const index = $derived(list.findIndex((x) => x.recipe.file === at)), first = $derived(Math.max(0, index));
  async function show(i: number, focus = true) {
    shown = Math.max(shown, i + 20);
    await tick();
    const b = box?.querySelectorAll<HTMLElement>("li > button")[i];
    if (focus) b?.focus({ preventScroll: true });
    b?.scrollIntoView({ block: "nearest" });
  }
  /** Shows the row of the chosen one. */
  export const reveal = (focus = false) => { if (index >= 0) show(index, focus); };
  function key(e: KeyboardEvent) {
    if (!list.length || e.ctrlKey || e.altKey || e.shiftKey || e.metaKey) return;
    const here = [...(box?.querySelectorAll("li > button") ?? [])].indexOf(e.target as HTMLElement), field = (e.target as HTMLElement).tagName === "INPUT";
    if (field && e.key === "Enter") { e.preventDefault(); return onpick(list[0].recipe); }
    if (field ? e.key !== "ArrowDown" : here < 0) return;
    const to = { ArrowDown: here + 1, ArrowUp: here - 1, Home: 0, End: list.length - 1, PageDown: here + 8, PageUp: here - 8 }[e.key];
    if (to === undefined) return;
    e.preventDefault();
    const i = Math.max(0, Math.min(list.length - 1, to));
    if (moves) onpick(list[i].recipe);
    show(i);
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="card book" aria-label="Your recipes" onkeydown={key}>
  <div class="find">
    <input class="field" type="search" bind:value={q} placeholder="Search" aria-label="Search your recipes" autocomplete="off" spellcheck="false" />
    <Select bind:value={by as string} label="Order" options={ORDERS} class="sm" />
  </div>
  {#if !loaded}
    <ul class="nobar" aria-busy="true">{#each { length: Math.min(12, wait || 5) } as _, i (i)}<li class="hold" data-skel aria-hidden="true"><i class="skel pic"></i><span class="text"><i class="skel" style:width="{[62, 48, 74, 55][i % 4]}%"></i><i class="skel" style:width="34%"></i></span></li>{/each}</ul>
  {:else if list.length}
    <ul class="nobar" bind:this={box}>
      {#each list.slice(0, shown) as { recipe: r, needs }, i (r.file)}
        <li><button class:on={moves && i === index} aria-current={moves && i === index ? "true" : undefined} data-file={r.file} tabindex={i === first ? 0 : -1} onclick={() => onpick(r)}>
          <span class="pic"><Dish file={r.file} name={r.name} /></span>
          <span class="text"><b>{r.name}</b><small>{[r.time ? `${r.time} min` : "", needText(r, needs, toBuy)].filter(Boolean).join(". ")}</small></span>
          {#if r.star}<svg class="star" viewBox="0 0 24 24" role="img" aria-label="Favourite"><path d="M12 3.2l2.7 5.6 6.1.8-4.5 4.3 1.1 6.1L12 17l-5.4 3 1.1-6.1-4.5-4.3 6.1-.8z" /></svg>{/if}
          {#if i === shown - 12 && list.length > shown}<i class="more" use:near={() => (shown += 40)}></i>{/if}
        </button></li>
      {/each}
    </ul>
  {:else}<p class="empty" role="status">{recipes.length ? "No recipe with these words." : "Your recipe book is empty. Look for one in Discover, or write your own."}</p>{/if}
  <div class="foot"><button aria-expanded={writing} onclick={onnew}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>New recipe</button></div>
</section>

<style>
  .book { display: flex; flex-direction: column; min-height: 0; padding: 14px 0 0; }
  .find { flex: none; display: flex; flex-wrap: wrap; align-items: center; gap: 8px; padding: 0 14px 8px; }
  .find input { flex: 1 1 130px; min-width: 0; }
  ul { flex: 1; min-height: 0; margin: 0; padding: 2px 10px 12px; list-style: none; overflow-y: auto; overscroll-behavior: contain; }
  li { position: relative; }
  li button, .hold { display: grid; grid-template-columns: 50px minmax(0, 1fr) auto; gap: 12px; align-items: center; width: 100%; min-height: 62px; padding: 6px 12px 6px 7px; border-radius: 15px; text-align: left; }
  li button:focus-visible { outline-offset: -2px; }
  .pic { display: block; width: 50px; height: 50px; border-radius: 12px; overflow: hidden; }
  .text { min-width: 0; }
  b { font-size: 16px; font-weight: 700; line-height: 1.25; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  small { display: block; min-height: 1lh; font-size: 13.5px; line-height: 1.3; color: var(--ink-soft); }
  .star { width: 16px; height: 16px; fill: var(--gold); }
  .on { background: var(--accent); color: var(--accent-ink); --focus: var(--accent-ink); }
  .on small { color: inherit; opacity: 0.85; }
  .on .star { fill: currentColor; }
  .hold .text .skel { display: block; height: 11px; margin: 5px 0; border-radius: 999px; }
  .more { position: absolute; top: 0; left: 0; width: 1px; height: 600px; pointer-events: none; }
  .empty { flex: 1; margin: 0; padding: 12px 20px; color: var(--ink-soft); text-wrap: pretty; }
  .foot { flex: none; padding: 8px 10px 10px; border-top: 1px solid var(--card-line); }
  .foot button { display: inline-flex; align-items: center; gap: 8px; min-height: 38px; padding: 6px 12px; border-radius: 13px; font-size: 14.5px; font-weight: 600; color: var(--ink-soft); }
  .foot svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  @media (hover: hover) and (pointer: fine) { li button:not(.on):hover, .foot button:hover { background: var(--hover); } }
  @media (max-width: 720px) {
    ul { overflow: visible; }
    .find :is(input, :global(.sel)), .foot button { min-height: 44px; }
    .find input { font-size: 16px; }
  }
</style>

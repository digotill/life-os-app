<!-- What is at home (meals\now.md), beside the groceries: a press on a thing says that it is used up. -->
<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import { oneClick } from "$lib/run";
  import Select from "$lib/ui/Select.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { CUPBOARD, KITCHEN, type Grocery } from "./meals-logic";
  import Reword from "./Reword.svelte";
  import Tick from "./Tick.svelte";
  import { addFood, clearFood, removeFood, reword, setFood } from "./wellbeing";

  let { food, loaded, run }: { food: Grocery[]; loaded: boolean; /** a write, then all is read again */ run: (f: () => Promise<unknown>) => Promise<boolean> } = $props();
  let words = $state(""); // the line whose words are open
  let change = $state(false), what = $state(""), meal = $state(CUPBOARD);
  const gone = new SvelteSet<string>(); // used up on this visit: it stays in its place, so a wrong press can be taken back
  const idOf = (f: Grocery) => `${f.aisle.toLowerCase()}: ${f.text}`;
  const kitchen = $derived(KITCHEN.map((name) => ({ name, items: food.filter((f) => f.aisle.toLowerCase() === name.toLowerCase()) })));
  const have = $derived(kitchen.flatMap((m) => m.items));
  const inHouse = $derived(have.some((f) => !f.done || gone.has(idOf(f))));
  function eat(f: Grocery) {
    f.done = !f.done;
    gone.add(idOf(f));
    run(() => setFood(f.aisle, f.text, f.done));
  }
  function add(e: SubmitEvent) {
    e.preventDefault();
    const t = what.trim(), to = meal;
    if (!t) return;
    what = ""; // empty at once, so a second Enter cannot add it twice
    run(() => addFood(to, t)).then((ok) => { if (!ok && !what) what = t; });
  }
</script>

<div class="kitchen">
  <div class="head">
    <h2>At home</h2>
    {#if inHouse && !change}<span class="soft tip">press what is gone</span>{/if}
    {#if have.length}<button class="btn sm end" aria-expanded={change} onclick={() => (change = !change)}>{change ? "Done" : "Change"}</button>{/if}
  </div>
  {#if !loaded}<Skeleton id="meals.kitchen" lines={4} h={200} />
  {:else if change}
    {#each kitchen.filter((m) => m.items.length) as m (m.name)}
      <h3>{m.name}</h3>
      {#each m.items as f, k (k)}
        {@const key = `${m.name}: ${f.text}`}
        <div class="line">
          {#if words === key}<Reword text={f.text} onsave={(to) => run(() => reword("kitchen", $state.snapshot(f), to))} onclose={() => (words = "")} />
          {:else}<Tick done={f.done} label={f.text} ontoggle={() => eat(f)} />
            <button class="x" aria-label="Change {f.text}" onclick={() => (words = key)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 13l.6-2.8L10.8 3l2.2 2.2l-7.2 7.2z" /></svg></button>{/if}
          <button class="x" aria-label="Delete {f.text}" onclick={oneClick(() => run(() => removeFood(f.aisle, f.text)))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg></button>
        </div>
      {/each}
    {/each}
    <button class="btn sm wipe" onclick={() => { change = false; run(clearFood); }}>Clear food</button>
  {:else}
    {#each kitchen as m (m.name)}
      {@const items = m.items.filter((f) => !f.done || gone.has(idOf(f)))}
      {#if items.length}
        <div class="shelf" data-shelf={m.name}><h3>{m.name}</h3><div class="chips">{#each items as f, k (k)}<button class="chip" role="checkbox" aria-checked={f.done} aria-label="{f.text}, used up" onclick={() => eat(f)}>{f.text}</button>{/each}</div></div>
      {/if}
    {/each}
    {#if !inHouse}<p class="soft">Nothing is written down. Add what is in the house, or tick what you buy.</p>{/if}
  {/if}
  <form class="add" onsubmit={add}>
    <input class="field" bind:value={what} data-combo="recipe-names" autocomplete="off" placeholder="Add what you have" aria-label="Add to the kitchen" />
    <Select bind:value={meal} label="For which meal" options={KITCHEN} />
    <button class="btn" disabled={!what.trim()}>Add</button>
  </form>
</div>

<style>
  h2 { margin: 0; font-size: 20px; font-weight: 700; letter-spacing: -0.01em; }
  h3 { margin: 14px 0 2px; font-size: 13.5px; font-weight: 700; color: var(--ink-soft); overflow-wrap: anywhere; }
  .soft { margin: 0; font-size: 14.5px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 12px; margin-bottom: 6px; min-height: 36px; }
  .end { margin-left: auto; align-self: center; }
  .shelf { display: grid; grid-template-columns: 92px minmax(0, 1fr); gap: 0 10px; align-items: start; padding: 5px 0; }
  .shelf h3 { margin: 9px 0 0; }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; }
  .chip { display: inline-flex; align-items: center; gap: 6px; max-width: 100%; min-height: 36px; padding: 5px 15px; border: 1px solid var(--card-line); border-radius: 999px; background: var(--glass); font-size: 15px; font-weight: 500; text-align: left; overflow-wrap: anywhere; transition: transform 160ms var(--ease-out), opacity 160ms var(--ease-out); }
  .chip:active { transform: scale(0.96); }
  .chip[aria-checked="true"] { opacity: 0.62; text-decoration: line-through; }
  .line { display: flex; align-items: center; gap: 6px; }
  .line :global(.row) { flex: 1; min-width: 0; }
  .x { position: relative; flex: none; display: grid; place-items: center; min-width: 28px; height: 28px; border-radius: 14px; color: var(--ink-faint); }
  .x svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .wipe { margin-top: 10px; }
  .add { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 14px; }
  .add input { flex: 1 1 150px; min-width: 0; }
  @media (hover: hover) and (pointer: fine) { .chip:hover, .x:hover { background: var(--hover); } }
  @media (max-width: 720px) {
    .x::after { content: ""; position: absolute; inset: -8px; }
    .tip { order: 1; flex: 1 1 100%; }
    .shelf { grid-template-columns: minmax(0, 1fr); }
    .shelf h3 { margin: 6px 0; }
    .chip, .add .btn, .head .btn { min-height: 44px; }
    .add input { flex: 1 1 100%; min-height: 44px; font-size: 16px; }
    .add .btn { margin-left: auto; }
  }
</style>

<!-- In the groceries, behind one press: what has a lot of protein and is not at home yet, and by another press what protein costs in the shops
     today. A price always stands with the day it was seen, also on the list. -->
<script lang="ts">
  import { calm } from "$lib/claude";
  import { openLink } from "$lib/home/home";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import { atHome, sameKey, type Grocery } from "./meals-logic";
  import { SOURCES, askPacks, asked, packs, type Pack } from "./protein-buy.svelte";

  let { list, food, onadd }: { list: Grocery[]; food: Grocery[]; onadd: (item: { aisle: string; text: string }) => Promise<boolean> } = $props();
  let open = $state(packs.busy || packs.done);
  const have = $derived(new Set([...atHome(food), ...list.map((g) => sameKey(g.text))]));
  const offers = $derived(SOURCES.filter((s) => !have.has(sameKey(s.text))).slice(0, 8));
  const line = (p: Pack) => `${p.name.replace(/[(),[\]]/g, " ").replace(/\s+/g, " ").trim()} (${p.shop}, ${p.price} on ${asked.at})`;
  const listed = (p: Pack) => list.some((g) => g.text === line(p));
  const size = (g: number) => (g >= 1000 ? `${+(g / 1000).toFixed(2)} kg` : `${g} g`);
</script>

<button class="plain" aria-expanded={open} onclick={() => (open = !open)}>{open ? "Close protein" : "Protein to buy"}</button>
{#if open}
  <div class="protein">
    {#if offers.length}
      <p class="soft">Not at home yet. The number is the protein in 100 g.</p>
      <div class="chips">{#each offers as s (s.text)}<button class="chip" aria-label="Put on the list: {s.text}" onclick={() => onadd({ aisle: s.aisle, text: s.text })}>{s.text}<small>{s.grams} g</small></button>{/each}</div>
    {/if}
    <form onsubmit={(e) => { e.preventDefault(); askPacks(); }}>
      <input class="field" bind:value={asked.what} aria-label="Compare the price of" placeholder="Protein powder" autocomplete="off" />
      {#if packs.busy}<button type="button" class="btn" onclick={() => packs.stop()}>Stop</button>{:else}<button class="btn" disabled={!asked.what.trim()}>Find the cheapest</button>{/if}
    </form>
    {#if packs.busy}<p class="soft" role="status">{packs.doing}, {packs.secs} s. You can leave the page.</p>
    {:else if packs.problem}<p class="soft" class:bad={!calm(packs.problem)} role="alert">{packs.problem} <KeyLink problem={packs.problem} /></p>
    {:else if packs.done}
      {#if packs.items.length}<p class="soft">Seen on {asked.at}. Look at the shop before you buy.</p>{/if}
      <ul>{#each packs.items as p (p.link + p.name)}
        <li>
          <span class="txt"><b>{p.name}</b><small>{p.shop}: {p.price} for {size(p.grams)}, {p.protein} g protein in 100 g</small>{#if p.but}<small>{p.but}</small>{/if}</span>
          <span class="cost"><b>{p.costs}</b><small>for 100 g of protein</small></span>
          <span class="acts"><button class="btn sm" disabled={listed(p)} onclick={() => onadd({ aisle: "Other", text: line(p) })}>{listed(p) ? "On your list" : "Buy it next time"}</button><button class="link" onclick={() => openLink(p.link)}>See it</button></span>
        </li>
      {/each}</ul>
      {#if packs.note}<p class="soft">{packs.note}</p>{/if}
    {/if}
  </div>
{/if}

<style>
  .plain { display: block; min-height: 36px; margin-bottom: 10px; padding: 4px 0; font-size: 14.5px; color: var(--ink-soft); text-decoration: underline; text-decoration-thickness: 1px; text-underline-offset: 3px; }
  .protein { display: grid; gap: 12px; padding: 6px 0 16px; border-bottom: 1px solid var(--card-line); }
  p { margin: 0; }
  .soft, small { font-size: 14px; line-height: 1.4; color: var(--ink-soft); }
  .bad { color: var(--accent); }
  .chips { display: flex; flex-wrap: wrap; gap: 7px; }
  .chip { display: inline-flex; align-items: baseline; gap: 7px; min-height: 36px; padding: 6px 14px; border: 1px solid var(--card-line); border-radius: 999px; background: var(--glass); font-size: 15px; font-weight: 500; transition: transform 160ms var(--ease-out); }
  .chip:active { transform: scale(0.97); }
  form { display: flex; flex-wrap: wrap; gap: 8px; }
  .field { flex: 1 1 180px; min-width: 0; }
  ul { margin: 0; padding: 0; list-style: none; }
  li { display: grid; grid-template-columns: minmax(0, 1fr) auto; gap: 4px 16px; padding: 10px 0; border-top: 1px solid var(--card-line); overflow-wrap: anywhere; }
  li b { font-size: 16px; }
  .txt small, .cost small { display: block; }
  .cost { text-align: right; font-variant-numeric: tabular-nums; }
  .cost b { font-size: 20px; }
  .acts { grid-column: 1 / -1; display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; }
  .link { padding: 4px; font-size: 14.5px; color: var(--ink-soft); text-decoration: underline; text-underline-offset: 3px; }
  @media (hover: hover) and (pointer: fine) { .chip:hover { background: var(--hover); } }
  @media (max-width: 720px) { .plain, .chip, .btn, .link { min-height: 44px; } .field { font-size: 16px; } }
</style>

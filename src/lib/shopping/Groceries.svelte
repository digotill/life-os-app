<!-- The groceries, on Meals: groceries.md by aisle, ticks, the usual shop (meals\usual.md), and one press that puts what was bought in
     the kitchen (meals\now.md). A thing remembers its aisle (meals\aisles.md), also one that comes by voice or from Search. -->
<script lang="ts">
  import { fade } from "svelte/transition";
  import { isLink } from "$lib/home/home-logic";
  import { inOrder } from "$lib/home/order";
  import Art from "$lib/art/Art.svelte";
  import { remember } from "$lib/remember";
  import { oneClick } from "$lib/run";
  import Lots from "$lib/ui/Lots.svelte";
  import Select from "$lib/ui/Select.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Protein from "$lib/wellbeing/Protein.svelte";
  import Reword from "$lib/wellbeing/Reword.svelte";
  import Tick from "$lib/wellbeing/Tick.svelte";
  import { AISLES, KITCHEN, byAisle, sameKey, stillHome, usualShop, type Grocery } from "$lib/wellbeing/meals-logic";
  import { addGroceries, addTheUsual, addUsual, aisles as readAisles, clearGroceries, food as readFood, groceries as readGroceries, putAway, removeGrocery, removeUsual, reword, setGrocery, toAisle, usual as readUsual } from "$lib/wellbeing/wellbeing";

  let { first = false, onlink, onchange }: { /** its field has the cursor once it opens over the page (mind/Sheet.svelte) */ first?: boolean; /** a link is no grocery: it waits on the wall of Shopping */ onlink: (link: string) => void; onchange: () => void } = $props();

  const kept = remember("groceries", () => ({ list, usual, food, known, item }));
  let list: Grocery[] = $state(kept.list ?? []);
  let usual: Grocery[] = $state.raw(kept.usual ?? []);
  let food: Grocery[] = $state.raw(kept.food ?? []); // what is in the kitchen: the usual shop leaves it off
  let known: Grocery[] = $state.raw(kept.known ?? []); // the aisles it remembers
  let loaded = $state(!!kept.list);
  let problem = $state("");

  async function load() {
    try {
      const [g, u, f, k] = await Promise.all([readGroceries(), readUsual(), readFood(), readAisles()]);
      list = g; usual = u; food = f; known = k; problem = "";
      loaded = true; // after a failed read the page does not say that there is nothing
    } catch (e) { problem = String(e); }
  }
  load();
  /** The page changed the list. */
  export const refresh = () => void load();
  $effect(() => {
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });
  const run = inOrder(() => { onchange(); return load(); }, (m) => (problem = m));

  let item: string = $state(kept.item ?? "");
  let chosen = $state(""); // the aisle the owner picked; without one the list knows it
  const groups = $derived(byAisle(list));
  /** The words, and a number for the second of two equal lines: one key twice would leave the whole list empty. */
  const keysOf = (l: Grocery[]) => { const seen = new Map<string, number>(); return l.map((x) => { const n = seen.get(x.text) ?? 0; seen.set(x.text, n + 1); return n ? `${x.text}\n${n}` : x.text; }); };
  const usualKeys = $derived(keysOf(usual));
  const got = $derived(list.filter((g) => g.done).length);
  const aisles = $derived([...AISLES, ...groups.map((g) => g.aisle).filter((a) => !AISLES.includes(a))]);
  /** The aisle a thing stands in, as the list, its memory or the usual shop has it. */
  const aisleOf = (text: string) => { const k = sameKey(text); return k ? [known, usual, list].map((l) => l.findLast((g) => g.aisle !== "Other" && sameKey(g.text) === k)?.aisle).find(Boolean) : undefined; };
  const aisle = $derived(chosen || (item.trim() && aisleOf(item)) || "Other");
  let changing = $state(""); // the line whose words are open: "list" or "usual", its aisle and its words
  const spot = (of: "list" | "usual", g: Grocery) => `${of} ${g.aisle} ${g.text}`;
  /** Into another aisle, with the words as they stand in the field. */
  async function shelve(g: Grocery, words: string, aisle: string) {
    if (words !== g.text) await reword("groceries", g, words);
    if (aisle !== g.aisle) await toAisle({ ...g, text: words }, aisle);
  }
  function tick(g: Grocery) {
    g.done = !g.done;
    run(() => setGrocery(g.aisle, g.text, g.done));
  }
  function addItem(e: SubmitEvent & { currentTarget: HTMLFormElement }) {
    e.preventDefault();
    const t = item.trim(), to = aisle, was = chosen;
    if (!t) return e.currentTarget.querySelector("input")?.focus();
    item = "";
    chosen = "";
    if (isLink(t)) return onlink(t);
    run(() => addGroceries([{ aisle: to, text: t }])).then((ok) => { if (!ok && !item) { item = t; chosen = was; } });
  }

  // The usual shop: what is at home or on the list stays off it.
  let picking = $state(false);
  let said = $state("");
  let always = $state("");
  let alwaysAisle = $state("Produce");
  const have = $derived(food.filter((f) => KITCHEN.some((m) => m.toLowerCase() === f.aisle.toLowerCase())));
  const pickable = $derived.by(() => { const has = new Set(usual.map((u) => sameKey(u.text))); return [...list, ...have.map((f) => ({ ...f, aisle: "Other" }))].filter((g) => { const k = sameKey(g.text); return !has.has(k) && has.add(k); }).slice(0, 24); });
  async function theUsual() {
    said = "";
    if (!usual.length) { picking = true; return; }
    const { add, home } = usualShop(usual, food, list), still = stillHome(home.map((h) => h.text));
    if (!add.length) { said = still || "It is all on the list already."; return; }
    if (await run(() => addTheUsual($state.snapshot(add)))) said = still;
  }
  function addAlways(e: SubmitEvent) {
    e.preventDefault();
    const t = always.trim(), to = alwaysAisle;
    if (!t) return;
    always = "";
    run(() => addUsual([{ aisle: to, text: t }])).then((ok) => { if (!ok && !always) always = t; });
  }
</script>

{#snippet cross()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg>{/snippet}
{#snippet pen()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 13l.6-2.8L10.8 3l2.2 2.2l-7.2 7.2z" /></svg>{/snippet}
{#snippet plus()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>{/snippet}

<form class="put" onsubmit={addItem}>
  <input class="field" data-first={first ? "" : undefined} bind:value={item} placeholder="Milk" aria-label="Add a grocery item" autocomplete="off" />
  <Select value={aisle} label="Aisle" options={aisles} onchange={(v) => (chosen = v)} />
  <button class="btn pri">Add</button>
</form>
{#if problem}<p class="problem" role="alert">{problem}</p>{/if}

<div class="bar">
  <button class="btn" disabled={!loaded} onclick={theUsual}>The usual</button>
  <button class="plain" aria-expanded={picking} onclick={() => (picking = !picking)}>{picking ? "Close the usual shop" : "Change the usual shop"}</button>
</div>
{#if said}<p class="soft said" role="status">{said}</p>{/if}
{#if picking}
  <div class="usual">
    <p class="soft">{usual.length ? "One press on “The usual” puts these on the list. What is still at home stays off it." : "What do you always buy? Pick it here once."}</p>
    {#if usual.length}<div class="chips">{#each usual as u, i (usualKeys[i])}<span class="chip own">{#if changing === spot("usual", u)}<Reword text={u.text} onsave={(to) => run(() => reword("usual", $state.snapshot(u), to))} onclose={() => (changing = "")} />{:else}<button class="wd" aria-label="Change {u.text}" onclick={() => (changing = spot("usual", u))}>{u.text}</button>{/if}<button aria-label="Take out of the usual shop: {u.text}" onclick={() => run(() => removeUsual($state.snapshot(u)))}>{@render cross()}</button></span>{/each}</div>{/if}
    {#if pickable.length}<h3>Add from here</h3><div class="chips">{#each pickable as g (g.text)}<button class="chip new" onclick={() => run(() => addUsual([$state.snapshot(g)]))}>{@render plus()}{g.text}</button>{/each}</div>{/if}
    <form class="add" onsubmit={addAlways}>
      <input class="field" bind:value={always} placeholder="Something else" aria-label="Add to the usual shop" />
      <Select bind:value={alwaysAisle} label="Aisle of the usual thing" options={aisles} />
      <button class="btn" disabled={!always.trim()}>Add</button>
    </form>
  </div>
{/if}

{#if loaded}<Protein {list} {food} onadd={(it) => run(() => addGroceries([it]))} />{/if}

{#if !loaded}<Skeleton id="groceries" lines={5} h={240} />
{:else if !list.length}<div class="none"><Art name="empty/meals" width={190} /><p>Nothing to buy.</p></div>
{:else}
  <div class="aisles shop">
    {#each groups as g (g.aisle)}
      {@const keys = keysOf(g.items)}
      <section>
        <h3>{g.aisle}</h3>
        <Lots list={g.items} key={(_, i) => keys[i]} tall={47}>
          {#snippet row(it)}
            <div class="line">
              {#if changing === spot("list", it)}<Reword text={it.text} onsave={(to) => run(() => reword("groceries", $state.snapshot(it), to))} onclose={() => (changing = "")}>
                {#snippet beside(words, shut)}{#if !it.done}<Select class="sm" value={g.aisle} label="Aisle of {it.text}" options={aisles} onchange={(v) => { shut(); run(() => shelve($state.snapshot(it), words(), v)); }} />{/if}{/snippet}
              </Reword>
              {:else}<Tick done={it.done} label={it.text} ontoggle={() => tick(it)} />
                <button class="x" aria-label="Change {it.text}" onclick={() => (changing = spot("list", it))}>{@render pen()}</button>{/if}
              {#if g.aisle === "Other" && !it.done && changing !== spot("list", it)}<Select class="sm" value="Other" label="Aisle of {it.text}" options={aisles} onchange={(v) => run(() => toAisle($state.snapshot(it), v))} />{/if}
              <button class="x" aria-label="Take off the list: {it.text}" onclick={oneClick(() => run(() => removeGrocery($state.snapshot(it))))}>{@render cross()}</button>
            </div>
          {/snippet}
        </Lots>
      </section>
    {/each}
  </div>
  {#if got}
    <div class="away" in:fade={{ duration: 160 }}>
      <button class="btn" onclick={() => run(() => putAway(got))}>Put {got === 1 ? "it" : `all ${got}`} in the kitchen</button>
      <button class="btn" onclick={oneClick(() => run(clearGroceries))}>Clear ticked</button>
    </div>
  {/if}
{/if}

<style>
  h3 { margin: 0 0 2px; font-size: 14.5px; font-weight: 700; color: var(--ink-soft); overflow-wrap: anywhere; }
  .soft { margin: 0; font-size: 14.5px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .problem { margin: 10px 0 0; font-size: 14px; color: var(--accent); }
  .put { display: flex; flex-wrap: wrap; gap: 8px; }
  .put .field { flex: 1 1 100%; min-height: 48px; padding: 8px 18px; border-radius: 16px; font-size: 16.5px; }
  .put .btn { min-height: 48px; padding-inline: 24px; border-radius: 16px; font-size: 15.5px; }
  .put :global(.sel) { flex: 1; min-height: 48px; min-width: 0; border-radius: 16px; }
  .bar { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 14px; margin: 14px 0 20px; }
  .away { display: flex; flex-wrap: wrap; gap: 8px; }
  .said { margin: -10px 0 16px; }
  .plain { min-height: 36px; padding: 0; font-size: 14px; color: var(--ink-soft); text-decoration: underline; text-decoration-thickness: 1px; text-underline-offset: 3px; }
  /* The aisles stand in columns, as many as there is room for. */
  .aisles { columns: 300px; column-gap: 44px; }
  .aisles section { break-inside: avoid; padding-bottom: 22px; }
  .line { display: flex; align-items: center; gap: 6px; border-bottom: 1px solid color-mix(in oklab, var(--card-line) 60%, transparent); }
  .line :global(.row) { flex: 1; min-width: 0; }
  .x { position: relative; flex: none; width: 28px; height: 28px; border-radius: 50%; display: grid; place-items: center; color: var(--ink-faint); opacity: 0; transition: opacity 150ms var(--ease-out), background-color 150ms var(--ease-out); }
  .x svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .line:hover .x, .x:focus-visible { opacity: 1; }
  @media (hover: none), (max-width: 720px) { .x { opacity: 1; } .x::after, .chip.own button::after { content: ""; position: absolute; inset: -8px; } }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; }
  .chip { display: inline-flex; align-items: center; gap: 6px; max-width: 100%; min-height: 36px; padding: 5px 15px; border: 1px solid var(--card-line); border-radius: 999px; background: var(--glass); font-size: 15px; font-weight: 500; text-align: left; overflow-wrap: anywhere; transition: transform 160ms var(--ease-out), background-color 150ms var(--ease-out); }
  .chip:active { transform: scale(0.96); }
  .chip.own { padding-right: 4px; }
  .chip.own:active { transform: none; }
  .chip.own button { position: relative; flex: none; display: grid; place-items: center; width: 28px; height: 28px; border-radius: 50%; color: var(--ink-faint); }
  .chip.own .wd { width: auto; height: auto; min-height: 28px; border-radius: 8px; color: inherit; text-align: left; overflow-wrap: anywhere; }
  .chip.new { border-style: dashed; background: none; }
  .chip svg { flex: none; width: 13px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .usual { display: grid; gap: 10px; margin: 0 0 22px; padding: 16px 18px; }
  .add { display: flex; flex-wrap: wrap; gap: 8px; }
  .add input { flex: 1 1 150px; }
  .none { display: grid; justify-items: center; gap: 10px; padding: 14px 0 30px; }
  .none p { margin: 0; font-size: 17px; font-weight: 600; }
  @media (hover: hover) and (pointer: fine) { .chip:not(.own):hover, .x:hover, .chip.own button:hover { background: var(--hover); } }
  @media (max-width: 720px) {
    .aisles { columns: auto; }
    .chip, .plain { min-height: 44px; }
    .add input { flex: 1 1 100%; }
    .add .btn { margin-left: auto; }
    .away .btn { flex: 1 1 auto; }
  }
</style>

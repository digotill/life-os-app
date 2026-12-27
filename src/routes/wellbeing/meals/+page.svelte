<!-- Meals: what can I cook now, from what is in the house (meals\now.md) and the recipes (meals\recipes\). What is missing for a
     recipe goes on the list of Shopping > Groceries (groceries.md), and one line here opens it. -->
<script lang="ts">
  import { SvelteSet } from "svelte/reactivity";
  import { tick as settled } from "svelte";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import { dayNow } from "$lib/home/day.svelte";
  import { inOrder } from "$lib/home/order";
  import { phone } from "$lib/phone";
  import { remember } from "$lib/remember";
  import { takeFocus } from "$lib/run";
  import { opensAt, opensOnNew } from "$lib/shell/new.svelte";
  import { Sure } from "$lib/sure.svelte";
  import { onBack } from "$lib/ui/back";
  import Combo from "$lib/ui/Combo.svelte";
  import Select from "$lib/ui/Select.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Cook from "$lib/wellbeing/Cook.svelte";
  import CookTimer from "$lib/wellbeing/CookTimer.svelte";
  import { cooking } from "$lib/wellbeing/cooking.svelte";
  import Fold from "$lib/wellbeing/Fold.svelte";
  import Dish from "$lib/wellbeing/Dish.svelte";
  import { keptAs } from "$lib/media/cover-logic";
  import { coverMove } from "$lib/media/covers.svelte";
  import RecipeSheet from "$lib/wellbeing/RecipeSheet.svelte";
  import Tick from "$lib/wellbeing/Tick.svelte";
  import { CUPBOARD, KITCHEN, canCook, minutesOf, needText, type Grocery } from "$lib/wellbeing/meals-logic";
  import { food as readFood, addFood, setFood, removeFood, clearFood, recipes as readRecipes, createRecipe, saveRecipe, removeRecipe, groceries as readGroceries, addGroceries, cooked, type Recipe } from "$lib/wellbeing/wellbeing";
  import { closes } from "$lib/shell/first.svelte";

  const kept = remember("meals", () => ({ food, recipes, list, form: editing ? aside : form }));
  let food: Grocery[] = $state(kept.food ?? []); // the aisle of each is its meal, or Cupboard
  let unread: string[] = $state.raw([]); // files that would not open: the others still show
  let recipes: Recipe[] = $state.raw(kept.recipes ?? []); // only read, so without a proxy round each line
  let list: Grocery[] = $state.raw(kept.list ?? []); // what is to buy already
  let problem = $state("");
  let loaded = $state(!!kept.recipes);
  const sure = new Sure(); // asks twice before it goes

  const today = dayNow();
  const count = $derived(Math.floor(Date.parse(today.now) / 864e5)); // another recipe each day, as on Today

  async function load() {
    try {
      const [f, r, g] = await Promise.all([readFood(), readRecipes(), readGroceries()]);
      food = f; recipes = r.filter((x) => x.mtime); unread = r.filter((x) => !x.mtime).map((x) => x.file); list = g; problem = "";
      if (open) open = recipes.find((x) => x.file === open!.file) ?? null; // an open recipe shows its saved text
      loaded = true; // after a failed read the page does not say that there is nothing
    } catch (e) { problem = String(e); }
  }
  load();
  $effect(() => {
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });
  const run = inOrder(load, (m) => (problem = m));

  /** Cooked today: the Journal tells it when it looks back at the day. */
  const made = (r: Recipe) => run(() => cooked(r.name));

  // ---- What can I cook ----
  const BEST = $derived(phone.current ? 2 : 3);
  const cookable = $derived(canCook(recipes, food, count));
  const best = $derived(cookable.slice(0, BEST));
  const lower = (r: Recipe, needs: { text: string; aisle: string }[]) => [r.time ? `${r.time} min` : "", needText(r, needs)].filter(Boolean).join(". ");
  let shown = $state(60); // recipes in the fold; Load more adds 60
  let allOpen = $state(false);
  let open = $state<Recipe | null>(null);
  let cook = $state<Recipe | null>(null);
  const startCook = (file: string) => { const r = recipes.find((x) => x.file === file); if (r?.method.length) { open = null; cook = r; } else if (r) open = r; };
  opensAt("cook", async (file) => { if (!recipes.length) await load(); startCook(file); });
  const waiting = $derived(cooking.timers[0]); // Cook view was closed with a timer on

  // ---- The kitchen ----
  let change = $state(false);
  let what = $state("");
  let meal = $state(CUPBOARD);
  const gone = new SvelteSet<string>(); // used up on this visit: it stays in its place, so a wrong press can be taken back
  const idOf = (f: Grocery) => `${f.aisle.toLowerCase()}: ${f.text}`;
  const kitchen = $derived(KITCHEN.map((name) => ({ name, items: food.filter((f) => f.aisle.toLowerCase() === name.toLowerCase()) })));
  const have = $derived(kitchen.flatMap((m) => m.items));
  const toGet = $derived(list.filter((g) => !g.done).length);
  const inHouse = $derived(have.some((f) => !f.done || gone.has(idOf(f))));
  function eat(f: Grocery) {
    f.done = !f.done;
    gone.add(idOf(f));
    run(() => setFood(f.aisle, f.text, f.done));
  }
  function addThing(e: SubmitEvent) {
    e.preventDefault();
    const t = what.trim(), to = meal;
    if (!t) return;
    what = ""; // empty at once, so a second Enter cannot add it twice
    run(() => addFood(to, t)).then((ok) => { if (!ok && !what) what = t; });
  }

  // ---- Write a recipe ----
  const EMPTY = { name: "", tags: "", time: "", ingredients: "", method: "" };
  let making = $state(false);
  let form: typeof EMPTY = $state(kept.form ?? { ...EMPTY });
  let odd = $state(false); // Save was pressed with minutes that are no time
  let editing = $state(""); // the file of the recipe the form edits; empty makes a new one
  let aside: typeof EMPTY = { ...EMPTY }; // the new recipe, half written, while another one is edited
  let since = 0; // the time of that file when its text came into the form
  async function makeRecipe(e: SubmitEvent) {
    e.preventDefault();
    if (!form.name.trim()) return;
    const time = minutesOf(form.time);
    if (Number.isNaN(time)) { odd = true; document.querySelector<HTMLInputElement>("form.recipe-form .time input")?.focus(); return; }
    const f = form, file = editing, at = since;
    form = { ...EMPTY }; // empty at once, so a second Enter cannot make it twice
    let saved = "";
    if (await run(async () => { saved = await (file ? saveRecipe(file, { ...f, time }, at) : createRecipe({ ...f, time })); })) {
      if (editing) form = aside;
      making = false; editing = "";
      if (file && saved !== file) coverMove(keptAs("recipe", file), keptAs("recipe", saved)); // its picture keeps with it
      open = recipes.find((x) => x.file === saved) ?? null;
    } else if (editing === file) form = f;
    else if (!file) aside = f; // another one was opened meanwhile
  }
  function editRecipe(r: Recipe) {
    if (!editing) aside = form;
    editing = r.file;
    since = r.mtime;
    form = {
      name: r.name, tags: r.tags.join(", "), time: r.time ? String(r.time) : "",
      ingredients: r.ingredients.map((i) => (i.aisle && i.aisle !== "Other" ? `${i.text} [${i.aisle}]` : i.text)).join("\n"),
      method: r.method.join("\n"),
    };
    open = null;
    making = true;
    toForm();
  }
  const toForm = () => settled().then(() => { const n = document.querySelector<HTMLInputElement>("form.recipe-form input"); n?.scrollIntoView({ block: "center", behavior: "smooth" }); n?.focus({ preventScroll: true }); });
  function newRecipe() {
    if (editing) closeForm();
    making = true;
    toForm();
  }
  opensOnNew(newRecipe);
  // A new recipe keeps what was typed for the next time the form opens; an edited one is dropped, and the new one is back.
  const closeForm = () => { making = false; if (editing) form = aside; editing = ""; };
  closes(() => making, closeForm);
  // The whole recipe goes to the bin, so Undo brings back every line of its file.
  async function dropRecipe(r: Recipe) {
    if (await run(() => removeRecipe(r))) { open = null; if (editing === r.file) closeForm(); }
  }
  // Android's Back closes the form before it leaves the page.
  $effect(() => (phone.current && making ? onBack(closeForm) : undefined));
</script>

<svelte:window onkeydown={(e) => { if (e.key === "Escape" && !e.defaultPrevented) closeForm(); }} />

{#snippet cross()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg>{/snippet}
{#snippet plus()}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>{/snippet}

<header class="page-head">
  <div>
    <h1 class="page-title rise" style="--d: 40ms">What can I cook now?</h1>
  </div>
  <button class="btn rise" style="--d: 70ms" onclick={() => { const was = making && !editing; closeForm(); if (!was) newRecipe(); }} aria-expanded={making && !editing}>{@render plus()}New recipe</button>
  {#if !loaded || recipes.length}<HeadArt name="empty/meals" />{/if}
</header>

{#if making}
  <form class="card recipe-form" data-tell="Write a recipe once and find it here again." onsubmit={makeRecipe}>
    <h2>{editing ? "Edit recipe" : "New recipe"}</h2>
    <div class="row3">
      <input class="field" bind:value={form.name} placeholder="Lemon chicken traybake" aria-label="Recipe name" use:takeFocus />
      <input class="field" bind:value={form.tags} placeholder="Tags: quick, family" aria-label="Tags, separated by commas" />
      <div class="time"><input class="field" bind:value={form.time} placeholder="Minutes" aria-label="Time in minutes" aria-invalid={odd && Number.isNaN(minutesOf(form.time))} />{#if odd && Number.isNaN(minutesOf(form.time))}<p class="odd" role="alert">Write minutes, such as 35.</p>{/if}</div>
    </div>
    <textarea class="field" bind:value={form.ingredients} rows="5" placeholder={"One per line, with an optional aisle:\nLemons [Produce]\nChicken thighs [Meat + fish]"} aria-label="Ingredients"></textarea>
    <textarea class="field" bind:value={form.method} rows="4" placeholder="Method, one step per line. A time such as 8 minutes becomes a timer." aria-label="Method"></textarea>
    <div class="fa"><button class="btn pri" disabled={!form.name.trim()}>Save recipe</button><button type="button" class="btn" onclick={closeForm}>{editing ? "Cancel" : "Close"}</button></div>
  </form>
{/if}

{#if problem && !open}<p class="problem" role="alert">{problem}</p>{/if}

{#if unread.length}<p class="problem" role="status">Could not read {unread.slice(0, 3).join(", ")}{unread.length > 3 ? ` and ${unread.length - 3} more` : ""}. The other recipes are all here.</p>{/if}

{#if waiting && !cook}
  <div class="going">
    {#each cooking.timers as t (t.id)}<CookTimer {t} dish />{/each}
    {#if recipes.some((r) => r.file === waiting.file)}<button class="btn" onclick={() => startCook(waiting.file)}>Go back to {waiting.dish}</button>{/if}
  </div>
{/if}

{#snippet cookNow()}
  <section class="now pane bare rise" style="--d: 80ms">
    {#if best.length}
      <div class="best">
        {#each best as { recipe: r, needs }, i (r.file)}
          <button class="rec art-host" data-file={r.file} data-tell="A recipe for now; press it to open." onclick={() => (open = r)}>
            <span class="cov" data-pic><Dish file={r.file} name={r.name} /></span><b>{r.name}</b><span class="under">{lower(r, needs)}</span>
          </button>
        {/each}
      </div>
    {:else if loaded}
      <div class="card none" data-tell="Your recipes will stand here.">
        <Art name="empty/meals" width={170} />
        <div><p>Write a recipe once. Then this page tells you when you can cook it.</p><button class="btn pri" onclick={newRecipe}>Write a recipe</button></div>
      </div>
    {:else}<Skeleton id="meals.best" h={270} />{/if}
  </section>
{/snippet}

{#snippet inKitchen()}
  <section class="kitchen pane bare rise" style="--d: 110ms">
    <div class="head">
      <h2>In the kitchen</h2>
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
            <Tick done={f.done} label={f.text} ontoggle={() => eat(f)} />
            <button class="x on" class:ask={sure.key === key} aria-label={sure.key === key ? `Confirm: delete ${f.text}` : `Delete ${f.text}`} onclick={() => sure.hit(key, () => run(() => removeFood(f.aisle, f.text)))} onblur={() => sure.key === key && (sure.key = "")}>{#if sure.key === key}Delete?{:else}{@render cross()}{/if}</button>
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
    <form class="add" onsubmit={addThing}>
      <input class="field" bind:value={what} data-combo="recipe-names" autocomplete="off" placeholder="Add what you have" aria-label="Add to the kitchen" />
      <Select bind:value={meal} label="For which meal" options={KITCHEN} />
      <button class="btn" disabled={!what.trim()}>Add</button>
    </form>
  </section>
{/snippet}

{@render cookNow()}
<a class="buy pane bare rise" style="--d: 100ms" href="/shopping?album=Groceries" data-tell="Opens your groceries in Shopping.">
  <span class="ic"><TabIcon of="/shopping" /></span>
  <b>{!loaded ? "To buy" : toGet ? `${toGet} ${toGet === 1 ? "thing" : "things"} to buy` : "Nothing to buy"}</b>
  <span class="few">{list.filter((g) => !g.done).slice(0, 6).map((g) => g.text).join(", ")}</span>
  <svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5 10.5 8 6 12.5" /></svg>
</a>
{@render inKitchen()}
<Combo id="recipe-names" options={recipes.map((r) => r.name)} />

{#if recipes.length > BEST}
  <Fold name="All recipes" hint="{recipes.length} recipes" bind:open={allOpen}>
    {#if allOpen}
      <div class="cards">
        {#each recipes.slice(0, shown) as r (r.file)}
          <button class="rcard art-host" data-file={r.file} data-tell="A recipe with its time; press it to open." onclick={() => (open = r)}>
            <span class="cov" data-pic><Dish file={r.file} name={r.name} /></span><span class="t"><b>{r.name}</b><span class="under">{[r.time ? `${r.time}\u00a0min` : "", r.tags.join(", ")].filter(Boolean).join(", ")}</span></span>
          </button>
        {/each}
      </div>
      {#if recipes.length > shown}<button class="btn more" onclick={() => (shown += 60)}>Load more</button>{/if}
    {/if}
  </Fold>
{/if}

{#if open}
  {#key open.file}<RecipeSheet recipe={open} {food} {list} {problem} onbuy={(items) => run(() => addGroceries(items))} oncook={() => startCook(open!.file)} onmade={() => made(open!)} onedit={() => editRecipe(open!)} onremove={() => dropRecipe(open!)} onclose={() => (open = null)} />{/key}
{/if}
{#if cook}{@const dish = cook}<Cook recipe={dish} onclose={() => (cook = null)} ondone={() => made(dish)} />{/if}

<style>
  h2 { margin: 0; font-size: 22px; font-weight: 700; letter-spacing: -0.01em; }
  h3 { margin: 14px 0 2px; font-size: 13.5px; font-weight: 700; color: var(--ink-soft); overflow-wrap: anywhere; }
  .soft { margin: 0; font-size: 14.5px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .under { font-size: 14.5px; color: var(--ink-soft); }
  .problem { margin: 0 0 12px; font-size: 14px; color: var(--accent); }
  .head { display: flex; flex-wrap: wrap; align-items: baseline; gap: 4px 12px; margin-bottom: 6px; min-height: 36px; }
  .end { margin-left: auto; align-self: center; }

  .recipe-form { display: grid; gap: 10px; margin-bottom: 18px; padding: 18px 20px; }
  .row3 { display: grid; grid-template-columns: 2fr 2fr 1fr; align-items: start; gap: 10px; }
  .time { min-width: 0; }
  .time input { width: 100%; }
  .odd { margin: 4px 0 0 2px; font-size: 14px; color: var(--accent); }
  .fa { display: flex; gap: 8px; }

  .going { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin-bottom: 18px; }

  .best { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 20px; }
  .rec { display: grid; align-content: start; gap: 2px; min-width: 0; padding: 0; text-align: left; transition: transform 160ms var(--ease-out); }
  .rec:active, .rcard:active { transform: scale(0.98); }
  .cov { display: block; overflow: hidden; }
  .rec .cov { aspect-ratio: 3 / 2; border-radius: 18px; margin-bottom: 8px; box-shadow: var(--shadow); }
  .rec b { font-size: 18px; font-weight: 700; overflow-wrap: anywhere; }
  .none { display: flex; align-items: center; gap: 28px; padding: 22px 28px; }
  .none > :global(.art) { flex: none; margin: 0; }
  .none p { margin: 0 0 12px; font-size: 17px; font-weight: 600; }

  .buy { display: flex; align-items: center; gap: 14px; min-height: 60px; margin: 30px 0 26px; padding: 8px 4px; border: solid var(--card-line); border-width: 1px 0; color: inherit; text-decoration: none; transition: transform 160ms var(--ease-out); }
  .buy:active { transform: scale(0.995); }
  .buy b { flex: none; font-size: 18px; font-weight: 700; }
  .ic { flex: none; display: grid; --ic: 24px; --ic-m: 0; }
  .few { flex: 1; min-width: 0; font-size: 14.5px; color: var(--ink-soft); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .chev { flex: none; width: 16px; height: 16px; fill: none; stroke: var(--ink-faint); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .kitchen { margin-bottom: 14px; }
  .shelf { display: grid; grid-template-columns: 92px minmax(0, 1fr); gap: 0 10px; align-items: start; padding: 5px 0; }
  .shelf h3 { margin: 9px 0 0; }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; }
  .chip { display: inline-flex; align-items: center; gap: 6px; max-width: 100%; min-height: 36px; padding: 5px 15px; border: 1px solid var(--card-line); border-radius: 999px; background: var(--glass); font-size: 15px; font-weight: 500; text-align: left; overflow-wrap: anywhere; transition: transform 160ms var(--ease-out), opacity 160ms var(--ease-out), background-color 150ms var(--ease-out); }
  .chip:active { transform: scale(0.96); }
  .chip[aria-checked="true"] { opacity: 0.62; text-decoration: line-through; }

  .line { display: flex; align-items: center; gap: 6px; }
  .line :global(.row) { flex: 1; min-width: 0; }
  .x { position: relative; flex: none; width: 28px; height: 28px; border-radius: 50%; display: grid; place-items: center; color: var(--ink-faint); opacity: 0; transition: opacity 150ms var(--ease-out), background-color 150ms var(--ease-out); }
  .x svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .x.on, .line:hover .x, .x:focus-visible { opacity: 1; }
  .x.ask { width: auto; padding: 0 8px; border-radius: 14px; font-size: 12.5px; font-weight: 600; color: var(--accent); }
  @media (hover: none), (max-width: 720px) { .x { opacity: 1; } .x::after { content: ""; position: absolute; inset: -8px; } }
  .wipe { margin-top: 10px; }
  .add { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 14px; }
  .add { max-width: 760px; }
  .add input { flex: 1 1 150px; }

  .cards { display: grid; grid-template-columns: repeat(auto-fill, minmax(270px, 1fr)); gap: 8px 20px; }
  .rcard { display: flex; align-items: center; gap: 14px; min-width: 0; padding: 6px 0; text-align: left; transition: transform 160ms var(--ease-out); }
  .rcard .cov { flex: none; width: 84px; aspect-ratio: 4 / 3; border-radius: 12px; }
  .rcard .t { display: grid; min-width: 0; overflow-wrap: anywhere; }
  .more { margin-top: 12px; }
  @media (hover: hover) and (pointer: fine) {
    .rec:hover b, .rcard:hover b { color: var(--accent); }
    .chip:hover, .x:hover { background: var(--hover); }
    .buy:hover b { color: var(--accent); }
  }

  @media (max-width: 720px) {
    .row3 { grid-template-columns: minmax(0, 1fr); }
    .recipe-form { padding: 14px; }
    input, textarea { min-height: 44px; font-size: 16px; }
    h2 { font-size: 20px; }
    .head { align-items: center; }
    .tip { order: 1; flex: 1 1 100%; }
    .best { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }
    .rec .cov { aspect-ratio: 4 / 3; border-radius: 16px; }
    .rec b { font-size: 16px; }
    .none { gap: 14px; padding: 14px 16px; }
    .none > :global(.art) { width: 104px !important; }
    .none p { font-size: 15px; }
    .buy { margin: 22px 0 20px; }
    .shelf { grid-template-columns: minmax(0, 1fr); }
    .shelf h3 { margin: 6px 0; }
    .chip { min-height: 44px; }
    .add input { flex: 1 1 100%; }
    .add .btn { min-height: 44px; margin-left: auto; }
  }
</style>

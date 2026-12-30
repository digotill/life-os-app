<!-- Meals: the recipe book (meals\recipes\), laid out as Games: the own recipes at the left, the chosen one at the right with its steps and timers.
     Discover finds more. Groceries (groceries.md) stand beside what is at home (meals\now.md). -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { fade } from "svelte/transition";
  import { tick as settled } from "svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { dayNow } from "$lib/home/day.svelte";
  import { inOrder } from "$lib/home/order";
  import { keptAs } from "$lib/media/cover-logic";
  import { coverMove, coverSave, pickCover } from "$lib/media/covers.svelte";
  import { swap } from "$lib/motion";
  import { onPhone, phone } from "$lib/phone";
  import { remember } from "$lib/remember";
  import { oneClick, takeFocus } from "$lib/run";
  import Segmented from "$lib/settings/Segmented.svelte";
  import { closes } from "$lib/shell/first.svelte";
  import { opensAt, opensOnNew } from "$lib/shell/new.svelte";
  import { stay } from "$lib/shell/typed";
  import Groceries from "$lib/shopping/Groceries.svelte";
  import { shop } from "$lib/shopping/shop.svelte";
  import { onBack } from "$lib/ui/back";
  import Combo from "$lib/ui/Combo.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import { offerBack } from "$lib/undo.svelte";
  import CookTimer from "$lib/wellbeing/CookTimer.svelte";
  import { cooking, goTo, goesOn, going } from "$lib/wellbeing/cooking.svelte";
  import Dish from "$lib/wellbeing/Dish.svelte";
  import FindRecipes from "$lib/wellbeing/FindRecipes.svelte";
  import { addWhole, type Whole } from "$lib/wellbeing/find.svelte";
  import Kitchen from "$lib/wellbeing/Kitchen.svelte";
  import { ORDERS, minutesOf, type By, type Grocery } from "$lib/wellbeing/meals-logic";
  import RecipeList from "$lib/wellbeing/RecipeList.svelte";
  import RecipePage from "$lib/wellbeing/RecipePage.svelte";
  import { food as readFood, recipes as readRecipes, createRecipe, saveRecipe, removeRecipe, starRecipe, groceries as readGroceries, addGroceries, putOnList, cooked, type Recipe } from "$lib/wellbeing/wellbeing";

  type Tab = "mine" | "discover" | "groceries";
  const ORDER = "meals.order", COUNT = "meals.n";
  const kept = remember("meals", () => ({ food, recipes, list, tab, at, q, form: editing ? aside : form }));
  let food: Grocery[] = $state(kept.food ?? []); // the aisle of each is its meal, or Cupboard
  let unread: string[] = $state.raw([]); // files that would not open: the others still show
  let recipes: Recipe[] = $state.raw(kept.recipes ?? []); // only read, so without a proxy round each line
  let list: Grocery[] = $state.raw(kept.list ?? []); // what is to buy already
  let tab: Tab = $state(kept.tab ?? "mine");
  let at: string = $state(kept.at ?? ""), q: string = $state(kept.q ?? "");
  let by = $state<By>(ORDERS.find((o) => o.value === localStorage.getItem(ORDER))?.value ?? "name");
  $effect(() => localStorage.setItem(ORDER, by));
  const wait = Number(localStorage.getItem(COUNT)) || 0;
  let basket = $state<{ refresh: () => void }>();
  let problem = $state("");
  let loaded = $state(!!kept.recipes);

  const today = dayNow(() => load());
  const count = $derived(Math.floor(Date.parse(today.now) / 864e5)); // Discover opens on another kind each day

  async function load() {
    try {
      const [f, r, g] = await Promise.all([readFood(), readRecipes(), readGroceries()]);
      food = f; recipes = r.filter((x) => x.mtime); unread = r.filter((x) => !x.mtime).map((x) => x.file); list = g; problem = "";
      localStorage.setItem(COUNT, String(recipes.length));
      loaded = true; // after a failed read the page does not say that there is nothing
    } catch (e) { problem = String(e); }
  }
  load();
  $effect(() => {
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });
  const run = inOrder(() => { basket?.refresh(); return load(); }, (m) => (problem = m));

  // ---- What shows ----
  // Less than 860 px: the list, and a press opens the recipe in its place. The first frame has to guess, as nothing is measured yet.
  let width = $state(innerWidth - (innerWidth > 720 && document.querySelector(".shell.side") ? 272 : 48));
  const narrow = $derived(phone.current || width < 860);
  let opened = $state(false), left = $state<{ reveal: (focus?: boolean) => void }>(), right = $state<HTMLElement>(), page = $state<HTMLElement>(), spot = 0;
  const main = () => page?.closest("main");
  // Without a choice: what is being cooked, else the first favourite.
  const chosen = $derived(recipes.find((r) => r.file === at) ?? recipes.find((r) => going(r.file)) ?? recipes.find((r) => r.star) ?? recipes[0]);
  const to = (t: Tab) => { if (t !== tab) swap(async () => { tab = t; opened = false; await settled(); main()?.scrollTo(0, 0); if (t === "mine") left?.reveal(); }); };
  function choose(r: Recipe) {
    const set = () => { at = r.file; tab = "mine"; if (making && !editing) making = false; };
    if (unsaved()) return;
    if (editing) closeForm();
    if (tab === "mine" && !narrow) { set(); right?.scrollTo(0, 0); return; }
    if (!opened) spot = main()?.scrollTop ?? 0;
    swap(async () => { set(); opened = true; await settled(); main()?.scrollTo(0, 0); right?.scrollTo(0, 0); left?.reveal(); });
  }
  const shut = () => { if (opened) swap(async () => { opened = false; await settled(); main()?.scrollTo(0, spot); left?.reveal(true); }); };
  const over = $derived(tab === "mine" && narrow && opened);
  $effect(() => (over && !making ? onBack(shut) : undefined));
  opensAt("cook", async (file) => { if (!recipes.length) await load(); const r = recipes.find((x) => x.file === file); if (r) { if (r.method.length && !going(file)) goTo(file, r.ingredients.length ? 0 : 1, []); choose(r); } });
  opensAt("side", (v) => { if (v === "groceries" || v === "discover") tab = v; });
  /** The timers of a recipe that is not the one on show. */
  const away = $derived(cooking.timers.filter((t) => tab !== "mine" || t.file !== chosen?.file || (narrow && !opened)));

  const buy = (items: { text: string; aisle: string }[], one = false) => run(() => (one ? putOnList(items[0], list) : addGroceries(items)));
  /** Cooked today: the Journal tells it when it looks back at the day. It ends the cooking too, and Undo goes back to the step. */
  function made(r: Recipe) {
    const was = going(r.file), back = () => { if (was) goTo(r.file, was.at, was.got); };
    goTo(r.file, undefined);
    return run(() => cooked(r.name, back)).then((ok) => { if (!ok && !going(r.file)) back(); });
  }
  const star = (r: Recipe) => { recipes = recipes.map((x) => (x.file === r.file ? { ...x, star: !r.star } : x)); run(() => starRecipe(r.file, !r.star)); };
  /** One from Discover goes into the book, its picture a moment later. */
  async function add(w: Whole): Promise<string> {
    let file = "";
    if (!(await run(async () => { file = await addWhole(w); }))) return "";
    if (w.pic) coverSave(keptAs("recipe", file), true, w.pic);
    const r = recipes.find((x) => x.file === file);
    if (r) offerBack("In your recipes:", w.name, () => removeRecipe(r));
    return file;
  }

  // ---- Write a recipe ----
  const EMPTY = { name: "", tags: "", time: "", ingredients: "", method: "" };
  let making = $state(false);
  let form: typeof EMPTY = $state(kept.form ?? { ...EMPTY });
  let odd = $state(false); // Save was pressed with minutes that are no time
  let editing = $state(""); // the file of the recipe the form edits; empty makes a new one
  let aside: typeof EMPTY = { ...EMPTY }; // the new recipe, half written, while another one is edited
  let asked = ""; // that recipe as it came into the form
  let since = 0; // the time of that file when its text came into the form
  async function makeRecipe(e: SubmitEvent) {
    e.preventDefault();
    if (!form.name.trim()) return;
    const time = minutesOf(form.time);
    if (Number.isNaN(time)) { odd = true; document.querySelector<HTMLInputElement>("form.recipe-form .time input")?.focus(); return; }
    const f = form, file = editing, mtime = since;
    form = { ...EMPTY }; // empty at once, so a second Enter cannot make it twice
    let saved = "";
    if (await run(async () => { saved = await (file ? saveRecipe(file, { ...f, time }, mtime) : createRecipe({ ...f, time })); })) {
      if (editing) form = aside;
      making = false; editing = "";
      if (file && saved !== file) { coverMove(keptAs("recipe", file), keptAs("recipe", saved)); goesOn(file, saved); } // its picture and its steps keep with it
      at = saved; opened = true;
      settled().then(() => left?.reveal());
    } else if (editing === file) form = f;
    else if (!file) aside = f; // another one was opened meanwhile
  }
  /** An edited recipe that is not saved stays, and a line says so. Only Cancel and Escape throw it away. */
  const unsaved = () => making && !!editing && JSON.stringify(form) !== asked && stay();
  function editRecipe(r: Recipe) {
    if (making && editing) {
      if (editing === r.file) return void toForm();
      if (unsaved()) return;
    }
    if (!editing) aside = form;
    editing = r.file;
    since = r.mtime;
    form = {
      name: r.name, tags: r.tags.join(", "), time: r.time ? String(r.time) : "",
      ingredients: r.ingredients.map((i) => (i.aisle && i.aisle !== "Other" ? `${i.text} [${i.aisle}]` : i.text)).join("\n"),
      method: r.method.join("\n"),
    };
    asked = JSON.stringify(form);
    making = true;
    toForm();
  }
  const toForm = () => settled().then(() => { const n = document.querySelector<HTMLInputElement>("form.recipe-form input"); right?.scrollTo(0, 0); n?.scrollIntoView({ block: "nearest" }); n?.focus({ preventScroll: true }); });
  function newRecipe() {
    if (unsaved()) return;
    if (editing) closeForm();
    tab = "mine";
    making = true;
    toForm();
  }
  opensOnNew(newRecipe);
  /** A link typed among the groceries waits on the wall of Shopping. */
  const toShop = (link: string) => shop.add("", { link }).then(() => goto("/shopping"));
  // A new recipe keeps what was typed for the next time the form opens; an edited one is dropped, and the new one is back.
  const closeForm = () => { making = false; if (editing) form = aside; editing = ""; };
  closes(() => making || over, () => (making ? closeForm() : shut()));
  // The whole recipe goes to the bin, so Undo brings back every line of its file. The step it was at waits with it.
  async function dropRecipe(r: Recipe) {
    if (await run(() => removeRecipe(r))) { opened = false; if (editing === r.file) closeForm(); }
  }
  // Android's Back closes the form before it leaves the page.
  $effect(() => (phone.current && making ? onBack(closeForm) : undefined));
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented || document.querySelector("[role=dialog]:not([inert] *)")) return;
    if (making) closeForm(); else if (over) { e.preventDefault(); shut(); }
  }
</script>

<svelte:window onkeydown={key} />

{#snippet write()}
  <form class="card recipe-form" in:fade={{ duration: 180 }} onsubmit={makeRecipe}>
    <h2>{editing ? "Edit recipe" : "New recipe"}</h2>
    <div class="row3">
      <input class="field" bind:value={form.name} placeholder="Lemon chicken traybake" aria-label="Recipe name" use:takeFocus />
      <input class="field" bind:value={form.tags} placeholder="Tags: quick, family" aria-label="Tags, separated by commas" />
      <div class="time"><input class="field" bind:value={form.time} placeholder="Minutes" aria-label="Time in minutes" aria-invalid={odd && Number.isNaN(minutesOf(form.time))} />{#if odd && Number.isNaN(minutesOf(form.time))}<p class="odd" role="alert">Write minutes, such as 35.</p>{/if}</div>
    </div>
    <textarea class="field" bind:value={form.ingredients} rows="8" placeholder={"One per line, with an optional aisle:\nLemons [Produce]\nChicken thighs [Meat + fish]"} aria-label="Ingredients"></textarea>
    <textarea class="field" bind:value={form.method} rows="9" placeholder={"One step per line:\nHeat the oven to 200C\nShake it for 30 seconds\n\nA time in a step becomes a timer."} aria-label="Method"></textarea>
    <div class="fa"><button class="btn pri" disabled={!form.name.trim()}>Save recipe</button><button type="button" class="btn" onclick={closeForm}>{editing ? "Cancel" : "Close"}</button></div>
  </form>
{/snippet}

<div class="meals" class:fixed={tab === "mine" && !phone.current} class:narrow bind:this={page} bind:clientWidth={width}>
  <header class="page-head">
    <div><h1 class="page-title rise" style="--d: 40ms">Meals</h1></div>
    <div class="acts rise" style="--d: 70ms"><Segmented options={[{ v: "mine", label: "My recipes" }, { v: "discover", label: "Discover" }, { v: "groceries", label: "Groceries" }]} value={tab} label="Meals" onchange={to} /></div>
    <HeadArt name="empty/meals" />
  </header>

  <Problem text={problem} />
  <Problem text={unread.length ? `Could not read ${unread.slice(0, 3).join(", ")}${unread.length > 3 ? ` and ${unread.length - 3} more` : ""}. The other recipes are all here.` : ""} />
  {#if away.length}
    {@const t = away[0]}
    <div class="going">
      {#each away as t (t.id)}<CookTimer {t} dish />{/each}
      {#if recipes.some((r) => r.file === t.file)}<button class="btn" onclick={() => choose(recipes.find((r) => r.file === t.file)!)}>Go back to {t.dish}</button>{/if}
    </div>
  {/if}

  {#if tab === "discover"}
    <FindRecipes {food} {list} {recipes} day={count} onbuy={buy} onadd={add} onopen={choose} />
  {:else if tab === "groceries"}
    <div class="shops">
      <section class="card rise" style="--d: 80ms" aria-label="Groceries"><Groceries bind:this={basket} onlink={toShop} onchange={load} /></section>
      <section class="card rise" style="--d: 110ms" aria-label="At home"><Kitchen {food} {loaded} {run} /></section>
    </div>
  {:else}
    <div class="panes rise" style="--d: 80ms">
      <div class="pane-l" class:gone={narrow && (opened || making)}>
        <RecipeList bind:this={left} {recipes} {food} {list} {loaded} {wait} at={making && !editing ? "" : (chosen?.file ?? "")} writing={making && !editing} bind:by bind:q moves={!narrow} onpick={choose} onnew={() => (making && !editing ? closeForm() : newRecipe())} />
      </div>
      {#if !narrow || opened || making}
        <div class="pane-r nobar" tabindex="-1" bind:this={right}>
          {#if making}{@render write()}
          {:else if chosen}
            {@const r = chosen}
            {#if narrow}<button class="btn sm back" onclick={shut}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>All recipes</button>{/if}
            {#key r.file}<div in:fade={{ duration: 180 }}>
              <RecipePage {r} file={r.file} {food} {list} onbuy={buy} ondone={() => made(r)}>
                {#snippet pic()}<Dish file={r.file} name={r.name} whole />{/snippet}
                {#snippet acts({ start, on })}
                  {#if r.method.length}<button class="btn pri" onclick={start}>{on ? "Go on" : "Start"}</button>{/if}
                  <button class="btn" aria-pressed={r.star} aria-label="Favourite" onclick={() => star(r)}><svg class="star" class:on={r.star} viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3.2l2.7 5.6 6.1.8-4.5 4.3 1.1 6.1L12 17l-5.4 3 1.1-6.1-4.5-4.3 6.1-.8z" /></svg></button>
                  <button class="btn" onclick={() => made(r)}>I made it</button>
                  <button class="btn" onclick={() => editRecipe(r)}>Edit</button>
                  {#if !onPhone()}<button class="btn" onclick={() => pickCover(keptAs("recipe", r.file), "recipe", true, r.name)}>Picture</button>{/if}
                  <button class="btn" onclick={oneClick(() => dropRecipe(r))}>Delete</button>
                {/snippet}
              </RecipePage></div>
            {/key}
          {:else if loaded}
            <section class="card none"><h2 class="serif-i">Your own recipe book</h2><p>Look for something you like in Discover, and add it with one press. Or write down one you know.</p><div class="fa"><button class="btn pri" onclick={() => to("discover")}>Discover</button><button class="btn" onclick={newRecipe}>New recipe</button></div></section>
          {:else}<section class="card none" aria-busy="true"><i class="skel" data-skel></i></section>{/if}
        </div>
      {/if}
    </div>
  {/if}
</div>
<Combo id="recipe-names" options={recipes.map((r) => r.name)} />

<style>
  h2 { margin: 0; font-size: 22px; font-weight: 700; letter-spacing: -0.01em; }
  .acts > :global(.seg) { background: var(--glass-solid); } /* words on the bare wallpaper are hard to read */
  .acts > :global(.seg button) { padding-inline: 18px; }
  .meals > :global(.problem) { flex: none; }
  .going { flex: none; display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin-bottom: 14px; }
  /* As high as the window: the list and the recipe scroll, and nothing around them. */
  .fixed { display: flex; flex-direction: column; height: calc(100dvh - var(--top)); min-height: 420px; margin-bottom: calc(-1 * var(--bottom)); }
  .fixed > .page-head { flex: none; }
  .panes { flex: 1; min-height: 0; display: grid; grid-template: minmax(0, 1fr) / 340px minmax(0, 1fr); gap: 14px; }
  .narrow .panes { grid-template-columns: minmax(0, 1fr); }
  .pane-l { display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr); min-width: 0; padding-bottom: 12px; }
  .pane-l.gone { display: none; }
  .pane-r { min-width: 0; outline: none; }
  .fixed .pane-r { overflow-y: auto; overscroll-behavior: contain; padding-bottom: 24px; border-radius: 22px 22px 0 0; }
  .back { margin-bottom: 12px; }
  .back svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .star { width: 19px; height: 19px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linejoin: round; }
  .star.on { fill: #f0cf8e; stroke: #f0cf8e; }
  .none { padding: 30px 32px; }
  .none h2 { font-size: 40px; font-weight: 400; line-height: 1.1; }
  .none p { max-width: 46ch; margin: 10px 0 18px; font-size: 16.5px; }
  .none .skel { display: block; height: 300px; border-radius: 16px; }
  .recipe-form { display: grid; gap: 10px; padding: 18px 20px; }
  .row3 { display: grid; grid-template-columns: 2fr 2fr 1fr; align-items: start; gap: 10px; }
  .time { min-width: 0; }
  .time input { width: 100%; }
  .odd { margin: 4px 0 0 2px; font-size: 14px; color: var(--accent); }
  .fa { display: flex; gap: 8px; }
  .shops { display: grid; grid-template-columns: minmax(0, 3fr) minmax(320px, 2fr); align-items: start; gap: 14px; }
  .shops .card { min-width: 0; padding: 20px 24px 22px; }
  @media (max-width: 920px) { .shops { grid-template-columns: minmax(0, 1fr); } }
  @container half (max-width: 900px) { .shops { grid-template-columns: minmax(0, 1fr); } }
  @media (max-width: 720px) {
    .acts { width: 100%; }
    .acts > :global(.seg) { flex: 1; }
    .acts > :global(.seg button) { padding-inline: 6px; }
    .panes { display: block; }
    .pane-l { padding-bottom: 0; }
    .back { min-height: 44px; }
    .row3 { grid-template-columns: minmax(0, 1fr); }
    .recipe-form { padding: 14px; }
    input, textarea { min-height: 44px; font-size: 16px; }
    .shops { gap: 10px; }
    .shops .card { padding: 14px 16px; }
    .none { padding: 18px 16px; }
    .none h2 { font-size: 30px; }
  }
</style>

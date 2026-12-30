<!-- Meals > Discover: recipes to look through and to add. One field takes a dish, a mood or what is in the house. TheMealDB answers without a
     key; "Ask Claude" thinks along with the kitchen list. A link of a page or a video becomes a recipe too. A press opens a recipe in this place, and from there it goes into the book. -->
<script lang="ts">
  import { tick } from "svelte";
  import { leftAt, swap } from "$lib/motion";
  import { openLink } from "$lib/home/home";
  import { closes } from "$lib/shell/first.svelte";
  import { onBack } from "$lib/ui/back";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import Dish from "./Dish.svelte";
  import FoundPic from "./FoundPic.svelte";
  import RecipePage from "./RecipePage.svelte";
  import { KINDS, askIdeas, forget, found, fromLink, ideaAs, ideas, linkIn, linked, ofKind, reader, search, show, type Whole } from "./find.svelte";
  import { HIGH } from "./high-protein";
  import { sameKey, thing, type Grocery } from "./meals-logic";
  import type { Recipe } from "./wellbeing";

  let { food, list, recipes, day, onbuy, onadd, onopen }: {
    food: Grocery[]; list: Grocery[]; recipes: Recipe[]; /** another kind stands first each day */ day: number;
    onbuy: (items: { text: string; aisle: string }[], one?: boolean) => Promise<boolean>; /** gives its file, "" when it was not saved */ onadd: (w: Whole) => Promise<string>; onopen: (r: Recipe) => void;
  } = $props();

  // svelte-ignore state_referenced_locally
  if (!found.of) ofKind(KINDS[((day % KINDS.length) + KINDS.length) % KINDS.length]);
  const home = $derived(food.filter((f) => !f.done).map((f) => thing(f.text)));
  const isKind = $derived(KINDS.includes(found.of));
  const mine = (name: string) => recipes.find((r) => sameKey(r.name) === sameKey(name));
  let shown = $state(24);

  // ---- One of them, open ----
  let open = $state<{ whole?: Whole; name: string; why: string; id: string; pic: string } | null>(null), trouble = $state(""), adding = $state(false), spot = 0, box = $state<HTMLElement>();
  const main = () => box?.closest("main");
  function into(o: NonNullable<typeof open>) {
    spot = main()?.scrollTop ?? 0; trouble = "";
    swap(async () => { open = o; await tick(); main()?.scrollTo(0, 0); });
    if (!o.whole) show(o.id).then((w) => { if (open?.id === o.id) open = { ...open, whole: w }; }, (e) => { if (open?.id === o.id) trouble = String(e); });
  }
  const shut = () => { if (open) swap(async () => { open = null; await tick(); main()?.scrollTo(0, spot); }); };
  $effect(() => (open ? onBack(shut) : undefined));
  closes(() => open, shut);
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented || !open || document.querySelector("[role=dialog]:not([inert] *)")) return;
    e.preventDefault(); shut();
  }
  async function add(w: Whole) {
    if (adding) return;
    adding = true;
    try { await onadd(w); } finally { adding = false; }
  }

  function go(e: SubmitEvent) {
    e.preventDefault();
    shown = 24;
    if (link) return void take(link);
    if (found.q.trim()) search(found.q.trim());
  }
  const link = $derived(linkIn(found.q)), from = $derived(linked.url.replace(/^https:\/\/(www\.)?/, "").split("/")[0]);
  const see = (w: Whole) => into({ whole: w, name: w.name, why: "", id: w.id, pic: w.pic });
  async function take(url: string) {
    found.q = "";
    const w = await fromLink(url);
    if (w && box?.isConnected && !open) see(w); // else it waits in its card
  }
  const use = () => { found.q = home.slice(0, 6).join(", "); shown = 24; search(found.q); };
  const count = $derived(found.hits.length);
</script>

<svelte:window onkeydown={key} />

<div class="discover" bind:this={box}>
  {#if open}
    {@const own = mine(open.name)}
    <button class="btn sm back" onclick={shut}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>
    {#if open.whole}
      {@const w = open.whole}
      <RecipePage r={w} why={open.why} {food} {list} {onbuy}>
        {#snippet pic()}{#if w.pic}<FoundPic id={w.id} pic={w.pic} name={w.name} />{:else}<Dish file={w.name} name={w.name} />{/if}{/snippet}
        {#snippet acts()}
          {#if own}<button class="btn pri" onclick={() => onopen(own)}>Open in my recipes</button>
          {:else}<button class="btn pri" disabled={adding} onclick={() => add(w)}>Add to my recipes</button>{/if}
        {/snippet}
      </RecipePage>
    {:else}
      <section class="card wait"><h2 class="serif-i">{open.name}</h2>{#if trouble}<p role="alert">{trouble}</p>{:else}<i class="skel" data-skel></i><i class="skel" data-skel></i><i class="skel" data-skel></i>{/if}</section>
    {/if}
  {:else}
    <section class="card ask">
      <form onsubmit={go} role="search">
        <input class="field" type="search" bind:value={found.q} placeholder="Something warm, chicken and rice, or a link" aria-label="What do you feel like, or what do you have?" autocomplete="off" />
        <button class="btn pri" disabled={!found.q.trim()}>{link ? "Get the recipe" : "Find"}</button>
        {#if !link}
        <button type="button" class="btn" disabled={ideas.busy || (!found.q.trim() && !home.length)} onclick={() => askIdeas(found.q.trim() || "Something with what is in my kitchen")}>Ask Claude</button>
        {#if home.length}<button type="button" class="btn" onclick={use}>What I have</button>{/if}
        {/if}
      </form>
      <div class="kinds" role="group" aria-label="Kinds">{#each KINDS as k (k)}<button class="chip" aria-pressed={found.of === k} onclick={() => { shown = 24; ofKind(k); }}>{k}</button>{/each}</div>
    </section>

    {#if linked.url}
      {@const w = linked.whole}
      <section class="card said" aria-live="polite">
        <header><h2>{linked.busy ? `Reading ${from}` : `From ${from}`}</h2><button class="btn sm" onclick={forget}>{linked.busy ? "Stop" : "Close"}</button></header>
        {#if linked.busy}<p class="soft">{reader.busy ? `Claude writes it down: ${reader.doing}, ${reader.secs} s. It goes on while you look around.` : "One moment."}</p>
        {:else if linked.problem}<p class="soft" role="alert">{linked.problem} <KeyLink problem={linked.problem} /></p>
        {:else if w}<ul><li><button onclick={() => see(w)}><span class="thumb">{#if w.pic}<FoundPic id={w.id} pic={w.pic} name={w.name} />{:else}<Dish file={w.name} name={w.name} />{/if}</span><span><b>{w.name}</b><small>{w.time ? `${w.time} min` : ""}</small></span></button></li></ul>{/if}
      </section>
    {/if}

    {#if ideas.busy || ideas.done || ideas.problem}
      <section class="card said" aria-live="polite">
        <header><h2>{ideas.busy ? "Claude is looking" : "From Claude"}</h2>
          {#if ideas.busy}<button class="btn sm" onclick={() => ideas.stop()}>Stop</button>{:else}<button class="btn sm" onclick={() => ideas.clear()}>Close</button>{/if}</header>
        {#if ideas.busy}<p class="soft">{ideas.doing}, {ideas.secs} s. It goes on while you look around.</p>
        {:else if ideas.problem}<p class="soft">{ideas.problem} <KeyLink problem={ideas.problem} /></p>
        {:else if !ideas.items.length}<p class="soft">{ideas.note || "Nothing fits. Say it in other words."}</p>
        {:else}
          {#if ideas.note}<p class="soft">{ideas.note}</p>{/if}
          <ul>{#each ideas.items as i, n (n)}<li><button onclick={() => into({ whole: ideaAs(i), name: i.name, why: i.why, id: "", pic: "" })}><span class="thumb"><Dish file={i.name} name={i.name} /></span><span><b>{i.name}</b><small>{i.minutes > 0 ? `${i.minutes} min. ` : ""}{i.why}</small></span></button></li>{/each}</ul>
        {/if}
      </section>
    {/if}

    <section class="card all">
      <h2>{isKind ? found.of : found.busy ? "Looking" : `${count === 60 ? "60 or more" : count} for “${found.of}”`}</h2>
      {#if found.problem}<p class="soft" role="alert">{found.problem} <button class="btn sm" onclick={() => (isKind ? ofKind(found.of) : search(found.of))}>Try again</button></p>
      {:else if !found.busy && !count}<p class="soft" role="status">Nothing with these words. Try one thing, such as "chicken", or ask Claude.</p>{/if}
      <ul class="tiles" aria-busy={found.busy}>
        {#if found.busy}{#each { length: 12 } as _, i (i)}<li class="tile" data-skel aria-hidden="true"><i class="skel cov"></i><i class="skel line" style:width="{[70, 52, 84][i % 3]}%"></i></li>{/each}
        {:else}
          {#each found.hits.slice(0, shown) as h (h.id)}
            <li><button class="tile" onclick={() => into({ name: h.name, why: "", id: h.id, pic: h.pic })}>
              <span class="cov"><FoundPic id={h.id} pic={h.pic} name={h.name} /></span>
              <b>{h.name}</b><small>{mine(h.name) ? "In your recipes" : h.grams ? `About ${h.grams} g protein in all` : h.uses.length && !isKind ? `With ${h.uses.join(", ")}` : ""}</small>
            </button></li>
          {/each}
        {/if}
      </ul>
      {#if !found.busy && count > shown}<button class="btn more" onclick={() => (shown += 24)}>Show more</button>{/if}
      <p class="soft">{#if found.of === HIGH}The protein is worked out from the ingredients. {/if}Recipes and pictures from <button class="plain" onclick={() => openLink("https://www.themealdb.com")}>TheMealDB</button></p>
    </section>
  {/if}
</div>

<style>
  .discover { display: grid; gap: 14px; }
  .back { justify-self: start; }
  .back svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .ask { padding: 18px 20px 16px; }
  form { display: flex; flex-wrap: wrap; gap: 8px; }
  form input { flex: 1 1 260px; min-width: 0; min-height: 46px; padding-inline: 18px; font-size: 16.5px; }
  form .btn { min-height: 46px; }
  .kinds { display: flex; flex-wrap: wrap; gap: 7px; margin-top: 14px; }
  .chip { min-height: 36px; padding: 5px 15px; border: 1px solid var(--card-line); border-radius: 999px; background: var(--glass); font-size: 15px; font-weight: 500; transition: transform 160ms var(--ease-out); }
  .chip:active { transform: scale(0.96); }
  .chip[aria-pressed="true"] { background: var(--accent); border-color: transparent; color: var(--accent-ink); }
  .said { padding: 14px 20px 12px; }
  .said header { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 36px; }
  h2 { margin: 0; font-size: 20px; font-weight: 700; letter-spacing: -0.01em; overflow-wrap: anywhere; }
  ul { margin: 0; padding: 0; list-style: none; }
  .said li + li { border-top: 1px solid var(--card-line); }
  .said li button { display: grid; grid-template-columns: 72px minmax(0, 1fr); align-items: center; gap: 16px; width: 100%; min-height: 70px; padding: 8px 6px; border-radius: 14px; text-align: left; }
  .thumb { width: 72px; height: 54px; border-radius: 12px; overflow: hidden; }
  b { display: block; font-size: 16px; font-weight: 700; line-height: 1.3; overflow-wrap: anywhere; }
  small { display: block; font-size: 14px; line-height: 1.35; color: var(--ink-soft); overflow-wrap: anywhere; }
  .soft { margin: 0; font-size: 14.5px; color: var(--ink-soft); }
  .all { display: grid; gap: 14px; padding: 18px 20px 16px; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(170px, 1fr)); gap: 20px 16px; align-items: start; }
  .tile { display: block; width: 100%; text-align: left; }
  .cov { display: block; aspect-ratio: 1; margin-bottom: 9px; border-radius: 18px; overflow: hidden; transition: transform 220ms var(--ease-out); }
  .tile:active .cov { transform: scale(0.98); }
  .line { display: block; height: 13px; border-radius: 999px; }
  .more { justify-self: center; }
  .plain { padding: 0; font-size: inherit; color: inherit; text-decoration: underline; text-decoration-thickness: 1px; text-underline-offset: 3px; }
  .wait { display: grid; gap: 14px; min-height: 380px; align-content: start; padding: 26px 28px; }
  .wait h2 { font-size: 42px; font-weight: 400; line-height: 1.1; }
  .wait .skel { height: 14px; width: 60%; border-radius: 999px; }
  @media (hover: hover) and (pointer: fine) { .tile:hover .cov { transform: translateY(-3px); } .tile:hover b { color: var(--accent); } .chip:not([aria-pressed="true"]):hover, .said li button:hover { background: var(--hover); } }
  @media (max-width: 720px) {
    .discover { gap: 10px; }
    .ask, .said, .all { padding: 14px 16px; }
    form input { flex: 1 1 100%; }
    form .btn { flex: 1 1 auto; }
    .chip, .btn, .plain { min-height: 44px; }
    .tiles { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 16px 10px; }
  }
</style>

<!-- What the user has already watched, read or played, with a star rating: add, rate, edit, search, sort. One Markdown file per kind (history.rs).
     `short` is the row on the page: the newest as covers, with their stars. -->
<script lang="ts">
  import { attempt } from "$lib/run";
  import { Sure } from "$lib/sure.svelte";
  import { ymd } from "$lib/plan-logic";
  import { flip } from "svelte/animate";
  import { afterSwap } from "$lib/motion";
  import { remember, sameOr } from "$lib/remember";
  import { fade, slide } from "svelte/transition";
  import { list, add, edit, rate, remove, type Kind } from "./history-api";
  import { again, shown, summary, tally, type Item, type Sort, type Stars } from "./history-logic";
  import { ask } from "./history-ask.svelte";
  import { list as planList, done as planDone } from "./api";
  import { planAs } from "./foryou-logic";
  import { prog } from "./progress.svelte";
  import { slug } from "./cover-logic";
  import { earlyList, firstRead, listsChanged, onLists } from "./lists";
  import { near } from "./near";
  import StarPick from "./StarPick.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Glide from "$lib/ui/Glide.svelte";
  import Cover from "./Cover.svelte";
  import Shelf from "./Shelf.svelte";
  import Tile from "./Tile.svelte";
  import { phone } from "$lib/phone";
  import { undo } from "$lib/undo.svelte";
  import { tip } from "$lib/viz/tip";
  import { openTitle } from "./open.svelte";

  let { kind, short = false, onall }: { kind: Kind; short?: boolean; onall?: () => void } = $props();
  // svelte-ignore state_referenced_locally
  const K = kind; // each page mounts its own list, so the kind never changes
  const T = {
    watched: { h: "Watched", noun: "title", types: ["movie", "series", "anime"], ph: "Add a title", empty: "Nothing here yet. Type a title above and press Enter." },
    read: { h: "Read", noun: "title", types: ["manga", "comic"], ph: "Add a title", empty: "Nothing here yet. Type a title above and press Enter." },
    played: { h: "Played", noun: "game", types: [] as string[], ph: "Add a game", empty: "Nothing here yet. Type a game above and press Enter." },
  }[K];
  const held = `history.${K}`;
  const kept: Item[] | undefined = remember<{ all?: Item[] }>(held, () => ({ all: loaded ? all : undefined })).all ?? earlyList<Item[]>(held);
  let all: Item[] = $state.raw(kept ?? []);
  let problem = $state("");
  let loaded = $state(!!kept);
  let q = $state("");
  let sort = $state<Sort>("new");
  let stars = $state<Stars>("any");
  // the add form
  let title = $state("");
  let tag = $state("");
  let rating = $state(0);
  let file = ""; // the film on this PC that "Mark watched" was pressed at
  let busy = $state(false);
  let input = $state<HTMLInputElement>();
  let top = $state<HTMLElement>();
  // the row being edited
  let editing = $state.raw<Item>();
  let ed = $state({ title: "", tag: "" });

  async function load(from?: unknown) {
    try { all = sameOr(all, await (from === "first" ? firstRead(held, () => list(K)) : list(K))); if (editing) editing = again(editing, all); problem = ""; } catch (e) { problem = String(e); }
    loaded = true;
  }
  // The first rows are built with the page, more once the page change has ended, and the rest as he comes near them. Rows move only
  // for a click or a key in this card: the shelves above can still change height, and the rows would glide after them.
  let far = $state(8), acted = -Infinity;
  Promise.all([load("first"), afterSwap()]).then(() => (far = Math.max(far, 40)));
  const moves = () => performance.now() - acted < 1500;
  const noteActs = (node: HTMLElement) => { for (const t of ["pointerdown", "keydown"]) node.addEventListener(t, () => (acted = performance.now()), true); };
  const glide: typeof flip = (node, box, p) => (moves() && box.from.height && box.to.height ? flip(node, box, p) : { duration: 0 }); // not one that is still opening: it has no height yet
  const come = (node: Element) => (moves() ? slide(node, { duration: 200 }) : { duration: 0 });
  $effect(() => onLists(load));

  const run = (go: () => Promise<unknown>) => attempt(go, load, (m) => (problem = m));
  $effect(() => { if (short && problem) undo.problem = problem; }); // the row has no place for it
  const sum = $derived(summary(all));
  const counts = $derived(tally(all));
  const rows = $derived(shown(all, q, stars, sort));

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    if (!title.trim() || busy) return;
    busy = true;
    // the day is kept for "Newest" without asking; there is no note to fill in
    const date = ymd(new Date()), rel = file;
    if (await run(async () => {
      // Out of the plan first: its line goes along with what it says. Adding the title then only gives it the stars.
      const { file: plan, tag: is } = planAs(K === "played" ? "game" : tag || (K === "read" ? "manga" : "movie")), secs = ["To watch", "To read", "Backlog"];
      const mine = (await planList(plan)).find((e) => slug(e.title) === slug(title) && secs.includes(e.section) && (!tag || !e.tag || e.tag === is));
      if (mine) await planDone(plan, mine, date);
      await add(K, { title, tag, rating, date, note: "" });
      if (rel) prog.set(rel, 0, true);
      listsChanged(); // the banner looks again too
    })) { title = file = ""; rating = 0; }
    busy = false;
    input?.focus();
  }
  // "Mark as watched" in the library fills the form and moves to it, so the stars are one click away.
  $effect(() => {
    if (!short && ask.n && ask.kind === K) {
      title = ask.title; tag = ask.tag; file = ask.rel; rating = 0;
      ask.kind = ""; // taken once: a later visit opens at the top
      top?.scrollIntoView({ block: "center", behavior: "smooth" });
      queueMicrotask(() => input?.focus());
    }
  });

  function startEdit(e: Item) { editing = e; ed = { title: e.title, tag: e.tag }; }
  async function save(e: SubmitEvent) {
    e.preventDefault();
    const it = editing;
    if (!it || !ed.title.trim()) return;
    if (await run(() => edit(K, it, { title: ed.title, tag: ed.tag, rating: it.rating, date: it.date ?? "", note: it.note }))) editing = undefined;
  }
  const sure = new Sure();
  const id = (e: Item) => `${e.title}:${e.line}`;
  const tags = $derived(T.types);
  const picks = $derived(tags.map((v) => ({ v, label: v[0].toUpperCase() + v.slice(1) })));
  const kindFor = (e: Item) => (K === "played" ? "game" : e.tag || (K === "read" ? "read" : "watch"));
  const open = (e: Item) => run(async () => { await openTitle(e.title, kindFor(e)); });
</script>

{#snippet last(e: Item)}
  <Tile title={e.title} kind={kindFor(e)} still label="Open {e.title}" onopen={() => open(e)}>
    {#snippet foot()}{#if phone.current}<span class="got" role="img" aria-label="{e.rating} stars of 5">{"★".repeat(e.rating)}<i>{"☆".repeat(5 - e.rating)}</i></span>{:else}<span class="give"><StarPick value={e.rating} label="Rating for {e.title}" size={17} onchange={(n) => run(() => rate(K, e, n))} /></span>{/if}{/snippet}
  </Tile>
{/snippet}

<!-- End goes to the end of the page, so all rows are built for it. -->
<svelte:window onkeydown={(e) => e.key === "End" && !short && loaded && !/^(INPUT|TEXTAREA|SELECT)$/.test((e.target as HTMLElement).tagName) && (far = Math.max(far, rows.length))} />

{#if short}
  <Shelf title="Your" it="scores" keep="scores.{K}" tell="What you finished, with your stars." items={loaded ? rows : undefined} {id} tile={last} row still wait={6} d={190} {onall} empty="What you finish will stand here, with your stars." />
{:else}

<h2 class="media-h rise" style="--d: 200ms" bind:this={top}>{T.h}</h2>


<section class="card hist rise" data-tell={all.length ? "Everything you finished, with your stars." : "What you finish will stand here, with your stars."} use:noteActs style="--d: 210ms" aria-label="{T.h} history">
  <div class="sum" aria-live="polite">
    <span><b>{sum.count}</b> {sum.count === 1 ? T.noun : T.noun + "s"}</span>
    <span><b>{sum.avg ? sum.avg.toFixed(1) : "-"}</b> average</span>
    <span class="bars" role="group" aria-label="How many of each rating">
      {#each [5, 4, 3, 2, 1] as n}
        <span class="bar" use:tip={`${counts[n]} with ${n} star${n > 1 ? "s" : ""}`}><i>{n}</i><u><s style:transform="scaleX({sum.count ? counts[n] / sum.count : 0})"></s></u></span>
      {/each}
    </span>
  </div>

  <form class="add" onsubmit={submit}>
    <input class="field ti" bind:this={input} bind:value={title} oninput={() => { if (!title) file = ""; }} placeholder={T.ph} aria-label="Add to {T.h.toLowerCase()} history" />
    {#if tags.length}
      <Segmented label="Type" value={tag} options={picks} onchange={(v) => (tag = tag === v ? "" : v)} />
    {/if}
    <StarPick value={rating} label="Your rating" onchange={(n) => (rating = n)} />
    <button class="btn pri" disabled={!title.trim() || busy}>Add</button>
  </form>

  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}

  {#if all.length}
    <div class="bar2">
      <input class="field find" type="search" bind:value={q} placeholder="Search" aria-label="Search {T.h.toLowerCase()} history" />
      <div class="seg" role="radiogroup" aria-label="Sort by">
        <Glide />
        {#each [["new", "Newest"], ["top", "Top rated"], ["title", "A to Z"]] as [id, text]}
          <button role="radio" aria-checked={sort === id} class:on={sort === id} onclick={() => (sort = id as Sort)}>{text}</button>
        {/each}
      </div>
      <div class="seg stars-row" role="radiogroup" aria-label="Show stars">
        <Glide />
        {#each [["any", "Any"], ["5", "5★"], ["4", "4★"], ["3", "3★"], ["2", "2★"], ["1", "1★"], ["none", "Unrated"]] as [id, text]}
          <button role="radio" aria-checked={stars === id} class:on={stars === id} aria-label="Show {id === 'any' ? 'any rating' : id === 'none' ? 'unrated' : id + ' stars'}" onclick={() => (stars = id as Stars)}>{text}</button>
        {/each}
      </div>
    </div>
  {/if}

  <div class="rows">
    {#each rows.slice(0, far) as e (id(e))}
      <div class="row" animate:glide={{ duration: 240 }} in:come out:fade={{ duration: moves() ? 150 : 0 }}>
        {#if editing && id(editing) === id(e)}
          <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
          <form class="edit" onsubmit={save} onkeydown={(ev) => ev.key === "Escape" && (ev.preventDefault(), ev.stopPropagation(), (editing = undefined))}>
            <input class="field" bind:value={ed.title} aria-label="Edit title" />
            {#if tags.length}
              <Segmented label="Type" value={ed.tag} options={picks} onchange={(v) => (ed.tag = ed.tag === v ? "" : v)} />
            {/if}
            <button class="btn pri sm" disabled={!ed.title.trim()}>Save</button>
            <button class="btn sm" type="button" onclick={() => (editing = undefined)}>Cancel</button>
          </form>
        {:else}
          <Cover title={e.title} w={38} kind={kindFor(e)} onopen={() => open(e)} />
          <div class="txt">
            <span class="name">{e.title}</span>
            <span class="meta">{e.tag && e.tag[0].toUpperCase() + e.tag.slice(1)}</span>
          </div>
          <StarPick value={e.rating} label="Rating for {e.title}" size={18} onchange={(n) => run(() => rate(K, e, n))} />
          <button class="ic" aria-label="Edit {e.title}" onclick={() => startEdit(e)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3 13l.6-2.6L10.8 3.2a1.4 1.4 0 012 2L5.6 12.4z" /></svg></button>
          <button class="ic" class:ask={sure.key === id(e)} aria-label={sure.key === id(e) ? `Confirm: delete ${e.title}` : `Delete ${e.title}`} onclick={() => sure.hit(id(e), () => run(() => remove(K, e)))} onblur={() => sure.key === id(e) && (sure.key = "")}>
            {#if sure.key === id(e)}Delete?{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg>{/if}
          </button>
        {/if}
      </div>
    {:else}
      <p class="empty" class:hide={!loaded}>{all.length ? "Nothing matches. Clear the search or the star filter." : T.empty}</p>
    {/each}
    {#if far > 8 && rows.length > far}{#key far}<div class="more" use:near={() => (far += 40)}></div>{/key}{/if}
  </div>
</section>
{/if}

<style>
  .media-h { margin: 34px 0 14px; }
  .give { margin-left: -4px; }
  .got { font-size: 15px; line-height: 1.35; letter-spacing: 1px; color: var(--gold); }
  .got i { font-style: normal; color: var(--ink-faint); }
  /* out of sight it costs no layout and no paint */
  .hist { padding: 18px 20px 12px; content-visibility: auto; contain-intrinsic-size: auto 560px; }
  .sum { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 22px; font-size: 13px; color: var(--ink-soft); margin-bottom: 12px; font-variant-numeric: tabular-nums; }
  .sum b { font-size: 20px; font-weight: 600; color: var(--ink); margin-right: 2px; }
  .bars { display: flex; gap: 10px; margin-left: auto; }
  .bar { display: flex; align-items: center; gap: 4px; font-size: 11px; color: var(--ink-faint); }
  .bar i { font-style: normal; width: 8px; text-align: right; }
  .bar u { width: 34px; height: 5px; border-radius: 3px; background: var(--hover); overflow: hidden; text-decoration: none; }
  .bar s { display: block; height: 100%; background: var(--gold); transform-origin: left; transition: transform 300ms var(--ease-out); }
  .add, .edit { display: flex; flex-wrap: wrap; gap: 8px 10px; align-items: center; }
  .add { padding-bottom: 12px; border-bottom: 1px solid var(--card-line); }
  .ti { flex: 1 1 220px; }
  .edit { flex: 1; min-width: 0; padding: 4px 0; }
  .edit input:first-child { flex: 1 1 180px; }
  .seg { display: flex; gap: 4px; padding: 3px; border-radius: 999px; background: var(--hover); width: fit-content; }
  .seg button { min-height: 24px; padding: 3px 12px; border-radius: 999px; font-size: 13px; font-weight: 600; color: var(--ink-soft); transition: color 150ms var(--ease-out); }
  .seg .on { color: var(--ink); }
  .bar2 { display: flex; flex-wrap: wrap; gap: 8px 12px; align-items: center; padding: 12px 0 4px; }
  .find { flex: 1 1 140px; max-width: 240px; }
  .rows { margin-top: 4px; }
  .row { display: flex; align-items: center; gap: 10px; min-height: 58px; padding: 8px 0; border-bottom: 1px solid var(--card-line); }
  .row:last-child { border-bottom: 0; }
  .txt { flex: 1; min-width: 0; display: grid; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 16px; }
  .meta { font-size: 12px; color: var(--ink-faint); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ic { flex: none; min-width: 28px; height: 28px; border-radius: 14px; display: grid; place-items: center; color: var(--ink-faint); opacity: 0.55; transition: opacity 150ms var(--ease-out), background-color 150ms var(--ease-out); }
  .ic svg { width: 13px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .row:hover .ic, .ic:focus-visible, .ic.ask { opacity: 1; }
  .ic.ask { padding: 0 8px; font-size: 12px; font-weight: 600; color: var(--accent); }
  @media (hover: hover) and (pointer: fine) { .ic:hover { background: var(--hover); } }
  .empty { margin: 12px 0; color: var(--ink-faint); }
  .hide { visibility: hidden; }
  .more { height: 1px; }
  .problem { margin: 8px 0 0; color: var(--accent); font-size: 12px; }
  @media (max-width: 720px) {
    .seg { flex-wrap: wrap; border-radius: 22px; }
    .seg button { min-height: 44px; }
    .ic { min-width: 44px; height: 44px; border-radius: 22px; }
    /* The cover, its name with the two buttons, and the stars under the name. */
    .row:not(:has(.edit)) { display: grid; grid-template-columns: auto minmax(0, 1fr) auto auto; gap: 0 10px; }
    .row > :global(:first-child) { grid-row: 1 / 3; }
    .name { white-space: normal; }
    .row > :global(.stars) { grid-area: 2 / 2 / 3 / -1; margin-left: -8px; }
    .stars-row { flex-wrap: nowrap; gap: 0; width: 100%; }
    .stars-row button { flex: 1 1 auto; padding: 4px; font-size: 13px; white-space: nowrap; }
    .bars { margin-left: 0; flex-wrap: wrap; }
    .find { max-width: none; min-height: 44px; }
  }
</style>

<!-- Finds one title by name: his own first, then any other with its picture, the button that opens it, and Add. AniList and TMDB are asked
     (names.svelte.ts). For a game nobody is asked: it goes on the plan, or Steam opens at it.
     Enter opens the first of his own games, or the first that Discover knows, and on Watch and Read a page with a card for everything of that name (Results.svelte). Up and Down go through what is found.
     The answers lie over the page, so nothing under them moves. -->
<script lang="ts" generics="T extends { name: string }, U extends { name: string }">
  import { fade } from "svelte/transition";
  import { onBack } from "$lib/ui/back";
  import { onPhone } from "$lib/phone";
  import Cover from "./Cover.svelte";
  import WatchOn from "./WatchOn.svelte";
  import { inPlan, openSteam } from "./open.svelte";
  import { add as planGame } from "./api";
  import { slug } from "./cover-logic";
  import { LATER, laterOf } from "./foryou-logic";
  import { listed } from "./games-logic";
  import { listsChanged } from "./lists";
  import KeyAsk from "./KeyAsk.svelte";
  import { Names } from "./names.svelte";
  import { about, source } from "./where-logic";
  import { closes } from "$lib/shell/first.svelte";

  let { page, own = [], said, others = [], saidOther, onother, onq, onopen, onall, whole = false, start = "" }: { page: "watch" | "read" | "games"; /** what he has himself */ own?: T[]; /** the word beside one of them, when it is not "Yours" */ said?: (x: T) => string; /** games that are not his, under his own */ others?: U[]; saidOther?: (x: U) => string; onother?: (x: U) => void; /** each time he types */ onq?: (q: string) => void; onopen: (x: T) => void;
    /** Enter opens the page of cards for these words, and "" shuts it */ onall?: (q: string) => void; /** that page is open: it follows what he types, and nothing lies over it */ whole?: boolean; /** the words that stand in the field at first */ start?: string } = $props();
  const T = $derived({ read: { ph: "Find any manga", none: "No manga has this name." }, watch: { ph: "Find a film or series", none: "No title has this name." }, games: { ph: "Find any game", none: "" } }[page]);

  const n = new Names(() => (page === "games" ? "" : page));
  // svelte-ignore state_referenced_locally
  n.q = start;
  let out = $state(false);
  let later: ReturnType<typeof setTimeout> | undefined;
  $effect(() => () => clearTimeout(later));
  $effect(() => { if (whole) return () => { n.q = ""; }; }); // the page of cards was shut: the field is empty again
  let box = $state<HTMLElement>(), input = $state<HTMLInputElement>();
  const has = $derived(slug(n.q).length < 2 ? [] : listed(own, "played", n.q).slice(0, page === "games" ? 8 : 3));
  const more = $derived(slug(n.q).length < 2 ? [] : listed(others, "played", n.q).filter((x) => !own.some((o) => slug(o.name) === slug(x.name))));
  const same = $derived(page === "games" && [...has, ...more].some((x) => slug(x.name) === slug(n.q))); // the very game he typed stands there

  const close = () => { out = false; };
  closes(() => out || n.q, () => { out = false; n.q = ""; n.typed(); });
  $effect(() => (out ? onBack(close) : undefined));
  $effect(() => () => n.stop());
  function typed(at?: number) {
    onq?.(n.q);
    clearTimeout(later);
    if (whole) { later = setTimeout(() => { if (n.enough || !n.q.trim()) onall?.(n.q.trim()); }, at ?? (n.q.trim() ? 450 : 0)); return; }
    out = n.enough; n.typed(at); }

  const open = (x: T) => { close(); onopen(x); };
  function enter() {
    const first = has[0], other = more[0]; // taken before the field is empty, or nothing is found any more
    if (page === "games" && first) { n.q = ""; n.typed(); open(first); } else if (other) { n.q = ""; n.typed(); close(); onother?.(other); } else if (onall && n.enough) { close(); n.stop(); clearTimeout(later); input?.blur(); onall(n.q.trim()); } else typed(0);
  }
  /** A game goes on the plan under the name he typed. */
  async function wish() {
    const title = n.q.trim();
    n.problem = "";
    try { await planGame("games", title, ""); listsChanged(); } catch (e) { n.problem = String(e); }
  }
  function key(e: KeyboardEvent) {
    if (e.key === "Escape" && !e.defaultPrevented && out) { e.preventDefault(); e.stopPropagation(); close(); input?.focus(); return; }
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (!step || !out || page !== "games" || e.ctrlKey || e.altKey || e.shiftKey) return;
    const all = [input!, ...box!.querySelectorAll<HTMLElement>(".out button:not(:disabled)")], to = all.indexOf(e.target as HTMLInputElement) + step;
    e.preventDefault();
    all[Math.max(0, Math.min(all.length - 1, to))].focus();
  }
  // A press in the list of other ways, which lies on <body>, is not a press outside.
  const away = (e: PointerEvent) => { const t = e.target as Element; if (out && !box?.contains(t) && !t.closest?.(".selmenu")) close(); };
</script>

<svelte:window onpointerdown={away} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="seek" bind:this={box} onkeydown={key}>
  <form class="find" onsubmit={(e) => { e.preventDefault(); enter(); }}>
    <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M7 2.5a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9zM10.4 10.4l3.1 3.1" /></svg>
    <input class="ti" bind:this={input} bind:value={n.q} placeholder={T.ph} aria-label={T.ph} maxlength="100" autocomplete="off" enterkeyhint="search" oninput={() => typed()} onfocus={() => { if (!whole && (n.hits || n.problem)) out = true; }} />
    {#if n.q}<button type="button" class="x" aria-label="Clear" onclick={() => { n.q = ""; typed(); input?.focus(); }}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 4.5l7 7M11.5 4.5l-7 7" /></svg></button>{/if}
  </form>
  {#if out}
    <div class="out float" role="region" aria-label="Found titles" aria-busy={n.busy} in:fade={{ duration: 120 }}>
      {#if n.problem}<p class="say bad" role="alert">{n.problem}</p>{/if}
      {#each has as x (x)}<button class="mine" onclick={() => open(x)}><span>{x.name}</span><small>{said ? said(x) : onPhone() && page !== "read" ? "On the PC" : "Yours"}</small></button>{/each}
      {#each more as x (x)}<button class="mine" onclick={() => { close(); onother?.(x); }}><span>{x.name}</span><small>{saidOther?.(x)}</small></button>{/each}
      {#if page === "games"}
        {#if !same}
        {@const on = inPlan(n.q.trim(), "game")}
        <div class="game"><b>{n.q.trim()}</b><button class="btn sm" disabled={on} onclick={wish}>{on ? "For later" : LATER.games}</button><button class="btn sm" onclick={() => openSteam(n.q.trim()).catch((e) => (n.problem = String(e)))}>Steam</button></div>
        {/if}
      {:else if n.hits && !(n.busy && !n.hits.rows.length)}
        {#each n.hits.rows as f (f.id)}
          {@const on = n.added[f.id] === "yes" || inPlan(f.name, f.kind)}
          <article class:old={n.busy}>
            <Cover title={f.name} w={56} like={f.kind} art={n.pics[f.id] ?? ""} />
            <div class="text">
              <h3>{f.name}</h3>
              <p>{about(f)}</p>
            </div>
            <button class="btn sm add" disabled={on || !!n.added[f.id]} aria-label="{on ? `In ${laterOf(f.kind)}` : "Add"}: {f.name}" onclick={() => n.add(f)}>{on ? "For later" : "Add"}</button>
            <div class="way"><WatchOn title={f.name} kind={f.kind} found={f} small /></div>
          </article>
        {:else}<p class="say" role="status">{T.none}</p>{/each}
        {#if n.hits.problem}<p class="say">{n.hits.problem}</p>{/if}
        {#if onall && n.hits.rows.length}<button class="mine all" onclick={enter}><span>Show everything for “{n.q.trim()}”</span><small>Enter</small></button>{/if}
        {#if n.hits.rows.length}<p class="say from">From {n.hits.rows.some((f) => source(f.kind) === "TMDB") ? "AniList, TMDB and JustWatch" : "AniList"}.</p>{/if}
        {#if n.hits.key}<div class="say">Films and series need a free TMDB key. <KeyAsk of="tmdb" ondone={() => n.typed(0)} /></div>{/if}
      {:else if n.busy}
        {#each { length: 3 } as _, i (i)}<div class="row" data-skel aria-hidden="true"><i class="pic"></i><span><i style:width="{[46, 62, 38][i]}%"></i><i style:width="24%"></i><i style:width="34%"></i></span></div>{/each}
      {/if}
    </div>
  {/if}
</div>

<style>
  .seek { position: relative; z-index: 3; margin: 0 0 30px; }
  form { display: flex; align-items: center; gap: 10px; width: min(560px, 100%); padding: 0 6px 0 16px; border-radius: 999px; background: var(--hover); }
  form svg { flex: none; width: 16px; height: 16px; fill: none; stroke: var(--ink-soft); stroke-width: 1.7; stroke-linecap: round; }
  .ti { flex: 1; min-width: 0; min-height: 42px; text-overflow: ellipsis; padding: 0; border: 0; background: none; box-shadow: none; outline: none; }
  .x { display: grid; place-items: center; width: 40px; height: 40px; }
  .out { position: absolute; top: calc(100% + 8px); left: 0; width: min(760px, 100%); padding: 8px; border-radius: 22px; transform-origin: 40px 0; }
  .mine { display: flex; align-items: center; gap: 12px; width: 100%; min-height: 44px; padding: 6px 12px; text-align: left; border-radius: 14px; font-weight: 600; }
  .mine span, .game b { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .mine small { font-size: 13px; font-weight: 400; color: var(--ink-soft); }
  .mine:hover { background: var(--hover); }
  .game { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; padding: 8px 12px; }
  article, .row { padding: 12px; }
  article { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; grid-template-rows: auto 1fr; align-items: start; gap: 8px 14px; }
  article > :global(.cover) { grid-row: 1 / 3; }
  .add { min-width: 84px; } /* "Planned" takes no more room than "Add", so no line beside it breaks */
  .way { grid-column: 2 / 4; }
  .row { display: flex; align-items: flex-start; gap: 14px; }
  article + article, .row + .row { border-top: 1px solid var(--card-line); }
  article { transition: opacity 160ms var(--ease-out); }
  article.old { opacity: 0.5; } /* the answer to older letters, until the new one is here */
  .text { min-width: 0; }
  h3 { margin: 0; font-size: 15px; font-weight: 650; line-height: 1.3; overflow-wrap: anywhere; }
  .text > p { margin: 1px 0 0; font-size: 13px; color: var(--ink-soft); }
  .say { margin: 0; padding: 12px; font-size: 14px; color: var(--ink-soft); }
  .say.from { padding-block: 8px; font-size: 12.5px; color: var(--ink-faint); }
  .say.bad { color: var(--accent); }
  .row { animation: in 200ms var(--ease-out) 80ms backwards; }
  @keyframes in { from { opacity: 0; } }
  .row span { flex: 1; display: grid; gap: 12px; padding-top: 4px; }
  .row i { display: block; height: 11px; border-radius: 999px; background: color-mix(in oklab, currentColor 13%, transparent); }
  .row .pic { flex: none; width: 56px; height: 84px; border-radius: 7px; }
  @media (max-width: 720px) {
    .seek { margin-bottom: 20px; }
    form { width: 100%; }
    .ti { min-height: 46px; font-size: 16px; }
    .x { width: 44px; height: 44px; }
    article, .row { gap: 12px; padding: 12px 6px; }
    article > :global(.cover) { grid-row: 1; }
    .way { grid-column: 1 / 4; }
    .add { min-height: 44px; }
  }
</style>

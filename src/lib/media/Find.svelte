<!-- Finds one title by name: his own first, then any other with its picture, the button that opens it, and Add. AniList and TMDB are asked
     (names.svelte.ts). For a game nobody is asked: it goes on the plan, or Steam opens at it.
     The answers lie over the page, so nothing under them moves. -->
<script lang="ts" generics="T extends { name: string }">
  import { fade } from "svelte/transition";
  import { onBack } from "$lib/ui/back";
  import { onPhone } from "$lib/phone";
  import { prefs } from "$lib/prefs.svelte";
  import Cover from "./Cover.svelte";
  import WatchOn from "./WatchOn.svelte";
  import { inPlan, openSteam } from "./open.svelte";
  import { add as planGame } from "./api";
  import { slug } from "./cover-logic";
  import { listsChanged } from "./lists";
  import { Names } from "./names.svelte";
  import { about, source } from "./where-logic";
  import { closes } from "$lib/shell/first.svelte";

  let { page, own = [], onopen }: { page: "home" | "watch" | "read" | "games"; /** what he has himself */ own?: T[]; onopen: (x: T) => void } = $props();
  const T = $derived({ read: { ph: "Find any manga", none: "No manga has this name." }, watch: { ph: "Find any film, series or anime", none: "No title has this name." }, games: { ph: "Find any game", none: "" }, home: { ph: "Find any title", none: "No title has this name." } }[page]);

  const n = new Names(() => (page === "games" ? "" : page));
  let out = $state(false);
  let box = $state<HTMLElement>(), input = $state<HTMLInputElement>();
  const has = $derived.by(() => { const s = slug(n.q); return s.length < 2 ? [] : own.filter((x) => slug(x.name).includes(s)).slice(0, 3); });

  const close = () => { out = false; };
  closes(() => out || n.q, () => { out = false; n.q = ""; n.typed(); });
  $effect(() => (out ? onBack(close) : undefined));
  $effect(() => () => n.stop());
  function typed(at?: number) { out = n.enough; n.typed(at); }

  /** A game goes on the plan under the name he typed. */
  async function wish() {
    const title = n.q.trim();
    n.problem = "";
    try { await planGame("games", title, ""); listsChanged(); } catch (e) { n.problem = String(e); }
  }
  function key(e: KeyboardEvent) {
    if (e.key === "Escape" && !e.defaultPrevented && out) { e.preventDefault(); e.stopPropagation(); close(); input?.focus(); }
  }
  // A press in the list of other ways, which lies on <body>, is not a press outside.
  const away = (e: PointerEvent) => { const t = e.target as Element; if (out && !box?.contains(t) && !t.closest?.(".selmenu")) close(); };
</script>

<svelte:window onpointerdown={away} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="seek" bind:this={box} onkeydown={key}>
  <form class="find" data-tell="Find any title, and the service that has it." onsubmit={(e) => { e.preventDefault(); typed(0); }}>
    <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M7 2.5a4.5 4.5 0 1 0 0 9 4.5 4.5 0 0 0 0-9zM10.4 10.4l3.1 3.1" /></svg>
    <input class="ti" bind:this={input} bind:value={n.q} placeholder={T.ph} aria-label={T.ph} maxlength="100" autocomplete="off" enterkeyhint="search" oninput={() => typed()} onfocus={() => { if (n.hits || n.problem) out = true; }} />
    {#if n.q}<button type="button" class="x" aria-label="Clear" onclick={() => { n.q = ""; typed(); input?.focus(); }}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4.5 4.5l7 7M11.5 4.5l-7 7" /></svg></button>{/if}
  </form>
  {#if out}
    <div class="out float" role="region" aria-label="Found titles" aria-busy={n.busy} in:fade={{ duration: 120 }}>
      {#if n.problem}<p class="say bad" role="alert">{n.problem}</p>{/if}
      {#each has as x (x)}<button class="mine" onclick={() => { close(); onopen(x); }}><span>{x.name}</span><small>{onPhone() && page !== "read" ? "On the PC" : "Yours"}</small></button>{/each}
      {#if page === "games"}
        {@const on = inPlan(n.q.trim(), "game")}
        <div class="game"><b>{n.q.trim()}</b><button class="btn sm" disabled={on} onclick={wish}>{on ? "Planned" : "Add to your plan"}</button><button class="btn sm" onclick={() => openSteam(n.q.trim()).catch((e) => (n.problem = String(e)))}>Steam</button></div>
      {:else if n.hits && !(n.busy && !n.hits.rows.length)}
        {#each n.hits.rows as f (f.id)}
          {@const on = n.added[f.id] === "yes" || inPlan(f.name, f.kind)}
          <article class:old={n.busy}>
            <Cover title={f.name} w={56} like={f.kind} art={n.pics[f.id] ?? ""} />
            <div class="text">
              <h3>{f.name}</h3>
              <p>{about(f)}</p>
            </div>
            <button class="btn sm add" disabled={on || !!n.added[f.id]} aria-label="{on ? "On your plan" : "Add"}: {f.name}" onclick={() => n.add(f)}>{on ? "Planned" : "Add"}</button>
            <div class="way"><WatchOn title={f.name} kind={f.kind} found={f} small /></div>
          </article>
        {:else}<p class="say" role="status">{T.none}</p>{/each}
        {#if n.hits.problem}<p class="say">{n.hits.problem}</p>{/if}
        {#if n.hits.rows.length}<p class="say from">From {n.hits.rows.some((f) => source(f.kind) === "TMDB") ? "AniList, TMDB and JustWatch" : "AniList"}.</p>{/if}
        {#if n.hits.key}<p class="say">Films and series need a free TMDB key. {#if onPhone()}Add it in Settings on the laptop.{:else}<a href="/settings#s-watch">Get the free key</a>{/if}</p>{/if}
        {#if n.hits.rows.length && !prefs.services.length}<p class="say"><a href="/settings#s-watch">Tick your services</a>, and a title opens with one press.</p>{/if}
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
  .ti { flex: 1; min-width: 0; min-height: 42px; padding: 0; border: 0; background: none; box-shadow: none; outline: none; }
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
  .say a { color: var(--ink); text-decoration: underline; text-underline-offset: 3px; text-decoration-color: color-mix(in srgb, currentColor 40%, transparent); }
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
    .say a { display: inline-block; padding: 12px 0; margin: -12px 0; }
  }
</style>

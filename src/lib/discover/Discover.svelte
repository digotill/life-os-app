<!-- Games > Discover: games he might want. One large game on top that changes, then rows, then all the well-known ones by kind.
     A press opens the page of a game in this place. The lists come once a day (discover.rs); the page shows the saved ones and never waits. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { invoke } from "@tauri-apps/api/core";
  import { onDestroy, setContext, tick, untrack } from "svelte";
  import { closes } from "$lib/shell/first.svelte";
  import { leaves } from "$lib/shell/keep.svelte";
  import { leftAt, swap } from "$lib/motion";
  import { onBack } from "$lib/ui/back";
  import { remember, sameOr } from "$lib/remember";
  import { dismiss, offerBack, undo } from "$lib/undo.svelte";
  import { add as planGame, list as planList, remove as unplan } from "$lib/media/api";
  import { slug } from "$lib/media/cover-logic";
  import Find from "$lib/media/Find.svelte";
  import Line from "$lib/media/Line.svelte";
  import { earlyList, firstRead, listsChanged, onLists } from "$lib/media/lists";
  import { near } from "$lib/media/near";
  import { inPlan, openSteam, planned, trailer } from "$lib/media/open.svelte";
  import Shelf from "$lib/media/Shelf.svelte";
  import FreeNow from "./FreeNow.svelte";
  import Full from "./Full.svelte";
  import One from "./One.svelte";
  import Top from "./Top.svelte";
  import { wanted } from "./see.svelte";
  import { kind as ofKind, list, type Game, type View } from "./api";
  import { cost, rowName, ROWS } from "./logic";

  setContext("flat", true); // no card behind the pictures
  type Kept = { view: View | undefined; open: Game | undefined; tag: number; walls: Record<number, Game[]>; no: Record<string, true> };
  const kept: Partial<Kept> = remember<Kept>("discover", (): Kept => ({ view: next ?? view, open, tag, walls, no }));
  let view = $state.raw<View | undefined>(kept.view ?? earlyList<View>("discover"));
  let next: View | undefined; // came while he was looking: it shows when he is back at the top
  let open = $state.raw<Game | undefined>(kept.open), was = 0;
  let no = $state<Record<string, true>>(kept.no ?? {});
  let busy = $state(false), problem = $state("");
  let page = $state<HTMLElement>();
  const main = () => page?.closest("main"), today = $derived(view?.today ?? "2026-01-01");

  // ---- The lists ----
  let gone = false, timer: ReturnType<typeof setTimeout>;
  onDestroy(() => { gone = true; clearTimeout(timer); });
  const free = () => !open && (main()?.scrollTop ?? 0) < 40;
  function show(v: View) {
    if (!view?.top.length || free()) { view = sameOr(view, v); next = undefined; } else next = v;
  }
  async function read(first = false) { const v = await (first ? firstRead("discover", list) : list()); if (!gone) { show(v); busy = v.busy; } }
  /** Asks for the lists of today when they are not here, and looks again until they are. */
  async function fresh() {
    clearTimeout(timer);
    try { busy = await invoke<boolean>("discover_fresh"); problem = ""; } catch (e) { busy = false; problem = String(e); }
    if (busy && !gone) timer = setTimeout(follow, 1500);
  }
  async function follow() {
    await read().catch(() => {});
    if (busy && !gone) timer = setTimeout(follow, view?.made ? 5000 : 1500);
    else if (!gone && !view?.top.length && !problem) problem = "Steam did not answer.";
  }
  /** The saved lists first. When even those do not come, the page says so. */
  const again = (first = false) => read(first).then(fresh, (e) => (problem = String(e)));
  $effect(() => {
    untrack(() => { again(true); if (!planned.games) plans(); });
    return onLists(plans, () => { plans(); if (!busy) void read().catch(() => {}).then(fresh); });
  });
  const turning = new Set<string>(); // games that go on or off the plan right now
  const LATER_SEC = /^(To |Backlog)/;
  const plans = () => planList("games").then((l) => { if (!turning.size) planned.games = l.filter((x) => LATER_SEC.test(x.section)).map((x) => slug(x.title)); }, () => {});

  // ---- One game ----
  let from = $state(false); // Installed led to it, so Back leads there
  $effect(() => { const g = wanted.g; if (g) untrack(() => { wanted.g = undefined; open = g; from = true; was = 0; requestAnimationFrame(() => main()?.scrollTo(0, 0)); }); });
  leaves(() => { from = false; });
  /** Back to Installed first, and then this page stands as it always does. */
  const back = () => { if (from) void goto("/games").then(() => (open = undefined)); else shut(); };
  function see(g: Game) {
    if (!open) was = main()?.scrollTop ?? 0;
    swap(async () => { open = g; await tick(); main()?.scrollTo(0, 0); });
  }
  function shut() {
    const g = open;
    swap(async () => { open = undefined; await tick(); main()?.scrollTo(0, was); if (g) page?.querySelector<HTMLElement>(`[data-game="${g.id}"] .open`)?.focus({ preventScroll: true }); if (next && was < 40) show(next); });
  }
  $effect(() => (open ? onBack(back) : undefined));
  closes(() => open, shut);
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented || !open || trailer.open || document.querySelector("[role=dialog]:not([inert] *)")) return;
    e.preventDefault(); back();
  }

  // ---- What he does ----
  const fails = (e: unknown) => { undo.problem = String(e); };
  /** On the plan, and off it. A line he took off here comes back out of the bin, so what he wrote on it is there again. */
  const off: Record<string, string> = {};
  async function plan(g: Game) {
    const s = slug(g.name), was = planned.games ?? [], on = was.includes(s);
    if (turning.has(s)) return;
    turning.add(s);
    planned.games = on ? was.filter((x) => x !== s) : [...was, s]; // at once
    try {
      if (on) { const e = (await planList("games")).find((x) => LATER_SEC.test(x.section) && slug(x.title) === s); if (e) off[s] = await unplan("games", e); }
      else {
        const kept = off[s];
        delete off[s];
        if (kept && undo.key === kept) dismiss();
        if (!kept || !(await invoke("bin_restore", { kept }).then(() => true, () => false))) await planGame("games", g.name, "");
      }
    } catch (e) { planned.games = on ? [...(planned.games ?? []), s] : (planned.games ?? []).filter((x) => x !== s); fails(e); }
    turning.delete(s);
    listsChanged();
  }
  async function refuse(g: Game, back = !!no[g.id]) {
    const set = (b: boolean) => { if (b) delete no[g.id]; else no[g.id] = true; };
    set(back);
    try { await invoke("foryou_refuse", { title: g.name, kind: "game", back }); if (!back) offerBack("Not for you:", g.name, () => refuse(g, true)); } catch (e) { set(!back); fails(e); }
  }
  async function film(g: Game) { trailer.open = { title: g.name, kind: "game", id: "", link: `https://store.steampowered.com/app/${g.id}/`, film: g.film }; }
  const steam = (g: Game) => openSteam(g.name, `https://store.steampowered.com/app/${g.id}/`).catch(fails);

  // ---- The field, and the kinds ----
  let found = $state.raw<Game[]>([]), asked = "";
  async function find(q: string) { asked = q; const l = q.trim().length < 2 ? [] : await invoke<Game[]>("discover_find", { q }).catch(() => []); if (asked === q) found = l; }
  let tag = $state(kept.tag ?? 0), walls = $state.raw<Record<number, Game[]>>(kept.walls ?? {});
  async function pick(id: number) { tag = id; if (!walls[id]) { const l = await ofKind(id).catch(fails); if (l) walls = { ...walls, [id]: l }; } }
  const wall = $derived(walls[tag]);
</script>

<svelte:window onkeydown={key} />

{#snippet row(cards: Game[] | undefined, id: string, title: string, it?: string)}
  {@const tall = id === "soon"}
  <div class="row" class:tall><Shelf {title} {it} keep="discover-{id}" items={cards} id={(g) => String(g.id)} row wide={tall ? 200 : 340} wait={6}>
    {#snippet tile(g)}<div data-game={g.id}><One {g} row={id} {today} {tall} place={id === "played" ? cards!.indexOf(g) + 1 : 0} off={!!no[g.id]} onopen={() => see(g)} onplan={() => plan(g)} onno={() => refuse(g)} /></div>{/snippet}
  </Shelf></div>
{/snippet}

<h1 class="sr">Discover games</h1>
<div class="discover" bind:this={page}>
  <Line><Find page="games" own={found} said={(g) => cost(g)} onq={find} onopen={(g) => see(g)} /></Line>
  {#if open}
    <!-- one page for all games: one out of "More like it" takes the place of the last, starts at the top, and the way back stays the first one's -->
    <Full g={open} {today} tags={view?.tags ?? {}} was={leftAt()} off={!!no[open.id]} onback={back} onplan={() => plan(open!)} onno={() => refuse(open!)} onfilm={() => film(open!)} onsteam={() => steam(open!)} onfree={() => invoke("open_link", { url: open!.url }).catch(fails)}>
      {#snippet more(cards: Game[])}{@render row(cards.length ? cards : undefined, "more", "More", "like it")}{/snippet}
    </Full>
  {:else if view ? !view.top.length && !view.rows.length : problem}
    <section class="card first" role="status">
      {#if problem}<h2 class="serif-i">No games yet</h2><p>{problem}</p><button class="btn pri" onclick={() => again()}>Try again</button>
      {:else}<h2 class="serif-i">Getting today's games</h2><p>The first time takes about a minute.</p>{/if}
    </section>
    <FreeNow onproblem={fails} />, they do not come from Steam -->
  {:else}
    <Top games={view?.top} {today} still={!!trailer.open} onopen={see} onplan={plan} />
    {#if view}
      {#each view.rows as r (r.id)}{@const [title, it] = rowName(r.id, r.cards[0])}{@render row(r.cards, r.id, title, it)}
        {#if r.id === "cheap"}<FreeNow onproblem={fails} />{/if}
      {/each}
      {#if !view.rows.some((r) => r.id === "cheap")}<FreeNow onproblem={fails} />{/if}
      {#if view.kinds.length}
        <section class="kinds" aria-label="By kind" use:near={() => { if (!tag) void pick(view!.kinds[0].id); }}>
          <h2 class="media-h">By&nbsp;kind</h2>
          <div class="chips" role="radiogroup" aria-label="Kind">{#each view.kinds as k (k.id)}<button class="btn" class:pri={k.id === tag} role="radio" aria-checked={k.id === tag} onclick={() => pick(k.id)}>{k.name}</button>{/each}</div>
          <div class="wall">
            {#key tag}<Shelf title="" keep="discover-kind" items={wall} id={(g) => String(g.id)} wide={300} wait={12}>
              {#snippet tile(g)}<div data-game={g.id}><One {g} row="kind" {today} off={!!no[g.id]} onopen={() => see(g)} onplan={() => plan(g)} onno={() => refuse(g)} /></div>{/snippet}
            </Shelf>{/key}
          </div>
        </section>
      {/if}
      <p class="from">{#if problem}{problem} These are the games of {view.made === view.today ? "today" : "the last time"}.{" "}{/if}From Steam and Epic Games.</p>
    {:else}{#each ["like", "new"] as id (id)}{@render row(undefined, id, ROWS[id][0], ROWS[id][1])}{/each}{/if}
  {/if}
</div>

<style>
  .sr { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .discover :global(.media-h) { font-size: 24px; }
  .discover :global(.media-h .n) { display: none; }
  .discover :global(.hold .skel) { aspect-ratio: 616 / 353; border-radius: 16px; }
  .discover :global(.hold i) { height: 60px; }
  .tall :global(.hold .skel) { aspect-ratio: 2 / 3; }
  .discover :global(.flat) { margin-bottom: 38px; }
  .kinds > h2 { margin: 0 6px 14px; }
  .chips { display: flex; flex-wrap: wrap; gap: 8px; margin: 0 6px 20px; }
  .chips .btn { min-height: 40px; max-width: 100%; font-size: 16px; white-space: normal; overflow-wrap: anywhere; }
  .wall :global(.sh) { display: none; }
  .wall :global(.posters) { grid-template-columns: repeat(auto-fill, minmax(min(100%, var(--col)), 1fr)); }
  .wall { min-height: 420px; }
  .first { display: grid; justify-items: start; gap: 8px; max-width: 520px; padding: 26px 28px 28px; }
  .first h2 { margin: 0; font-size: 44px; line-height: 1.1; }
  .first p { margin: 0 0 10px; font-size: 18px; color: var(--ink-soft); }
  .from { margin: 0 6px 20px; font-size: 15.5px; color: var(--ink-soft); }
  @media (max-width: 720px) { .discover :global(.media-h) { font-size: 20px; } .chips .btn { min-height: 44px; } .discover :global(.flat) { margin-bottom: 28px; } }
</style>

<!-- Every statement that Life OS has, each account for itself, the newest first. A press shows its pages; where Windows cannot draw them, its
     payments. One that Life OS keeps can go; one in the Money folder stays. -->
<script lang="ts">
  import { fade, scale } from "svelte/transition";
  import { onBack } from "$lib/ui/back";
  import { dialog } from "$lib/media/dialog";
  import { portal } from "$lib/media/portal";
  import * as api from "./money";
  import { dayLong, dayShort } from "./dates";
  import { money, pounds } from "./money-logic";
  import type { Paper } from "./papers";
  import type { Statement } from "./statement";

  let { list, today, back, load, onadd, onclose }: { list: Paper[] | null; today: string; back: () => HTMLElement | null | undefined; load: () => Promise<unknown>; onadd: () => void; onclose: () => void } = $props();

  // Not what is no statement in the Money folder, and one that lies there twice shows once.
  const same = (p: Paper) => p.fact?.to ? JSON.stringify([p.fact.account, p.fact.from, p.fact.to, p.fact.end, p.fact.lines]) : p.id;
  const shown = $derived([...new Map((list ?? []).filter((p) => p.kept || !p.fact?.bad).toReversed().map((p) => [same(p), p])).values()]);
  const groups = $derived([...Map.groupBy(shown.toSorted((a, b) => ((a.fact?.to || a.name) < (b.fact?.to || b.name) ? 1 : -1)), (p) => p.fact?.account || (p.fact?.bad ? "Cannot be read" : "No account on it"))]);
  const days = (p: Paper) => (p.fact?.to ? `${dayLong(p.fact.from, today)} to ${dayLong(p.fact.to, today)}` : p.name);
  let problem = $state("");
  let going = false;
  async function drop(p: Paper) { if (going) return; going = true; try { problem = ""; await api.dropPaper(p); if (open?.id === p.id) shut(); } catch (e) { problem = String(e); } await load(); going = false; }

  // ---- One of them ----
  let open = $state.raw<Paper | null>(null), pages = $state<string[]>([]), of = $state(0), got = $state.raw<Statement | null>(null), waits = $state(false);
  let turn = 0, body = $state<HTMLElement>();
  function shut() { turn++; for (const u of pages) URL.revokeObjectURL(u); [open, pages, of, got, waits] = [null, [], 0, null, false]; }
  async function show(p: Paper) {
    shut();
    const mine = turn;
    [open, waits, problem] = [p, true, ""];
    body?.scrollTo({ top: 0 });
    try {
      if (!/\.pdf$/i.test(p.name)) throw "a list";
      const n = await api.paperPages(p.id);
      if (mine !== turn) return;
      of = n;
      for (let i = 0; i < n; i++) { // the first page shows while the others are drawn
        const u = URL.createObjectURL(new Blob([await api.paperPage(p.id, i, 1100)], { type: "image/png" }));
        if (mine !== turn) { URL.revokeObjectURL(u); return; }
        pages = [...pages, u];
        waits = false;
      }
    } catch {
      try {
        const { readFile, unpack } = await import("./file"), s = await readFile(p.name, unpack(await api.readPaper(p.id)));
        if (mine === turn) got = s;
      } catch (e) { if (mine === turn) problem = typeof e === "string" ? e : "This file cannot be read. It may be broken."; }
    }
    if (mine === turn) waits = false;
  }
  $effect(() => shut);
  const key = (e: KeyboardEvent) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); if (open) shut(); else onclose(); } };
  $effect(() => onBack(() => { if (open) { shut(); return false; } onclose(); }));
</script>

<svelte:window onkeydowncapture={key} />

<div class="scrim" use:portal transition:fade={{ duration: 140 }} role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="papers float" role="dialog" aria-modal="true" aria-label="Statements" use:dialog={back} in:scale={{ start: 0.97, duration: 180 }}>
    <header>
      {#if open}<button class="btn sm" onclick={shut}>Back</button><h2 class="one">{days(open)}</h2>{:else}<h2>Statements</h2>{/if}
      <button class="btn sm" onclick={onclose}>Close</button>
    </header>
    <div class="body scrolls" bind:this={body}>
      {#if open}
        {#each pages as u, i (u)}<img src={u} alt="Page {i + 1} of {of}" />{/each}
        {#if waits || (pages.length && pages.length < of)}<p class="say" role="status">Opening…</p>{/if}
        {#if got}
          <p class="say">{got.lines.length} payments{open.fact?.end != null ? `, ${money(open.fact.end)} at the end` : ""}.</p>
          {#each got.lines as l, i (i)}<div class="row"><span class="d">{dayShort(l.date, today)}</span><b>{l.desc}</b><span class="amt" class:into={l.amount > 0}>{pounds(l.amount, 2)}</span></div>{/each}
        {/if}
      {:else if list && !shown.length}<p class="say">No statement yet. The ones you add stand here, as your bank made them.</p>
      {:else}
        {#each groups as [account, all] (account)}
          <section aria-label={account}>
            <h3>{account}<span>{all.length}</span></h3>
            {#each all as p (p.id)}
              <div class="row file">
                <button class="go" onclick={() => show(p)}><b>{days(p)}</b>{#if p.fact?.end != null}<small>{money(p.fact.end)} at the end</small>{:else if p.fact?.to}<small>{p.name}</small>{/if}</button>
                {#if p.kept}<button class="btn sm" aria-label="Delete {p.name}" onclick={() => drop(p)}>Delete</button>{/if}
              </div>
            {/each}
          </section>
        {/each}
      {/if}
    </div>
    {#if problem}<p class="say bad" role="alert">{problem}</p>{/if}
    {#if !open}<footer><button class="btn pri" onclick={onadd}>Add a statement</button></footer>{/if}
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; }
  .papers { display: flex; flex-direction: column; width: min(760px, calc(100vw - 64px)); max-height: 84vh; padding: 22px 26px; --edge: 26px; border-radius: 22px; }
  header { display: flex; align-items: center; gap: 12px; margin-bottom: 10px; }
  h2 { flex: 1; min-width: 0; margin: 0; font-size: 24px; font-weight: 700; letter-spacing: -0.02em; }
  h2.one { font-size: 17px; }
  h3 { display: flex; gap: 8px; margin: 0 0 4px; font-size: 15px; font-weight: 650; overflow-wrap: anywhere; }
  h3 span { font-weight: 400; color: var(--ink-soft); }
  section + section { margin-top: 20px; }
  .body { min-height: 0; overflow-y: auto; }
  img { display: block; width: 100%; border-radius: 10px; background: #fff; }
  img + img { margin-top: 12px; }
  .row { display: flex; align-items: center; gap: 12px; min-height: 46px; padding: 5px 0; border-top: 1px solid var(--card-line); }
  .row b { flex: 1; min-width: 0; font-size: 14.5px; font-weight: 600; overflow-wrap: anywhere; }
  .d { flex: none; width: 58px; font-size: 13px; color: var(--ink-soft); }
  .amt { flex: none; font-weight: 600; font-variant-numeric: tabular-nums; }
  .into { color: var(--good); }
  .go { display: flex; flex-wrap: wrap; align-items: baseline; gap: 2px 12px; flex: 1; min-width: 0; margin: 0 -10px; padding: 9px 10px; border-radius: 12px; text-align: left; }
  .go:hover { background: var(--hover); }
  .file { padding: 0; }
  small { font-size: 13px; color: var(--ink-soft); }
  .say { margin: 0; padding: 4px 0 10px; font-size: 14px; line-height: 1.45; color: var(--ink-soft); }
  footer { padding-top: 16px; }
  @media (max-width: 720px) {
    .scrim { place-items: end stretch; }
    .papers { width: 100%; max-height: calc(100dvh - 48px); padding: 20px 16px max(20px, env(safe-area-inset-bottom, 0px)); --edge: 16px; border-radius: 28px 28px 0 0; }
    .papers :global(.btn), .go { min-height: 44px; }
  }
</style>

<!-- The list of an album: one row for each thing. Drag a row by its handle, or hold Alt and press Up or Down on it. -->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import { flip } from "svelte/animate";
  import { openLink } from "$lib/home/home";
  import { shopOf } from "$lib/home/home-logic";
  import Lots from "$lib/ui/Lots.svelte";
  import { SIZE } from "$lib/ui/lots";
  import { buzz } from "$lib/ui/touch";
  import Pic from "./Pic.svelte";
  import { shop } from "./shop.svelte";
  import { moved, priced, since, type Album, type Thing } from "./shop-logic";

  let { list, role = "", open, wide = false, order = true, onopen, onmove, ongot, under }: {
    list: Thing[]; role?: Album["role"]; open: string; /** the open one stands beside the list */ wide?: boolean; order?: boolean;
    onopen: (id: string) => void; onmove?: (id: string, to: number) => void; ongot?: (t: Thing) => void; under?: Snippet<[Thing]>;
  } = $props();

  // While one is dragged the order lives here, and it is saved once, when it is let go.
  let box = $state<HTMLElement>();
  let live = $state.raw<string[] | null>(null);
  let drag = $state("");
  let dy = $state(0);
  let py = 0, grabAt = 0;
  const ids = $derived(list.map((t) => t.id));
  const shown = $derived(live ? live.map((id) => list.find((t) => t.id === id)!).filter(Boolean) : list);
  const rows = () => [...(box?.querySelectorAll<HTMLElement>("[data-row]") ?? [])];
  function follow() {
    const all = rows(), el = all.find((r) => r.dataset.row === drag), end = all.at(-1);
    if (el && end) dy = Math.min(Math.max(py - grabAt, all[0].offsetTop), end.offsetTop + end.offsetHeight - el.offsetHeight) - el.offsetTop;
  }
  function grab(e: PointerEvent, id: string) {
    if (e.button !== 0 || !box || drag) return;
    if (e.pointerType === "touch") buzz();
    if (!wide) onopen(""); // an open row is too tall to carry
    live = [...ids];
    drag = id;
    py = e.clientY - box.getBoundingClientRect().top;
    grabAt = py - (rows().find((r) => r.dataset.row === id)?.offsetTop ?? 0);
    dy = 0;
    for (const [t, f] of EVENTS) window.addEventListener(t, f as EventListener);
  }
  function over(e: PointerEvent) {
    if (!drag || !box || !live) return;
    py = e.clientY - box.getBoundingClientRect().top;
    const from = live.indexOf(drag), above = rows().findLast((r) => r.dataset.row !== drag && py > r.offsetTop + r.offsetHeight / 2), at = +(above?.dataset.at ?? -1), to = at < from ? at + 1 : at;
    follow();
    if (to !== from) { live = moved(live, from, to); tick().then(follow); }
  }
  function end(keep: boolean) {
    for (const [t, f] of EVENTS) window.removeEventListener(t, f as EventListener);
    const id = drag, to = live?.indexOf(id) ?? -1;
    drag = "";
    dy = 0;
    if (keep && id && to >= 0 && to !== ids.indexOf(id)) onmove?.(id, to);
    live = null;
  }
  const drop = () => end(true), stop = () => end(false), esc = (e: KeyboardEvent) => { if (e.key === "Escape") { e.preventDefault(); stop(); } };
  const EVENTS = [["pointermove", over], ["pointerup", drop], ["pointercancel", stop], ["blur", stop], ["keydown", esc]] as const;
  function nudge(e: KeyboardEvent, id: string) {
    if (!e.altKey || (e.key !== "ArrowUp" && e.key !== "ArrowDown")) return;
    e.preventDefault();
    const i = ids.indexOf(id), to = i + (e.key === "ArrowUp" ? -1 : 1), grip = e.currentTarget as HTMLElement;
    if (to < 0 || to >= ids.length) return;
    onmove?.(id, to);
    tick().then(() => (grip.isConnected ? grip : box?.querySelector<HTMLElement>(`[data-row="${CSS.escape(id)}"] .grip`))?.focus()); // a button that moves in the page lets go of the keyboard, and in a long list it is made anew
  }
</script>

{#snippet what(t: Thing)}
  {@const asking = shop.reading.has(t.id)}
  <div class="row">
    {#if order}
      <button class="grip" aria-label="Move {t.name}. Hold Alt and press Up or Down" onpointerdown={(e) => grab(e, t.id)} onkeydown={(e) => nudge(e, t.id)}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 4h6M5 8h6M5 12h6" /></svg>
      </button>
    {/if}
    <span class="jw art-host"><Pic name={t.name} photo={t.photo} {role} /></span>
    <div class="tx">
      <span class="top">
        <button class="nm" aria-expanded={wide ? undefined : open === t.id} aria-current={wide && open === t.id ? "true" : undefined} onclick={() => onopen(open === t.id && !wide ? "" : t.id)}>{t.name}</button>
        {#if t.why}<span class="why">{t.why}</span>{/if}
      </span>
      <span class="meta">
        {#if t.link}<button class="shop" aria-label="Open the shop {shopOf(t.link)}" onclick={() => openLink(t.link).catch((e) => (shop.problem = String(e)))}><span>{shopOf(t.link)}</span><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M7 3H3.5v9.5H13V9M9.5 2.5H13.5V6.5M13 3 7.5 8.5" /></svg></button>{/if}
        {#if asking}<span role="status">Asking the shop…</span>
        {:else if t.unnamed && t.link}<span class="calm">The shop does not say what it is. Type its name, or paste a picture.</span>
        {:else if since(t)}<span>{since(t)}</span>{/if}
      </span>
    </div>
    {#if t.price}<span class="price">{priced(t.price)}</span>{/if}
    {#if ongot}<button class="btn sm got" aria-label="Bought: {t.name}" onclick={() => ongot(t)}>Bought</button>{/if}
  </div>
  {@render under?.(t)}
{/snippet}

<div class="things pane bare" role="list" bind:this={box}>
  {#if shown.length > SIZE}
    <Lots list={shown} key={(t) => t.id} tall={89} want={[drag, open].filter(Boolean).map((id) => shown.findIndex((t) => t.id === id))}>
      {#snippet row(t, i)}
        <div class="one" data-row={t.id} data-at={i} role="listitem" class:drag={drag === t.id} class:on={open === t.id} style:transform={drag === t.id ? `translateY(${dy}px)` : null}>{@render what(t)}</div>
      {/snippet}
    </Lots>
  {:else}
    {#each shown as t, i (t.id)}
      <div class="one" data-row={t.id} data-at={i} role="listitem" class:drag={drag === t.id} class:on={open === t.id} style:transform={drag === t.id ? `translateY(${dy}px)` : null} animate:flip={{ duration: drag === t.id ? 0 : 240 }}>{@render what(t)}</div>
    {/each}
  {/if}
</div>

<style>
  .things { position: relative; }
  .one { position: relative; border-top: 1px solid var(--card-line); transition: background-color 150ms var(--ease-out), box-shadow 150ms var(--ease-out); }
  .one[data-at="0"] { border-top-color: transparent; }
  .one.drag { z-index: 2; border-radius: 18px; border-color: transparent; background: var(--glass-solid); box-shadow: var(--shadow-float); }
  .row { position: relative; display: grid; grid-template-columns: auto 64px minmax(0, 1fr) auto auto; align-items: center; gap: 0 16px; min-height: 88px; padding: 10px 4px 10px 0; }
  .row:not(:has(.grip)) { grid-template-columns: 64px minmax(0, 1fr) auto auto; }
  .grip { flex: none; display: grid; place-items: center; width: 28px; height: 44px; margin-right: -10px; padding: 0; border-radius: 8px; color: var(--ink-faint); cursor: grab; touch-action: none; opacity: 0; transition: opacity 150ms var(--ease-out); }
  .grip:active { cursor: grabbing; }
  .grip svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; }
  .row:hover .grip, .grip:focus-visible, .drag .grip { opacity: 1; }
  .jw { position: relative; display: block; width: 64px; height: 64px; border-radius: 16px; overflow: hidden; background: var(--hover); }
  .tx { min-width: 0; display: grid; gap: 3px; }
  .top { display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 12px; min-width: 0; }
  .nm { padding: 0; min-width: 0; text-align: left; font-size: 17.5px; font-weight: 700; line-height: 1.25; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; overflow: hidden; }
  .nm::after { content: ""; position: absolute; inset: 0; border-radius: 16px; } /* the whole row opens it, what else can be pressed lies over it */
  .on .nm { color: var(--accent); }
  .why { min-width: 0; font-size: 14.5px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .meta { display: flex; flex-wrap: wrap; align-items: center; gap: 0 14px; min-width: 0; font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .shop { position: relative; z-index: 1; display: inline-flex; align-items: center; gap: 5px; min-width: 0; min-height: 24px; padding: 0; color: var(--ink-soft); }
  .shop span { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .shop svg { flex: none; width: 12px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .price { min-width: 72px; text-align: right; font-family: var(--serif); font-size-adjust: none; font-size: 25px; line-height: 1.1; font-variant-numeric: tabular-nums; white-space: nowrap; }
  .grip, .got { position: relative; z-index: 1; }
  .got { min-height: 34px; padding: 4px 14px; font-size: 14px; grid-column: -2; }
  .price { grid-column: -3; }
  @media (hover: hover) and (pointer: fine) { .shop:hover { color: var(--accent); } .row:hover .nm { color: var(--accent); } }
  @media (hover: none) { .grip { opacity: 1; } }
  @media (max-width: 720px) {
    .row, .row:not(:has(.grip)) { grid-template-columns: 60px minmax(0, 1fr) auto; gap: 2px 14px; padding: 12px 0; }
    .jw { grid-row: 1 / 3; align-self: start; width: 60px; height: 60px; border-radius: 14px; }
    .tx { grid-column: 2; }
    .grip { opacity: 1; grid-column: 3; grid-row: 1; width: 44px; margin: 0 -10px 0 0; align-self: start; justify-self: end; }
    .nm { font-size: 16px; -webkit-line-clamp: 5; line-clamp: 5; }
    .shop { min-height: 32px; }
    .price { grid-column: 3; grid-row: 2; min-width: 0; align-self: end; font-size: 22px; }
    .got { display: none; } /* it stands in the open row, 44 px high */
  }
</style>

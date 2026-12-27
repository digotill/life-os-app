<!-- Every game on this computer in one list, with a field that finds one and three orders. At its foot stand the plan, the picks, the scores
     and the time played. Up and Down go through it. -->
<script lang="ts" generics="Mine extends Game & { time?: Played }">
  import AppIcon from "$lib/pc/AppIcon.svelte";
  import { launcher } from "$lib/pc/app-rows";
  import Segmented from "$lib/settings/Segmented.svelte";
  import { tick, type Snippet } from "svelte";
  import Cover from "./Cover.svelte";
  import { posterOf } from "./covers.svelte";
  import type { Game } from "./Installed.svelte";
  import SearchField from "./SearchField.svelte";
  import type { Played } from "./Time.svelte";
  import { lastDay, shortHours, type By } from "./games-logic";
  import { url } from "./library";
  import { near } from "./near";

  let { list, at, q = $bindable(), by, onby, oncovers, onpick, moves, counted, wait, none, empty, foot }: {
    /** what the field left, undefined while it is read */ list: Mine[] | undefined; /** the chosen one */ at: Mine | undefined; q: string; by: By; onby: (v: By) => void; oncovers: () => void; onpick: (g: Mine) => void;
    /** the arrow keys choose too: its page stands beside the list */ moves: boolean; /** the time played is counted, or was */ counted: boolean; /** how many there were last time */ wait: number; /** nothing on this PC */ none: boolean; empty: string; foot: Snippet;
  } = $props();
  const idOf = (g: Mine) => g.source + g.id;
  let shown = $state(40), box = $state<HTMLElement>();
  const index = $derived(at && list ? list.findIndex((g) => idOf(g) === idOf(at)) : -1), first = $derived(Math.max(0, index));
  const row = (i: number) => box?.querySelectorAll<HTMLElement>("li > button")[i];
  /** Shows the row of the chosen one. */
  export async function reveal(focus = false) {
    if (index < 0) return;
    shown = Math.max(shown, index + 20);
    await tick();
    row(index)?.scrollIntoView({ block: "nearest" });
    if (focus) row(index)?.focus({ preventScroll: true });
  }
  async function key(e: KeyboardEvent) {
    const t = e.target as HTMLElement, field = t.matches("input"), here = field ? -1 : [...box!.querySelectorAll("li > button")].indexOf(t);
    if (!list?.length || e.ctrlKey || e.altKey || e.shiftKey || (!field && here < 0)) return;
    const page = Math.max(1, Math.floor(box!.clientHeight / 56) - 1);
    const to = field ? { ArrowDown: moves && index >= 0 && !q ? Math.min(index + 1, list.length - 1) : 0 }[e.key] : { ArrowDown: here + 1, ArrowUp: here - 1, Home: 0, End: list.length - 1, PageDown: here + page, PageUp: here - page }[e.key];
    if (to === undefined) return;
    e.preventDefault();
    const i = Math.max(0, Math.min(list.length - 1, to));
    shown = Math.max(shown, i + 20);
    if (moves) onpick(list[i]);
    await tick();
    row(i)?.focus({ preventScroll: true });
    row(i)?.scrollIntoView({ block: "nearest" });
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="card games" data-tell="Every game on this PC; press one to see its page." aria-label="Games" onkeydown={key}>
  <div class="top">
    <SearchField bind:q hint="Find a game" label="Find a game" onenter={() => list?.[0] && onpick(list[0])} />
    <div class="order">
      <Segmented label="Order" value={by} options={[{ v: "played", label: "Played" }, { v: "time", label: "Time" }, { v: "name", label: "Name" }]} onchange={onby} />
      <button class="btn grid" aria-label="Show covers" onclick={oncovers}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M2.8 2.8h4v4h-4zM9.2 2.8h4v4h-4zM2.8 9.2h4v4h-4zM9.2 9.2h4v4h-4z" /></svg></button>
    </div>
  </div>
  {#if list?.length}
    <ul class="nobar" bind:this={box}>
      {#each list.slice(0, shown) as g, i (idOf(g))}
        {@const pic = posterOf(g.name) || (g.art ? url(g.art) : "")}
        <li><button class:on={moves && i === index} aria-current={moves && i === index ? "true" : undefined} tabindex={i === first ? 0 : -1} onclick={() => onpick(g)}>
          <span class="pic">{#if pic}<Cover title={g.name} kind="game" w={44} art={g.art ? url(g.art) : ""} steam={g.source === "steam" ? g.id : ""} />{:else}<AppIcon id={g.app} name={g.name} icon={g.icon} px={40} />{/if}</span>
          <span class="text"><b>{g.name}</b><small>{g.time ? lastDay(g.time.last) : counted ? "Not played yet" : launcher(g.source)}</small></span>
          {#if i === shown - 12 && list.length > shown}<i class="more" use:near={() => (shown += 40)}></i>{/if}
          {#if g.time}<span class="h">{shortHours(g.time.total)}</span>{/if}
        </button></li>
      {/each}
    </ul>
  {:else if list}<p class="empty" role="status">{none ? empty : "No game with that name."}</p>
  {:else}
    <ul class="nobar" aria-busy="true">{#each { length: Math.min(14, wait || 6) } as _, i (i)}<li class="hold" data-skel aria-hidden="true"><i class="skel pic"></i><span class="text"><i class="skel" style:width="{[62, 48, 74, 55][i % 4]}%"></i><i class="skel" style:width="34%"></i></span></li>{/each}</ul>
  {/if}
  <div class="foot">{@render foot()}</div>
</section>

<style>
  .games { display: flex; flex-direction: column; min-height: 0; padding: 14px 0 0; }
  .top { flex: none; display: grid; gap: 10px; padding: 0 14px 8px; }
  .top :global(.find) { flex: none; min-height: 42px; background: var(--hover); border-color: transparent; }
  .order { display: flex; align-items: center; gap: 8px; }
  .order > :global(.seg) { flex: 1; }
  .order > :global(.seg button) { padding-inline: 6px; }
  .grid { flex: none; width: 36px; height: 36px; min-height: 0; padding: 0; border-radius: 50%; }
  .grid svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linejoin: round; }
  ul { flex: 1; min-height: 0; margin: 0; padding: 2px 10px 12px; list-style: none; overflow-y: auto; overscroll-behavior: contain; }
  li button, .hold { display: grid; grid-template-columns: 44px minmax(0, 1fr) auto; gap: 12px; align-items: center; width: 100%; min-height: 56px; padding: 6px 12px 6px 7px; border-radius: 15px; text-align: left; }
  li button:focus-visible { outline-offset: -2px; }
  .pic { display: grid; place-items: center; width: 44px; height: 44px; border-radius: 11px; overflow: hidden; }
  .pic :global(.cover) { border-radius: 0; box-shadow: none; }
  .text { min-width: 0; }
  b { display: block; font-size: 16px; font-weight: 700; line-height: 1.25; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  small { display: block; min-height: 1lh; font-size: 13.5px; line-height: 1.3; color: var(--ink-soft); }
  .h { font-size: 15px; font-weight: 700; white-space: nowrap; font-variant-numeric: tabular-nums; }
  .on { background: var(--accent); color: var(--accent-ink); --focus: var(--accent-ink); }
  .on small { color: inherit; opacity: 0.85; }
  .on .pic :global(.sign) { color: inherit; }
  @media (hover: hover) and (pointer: fine) { li button:not(.on):hover { background: var(--hover); } }
  .hold .text .skel { display: block; height: 11px; margin: 5px 0; border-radius: 999px; }
  li { position: relative; }
  .more { position: absolute; top: 0; left: 0; width: 1px; height: 600px; pointer-events: none; } /* over the last rows, so a jump to the end meets it too */
  .empty { flex: 1; margin: 0; padding: 12px 20px; color: var(--ink-soft); text-wrap: pretty; }
  .foot { flex: none; display: grid; grid-template-columns: 1fr 1fr; gap: 2px; padding: 8px 10px 10px; border-top: 1px solid var(--card-line); }
  .foot :global(> button) { min-height: 38px; padding: 6px 12px; border-radius: 13px; text-align: left; font-size: 14.5px; font-weight: 600; color: var(--ink-soft); }
  .foot :global(> button[aria-pressed="true"]) { background: var(--accent-tint); color: var(--ink); }
  @media (hover: hover) and (pointer: fine) { .foot :global(> button:hover) { background: var(--hover); color: var(--ink); } }
  @media (max-width: 720px) {
    .grid { width: 44px; height: 44px; }
    ul { overflow: visible; }
    .foot :global(> button) { min-height: 46px; }
  }
</style>

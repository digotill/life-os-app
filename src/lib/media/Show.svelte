<!-- One show, manga or comic: its cover, how far you are, and every episode or chapter. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Entry, Group } from "./library";
  import { prog } from "./progress.svelte";
  import { resumeIndex } from "./lib-logic";
  import { inner } from "./dialog";
  import { stoodOpen } from "./case";
  import { leftAt } from "$lib/motion";
  import Cover from "./Cover.svelte";
  import WatchOn from "./WatchOn.svelte";
  import Meter from "$lib/viz/Meter.svelte";

  let { group, kind, unit, done, label, onback, onplay, onhistory, tools, row, off = () => false, note = "" }: {
    group: Group; kind: string; unit: "episode" | "chapter"; /** Watched or Read */ done: string; label: (e: Entry) => string;
    onback: () => void; onplay: (n: number) => void; onhistory: () => void;
    tools?: Snippet; row?: Snippet<[Entry]>; /** cannot be opened */ off?: (e: Entry) => boolean; note?: string;
  } = $props();
  const items = $derived(group.items);
  const n = $derived(items.filter((e) => prog.map[e.rel]?.done).length);
  const next = $derived(resumeIndex(items, prog.map, unit === "chapter" ? 2 : 5, (e) => !off(e)));
  const over = $derived(items.length > 0 && n === items.length);
  const fresh = $derived(!items.some((e) => prog.map[e.rel]));
</script>

<section class="show" data-tell="Its episodes or chapters; press one to open it." use:inner={{ was: leftAt(), grow: `cover:${group.name}` }} aria-label={group.name}>
  <div class="hero">
    <div class="cov" data-grow="cover:{group.name}" use:stoodOpen><Cover title={group.name} {kind} fill onopen={() => !off(items[next]) && onplay(next)} /></div>
    <div class="who" data-line>
      <button class="btn sm back" onclick={onback}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>
      <h2>{group.name}</h2>
      <p>{n} of {items.length} {unit}{items.length === 1 ? "" : "s"} {done.toLowerCase()}</p>
      <div class="met"><Meter value={items.length ? n / items.length : 0} height={6} label="{n} of {items.length} {done.toLowerCase()}" /></div>
      <div class="acts">
        <button class="btn pri" data-opens onclick={() => onplay(next)}>{fresh ? "Start" : over ? (unit === "chapter" ? "Read again" : "Watch again") : "Continue"}</button>
        <button class="btn" onclick={onhistory}>Mark as {done.toLowerCase()}</button>
        {@render tools?.()}
      </div>
      {#if note}<p class="hint">{note}</p>{/if}
      <div class="on"><WatchOn title={group.name} {kind} quiet /></div>
    </div>
  </div>
  <div class="card eps">
    {#each items as e, i (e.rel)}
      {#if items[i - 1]?.sub !== e.sub && e.sub}<h3>{e.sub}</h3>{/if}
      <div class="row">
        <button class="play" disabled={off(e)} onclick={() => onplay(i)}>
          <span class="name">{e.name}</span>
          <span class="state" class:done={prog.map[e.rel]?.done}>{label(e)}</span>
        </button>
        {@render row?.(e)}
      </div>
    {/each}
  </div>
</section>

<style>
  .show { margin-bottom: 34px; animation: rise 300ms var(--ease-out) backwards; }
  .hero { display: flex; gap: 28px; align-items: flex-end; margin-bottom: 20px; }
  .cov { position: relative; flex: none; width: 190px; margin-right: 14px; } /* the room of its spine: it stands open (case.ts) */
  .who { flex: 1; min-width: 0; padding-bottom: 4px; }
  .back { margin-bottom: 14px; }
  h2 { margin: 0; font-family: var(--serif); font-style: italic; font-weight: 400; font-size-adjust: none; font-size: 44px; line-height: 1.08; color: var(--accent); overflow-wrap: anywhere; }
  p { margin: 6px 0 10px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .met { max-width: 340px; }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 16px; }
  .on { margin-top: 12px; }
  .hint { margin: 10px 0 0; font-size: 13px; }
  .eps { padding: 10px 22px 14px; }
  h3 { margin: 16px 0 4px; font-size: 13px; font-weight: 600; letter-spacing: 0.06em; text-transform: uppercase; color: var(--eyebrow); }
  .row { display: flex; align-items: center; gap: 10px; min-height: 46px; border-bottom: 1px solid var(--card-line); }
  .row:last-child { border-bottom: 0; }
  .play { flex: 1; min-width: 0; display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 40px; padding: 0; text-align: left; }
  .play:disabled { opacity: 0.6; cursor: default; }
  .name { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 16px; }
  .state { flex: none; font-size: 13px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .state.done { color: var(--good); }
  @media (max-width: 720px) {
    /* The buttons take the whole width under the cover, so they need two lines and not three. */
    .hero { display: grid; align-items: start; grid-template: repeat(4, auto) minmax(0, 1fr) / 112px minmax(0, 1fr); gap: 0 16px; }
    .cov { grid-row: 1 / span 5; width: 112px; margin: 0; }
    .who { display: contents; }
    .back { justify-self: start; }
    .acts, .hint { grid-column: 1 / -1; }
    h2 { font-size: 28px; }
    .on { grid-column: 1 / -1; } /* under the cover too */
    .eps { padding: 6px 14px 10px; }
    .play { min-height: 48px; }
  }
</style>

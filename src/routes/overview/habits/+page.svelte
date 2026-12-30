<!-- Habits: the list in habits.md, each day's ticks in that day's file under ## Habits.
     A row is one thread of beads, a bead for each day: 25 weeks in bows (strand.ts), then the last seven days, large and to tick.
     Remove takes only its line out of habits.md: the ticks stay in the days, so Undo brings all of it back. -->
<script lang="ts">
  import { tick } from "svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { tip } from "$lib/viz/tip";
  import { opensOnNew } from "$lib/shell/new.svelte";
  import { fmtDate } from "$lib/fmt";
  import { takeFocus } from "$lib/run";
  import Unsaved from "$lib/Unsaved.svelte";
  import { keepFresh } from "$lib/lists.svelte";
  import { habitList as habits } from "$lib/plan-lists.svelte";
  import { monday, plus, parse, spares, strengths, total, ticked } from "$lib/plan-logic";
  import { lows } from "$lib/overview/low.svelte";
  import Rename from "$lib/media/Rename.svelte";
  import HabitWeek from "$lib/overview/HabitWeek.svelte";
  import { BOW, HIGH, TAIL, bead, bows, nearest, strand, wordOf } from "$lib/overview/strand";

  const colors = ["var(--ring-1)", "var(--ring-2)", "var(--ring-3)", "var(--ring-4)", "var(--ring-5)", "var(--ring-6)"];

  keepFresh(habits);
  keepFresh(lows);
  const list = $derived(habits.shown.list);
  const ticks = $derived(habits.shown.ticks);
  const today = $derived(habits.today);
  const draft = habits.draft;
  let shift = $state(0); // weeks back from the last seven days
  let making = $state(!!draft.text); // words that were typed before the page went away
  opensOnNew(() => (making = true));

  const end = $derived(plus(today, shift * 7)); // the day of the last bead
  const days = $derived(Array.from({ length: 7 }, (_, i) => plus(end, i - 6)));
  const low = $derived(lows.shown);
  const done = $derived(list.filter((h) => ticked(ticks, today, h)).length);
  const lines = $derived(list.map((h) => strengths(ticks, h, today, low)));
  const label = (d: string, o: Intl.DateTimeFormatOptions) => fmtDate(parse(d), o);
  const longDay = (d: string) => label(d, { weekday: "short", day: "numeric", month: "short" });

  // The weeks before: as many as fit, 25 at most. The width comes from the row of the months, which is as wide as each strand.
  let room = $state.raw<DOMRectReadOnly>();
  const weeks = $derived(bows(room?.width ?? 700));
  const before = $derived(Array.from({ length: weeks * 7 }, (_, i) => plus(end, i - 6 - weeks * 7)));
  const wide = $derived(weeks * BOW + TAIL);
  const began = $derived.by(() => {
    const first: Record<string, string> = {}, all = Object.keys(ticks).sort();
    for (const h of list) first[h] = all.find((d) => ticked(ticks, d, h)) ?? "";
    return first;
  });
  const paid = $derived(list.map((h) => spares(ticks, h, today, low)));
  const strands = $derived(list.map((h, r) => strand(before, (d) => ticked(ticks, d, h), began[h], paid[r])));
  /** Said only when one is used: what is left of the two spare days of this week. */
  const leftOf = (r: number) => { const n = [...paid[r]].filter((d) => d >= monday(today)).length; return shift || !n ? "" : n === 1 ? "1 spare day left" : "spare days used"; };
  // The name of a month stands over the week it begins in, when the next one leaves it room.
  const months = $derived(before.flatMap((d, i) => (d.endsWith("-01") ? [{ k: Math.floor(i / 7), name: label(d, { month: "short" }) }] : [])));

  // The day under the mouse: one mark that goes from bead to bead.
  let at = $state<{ row: number; i: number } | null>(null);
  const said = (h: string, d: string, spare: boolean) => `${longDay(d)}: ${ticked(ticks, d, h) ? "done" : d === today ? "not yet" : low[d] ? "a lighter day" : spare ? "a spare day" : !began[h] || d < began[h] ? "before it began" : "not done"}`;
  function look(e: PointerEvent, row: number) {
    const r = (e.currentTarget as Element).getBoundingClientRect(), k = wide / r.width;
    at = { row, i: nearest((e.clientX - r.left) * k, ((e.clientY - r.top) / r.height) * HIGH, before.length) };
  }

  function make(e: SubmitEvent) {
    e.preventDefault();
    if (!draft.text.trim()) return;
    making = false;
    habits.add(draft.take().text);
  }
  /** One place up or down. The button that was pressed keeps the focus, at the end of the list the other one takes it. */
  function shove(h: string, by: 1 | -1, on: HTMLButtonElement) {
    void habits.move(h, by);
    tick().then(() => (on.disabled ? on.parentElement!.querySelector<HTMLElement>("button:not(:disabled)") : on)?.focus());
  }
  // Arrow keys move between the large beads.
  function nav(e: KeyboardEvent) {
    const k = { ArrowRight: [0, 1], ArrowLeft: [0, -1], ArrowDown: [1, 0], ArrowUp: [-1, 0] }[e.key];
    const el = e.target as HTMLElement;
    if (!k || !el.dataset.cell) return;
    const [r, c] = el.dataset.cell.split(",").map(Number);
    const next = document.querySelector<HTMLElement>(`[data-cell="${r + k[0]},${c + k[1]}"]`);
    if (next) { e.preventDefault(); next.focus(); }
  }
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && !e.defaultPrevented && (making = false)} />

<header class="page-head">
  <div class="say">
    <h1 class="page-title rise" style="--d: 40ms">Habits</h1>
    {#if list.length}<p class="page-sub rise" style="--d: 60ms">{shift ? `${label(days[0], { day: "numeric", month: "short" })} to ${label(end, { day: "numeric", month: "short" })}` : `${done} of ${list.length} today`}</p>{/if}
  </div>
  <div class="acts rise" style="--d: 70ms">
    {#if list.length || !habits.loaded || habits.problem}<button class="btn pri" aria-label="New habit" onclick={() => (making = !making)} aria-expanded={making}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg><span>New<span class="more-room">&nbsp;habit</span></span>
    </button>{/if}
    {#if list.length}
      <button class="btn round" aria-label="Previous week" onclick={() => shift--}><svg viewBox="0 0 16 16"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg></button>
      <button class="btn round" aria-label="Next week" disabled={shift >= 0} onclick={() => shift++}><svg viewBox="0 0 16 16"><path d="M6 3.5L10.5 8 6 12.5" /></svg></button>
    {/if}
  </div>
  {#if list.length}<HeadArt name="empty/beads" />{/if}
</header>

{#if making}
  <form class="card make" onsubmit={make}>
    <input bind:value={draft.text} placeholder="Stretch for 10 minutes" aria-label="New habit" use:takeFocus />
    <button class="btn pri" disabled={!draft.text.trim()}>Add habit</button>
  </form>
{/if}

<Unsaved list={habits} />

{#if list.length}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <section class="table pane bare rise" class:more={list.length > 4} class:many={list.length > 7} role="grid" tabindex="-1" onkeydown={nav} style="--d: 90ms">
    <div class="row top" role="presentation">
      <span></span>
      <span class="months" aria-hidden="true" bind:contentRect={room}>{#each months as m, i}{#if (months[i + 1]?.k ?? weeks + 1) - m.k > 1}<span style:left="{(m.k * BOW * 100) / wide}%">{m.name}</span>{/if}{/each}</span>
      <span class="letters">{#each days as d}<span class:now={d === today}>{label(d, { weekday: "narrow" })}</span>{/each}</span>
    </div>
    {#each list as h, r (h)}
      {@const s = strands[r]}
      {@const n = total(ticks, h)}
      <div class="row" role="row" style:--c={colors[r % colors.length]}>
        <div class="who" role="rowheader">
          <span class="nm"><Rename name={h} onrename={(to) => habits.rename(h, to)} /></span>
          <span class="word" use:tip={`${Math.round(lines[r].at(-1) ?? 0)} of 100, ${n} ${n === 1 ? "time" : "times"} in all`}>{wordOf(lines[r])}</span>{#if leftOf(r)}<span class="word spare">{leftOf(r)}</span>{/if}
          <button class="x" aria-label="Remove {h}" onclick={() => habits.remove(h)}>Remove</button>
          {#if list.length > 1}<span class="mv">
            <button disabled={!r} aria-label="Move {h} up" onclick={(e) => shove(h, -1, e.currentTarget)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 10l4-4 4 4" /></svg></button>
            <button disabled={r === list.length - 1} aria-label="Move {h} down" onclick={(e) => shove(h, 1, e.currentTarget)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg></button>
          </span>{/if}
        </div>
        <div class="strand" role="gridcell" tabindex="-1" onpointermove={(e) => look(e, r)} onpointerleave={() => (at = null)}>
          <svg viewBox="0 0 {wide} {HIGH}" role="img" aria-label="{h}, the {weeks} weeks before: {before.filter((d) => ticked(ticks, d, h)).length} of {before.length} days">
            <path class="thread" d={s.thread} /><path class="rings" d={s.rings} /><path class="paid" d={s.paid} /><path class="beads" d={s.beads} />
          </svg>
          {#if at?.row === r && at.i < before.length}<span class="spot" style:left="{(bead(at.i)[0] * 100) / wide}%" style:top="{(bead(at.i)[1] * 100) / HIGH}%" use:tip={said(h, before[at.i], paid[r].has(before[at.i]))}></span>{/if}
        </div>
        <div class="seven" role="gridcell"><HabitWeek beads spare={paid[r]} habit={h} {days} {today} {ticks} color={colors[r % colors.length]} row={r} onpress={(d, on) => habits.tick(h, d, on)} /></div>
      </div>
    {/each}
  </section>
{:else if habits.problem} <!-- said above: a list that was not read is not an empty one -->
{:else if habits.loaded}
  <div class="empty"><Art name="empty/beads" width={300} /><p>No habits yet.</p><button class="btn pri" onclick={() => (making = true)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>New habit</button></div>
{:else}
  <Skeleton id="habits" lines={7} h={340} />
{/if}

<style>
  .page-head { --under: 24px; margin-bottom: var(--under); }
  .page-sub { font-variant-numeric: tabular-nums; }
  .round { width: 36px; padding: 0; }
  .round:disabled { opacity: 0.4; }
  .make { display: flex; gap: 10px; padding: 10px 10px 10px 18px; margin-bottom: 18px; }
  .make input { flex: 1; min-width: 0; border: 0; background: none; }

  .table { --thread: color-mix(in oklab, var(--ink) 24%, transparent); --name: 218px; --step: 42px; --dot: 35px; --gap: 14px; container-type: inline-size; }
  .row { display: grid; grid-template-columns: var(--name) minmax(0, 1fr) calc(7 * var(--step)); align-items: center; column-gap: var(--gap); min-height: 104px; padding: 7px 0; box-sizing: border-box; }
  .more .row { min-height: 84px; }
  .many .row { min-height: 66px; }
  .table .top { min-height: 22px; padding: 0; font-size: 13px; font-weight: 700; color: var(--ink-faint); }
  .months { position: relative; height: 20px; }
  .months span { position: absolute; }
  .letters { display: grid; grid-template-columns: repeat(7, 1fr); justify-items: center; }
  .letters span { width: 24px; text-align: center; }
  .letters .now { color: var(--accent); }
  .who { position: relative; display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: baseline; column-gap: 12px; }
  .nm { grid-column: 1 / -1; font-size: 18px; font-weight: 700; line-height: 1.2; overflow-wrap: anywhere; }
  .nm :global(.nm) { margin-left: -6px; }
  .nm :global(.rn) { width: 100%; margin-left: -10px; }
  .word { font-size: 14.5px; color: var(--ink-soft); }
  .x { justify-self: start; min-height: 24px; padding: 0 6px; margin: 0 -6px; border-radius: 12px; font-size: 13px; font-weight: 600; color: var(--ink-faint); opacity: 0; transition: opacity 150ms var(--ease-out); }
  .row:hover .x, .x:focus-visible { opacity: 1; }
  .mv { position: absolute; right: 0; bottom: 0; display: flex; opacity: 0; transition: opacity 150ms var(--ease-out); }
  .row:hover .mv, .mv:focus-within { opacity: 1; }
  .mv button { display: grid; place-items: center; width: 24px; height: 24px; border-radius: 12px; color: var(--ink-faint); }
  .mv button:hover { background: var(--hover); color: var(--ink); }
  .mv button:disabled { opacity: 0.35; background: none; }
  .mv svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .strand { position: relative; min-width: 0; }
  .strand svg { display: block; width: 100%; height: auto; overflow: visible; }
  .strand path { fill: none; }
  .thread { stroke: var(--thread); }
  .rings { stroke: color-mix(in oklab, var(--ink) 34%, transparent); }
  .strand :is(.beads, .paid) { fill: var(--c); }
  .seven { position: relative; }
  .seven::before { content: ""; position: absolute; right: calc(100% - (var(--step) - var(--dot)) / 2 - 1px); width: calc(var(--gap) + (var(--step) - var(--dot)) / 2 + 1px); top: calc(50% - 0.75px); height: 1.5px; background: var(--thread); }
  .spot { position: absolute; width: 14px; height: 14px; margin: -7px; border-radius: 50%; box-shadow: 0 0 0 1.5px var(--ink); }

  .empty { display: grid; justify-items: center; gap: 10px; padding: 36px 0; text-align: center; }
  .empty p { margin: 0; font-size: 18px; color: var(--ink-soft); }

  @container (max-width: 940px) { .row { --name: 160px; --step: 34px; --dot: 29px; } }
  @media (max-width: 720px) {
    .page-head { --under: 14px; }
    .page-head > .say { flex: 1 1 auto; } /* the buttons stay beside it */
    .more-room { display: none; }
    .round { width: 44px; }
    .table .row { grid-template-columns: minmax(0, 1fr); row-gap: 8px; min-height: 0; padding: 12px 0; }
    .table .top { row-gap: 0; padding: 0; }
    .months { height: 0; visibility: hidden; }
    .strand { order: 1; }
    .seven::before { display: none; }
    .x, .mv { opacity: 1; }
    .x { min-height: 44px; margin-block: -12px; }
    .mv button { width: 44px; height: 44px; }
    .letters, .seven { --dot: 38px; margin: 0 -4px; }
  }
</style>

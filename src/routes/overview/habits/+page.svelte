<!-- Habits: the list in habits.md, each day's ticks in that day's file under ## Habits.
     A row is one thread of beads, a bead for each day: 25 weeks in bows (strand.ts), then the last seven days, large and to tick. -->
<script lang="ts">
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { tip } from "$lib/viz/tip";
  import { opensOnNew } from "$lib/shell/new.svelte";
  import { fmtDate } from "$lib/fmt";
  import { takeFocus } from "$lib/run";
  import Unsaved from "$lib/Unsaved.svelte";
  import { Sure } from "$lib/sure.svelte";
  import { keepFresh } from "$lib/lists.svelte";
  import { habitList as habits } from "$lib/plan-lists.svelte";
  import { plus, parse, strengths, total, ticked } from "$lib/plan-logic";
  import { lows } from "$lib/overview/low.svelte";
  import HabitWeek from "$lib/overview/HabitWeek.svelte";
  import { BOW, HIGH, TAIL, bead, bows, nearest, strand, wordOf } from "$lib/overview/strand";

  const colors = ["var(--ring-1)", "var(--ring-2)", "var(--ring-3)", "var(--ring-4)", "var(--ring-5)", "var(--ring-6)"];

  keepFresh(habits);
  keepFresh(lows);
  const list = $derived(habits.shown.list);
  const ticks = $derived(habits.shown.ticks);
  const today = $derived(habits.today);
  const draft = habits.draft;
  const sure = new Sure(); // a habit asks twice before it goes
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
  const strands = $derived(list.map((h) => strand(before, (d) => ticked(ticks, d, h), began[h])));
  // The name of a month stands over the week it begins in, when the next one leaves it room.
  const months = $derived(before.flatMap((d, i) => (d.endsWith("-01") ? [{ k: Math.floor(i / 7), name: label(d, { month: "short" }) }] : [])));

  // The day under the mouse: one mark that goes from bead to bead.
  let at = $state<{ row: number; i: number } | null>(null);
  const said = (h: string, d: string) => `${longDay(d)}: ${ticked(ticks, d, h) ? "done" : d === today ? "not yet" : low[d] ? "a low day" : !began[h] || d < began[h] ? "before it began" : "not done"}`;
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
    {#if list.length || !habits.loaded}<button class="btn pri" aria-label="New habit" onclick={() => (making = !making)} aria-expanded={making}>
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
  <form class="card make" data-tell="Name the habit and press Add." onsubmit={make}>
    <input bind:value={draft.text} placeholder="Stretch for 10 minutes" aria-label="New habit" use:takeFocus />
    <button class="btn pri" disabled={!draft.text.trim()}>Add habit</button>
  </form>
{/if}

<Unsaved list={habits} />

{#if list.length}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <section class="table pane bare rise" class:more={list.length > 4} class:many={list.length > 7} role="grid" tabindex="-1" onkeydown={nav} data-tell="Each bead is a day, press a large one to tick it." data-real="This is your real list." style="--d: 90ms">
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
          <span class="nm">{h}</span>
          <span class="word" use:tip={`${Math.round(lines[r].at(-1) ?? 0)} of 100, ${n} ${n === 1 ? "time" : "times"} in all`}>{wordOf(lines[r])}</span>
          <button class="x" class:ask={sure.key === h} aria-label={sure.key === h ? `Confirm: remove ${h}` : `Remove ${h}`} onclick={() => sure.hit(h, () => habits.remove(h))} onblur={() => sure.key === h && (sure.key = "")}>{sure.key === h ? "Sure?" : "Remove"}</button>
        </div>
        <div class="strand" role="gridcell" tabindex="-1" onpointermove={(e) => look(e, r)} onpointerleave={() => (at = null)}>
          <svg viewBox="0 0 {wide} {HIGH}" role="img" aria-label="{h}, the {weeks} weeks before: {before.filter((d) => ticked(ticks, d, h)).length} of {before.length} days">
            <path class="thread" d={s.thread} /><path class="rings" d={s.rings} /><path class="beads" d={s.beads} />
          </svg>
          {#if at?.row === r && at.i < before.length}<span class="spot" style:left="{(bead(at.i)[0] * 100) / wide}%" style:top="{(bead(at.i)[1] * 100) / HIGH}%" use:tip={said(h, before[at.i])}></span>{/if}
        </div>
        <div class="seven" role="gridcell"><HabitWeek beads habit={h} {days} {today} {ticks} color={colors[r % colors.length]} row={r} onpress={(d, on) => habits.tick(h, d, on)} /></div>
      </div>
    {/each}
  </section>
{:else if habits.loaded}
  <div class="empty" data-tell="Your habits will hang here, one thread for each."><Art name="empty/beads" width={300} /><p>No habits yet.</p><button class="btn pri" onclick={() => (making = true)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>New habit</button></div>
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
  .who { display: grid; grid-template-columns: auto minmax(0, 1fr); align-items: baseline; column-gap: 12px; }
  .nm { grid-column: 1 / -1; font-size: 18px; font-weight: 700; line-height: 1.2; overflow-wrap: anywhere; }
  .word { font-size: 14.5px; color: var(--ink-soft); }
  .x { justify-self: start; min-height: 24px; padding: 0 6px; margin: 0 -6px; border-radius: 12px; font-size: 13px; font-weight: 600; color: var(--ink-faint); opacity: 0; transition: opacity 150ms var(--ease-out); }
  .row:hover .x, .x:focus-visible, .x.ask { opacity: 1; }
  .x.ask { color: var(--accent); }
  .strand { position: relative; min-width: 0; }
  .strand svg { display: block; width: 100%; height: auto; overflow: visible; }
  .strand path { fill: none; }
  .thread { stroke: var(--thread); }
  .rings { stroke: color-mix(in oklab, var(--ink) 34%, transparent); }
  .strand .beads { fill: var(--c); }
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
    .x { opacity: 1; min-height: 44px; margin-block: -12px; }
    .letters, .seven { --dot: 38px; margin: 0 -4px; }
  }
</style>

<!-- What must happen on this day: the Top 3 and what is due, each thing once, with one field for a new line.
     It asks at most one thing at a time: a to-do that moved three times, the old list after days away, or what yesterday left open. -->
<script lang="ts">
  import Art from "$lib/art/Art.svelte";
  import TaskRow from "$lib/TaskRow.svelte";
  import TopThree from "$lib/TopThree.svelte";
  import Unsaved from "$lib/Unsaved.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import TypedLine from "$lib/ui/TypedLine.svelte";
  import { keepFresh } from "$lib/lists.svelte";
  import { todoList as todo } from "$lib/plan-lists.svelte";
  import { plus, when } from "$lib/plan-logic";
  import { offerBack } from "$lib/undo.svelte";
  import type { Item } from "$lib/plan";
  import type { Gone } from "$lib/today";
  import { resetRead } from "$lib/mind/mind";
  import { setOn } from "$lib/mind/mind-logic";
  import { remember } from "$lib/remember";
  import Ask from "./Ask.svelte";
  import { dayFile as day } from "./day.svelte";
  import { leftFrom, movedTimes, THRICE } from "./day-logic";
  import { notes } from "./kept.svelte";

  // The big three of this week, from the Sunday reset before it.
  const was = remember("bigthree", () => ({ three }));
  let three: string[] = $state(was.three ?? []);
  const readThree = () => { const on = setOn(today); resetRead(on).then((r) => { if (on === setOn(day.today)) three = r.next.split("\n").map((l) => l.trim()).filter(Boolean); }, () => {}); };
  $effect(() => { void today; readThree(); window.addEventListener("focus", readThree); return () => window.removeEventListener("focus", readThree); });

  let { reset = null }: { reset?: number | null } = $props();
  keepFresh(todo);

  const FEW = 5; // rows before "Show all"
  let all = $state(false);
  const here = $derived(day.date === day.today);
  const kept = $derived(notes.now);
  const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();

  const own = (file: string) => file === "todo.md";
  const today = $derived(day.today);
  const past = $derived(day.date < today);
  const dated = $derived(todo.rows(todo.shown).filter((r) => r.it.date && !day.top.some((t) => same(t.text, r.it.text))));
  const old = $derived(here ? dated.filter(({ it }) => it.date! < today && !(own(it.file) ? false : it.date! < kept.shelf)
    && (!it.done || (kept.ticked?.date === today && kept.ticked.texts.some((t) => same(t, it.text))))) : []);
  // After days away the old ones wait until the user says what to do with them. No number says how many.
  const waiting = $derived(old.filter((r) => !r.it.done).length);
  const back = $derived(here && kept.seen.back === today && kept.shown !== today && waiting > 0);
  const rows = $derived([...dated.filter((r) => r.it.date === day.date), ...(back ? [] : old.toSorted((a, b) => b.it.date!.localeCompare(a.it.date!)))]);
  const open = $derived(day.top.filter((t) => !t.done).length + rows.filter((r) => !r.it.done).length);
  const total = $derived(day.top.length + rows.length);
  const ready = $derived(day.loaded && todo.loaded);

  const yesterday = $derived(here && ready ? leftFrom(day.before, [...day.top, ...rows.map((r) => r.it)], kept.asked?.date === today ? kept.asked.texts : []) : []);

  /** A due to-do with the words of a Top 3 line is the same thing: it is shown once and ticked with it. */
  const ontick = (it: { text: string; done: boolean }) => {
    for (const r of todo.rows(todo.shown)) if (r.it.date && r.it.date <= day.date && r.it.done !== it.done && same(r.it.text, it.text)) todo.tick(r.key, it.done);
  };

  /** A line that leaves the three: its to-do comes back lower in the card, so it is not gone. */
  const off = (gone?: Gone) => day.save(gone && { ...gone, due: todo.rows(todo.shown).some((r) => !r.it.done && same(r.it.text, gone.line.text)) });

  function add(e: SubmitEvent) {
    e.preventDefault();
    if (!day.draft.text.trim()) return;
    const { time } = day.draft.read, { text, date } = day.draft.send(), other = !!date && date !== day.date;
    if (!other && !time && day.top.length < 3) return day.add(text);
    todo.add(text, date || day.date); // a time needs its place in the list, or nothing reminds of it
    if (other) offerBack(`${when(date, today)}:`, text, async () => { const r = todo.rows(todo.shown).findLast((r) => r.it.text === text && r.it.date === date); if (r) await todo.remove(r.key); });
  }
  $effect(() => { day.draft.on = here ? "" : day.date; });

  // ---- What yesterday left open ----

  function move(text: string) {
    if (day.top.length < 3) day.add(text); else todo.add(text, today);
    notes.answered(text);
  }

  // ---- Not today ----

  let asked = $state.raw<{ key: string; it: Item } | null>(null);
  let words = $state<string | null>(null); // the smaller to-do that is being typed

  async function later(key: string, it: Item) {
    const was = notes.now.moves, to = plus(today, 1);
    if (!(await todo.edit(key, it.text, to))) return;
    if (movedTimes(notes.now.moves, it.text) >= THRICE) { asked = { key, it: { ...it, date: to } }; words = null; }
    else offerBack("Moved to tomorrow:", it.text, async () => { await todo.edit(key, it.text, it.date ?? ""); notes.set({ moves: was }); });
  }
  /** After an answer the count starts again. */
  async function answer(text: string, date: string) {
    const { key, it } = asked!;
    asked = null;
    if (!(await todo.edit(key, text, date))) { asked = { key, it }; return; } // the typed words are still in the field
    forget(it.text, text);
  }
  function forget(...texts: string[]) {
    const moves = { ...notes.now.moves };
    for (const t of texts) delete moves[t.trim().toLowerCase()];
    notes.set({ moves });
    asked = null;
  }

  // ---- A fresh start ----

  function shelve() {
    const mine = old.filter((r) => !r.it.done && own(r.it.file)), shelf = kept.shelf;
    notes.set({ shelf: today, shown: today });
    for (const r of mine) todo.edit(r.key, r.it.text, "");
    offerBack("On the shelf:", "Your old to-dos", async () => {
      notes.set({ shelf });
      await Promise.all(mine.map((r) => todo.edit(r.key, r.it.text, r.it.date ?? "")));
    });
  }
</script>

<Unsaved list={todo} />

<section class="card things">
  <header>
    <h2>{!ready ? "Things to do" : open ? `${open} ${open === 1 ? "thing" : "things"} to do` : total ? "All done" : past ? "Nothing written" : "Nothing to do yet"}</h2>
    <a href="/plan/todo">Open Plan</a>
  </header>
  {#if day.problem}<p class="problem" role="alert">{day.problem}</p>{/if}

  {#if asked}
    {@const it = asked.it}
    <Ask title={it.text} text="This one moved 3 times. What does it need?">
      {#if words !== null}
        <form class="small" onsubmit={(e) => { e.preventDefault(); if (words?.trim()) answer(words.trim(), it.date ?? ""); }}>
          <!-- svelte-ignore a11y_autofocus -->
          <input class="field" data-prose data-at bind:value={words} aria-label="A smaller to-do" autofocus /><button class="btn sm pri" disabled={!words.trim()}>Save</button>
        </form>
      {:else}
        <button class="btn sm pri" onclick={() => (words = it.text)}>Smaller</button>
        <button class="btn sm" onclick={() => answer(it.text, "")}>Someday</button>
        <button class="btn sm" onclick={() => { todo.remove(asked!.key); forget(it.text); }}>Let go</button>
        <button class="btn sm" onclick={() => forget(it.text)}>Keep it</button>
      {/if}
    </Ask>
  {:else if back}
    <Ask title={waiting === 1 ? "1 old to-do" : `${waiting} old to-dos`} text="{waiting === 1 ? "It" : "They"} can wait on the shelf, without a date.">
      <button class="btn sm pri" onclick={shelve}>Put on the shelf</button><button class="btn sm" onclick={() => notes.set({ shown: today })}>Show them</button>
    </Ask>
  {:else if yesterday.length}
    <Ask title={yesterday[0]} text="Still open from yesterday.">
      <button class="btn sm pri" onclick={() => move(yesterday[0])}>Move here</button><button class="btn sm" onclick={() => notes.answered(yesterday[0])}>Let go</button>
    </Ask>
  {/if}

  {#if !ready && day.read !== "failed"}<Skeleton id="ov.things" lines={4} h={210} />
  {:else}
    <TopThree bare bind:items={day.top} onsave={off} nextId={day.nextId} {ontick} />
    <div class="rows" class:first={!day.top.length}>
      {#each all ? rows : rows.slice(0, FEW) as { key, it } (key)}
        <TaskRow full {key} {it} {today} from={it.goal} ontoggle={() => todo.tick(key, !it.done)} onedit={(text, date) => todo.edit(key, text, date)} onlost={(text, date) => todo.strand(text, () => todo.add(text, date))} onlater={here ? () => later(key, it) : undefined} />
      {/each}
      {#if reset && here}<a class="reset" href="/journal/reset"><span class="ring" aria-hidden="true"></span>Sunday reset<span class="n">{reset} {reset === 1 ? "step" : "steps"} left</span></a>{/if}
    </div>
    {#if rows.length > FEW}<button class="all" onclick={() => (all = !all)}>{all ? "Show fewer" : "Show all"}</button>{/if}
    {#if !total && !back}<div class="empty"><Art name="empty/todo" width={120} /><p>{past ? "This day has no list." : "What matters most? Write one thing."}</p></div>{/if}
    {#if day.loaded}
      <form class="add" onsubmit={add}><TypedLine draft={day.draft} placeholder={day.top.length ? "Add another, then press Enter" : "Add one thing, then press Enter"} label="Add a thing to do" /></form>
    {/if}
  {/if}
  {#if here && three.length}<a class="week" href="/journal/reset"><b>The big three this week</b>{#each three.slice(0, 3) as t, i (i)}<span>{t}</span>{/each}</a>{/if}
</section>

<style>
  .things { padding: 18px 22px 12px; }
  header { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; margin-bottom: 4px; }
  h2 { margin: 0; font-size: 19px; font-weight: 700; }
  header a { display: inline-flex; align-items: center; min-height: 28px; font-size: 13px; font-weight: 600; color: var(--accent); text-decoration: none; white-space: nowrap; }
  .problem { margin: 0 0 6px; color: var(--bad); font-size: 13px; }
  .rows :global(.row) { border-top: 1px solid var(--card-line); }
  .rows.first :global(.row:first-child) { border-top: 0; }
  .rows :global(.tick) { width: 28px; height: 28px; }
  .rows :global(.x-gap), .rows :global(.date:not(.late)) { display: none; } /* every row is of this day; only a late one says so */
  .rows :global(.row.full) { align-items: center; }
  .reset { display: flex; align-items: center; gap: 12px; min-height: 48px; border-top: 1px solid var(--card-line); color: inherit; text-decoration: none; }
  .ring { flex: none; width: 28px; height: 28px; border-radius: 50%; border: 1.5px dashed var(--ink-faint); }
  .n { margin-left: auto; font-size: 13px; color: var(--ink-soft); }
  .week { display: grid; gap: 2px; margin-top: 12px; padding: 10px 0 4px; border-top: 1px solid var(--card-line); font-size: 14.5px; color: inherit; text-decoration: none; }
  .week b { font-size: 13px; color: var(--ink-soft); }
  .week span { overflow-wrap: anywhere; }
  .all { min-height: 32px; padding: 0; font-size: 13px; font-weight: 600; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .all:hover { color: var(--accent); } }
  .add { margin-top: 10px; padding: 4px 10px; border: 1px solid transparent; border-radius: 12px; background: var(--hover); transition: border-color 150ms var(--ease-out); }
  .add :global(input:focus-visible) { outline: none; } /* the field round it has the line */
  .add :global(input::placeholder) { color: var(--ink-faint); }
  .add:focus-within { border-color: var(--gold); }
  .small { display: flex; gap: 8px; flex: 1 1 240px; }
  .small input { flex: 1; }
  .empty { display: grid; justify-items: center; gap: 6px; padding: 8px 0 4px; }
  .empty p { margin: 0; color: var(--ink-soft); }
  @media (max-width: 720px) {
    .things { padding: 14px 16px 8px; }
    header a, .all, .small input { min-height: 44px; }
    .small input { font-size: 16px; }
  }
  /* In a half the date goes under the words, so they get the width. */
  @container half (max-width: 900px) {
    .rows :global(.row:not(.open)) { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; row-gap: 2px; }
    .rows :global(.row:not(.open) .tags) { grid-area: 2 / 2; justify-self: start; }
    .rows :global(.row:not(.open) .later) { grid-area: 1 / 3; }
  }
</style>

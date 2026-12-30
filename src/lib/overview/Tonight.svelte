<!-- From eight in the evening, in place of "Things to do" and "Every day": what is still open today, each thing once, with the daily goals that are not reached. What is ticked here stays
     in its place until the page opens again, so a wrong press can be taken back. "The whole list" brings both cards back for this evening. -->
<script lang="ts">
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import TaskRow from "$lib/TaskRow.svelte";
  import Unsaved from "$lib/Unsaved.svelte";
  import { keepFresh } from "$lib/lists.svelte";
  import { plus } from "$lib/plan-logic";
  import { habitList as habits, todoList as todo } from "$lib/plan-lists.svelte";
  import { offerBack } from "$lib/undo.svelte";
  import { dayFile as day } from "./day.svelte";
  import Goals from "./Goals.svelte";
  import { stillOpen, type Open } from "./day-logic";

  let { reset = null, onwhole }: { /** steps left of the Sunday reset */ reset?: number | null; onwhole: () => void } = $props();
  keepFresh(todo);
  keepFresh(habits);
  const today = $derived(day.today), ready = $derived(day.loaded && todo.loaded && habits.loaded);
  const same = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();
  let mine = $state<string[]>([]); // ticked here
  const list = $derived(stillOpen({ today, top: day.top, tasks: todo.rows(todo.shown).map(({ key, it }) => ({ ...it, key })), habits: habits.shown.list, ticked: habits.shown.ticks[today] ?? [], keep: mine }));
  let counted = $state<string[]>([]); // goals counted here: one that is reached stays too
  const goals = $derived(day.goals.filter((g) => g.done < g.target || counted.includes(g.name)));
  const left = $derived(list.filter((x) => !x.done).length + goals.filter((g) => g.done < g.target).length);
  const problem = $derived(day.problem || habits.problem);

  function tick(x: Open) {
    const done = !x.done;
    mine = [...mine.filter((t) => !same(t, x.text)), x.text];
    if (x.kind === "habit") return void habits.tick(x.text, today, done);
    const line = day.top.find((t) => same(t.text, x.text));
    if (line) { line.done = done; day.save(); }
    for (const r of todo.rows(todo.shown)) if (r.it.date && r.it.date <= today && r.it.done !== done && same(r.it.text, x.text)) todo.tick(r.key, done);
  }
  async function later(x: Open) {
    const r = todo.rows(todo.shown).find((r) => r.key === x.key);
    if (r && (await todo.edit(r.key, r.it.text, plus(today, 1)))) offerBack("Moved to tomorrow:", r.it.text, async () => { await todo.edit(r.key, r.it.text, today); });
  }
</script>

<Unsaved list={todo} />

<section class="card tonight">
  <header><h2>{!ready || left || reset ? "Still open today" : "All done for today"}</h2><button class="whole" onclick={onwhole}>The whole list</button></header>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  {#if !ready && day.read !== "failed"}<Skeleton id="ov.tonight" lines={4} h={210} />
  {:else}
    {#each list as x (x.kind + x.text)}
      <TaskRow full dated={false} it={{ line: 0, raw: "", text: x.text, done: x.done, date: null }} {today} from={x.kind === "habit" ? "Habit" : ""} ontoggle={() => tick(x)} onlater={x.kind === "todo" && !x.done ? () => later(x) : undefined} />
    {:else}{#if !reset && !goals.length}<p>Nothing is left. Rest well.</p>{/if}{/each}
    {#if goals.length}<Goals bind:goals={day.goals} only={goals.map((g) => g.name)} onsave={(g) => { if (g) counted = [...counted, g.name]; day.save(); }} />{/if}
    {#if reset}<a class="reset" href="/journal/reset">Sunday reset<span>{reset} {reset === 1 ? "step" : "steps"} left</span></a>{/if}
  {/if}
</section>

<style>
  .tonight { padding: 18px 22px 12px; }
  header { display: flex; align-items: baseline; justify-content: space-between; gap: 12px; margin-bottom: 4px; }
  h2 { margin: 0; font-size: 19px; font-weight: 700; }
  .whole { min-height: 28px; padding: 0; font-size: 13px; font-weight: 600; color: var(--accent); white-space: nowrap; }
  p { margin: 4px 0 10px; color: var(--ink-soft); }
  .problem { color: var(--bad); font-size: 13px; }
  .tonight :global(.row) { border-top: 1px solid var(--card-line); }
  .reset { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 48px; padding-left: 40px; border-top: 1px solid var(--card-line); color: inherit; text-decoration: none; }
  .reset span { font-size: 13px; color: var(--ink-soft); }
  header + :global(.row) { border-top: 0; }
  @media (max-width: 720px) { .tonight { padding: 14px 16px 8px; } .whole { min-height: 44px; } }
</style>

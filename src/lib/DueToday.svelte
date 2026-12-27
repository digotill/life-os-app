<!-- To-dos and goal steps dated on the day Today shows. Hidden when there are none. -->
<script lang="ts">
  import TaskRow from "$lib/TaskRow.svelte";
  import { keepFresh } from "$lib/lists.svelte";
  import { todoList as todo } from "$lib/plan-lists.svelte";

  let { date, full = false }: { date: string; full?: boolean } = $props();
  keepFresh(todo);
  const due = $derived(todo.rows(todo.shown).filter((r) => r.it.date === date));
</script>

{#if due.length || todo.problem}
  <section class="card due" data-tell="What is due on this day.">
    <header><h2>Due</h2><a href="/plan/todo">All to-dos</a></header>
    {#if todo.problem}<p class="problem" role="alert">{todo.problem}</p>{/if}
    {#each due as { key, it } (key)}
      <TaskRow {full} {key} {it} today={todo.today} from={it.goal} ontoggle={() => todo.tick(key, !it.done)} />
    {/each}
  </section>
{:else}<i hidden data-tell="To-dos for this day will stand here."></i>{/if}

<style>
  .due { padding: 18px 22px 10px; }
  header { display: flex; justify-content: space-between; align-items: baseline; }
  h2 { margin: 0 0 4px; font-size: 17px; font-weight: 700; }
  a { display: inline-flex; align-items: center; min-height: 24px; font-size: 12.5px; color: var(--ink-soft); }
  .problem { margin: 0; color: var(--accent); font-size: 12px; }
  @media (max-width: 720px) { a { min-height: 44px; } }
  /* Every row here is dated the page's own day, so only a late one says so; no row can be deleted here. */
  .due :global(:is(.date:not(.late), .x-gap)) { display: none; }
</style>

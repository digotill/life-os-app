<!-- In the card of a repeat: the days that were taken out, from today on. One press brings them back, and Undo takes them out again.
     The last line opens the question of Delete at "A stretch of days" (WhichDays.svelte). -->
<script lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { iso } from "$lib/today";
  import { addDays, parseTime, spanLabel } from "../calendar-time";

  let { list, one, back, more, readOnly = false }: {
    /** Asks for the stretches, as first and last day. */
    list: () => Promise<[string, string][]>;
    /** Asks for the days that were taken out one by one, each with its id. */
    one: () => Promise<[string, string][]>;
    /** `id` is there for a single day. */
    back: (from: string, to: string, id?: string) => void;
    more: () => void;
    readOnly?: boolean;
  } = $props();

  type Off = { from: string; to: string; id?: string };
  let all = $state.raw<Off[]>([]), whole = $state(false);
  $effect(() => {
    const today = iso(new Date());
    Promise.all([list().catch(() => []), one().catch(() => [])]).then(([l, o]) => {
      all = [...l.filter(([, to]) => to >= today).map(([from, to]): Off => ({ from, to })), ...o.map(([d, id]): Off => ({ from: d, to: d, id }))].sort((a, b) => a.from.localeCompare(b.from));
    });
  });
  const words = (o: Off) => (o.from === o.to ? fmtDate(parseTime(o.from, true), { weekday: "short", day: "numeric", month: "short" }) : spanLabel(parseTime(o.from, true), addDays(parseTime(o.to, true), 1)));
  const MOST = 3; // a card is no list: the rest behind one press
</script>

{#each whole ? all : all.slice(0, MOST) as o (o.id ?? `${o.from} ${o.to}`)}
  <p class="rest"><span>Not on {words(o)}</span>{#if !readOnly}<button type="button" class="back" aria-label="Bring back {words(o)}" onclick={() => back(o.from, o.to, o.id)}>Bring back</button>{/if}</p>
{/each}
{#if all.length > MOST && !whole}<button type="button" class="add" onclick={() => (whole = true)}>{all.length - MOST} more</button>{/if}
{#if !readOnly}<button type="button" class="add" onclick={more}>Take some days out</button>{/if}

<style>
  .rest { display: flex; align-items: center; gap: 8px; margin: -4px 0 0 30px; font-size: 13px; color: var(--ink-soft); }
  button { border-radius: 10px; font-size: 12.5px; font-weight: 600; }
  .back { flex: none; white-space: nowrap; padding: 0 10px; min-height: 28px; background: var(--hover); color: var(--ink); }
  .back:hover { background: var(--accent-tint); color: var(--accent); }
  .add { justify-self: start; margin: -4px 0 0 20px; padding: 0 10px; min-height: 28px; color: var(--ink-soft); }
  .add:hover { color: var(--accent); background: var(--hover); }
  @media (max-width: 720px) { .back, .add { min-height: 44px; font-size: 14px; } }
</style>

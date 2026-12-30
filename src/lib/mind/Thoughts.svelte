<!-- The thoughts of a brain dump, one row each: a press sends it to To-do, or takes it back. For the evening page and Brain dump. -->
<script lang="ts">
  let { rows, onpress }: { rows: { words: string; /** its day, beside what the press does */ day?: string; says: string; on: boolean; off?: boolean }[]; onpress: (i: number) => void } = $props();
</script>

<ul>
  {#each rows as r, i (i)}
    <li><button aria-pressed={r.on} disabled={r.off} onclick={() => onpress(i)}><span class="words">{r.words}</span>{#if r.day}<small>{r.day}</small>{/if}<span class="day" class:on={r.on}>{r.says}</span></button></li>
  {/each}
</ul>

<style>
  ul { margin: 0; padding: 0; list-style: none; }
  button { display: flex; align-items: center; gap: 16px; width: 100%; min-height: 52px; padding: 8px 14px; border-radius: 16px; font-size: 17px; text-align: left; }
  .words { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  small { flex: none; font-size: 14px; color: var(--ink-soft); }
  .day { flex: none; min-width: 76px; padding: 4px 14px; border-radius: 999px; background: color-mix(in oklab, var(--ink) 9%, transparent); font-size: 14px; font-weight: 600; text-align: center; color: var(--ink-soft); }
  .day.on { background: var(--accent); color: var(--accent-ink); }
  @media (hover: hover) and (pointer: fine) { button:hover { background: var(--hover); } }
</style>

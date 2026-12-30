<!-- One course as a row that folds open to its lessons. A long course shows the lessons around the next one, and finds the others. -->
<script lang="ts">
  import { study } from "$lib/art/names";
  import Paper from "$lib/art/Paper.svelte";
  import Ring from "$lib/viz/Ring.svelte";
  import { filterLessons, readCount, resume, sectionName, type Course, type Progress } from "./learning-logic";
  import { leftOf, long } from "./times";

  let { c, prog, by, left, open, near, pace, ontoggle, onlesson, onnew, onedit }: { c: Course; prog: Progress; /** how much longer than its length says this course takes, and the minutes left in it */ by: number; left: number; open: boolean; /** the lesson that was open last */ near: string; pace: string; ontoggle: () => void; onlesson: (key: string) => void; /** for a course of your own */ onnew: () => void; onedit: () => void } = $props();
  const FEW = 12;
  const took = $derived(c.lessons.reduce((n, l) => n + (prog.time?.[l.key] ?? 0), 0));
  let filter = $state("");
  let all = $state(false);
  const reads = $derived(new Set(prog.read));
  const n = $derived(readCount(c, prog));
  const next = $derived(n < c.lessons.length ? resume(c, prog)?.key : undefined);
  const shown = $derived.by(() => {
    if (filter.trim()) return filterLessons(c.lessons, filter);
    if (all || c.lessons.length <= FEW) return c.lessons;
    const at = c.lessons.findIndex((l) => l.key === (near || next));
    const from = Math.max(0, Math.min(at - 3, c.lessons.length - FEW));
    return c.lessons.slice(from, from + FEW);
  });
</script>

<li data-course={c.id}>
  <button class="course art-host" aria-expanded={open} onclick={ontoggle}>
    <Ring value={c.lessons.length ? n / c.lessons.length : 0} size={56} width={4}><span class="cov"><Paper kind={study(c.name || c.id, c.section)} name={c.name || c.id} /></span></Ring>
    <span class="info"><b>{c.name || c.id}</b><span class="soft">{c.section ? `${sectionName(c.section)}. ` : ""}{n} of {c.lessons.length} lessons read{n < c.lessons.length ? `. About ${long(left)}${n ? " left" : ""}` : took >= 1 ? `. Took ${long(took, false)}` : ""}{pace ? `. ${pace}` : ""}</span></span>
    <svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
  </button>
  {#if open}
    <div class="lessons">
      {#if c.lessons.length > FEW}<input class="find" bind:value={filter} placeholder="Filter lessons" aria-label="Filter lessons" />{/if}
      {#each shown as l (l.key)}
        <button class="lrow" data-key={l.key} onclick={() => onlesson(l.key)}>
          <span class="tick" class:on={reads.has(l.key)}>{#if reads.has(l.key)}<svg viewBox="0 0 16 16" role="img" aria-label="Read"><path d="M3.5 8.5l3 3 6-7" /></svg>{/if}</span>
          <span class="lid">{l.id}</span>
          <span class="ltitle">{l.en || l.title || "No name"}</span>
          {#if l.key === next}<span class="pill">Next</span>{/if}
          {#if l.tasks}<span class="soft">{l.tasks} {l.tasks === 1 ? "task" : "tasks"}</span>{/if}
          {#if !reads.has(l.key)}<span class="soft min">about {long(leftOf(l, by, prog))}</span>{:else if (prog.time?.[l.key] ?? 0) >= 1}<span class="soft min">took {long(prog.time![l.key], false)}</span>{/if}
        </button>
      {:else}<p class="soft">{filter.trim() ? `No lesson matches "${filter}".` : "No lessons yet."}</p>{/each}
      {#if !filter.trim() && shown.length < c.lessons.length}<button class="btn sm more" onclick={() => (all = true)}>All {c.lessons.length} lessons</button>{/if}
      {#if c.own}
        <div class="own">
          <button class="btn sm" onclick={onnew}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>New lesson</button>
          <button class="btn sm" onclick={onedit}>Edit course</button>
        </div>
      {/if}
    </div>
  {/if}
</li>

<style>
  li:not(:last-child) { border-bottom: 1px solid var(--card-line); }
  .course { display: flex; align-items: center; gap: 16px; width: 100%; min-height: 72px; padding: 12px 0; text-align: left; }
  .cov { display: block; width: 44px; height: 44px; border-radius: 50%; overflow: hidden; }
  .info { flex: 1; min-width: 0; display: grid; gap: 2px; }
  b { font-size: 17px; line-height: 1.25; overflow-wrap: anywhere; }
  .soft { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .chev { flex: none; width: 18px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  [aria-expanded="true"] .chev { transform: rotate(180deg); }
  .lessons { padding: 0 0 16px 72px; }
  .find { width: 100%; min-height: 38px; margin-bottom: 8px; padding: 8px 16px; border: 0; border-radius: 999px; background: var(--hover); }
  /* A course can have hundreds: out of sight a row is not styled or laid out. */
  .lrow { display: flex; align-items: center; gap: 12px; width: calc(100% + 20px); min-height: 44px; margin: 0 -10px; padding: 6px 10px; border-radius: 12px; text-align: left; content-visibility: auto; contain-intrinsic-height: auto 44px; }
  .tick { flex: none; display: grid; place-items: center; width: 22px; height: 22px; border: 1.5px solid var(--ink-faint); border-radius: 50%; }
  .tick.on { border-color: var(--accent); background: var(--accent); color: var(--accent-ink); }
  .tick svg { width: 13px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .lid { flex: none; min-width: 48px; max-width: 90px; overflow: hidden; text-overflow: ellipsis; font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .ltitle { flex: 1; min-width: 0; font-weight: 600; overflow-wrap: anywhere; }
  .pill { flex: none; padding: 3px 11px; border-radius: 999px; background: var(--accent); color: var(--accent-ink); font-size: 13px; font-weight: 600; }
  .min { flex: none; min-width: 104px; text-align: right; }
  .more { margin-top: 8px; }
  .own { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 8px; }
  @media (hover: hover) and (pointer: fine) { .lrow:hover { background: var(--hover); } }
  @media (max-width: 720px) {
    .course { gap: 12px; }
    .lessons { padding-left: 0; }
    .find { min-height: 44px; font-size: 16px; }
    .lrow { flex-wrap: wrap; gap: 0 10px; }
    .lid { min-width: 0; }
    .ltitle { flex: 1 1 calc(100% - 32px); order: 1; margin-left: 32px; }
    .more { min-height: 44px; }
  }
</style>

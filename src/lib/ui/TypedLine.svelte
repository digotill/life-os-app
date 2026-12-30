<!-- A field for a to-do that reads its words: in "call mum friday 18:00" the day and the time get a colour, and each shows beside the
     field as what it means. A press on one takes it back, then it is only a word. The form around it calls `draft.send()`. -->
<script lang="ts">
  import type { Draft } from "$lib/lists.svelte";
  import type { Mark } from "$lib/calendar-time";
  import { when, ymd } from "$lib/plan-logic";
  import { prefs } from "$lib/prefs.svelte";
  import { takeFocus } from "$lib/run";

  let { draft, placeholder, label, el = $bindable(), grab = false }: {
    draft: Draft; placeholder: string; label: string; el?: HTMLInputElement; grab?: boolean; // `grab`: it takes the focus when it comes
  } = $props();

  let under = $state<HTMLElement>();
  const read = $derived(draft.read);
  /** The line cut at its marks. */
  const parts = $derived.by(() => {
    const out: { text: string; on: boolean }[] = [];
    let at = 0;
    for (const m of read.marks) { out.push({ text: draft.text.slice(at, m.a), on: false }, { text: draft.text.slice(m.a, m.b), on: true }); at = m.b; }
    return [...out, { text: draft.text.slice(at), on: false }];
  });
  const day = $derived(read.date ? when(read.date, ymd(new Date())) : "");
  const both = $derived(!!draft.date || read.marks.some((m) => m.kind === "day")); // the day stands on its own already
  const says = (m: Mark) => (m.kind === "day" ? day : both || !day ? read.time : `${day}, ${read.time}`);
  const hint = (m: Mark) => `${m.kind !== "day" && day && prefs.says.todo !== false ? `Reminds you at ${read.time.slice(0, 5)}. ` : ""}Press to keep it as a word`;

  function back(m: Mark) {
    draft.off = [...draft.off, draft.text.slice(m.a, m.b).toLowerCase()];
    el?.focus();
  }
  // The colours stand behind the field, so they go along when a long line scrolls in it.
  const along = () => requestAnimationFrame(() => { if (under && el) under.scrollLeft = el.scrollLeft; });
  $effect(() => { draft.text; along(); });
</script>

<span class="typed">
  <span class="line">
    <span class="under" data-still aria-hidden="true" bind:this={under}>{#each parts as p}{#if p.on}<mark>{p.text}</mark>{:else}{p.text}{/if}{/each}&nbsp;</span>
    <input data-prose data-at bind:this={el} bind:value={draft.text} {placeholder} aria-label={label} onkeydown={along} onselect={along} onscroll={along} use:takeFocus={grab} />
  </span>
  {#each read.marks.filter((m) => m.kind !== "length") as m (m.kind)}
    <button type="button" class="read" aria-label="{says(m)}. {hint(m)}" onclick={() => back(m)}>{says(m)}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg></button>
  {/each}
</span>

<style>
  .typed { flex: 1 1 200px; min-width: 0; display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; }
  .line { position: relative; flex: 1 1 160px; min-width: 0; display: grid; }
  .under, input { grid-area: 1 / 1; min-width: 0; width: 100%; margin: 0; padding: 6px 4px; border: 0; font: inherit; letter-spacing: inherit; line-height: 1.4; white-space: pre; }
  .under { align-self: center; overflow: hidden; color: transparent; pointer-events: none; }
  mark { border-radius: 5px; background: color-mix(in oklab, var(--gold) 26%, transparent); box-shadow: 0 0 0 2px color-mix(in oklab, var(--gold) 26%, transparent); color: transparent; }
  input { position: relative; background: none; color: var(--ink); }
  .read { flex: none; display: inline-flex; align-items: center; gap: 5px; min-height: 28px; padding: 2px 8px 2px 11px; border-radius: 999px; background: color-mix(in oklab, var(--gold) 26%, transparent); color: var(--ink); font-size: 13px; font-weight: 600; font-variant-numeric: tabular-nums; white-space: nowrap; animation: come 170ms var(--ease-out); transition: transform 120ms var(--ease-out); }
  .read:active { transform: scale(0.96); }
  .read svg { width: 11px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; opacity: 0.6; }
  @keyframes come { from { opacity: 0; transform: scale(0.9); } }
  @media (max-width: 720px) { .line { flex-basis: 100%; } input, .under { font-size: 16px; } .read { min-height: 44px; padding: 4px 12px 4px 14px; } }
</style>

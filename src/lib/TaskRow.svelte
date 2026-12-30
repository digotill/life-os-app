<!-- One checklist row for a to-do or a project's task: tick, text, where it comes from, its date. Delete asks twice.
     With onedit, a click on the text edits the text and date in place. -->
<script module lang="ts">
  import { badDay, dateField } from "$lib/ui/DatePop.svelte";
  import { Sure } from "$lib/sure.svelte";
  const sure = new Sure(); // one for every row, so only one asks at a time
  class Editing { key = $state(""); }
  const open = new WeakMap<object, Editing>(); // one row of a page edits at a time: that of another page waits there
</script>

<script lang="ts">
  import { between, when } from "$lib/plan-logic";
  import { kindOf } from "$lib/projects/logic";
  import TreatChip from "./TreatChip.svelte";
  import { onDestroy } from "svelte";
  import { hold, saveAll } from "$lib/mind/autosave";
  import { phone } from "$lib/phone";
  import { here } from "$lib/shell/keep.svelte";
  import { onBack } from "$lib/ui/back";
  import type { Item } from "$lib/plan";

  let { it, key, today, from = "", full = false, dated = true, ontoggle, onremove, onedit, onlost, onlater }: {
    it: Item; key?: string; today: string; from?: string; full?: boolean; dated?: boolean; ontoggle: () => void; onremove?: () => void;
    onedit?: (text: string, date: string) => Promise<unknown>; // throws or gives false when it was not saved
    onlost?: (text: string, date: string) => void; // the line went from the list while it was open, with these words typed
    onlater?: () => void; // "Not today"
  } = $props();
  const place = here() ?? open;
  if (!open.has(place)) open.set(place, new Editing());
  const editing = open.get(place)!;
  const own = $derived(kindOf(it.text)); // "Exam: Final" shows as Final with the mark Exam, as on Projects
  const near = $derived(!it.done && !!it.date && it.date >= today && between(today, it.date) <= 7);
  const late = $derived(!it.done && !!it.date && it.date < today);
  const id = $props.id(); // two lists on one page can hold the same line at the same place
  const me = $derived(`${id}:${key ?? `${it.line}:${it.raw}`}`); // `key` names the line for good, so an open row outlives a change above it
  let draft = $state({ text: "", date: "" });
  let busy = $state(false);

  let form = $state<HTMLElement>();
  async function start() {
    if (!(await saveAll())) return; // another open row is saved first, and stays open when that fails
    draft = { text: it.text, date: it.date ?? "" }; editing.key = me;
  }
  async function save(e?: Event) {
    e?.preventDefault();
    if (busy || !onedit || badDay(form)) return;
    if (!draft.text.trim()) { editing.key = ""; return; }
    if (draft.text.trim() === it.text && draft.date === (it.date ?? "")) { editing.key = ""; return; }
    busy = true;
    let ok = false;
    try { ok = (await onedit(draft.text.trim(), draft.date)) !== false; } catch {}
    if (ok || gone) editing.key = "";
    if (!ok && gone) lose();
    busy = false;
  }
  // The other computer renamed the line or took it out: its row goes, the typed words do not.
  let gone = false;
  function lose() {
    const text = draft.text.trim();
    if (text && (text !== it.text || draft.date !== (it.date ?? ""))) onlost?.(text, draft.date);
  }
  onDestroy(() => { gone = true; if (onedit && !busy && editing.key === me) { editing.key = ""; lose(); } });
  // An open row is typed text too: a click on the open tab saves it first. Still open after that means it failed.
  const keep = () => save().then(() => editing.key !== me);
  $effect(() => { if (onedit && editing.key === me) return hold(keep); });
  $effect(() => (phone.current && onedit && editing.key === me ? onBack(keep) : undefined)); // Android's Back saves it
  const esc = (e: KeyboardEvent) => { if (e.key === "Escape") { e.stopPropagation(); editing.key = ""; } };
  const focus = (el: HTMLInputElement) => { el.focus(); el.select(); };
</script>

<div class="row" class:done={it.done} class:full class:open={!!onedit && editing.key === me}>
  <button class="tick" role="checkbox" aria-checked={it.done} aria-label={`${it.text}${it.done ? ", done" : ""}`} onclick={ontoggle}>
    <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg>
  </button>
  {#if onedit && editing.key === me}
    <form class="ed" bind:this={form} onsubmit={save}>
      <input data-prose data-at class="field et" bind:value={draft.text} aria-label="Edit text of {it.text}" use:focus disabled={busy} onkeydown={esc} />
      {#if dated}<input class="field" data-date use:dateField={[draft.date, (v) => (draft.date = v)]} aria-label="Date of {it.text}, empty for Someday" disabled={busy} onkeydown={esc} />{/if}
      <span class="go"><button class="btn sm pri" disabled={busy || !draft.text.trim()}>Save</button><button type="button" class="btn sm" onclick={() => (editing.key = "")}>Cancel</button></span>
    </form>
  {:else}
  <div class="txt">
    {#if onedit}<button class="text tb" aria-label="Edit {it.text}" onclick={start}>{own.name}</button>{:else}<span class="text">{own.name}</span>{/if}
    {#if from}<span class="from">{from}</span>{/if}
  </div>
  {#if it.treat}<TreatChip treat={it.treat} />{/if}
  {#if own.kind || it.date}
    <span class="tags">
      {#if own.kind}<span class="kind" class:near>{own.kind}</span>{/if}
      {#if it.date}<span class="date" class:late>{when(it.date, today)}</span>{/if}
    </span>
  {/if}
  {/if}
  {#if onlater && !it.done && editing.key !== me}<button class="later" aria-label="Not today: {it.text}" onclick={onlater}>Not today</button>{/if}
  {#if onedit && editing.key === me}<!-- an open row has no delete button, as on Projects -->
  {:else if onremove}
    <button class="x" class:ask={sure.key === me} aria-label={sure.key === me ? `Confirm: delete ${it.text}` : `Delete ${it.text}`} onclick={() => sure.hit(me, onremove)} onblur={() => sure.key === me && (sure.key = "")}>
      {#if sure.key === me}Delete?{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 5l6 6M11 5l-6 6" /></svg>{/if}
    </button>
  {:else}<span class="x-gap"></span>
  {/if}
</div>

<style>
  .row { display: flex; align-items: center; gap: 12px; min-height: 44px; padding: 6px 0; }
  .tick {
    flex: none; width: 24px; height: 24px; border-radius: 50%;
    display: grid; place-items: center;
    border: 1.5px solid var(--ink-faint); color: transparent;
    transition: background-color 150ms var(--ease-out), border-color 150ms var(--ease-out), transform 120ms var(--ease-out);
  }
  .tick:active { transform: scale(0.9); }
  .tick svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .done .tick { background: var(--accent); border-color: var(--accent); color: var(--accent-ink); }
  .txt { flex: 1; min-width: 0; display: grid; }
  .text { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; transition: color 150ms var(--ease-out); }
  .full .text { overflow: visible; white-space: normal; overflow-wrap: anywhere; }
  .row.full { align-items: flex-start; }
  .full { padding: 10px 0; } /* everything stands on the first line, and one line is in the middle */
  .full .x { margin: -1px 0; }
  .done .text { color: var(--ink-faint); text-decoration: line-through; }
  .tb { text-align: left; padding: 0; cursor: text; border-radius: 4px; }
  @media (hover: hover) and (pointer: fine) { .tb:hover { text-decoration: underline dotted var(--ink-faint); text-underline-offset: 3px; } }
  .ed { flex: 1; min-width: 0; display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .ed .et { flex: 1; min-width: 160px; }
  .go { display: flex; gap: 8px; }
  .from { font-size: 12px; color: var(--ink-faint); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .tags { order: 1; flex: none; display: flex; align-items: center; gap: 6px; }
  .kind, .date { padding: 3px 10px; border-radius: 999px; background: var(--hover); font-size: 12px; font-weight: 600; font-variant-numeric: tabular-nums; }
  .kind { background: var(--gold-soft); }
  .kind.near { background: var(--gold); color: var(--gold-ink); }
  .date.late { background: color-mix(in srgb, var(--bad) 16%, transparent); color: var(--bad); }
  .later { order: 2; flex: none; min-height: 28px; padding: 3px 11px; border-radius: 999px; border: 1px solid var(--card-line); font-size: 12px; font-weight: 600; color: var(--ink-soft); transition: background-color 150ms var(--ease-out); }
  @media (hover: hover) and (pointer: fine) { .later:hover { background: var(--hover); color: var(--ink); } }
  .x-gap { flex: none; width: 26px; } /* dates line up with rows that have a delete button */
  .x {
    flex: none; width: 26px; height: 26px; border-radius: 50%; display: grid; place-items: center;
    color: var(--ink-faint); opacity: 0; transition: opacity 150ms var(--ease-out), background-color 150ms var(--ease-out);
  }
  .x svg { width: 12px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .row:hover .x, .x:focus-visible { opacity: 1; }
  .x.ask { width: auto; padding: 0 8px; border-radius: 13px; opacity: 1; font-size: 12px; font-weight: 600; color: var(--accent); }
  @media (hover: hover) and (pointer: fine) { .x:hover { background: var(--hover); } }
  @media (max-width: 720px), (hover: none) {
    .tick { position: relative; }
    .tick::after { content: ""; position: absolute; inset: -10px; }
    .x { opacity: 1; } /* a finger has no hover, and an unseen button still takes taps */
  }
  @media (max-width: 720px) {
    /* The date goes under the text, so the text gets the width. */
    .row { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; column-gap: 12px; row-gap: 2px; }
    .tick { grid-area: 1 / 1; }
    .txt, .ed { grid-area: 1 / 2; }
    .x, .x-gap { grid-area: 1 / 3 / span 2; }
    .tags { grid-area: 2 / 2; justify-self: start; flex-wrap: wrap; }
    .later { grid-area: 1 / 3; position: relative; }
    .later::after { content: ""; position: absolute; inset: -8px 0; }
    .text, .from { white-space: normal; overflow-wrap: anywhere; }
    .x { position: relative; width: 32px; height: 32px; }
    .x::after { content: ""; position: absolute; inset: -6px; }
    .x-gap { width: 32px; }
    .row.full .x { margin-top: -4px; } /* on the middle of the tick */
    .kind, .date { padding: 3px 8px; }
    .ed { grid-column: 2 / 4; }
    .ed .et, .go { flex: 1 1 100%; }
    .go .btn { flex: 1; min-height: 44px; }
    .open .tick { margin-top: 10px; }
    .tb { position: relative; overflow: visible; }
    .tb::after { content: ""; position: absolute; inset: -11px 0; }
  }
</style>

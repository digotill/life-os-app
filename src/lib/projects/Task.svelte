<!-- One task of a list: tick, words, its kind, its day, and a round button that starts the clock for it. One
     that is due, late or without a day says "Tomorrow" under the mouse. A press on the words opens
     what can be done with it (TaskPop), a drag moves it. While it is changed its fields stand in its place. -->
<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { badDay, dateField } from "$lib/ui/DatePop.svelte";
  import Select from "$lib/ui/Select.svelte";
  import { hold } from "$lib/mind/autosave";
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import KindPick from "./KindPick.svelte";
  import type { Desk } from "./desk.svelte";
  import TreatChip from "$lib/TreatChip.svelte";
  import { days, dueSays, kindOf, listNames, rowOf, withKind, type Group, type Kind, type Step } from "./logic";

  let { desk, g, id, it }: { desk: Desk; g: Group; id: string; it: Step } = $props(); // `id` is the key of the task

  const own = $derived(kindOf(it.text)); // as it is typed
  const row = $derived(rowOf(it)); // as it is shown
  const late = $derived(!it.done && !!it.date && days(desk.today, it.date) < 0);
  const near = $derived(!it.done && !!it.date && !late && days(desk.today, it.date) <= 7);
  const open = $derived(desk.editing === id);
  const off = $derived(!it.done && (!it.date || it.date <= desk.today)); // it can be put off

  let draft = $state({ name: "", kind: "" as Kind, date: "", to: "" });
  let busy = $state(false);
  let el = $state<HTMLElement>();
  $effect.pre(() => { if (open) untrack(() => (draft = { ...own, date: it.date ?? "", to: g.id })); });
  const shut = () => { if (desk.editing === id) desk.editing = ""; };
  // The old words stay as they are when only the date or the list changes.
  const typed = () => (draft.name.trim() === own.name && draft.kind === own.kind ? it.text : withKind(draft.kind, draft.name));
  async function save(e?: Event) {
    e?.preventDefault();
    if (busy || badDay(el)) return;
    const text = typed();
    if (!draft.name.trim() || (text === it.text && draft.date === (it.date ?? "") && draft.to === g.id)) return shut();
    busy = true;
    const box = el!.getBoundingClientRect();
    if (await desk.change(g.id, id, it, text, draft.date, draft.to, box)) shut(); // a failed one stays open, so the typed text is not lost
    else if (gone) lose();
    busy = false;
  }
  // The other computer renamed the line or took it out: its row goes, the typed words do not.
  let gone = false;
  function lose() {
    const text = typed(), { date, to } = draft;
    shut();
    if (draft.name.trim() && text !== it.text) desk.strand(text, () => desk.add(to, text, date));
  }
  onDestroy(() => { gone = true; if (open && !busy) lose(); });
  // An open row is typed text too: a click on the open tab saves it first. Still open after that means it failed.
  const keep = () => save().then(() => !open);
  $effect(() => { if (open) return hold(keep); });
  $effect(() => (phone.current && open ? onBack(keep) : undefined)); // Android's Back saves it
  const esc = (e: KeyboardEvent) => { if (e.key === "Escape" && !e.defaultPrevented) { e.stopPropagation(); shut(); } };
  const focus = (el: HTMLInputElement) => { el.focus(); el.select(); };
</script>

<div class="row" class:done={it.done} class:open bind:this={el}>
  <button class="tick" role="checkbox" data-own aria-checked={it.done} aria-label={`${row.name}${it.done ? ", done" : ""}`} onclick={() => desk.tick(id, !it.done)}>
    <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.5l2.6 2.5L12 5.5" /></svg>
  </button>
  {#if open}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <form class="ed" onsubmit={save} onkeydown={esc}>
      <input data-prose data-at class="field et" bind:value={draft.name} aria-label="Name of {own.name}" use:focus disabled={busy} />
      <KindPick bind:kind={draft.kind} label="Kind of {own.name}" />
      <input class="field" data-date use:dateField={[draft.date, (v) => (draft.date = v)]} aria-label="Date of {own.name}, may stay empty" disabled={busy} />
      <Select class="sm" bind:value={draft.to} label="List of {own.name}" options={listNames(desk.groups)} />
      <span class="go"><button class="btn sm pri" disabled={busy || !draft.name.trim()}>Save</button><button type="button" class="btn sm" onclick={shut}>Cancel</button></span>
    </form>
  {:else}
    <button class="text" aria-haspopup="dialog" aria-expanded={desk.asked?.key === id} onclick={(e) => desk.ask(g.id, id, e.currentTarget)}><span class="name" data-words={row.name}>{row.name}</span></button>
    {#if it.treat}<TreatChip treat={it.treat} />{/if}
    {#if row.kind || it.date || off}
      <span class="tags" class:off>
        {#if row.kind}<span class="kind" class:near>{row.kind}</span>{/if}
        {#if it.date && !it.done}<span class="date" class:late>{dueSays(it.date, desk.today)}{row.time ? ` ${row.time}` : ""}</span>{/if}
        {#if off}<button class="put" aria-label="Tomorrow: {row.name}" onclick={() => desk.tomorrow(id, it)}>Tomorrow</button>{/if}
      </span>
    {/if}
    {#if !it.done}
      <button class="play" aria-label="Start the clock for {row.name}" onclick={() => desk.start(row.name)}>
        <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 4.4a4.9 4.9 0 1 0 0 9.8a4.9 4.9 0 1 0 0-9.8M8 9.3V6.6M6.5 1.8h3" /></svg>
      </button>
    {/if}
  {/if}
</div>

<style>
  .row { display: flex; align-items: flex-start; gap: 12px; min-height: 44px; padding: 8px 0; } /* a long name takes more lines, the rest stands on the first */
  .tick, .tags { margin: 2px 0; }
  /* The tick: the box fills from its middle, the check is drawn, and a line runs out of the box through the words. Pressed again
     halfway, each part turns round where it is. */
  .tick {
    flex: none; position: relative; width: 24px; height: 24px; border-radius: 50%;
    display: grid; place-items: center;
    border: 1.5px solid var(--ink-faint); color: var(--accent-ink);
    transition: transform 160ms var(--spring);
  }
  .tick:active { transform: scale(0.86); }
  .tick::before { content: ""; position: absolute; inset: -1.5px; border-radius: 50%; background: var(--accent); opacity: 0; transform: scale(0.3); transition: transform 170ms var(--ease-out), opacity 110ms var(--ease-out); }
  .done .tick::before { opacity: 1; transform: none; }
  .tick svg { position: relative; width: 14px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; clip-path: inset(0 100% 0 0); transition: clip-path 200ms var(--ease-out); }
  .done .tick svg { clip-path: inset(0); transition-delay: 20ms; }
  .text { flex: 1; min-width: 0; min-height: 28px; padding: 0; text-align: left; border-radius: 4px; }
  .name { position: relative; display: inline-block; max-width: 100%; overflow-wrap: anywhere; vertical-align: top; }
  .name::after { content: attr(data-words) / ""; position: absolute; inset: 0; color: transparent; text-decoration: line-through; text-decoration-color: var(--ink); clip-path: inset(0 100% 0 0); transition: clip-path 300ms var(--ease-out); }
  .done .name::after { clip-path: inset(0); transition-delay: 35ms; }
  .text, .tags { transition: opacity 200ms var(--ease-out); }
  .done :is(.text, .tags) { opacity: 0.58; }
  .tags { flex: none; display: flex; align-items: center; gap: 8px; min-height: 24px; }
  .date { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .date.late { color: var(--bad); }
  .kind { padding: 2px 10px; border-radius: 999px; background: var(--gold-soft); font-size: 12px; font-weight: 600; }
  .kind.near { background: var(--gold); color: var(--gold-ink); }
  .play {
    flex: none; position: relative; width: 30px; height: 30px; margin: -1px 0; border-radius: 50%; display: grid; place-items: center;
    color: var(--ink-soft); background: var(--hover); transition: opacity 120ms var(--ease-out), transform 130ms var(--ease-out), background-color 150ms var(--ease-out);
  }
  .play svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; }
  .put { display: none; }
  .play:active { transform: scale(0.92); }
  @media (hover: hover) and (pointer: fine) {
    .play { opacity: 0; }
    .row:hover .play, .row:focus-within .play { opacity: 1; }
    /* "Tomorrow" stands where the day was, so no word moves. */
    .tags.off { position: relative; justify-content: flex-end; min-width: 82px; }
    .put { display: block; position: absolute; right: 0; top: 50%; height: 28px; margin-top: -14px; padding: 0 11px; border-radius: 999px; border: 1px solid var(--card-line); font-size: 12px; font-weight: 600; color: var(--ink-soft); opacity: 0; transition: opacity 120ms var(--ease-out), background-color 150ms var(--ease-out); }
    .off .date { transition: opacity 120ms var(--ease-out); }
    .row:is(:hover, :focus-within) .put { opacity: 1; }
    .row:is(:hover, :focus-within) .off .date { opacity: 0; }
    .put:hover { background: var(--hover); color: var(--ink); }
    .play:hover { background: var(--accent); color: var(--accent-ink); }
    .text:hover .name { text-decoration: underline dotted var(--ink-faint); text-underline-offset: 3px; }
  }
  .ed { flex: 1; min-width: 0; display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .ed .et { flex: 1 1 240px; min-width: 160px; }
  .go { display: flex; gap: 8px; }

  @media (max-width: 720px), (hover: none) {
    .tick::after { content: ""; position: absolute; inset: -10px; }
    .play::after { content: ""; position: absolute; inset: -7px; } /* 44 px for a finger */
  }
  @media (max-width: 720px) {
    /* The kind and the day go under the words, so the words get the width. */
    .row { display: grid; grid-template-columns: auto minmax(0, 1fr) auto; column-gap: 12px; row-gap: 0; }
    .tick { grid-area: 1 / 1; }
    .text, .ed { grid-area: 1 / 2; }
    .text { position: relative; }
    .text::after { content: ""; position: absolute; inset: -8px 0; }
    .tags { grid-area: 2 / 2 / 3 / 4; flex-wrap: wrap; min-height: 0; margin: 0; }
    .play { grid-area: 1 / 3; }
    .open .tick { margin-top: 10px; }
    .ed { grid-column: 2 / 4; }
    .ed .et, .go { flex: 1 1 100%; }
    .go .btn { flex: 1; }
  }
</style>

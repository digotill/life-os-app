<!-- Under the year: every stretch of days, such as a semester, a holiday or a trip. A press opens one and lights its days above; here it is
     added, changed and taken away. A holiday that the app works out itself opens as a new one with its days in it, and gives way to it.
     With `card` it is that form alone, on a small card under the line of Details that was pressed. -->
<script module lang="ts">
  import { keeper } from "./kept";
  const words = keeper<{ name: string; from: string; to: string }>();
</script>

<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import { goto } from "$app/navigation";
  import { closes } from "$lib/shell/first.svelte";
  import { ymd } from "$lib/plan-logic";
  import { dialog } from "$lib/media/dialog";
  import { portal } from "$lib/media/portal";
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import { pop } from "$lib/ui/pop";
  import { addDays, daysBetween, parseTime, spanLabel } from "../calendar-time";
  import type { Beside } from "./beside.svelte";
  import { periodName, periodTitle, type Quiet } from "./quiet";
  import { newDraft, type CalendarStore, type Ev } from "./store.svelte";
  import { under } from "./under";
  import "./bar.css";

  let { cal, beside, from, to, gate, lit = $bindable(null), onday, card }: {
    cal: CalendarStore; beside: Beside;
    /** The days a new period starts with: today, or the first day shown. */
    from: string; to: string;
    gate: boolean; lit?: string | null; onday: (d: Date) => void;
    /** In Details: the period that is changed, null for a new one, what was pressed, and the way to close it. */
    card?: { q: Quiet<Ev> | null; by: Element; shut: () => void };
  } = $props();

  /** `ev`: the event that is changed, none for a new one. `why`: what the row under the names says. */
  let form = $state<{ name: string; from: string; to: string; ev?: Ev; says?: string } | null>(null);
  let was = { name: "", from: "", to: "" }; // the period as it opened
  let shown = $state<string | null>(null); // an open row with nothing to type: a trip, or a period of many events
  let sending = $state(false);
  let saidNo = $state("");
  let first = $state<HTMLInputElement>();
  const fits = $derived(!!form && !!periodName(form.name) && !!form.from && !!form.to && form.to >= form.from);
  const same = $derived(!!form?.ev && form.name === was.name && form.from === was.from && form.to === was.to);

  // A press beside the card saves it. Escape, Cancel and a save drop what was typed.
  // svelte-ignore state_referenced_locally
  const kept = card && words(card.q?.key ?? null);
  if (kept) onDestroy(kept.close);

  export const close = () => {
    if (card) { kept!.set(); card.shut(); return true; } // its fields go with it, not before it
    const open = !!form || !!shown || !!lit;
    form = shown = lit = null;
    saidNo = "";
    return open;
  };
  closes(() => form || shown || lit, close);

  async function show(f: NonNullable<typeof form>) {
    shown = null;
    saidNo = "";
    was = { name: f.name, from: f.from, to: f.to };
    form = { ...f, ...kept?.get() };
    await tick();
    first?.focus();
    if (!f.ev) first?.select();
  }
  function add() {
    if (!cal.newCal()) return cal.cantNew();
    lit = null;
    show({ name: "", from, to: from });
  }
  function press(q: Quiet<Ev>) {
    if (lit === q.key) return void close();
    if (q.events[0]?.id.startsWith("tmp-")) return; // it is still being saved
    form = null;
    lit = q.key;
    const [a, b, ev] = [ymd(q.from), ymd(addDays(q.to, -1)), q.events[0]];
    if (q.kind === "holiday" && cal.newCal()) return void show({ name: q.name, from: a, to: b, says: "Life OS works these days out. Save your own, and they take its place." });
    if (q.kind === "period" && q.events.length === 1 && !ev.recurring_id && ev.all_day && cal.writable(ev)) return void show({ name: q.name, from: a, to: b, ev });
    shown = q.key;
  }

  async function send(e?: SubmitEvent) {
    e?.preventDefault();
    if (!form || !fits || sending) return;
    if (same) return void close();
    const f = form, days = daysBetween(parseTime(f.from, true), parseTime(f.to, true)) + 1;
    const goes = cal.newCal();
    if (!f.ev && !goes) return cal.cantNew();
    sending = true;
    saidNo = "";
    const title = periodTitle(f.name, days, f.ev?.title);
    const ok = f.ev
      ? await cal.update(f.ev.id, { ...f.ev, title, start: f.from, end: ymd(addDays(parseTime(f.to, true), 1)) })
      : await cal.save({ ...newDraft(goes!.id, parseTime(f.from, true), 0, 0), title, allDay: true, days });
    sending = false;
    if (ok) { if (form === f) close(); } // else the words stay, and the line under them says why
    else saidNo = cal.note || "It was not saved.";
  }
  function take() {
    const ev = form?.ev && cal.events.find((x) => x.id === form!.ev!.id);
    close();
    if (ev) cal.remove(ev);
  }
  // svelte-ignore state_referenced_locally
  if (card) {
    if (card.q) press(card.q);
    else add();
    $effect(() => { if (!sending) kept!.set(form && (form.name !== was.name || form.from !== was.from || form.to !== was.to) ? { name: form.name, from: form.from, to: form.to } : undefined); });
    $effect(() => onBack(close));
  }
  const beyond = (e: Event) => card && !sending && !(e.target as HTMLElement).closest?.(".percard, .selmenu") && away();
  /** Leaving the card saves what was typed. What is only half there waits for its next opening, and a line says so. */
  function away() {
    if (!kept?.get()) return card!.shut();
    if (fits) return void send();
    cal.say(form?.name.trim() ? `“${form.name.trim()}” is not saved. Its days are not right yet.` : "The period is not saved. It has no name yet.");
    card!.shut();
  }
  const count = (n: number) => `${n} ${n === 1 ? "day" : "days"}`;
</script>

<svelte:window onpointerdown={beyond} onscrollcapture={(e) => !phone.current && beyond(e)} />

{#snippet says(q: Quiet<Ev>)}
  <p class="says">
    {#if q.trip}It comes from Travel.<button class="btn sm" onclick={() => goto(`/travel?trip=${encodeURIComponent(q.trip!)}`)}>Open Travel</button>
    {:else}It is made of events.<button class="btn sm" onclick={() => onday(q.from)}>Open its first day</button>{/if}
  </p>
{/snippet}
{#snippet fields()}
  {#if form}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
    <form class="newform" onsubmit={send} onkeydown={(e) => { if (e.key === "Escape") { e.stopPropagation(); close(); } }}>
      <input class="field pname" bind:this={first} bind:value={form.name} placeholder="First semester" aria-label="Name of the period" maxlength="200" autocomplete="off" disabled={sending} />
      <span class="span"><input class="field" data-date use:dateField={[form.from, (v) => { if (!v) return; form!.from = v; if (form!.to < v) form!.to = v; }]} aria-label="First day" disabled={sending} />
      to
      <input class="field" data-date use:dateField={[form.to, (v) => { if (v) form!.to = v; }, form.from]} aria-label="Last day" disabled={sending} /></span>
      <span class="go">
        {#if form.ev}<button type="button" class="btn sm" disabled={sending} onclick={take}>Delete</button>{/if}
        <button type="button" class="btn sm" onclick={close}>Cancel</button><button class="btn sm pri" disabled={!fits || sending}>{sending ? "Saving…" : form.ev ? "Save" : "Add"}</button>
      </span>
      {#if form.says}<p class="says">{form.says}</p>{/if}
      {#if saidNo}<p class="problem" role="alert">{saidNo}</p>{/if}
    </form>
  {/if}
{/snippet}

{#if card}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
  <div class="percard float" role="dialog" aria-label={card.q?.name ?? "New period"} tabindex="-1" use:portal use:dialog use:under={card.by} transition:pop|global onkeydown={(e) => { if (e.key === "Escape") { e.stopPropagation(); close(); } }}>
    {@render fields()}
    {#if card.q && shown}<b class="name serif-i">{card.q.name}</b>{@render says(card.q)}{/if}
  </div>
{:else}
<section class="card periods">
  <header><h2>Periods</h2>{#if !gate && !form}<button class="btn sm pri newp" onclick={add}>+ New period</button>{/if}</header>
  {@render fields()}
  <ul class="list">
    {#each beside.quiet as q (q.key)}
      <li>
        <button class="row stretch" class:on={lit === q.key} aria-pressed={lit === q.key} style:--tone={q.tone} onclick={() => press(q)}>
          <span class="name serif-i">{q.name}</span>
          <span class="dates">{spanLabel(q.from, q.to)}<b>{count(daysBetween(q.from, q.to))}</b></span>
        </button>
        {#if shown === q.key}{@render says(q)}{/if}
      </li>
    {:else}
      <li class="empty">No period in these months.</li>
    {/each}
  </ul>
</section>
{/if}

<style>
  .periods { padding: 14px 16px 16px; }
  header { display: flex; align-items: center; justify-content: space-between; gap: 8px; min-height: 32px; margin-bottom: 8px; }
  h2 { margin: 0; font-size: 17px; font-weight: 700; }
  .newform { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 12px; margin: 0 0 14px; }
  .pname { flex: 1 1 220px; font-size: 15px; }
  .span { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; font-size: 13px; color: var(--ink-soft); }
  .go { display: flex; gap: 6px; margin-left: auto; }
  .says, .problem { flex: 1 0 100%; margin: 0; font-size: 13px; color: var(--ink-soft); }
  .problem { color: var(--accent); }
  .list { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 250px), 1fr)); gap: 8px; align-items: start; }
  .row {
    display: grid; gap: 2px; width: 100%; min-height: 58px; padding: 8px 16px 9px; border-radius: 18px; text-align: left;
    transition: transform 160ms var(--ease-out), background-color 150ms var(--ease-out);
  }
  .row:active { transform: scale(0.98); }
  .row.on, .row.on:hover { background-color: color-mix(in oklab, var(--tone) calc(var(--stretch) + 20%), transparent); }
  .name { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 20px; line-height: 1.2; color: color-mix(in oklab, var(--tone) 55%, var(--ink)); }
  .dates { display: flex; flex-wrap: wrap; justify-content: space-between; gap: 0 10px; font-size: 12.5px; color: var(--ink); font-variant-numeric: tabular-nums; }
  .dates b { font-weight: 600; margin-left: auto; }
  li .says { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 10px; padding: 8px 8px 2px 16px; }
  .empty { font-size: 13px; color: var(--ink-soft); }
  .percard { position: fixed; z-index: 80; width: 340px; padding: 14px; border-radius: 18px; }
  .percard .newform { margin: 0; }
  .percard .span { width: 100%; }
  .percard .span input { flex: 1; width: 0; min-width: 0; padding: 0 10px; }
  .percard > .says { display: flex; align-items: center; justify-content: space-between; margin-top: 8px; }
  @media (hover: hover) and (pointer: fine) { .row:hover { background-color: color-mix(in oklab, var(--tone) calc(var(--stretch) + 6%), transparent); } }
  @media (max-width: 720px) {
    .percard { left: 10px; right: 10px; bottom: calc(env(safe-area-inset-bottom, 0px) + 10px); width: auto; }
    .pname, .span input, .newp { min-height: 44px; }
    .span { flex: 1 0 100%; flex-wrap: nowrap; }
    .span input { flex: 1; width: 0; min-width: 0; padding: 0 10px; font-size: 15px !important; } /* two dates on one line; a press opens the calendar, no keyboard, so no zoom */
    .go { flex: 1 0 100%; }
    .go .btn { flex: 1; }
  }
</style>

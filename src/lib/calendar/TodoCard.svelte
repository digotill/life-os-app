<!-- The card of a to-do in the calendar: its day, and its hours. Everything a drag can do is here too, for a finger and for the keyboard. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { goto } from "$app/navigation";
  import { portal } from "$lib/media/portal";
  import { onBack } from "$lib/ui/back";
  import { pop } from "$lib/ui/pop";
  import { phone } from "$lib/phone";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import { duration, midnight, ymd } from "../calendar-time";
  import { fmtDate } from "$lib/fmt";
  import type { Beside, Due } from "./beside.svelte";
  import TimeField from "./TimeField.svelte";
  import { TODO_LEN } from "./todo-time";
  import { undo } from "$lib/undo.svelte";
  import { under } from "./under";

  let { due, day, by, beside, free, onclose }: {
    due: Due; day: Date; by: Element; beside: Beside;
    /** A free place of the day, for a to-do that has no time yet. */
    free: (d: Date) => [number, number];
    onclose: () => void;
  } = $props();

  const start = () => (due.time ? [due.time.s, due.time.e] : free(day));
  // svelte-ignore state_referenced_locally
  const [s0, e0] = start();
  // svelte-ignore state_referenced_locally
  let on = $state(day);
  const e00 = Math.min(1440, e0 > s0 ? e0 : s0 + TODO_LEN);
  let s = $state(s0), e = $state(e00);
  let badS = $state(false), badE = $state(false);
  const ok = $derived(!badS && !badE && e > s && e <= 1440);
  const text = (v: string) => (v ? fmtDate(new Date(`${v}T00:00`), { weekday: "short", day: "numeric", month: "short" }) : "");

  const file = $derived(encodeURIComponent(due.it.file));
  const href = $derived(due.it.goal ? `/plan/projects?project=${file}` : "/plan/todo");
  const where = $derived(due.it.goal ? "Open the project" : "Open To-do");

  // `due` is gone once the card is closed, so it is read before.
  function put(from: number | null, to?: number) { const t = due; onclose(); beside.place(t, on, from, to); }
  function leave() { const to = href; onclose(); goto(to); }
  function save(ev: Event) {
    ev.preventDefault();
    if (ok) put(s, e);
  }
  let card = $state<HTMLElement>();
  onMount(() => {
    const was = document.activeElement as HTMLElement | null;
    card?.focus({ preventScroll: true });
    return () => { if (was?.isConnected) was.focus({ preventScroll: true }); };
  });
  $effect(() => onBack(onclose));
  const outside = (ev: PointerEvent) => !(ev.target as HTMLElement).closest(".todocard, .selmenu") && away();
  /** Leaving the card saves what was changed in it. Escape does not. */
  function away() {
    const now = [+on, s, e].join() !== [+day, s0, e00].join();
    if (now && ok) return put(s, e);
    onclose();
    if (now || badS || badE) undo.problem = "The new time is not saved. It was not right yet.";
  }
</script>

<svelte:window onpointerdown={outside} onscrollcapture={(ev) => !phone.current && !(ev.target as HTMLElement).closest?.(".selmenu") && away()} />

<!-- svelte-ignore a11y_no_noninteractive_element_to_interactive_role -->
<form bind:this={card} class="todocard float" tabindex="-1" role="dialog" aria-label="To-do: {due.name}" use:portal use:under={by} transition:pop onsubmit={save}
  onkeydown={(ev) => { if (ev.key === "Escape") { ev.stopPropagation(); onclose(); } }}>
  <b class="name">{due.name}</b>
  {#if due.it.goal}<span class="from">{due.it.goal}</span>{/if}
  <div class="row">
    <input data-date class="chip" use:dateField={[ymd(on), (v) => (on = v ? midnight(new Date(`${v}T00:00`)) : new Date(on)), "", text]} aria-label="Day" />
    <TimeField value={s} label="Starts" bind:invalid={badS} onchange={(v) => { e = Math.min(1440, v + e - s); s = v; }} />
    <span class="dash">–</span>
    <TimeField value={e} after={s} label="Ends" bind:invalid={badE} onchange={(v) => (e = v)} />
    <span class="len">{ok ? duration(e - s) : ""}</span>
  </div>
  {#if badS || badE}<p role="alert">That is not a time. Try 18:30 or 6pm.</p>{:else if !ok}<p role="alert">It has to end on the same day.</p>{/if}
  <div class="foot">
    <button type="button" class="quiet" onclick={leave}>{where}</button>
    {#if due.time}<button type="button" class="quiet" onclick={() => put(null)}>Take out the time</button>{/if}
    <button class="save" disabled={!ok}>{due.time ? "Save" : "Put it in the day"}</button>
  </div>
</form>

<style>
  .todocard { position: fixed; z-index: 80; width: 420px; display: grid; gap: 8px; padding: 14px; border-radius: 18px; outline: none; }
  .name { font-size: 16px; overflow-wrap: anywhere; }
  .from { margin-top: -6px; font-size: 12px; color: var(--ink-soft); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .chip { width: auto; field-sizing: content; min-width: 6ch; min-height: 32px; padding: 0 12px; border: 0; border-radius: 10px; background: var(--field); font-size: 14px; font-weight: 500; }
  .dash { color: var(--ink-soft); }
  .len, p { font-size: 12px; color: var(--ink-soft); }
  p { margin: 0; }
  .foot { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 6px; margin-top: 2px; }
  .foot button { min-height: 32px; padding: 0 12px; border-radius: 999px; font-size: 12px; font-weight: 600; transition: transform 160ms var(--ease-out); }
  .foot button:active { transform: scale(0.97); }
  .quiet { color: var(--ink-soft); }
  .save { margin-left: auto; background: var(--accent); color: var(--accent-ink); }
  .save:disabled { opacity: 0.45; }
  @media (hover: hover) and (pointer: fine) { .quiet:hover { background: var(--hover); color: var(--ink); } }
  @media (max-width: 720px) {
    .todocard { left: 10px; right: 10px; bottom: calc(env(safe-area-inset-bottom, 0px) + 10px); width: auto; }
    .chip, .row :global(input) { min-height: 44px; font-size: 16px; }
    .foot button { min-height: 44px; font-size: 14px; }
    .save { flex: 1 0 100%; }
  }
</style>

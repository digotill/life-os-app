<!-- In the card of a repeat, after Delete: which days go. After Save (`change`): which days take the change, this one or also all after it. It stands in the place of the card's own rows. Each answer acts at once, as the
     Undo bar takes it back. "A stretch of days" opens two dates and says how many days that takes out before it does. -->
<script lang="ts">
  import { onMount, tick } from "svelte";
  import { badDay, dateField } from "$lib/ui/DatePop.svelte";
  import { fmtDate } from "$lib/fmt";
  import { addDays, parseTime, ymd } from "../calendar-time";
  import type { Gone } from "./repeat";

  let { day, stretch = false, change = false, own, days, onpick, onback }: {
    /** The day of the card, as YYYY-MM-DD. */
    day: string;
    /** The stretch is open from the start. */
    stretch?: boolean;
    change?: boolean;
    /** The calendar is in Life OS. At Google each day of a stretch is a delete by itself. */
    own: boolean;
    /** The days of this repeat between two dates. */
    days: (from: string, to: string) => Promise<string[]>;
    onpick: (how: Gone) => void;
    onback: () => void;
  } = $props();

  const text = (v: string) => (v ? fmtDate(parseTime(v, true), { weekday: "short", day: "numeric", month: "short" }) : "");
  // svelte-ignore state_referenced_locally
  let from = $state(day), to = $state(""), open = $state(stretch);
  let hit = $state.raw<string[] | null>(null); // null: being counted
  let last = $state<HTMLInputElement>(), first = $state<HTMLButtonElement>();
  $effect(() => {
    if (!open || !to) return;
    let gone = false;
    hit = null;
    days(from, to).then((l) => { if (!gone) hit = l; }, () => { if (!gone) hit = []; });
    return () => { gone = true; };
  });
  // A repeat that was cut before starts later than he may think: "all of them" says from which day.
  let began = $state("");
  onMount(() => {
    if (!own || change) return;
    const back = ymd(addDays(parseTime(day, true), -3 * 366));
    days(back, day).then((l) => { if (l[0] && l[0] > ymd(addDays(parseTime(back, true), 400))) began = l[0]; }, () => {}); // else it began before that
  });
  const n = $derived(hit?.length ?? 0);
  const count = $derived(n === 1 ? "1 day" : `${n} days`);
  const says = $derived(!to ? "Choose the last day. That day goes too." : hit === null ? "Counting…" : !n ? "It has no day in this time."
    : `${n === 1 ? `Only ${text(hit[0])} goes` : `${count} go, from ${text(hit[0])} to ${text(hit[n - 1])}`}. The ones before and after stay.`);
  async function unfold() {
    open = !open;
    if (!open) return;
    await tick();
    last?.focus({ preventScroll: true });
    last?.closest("form")?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }
  $effect(() => { (open ? last : first)?.focus({ preventScroll: true }); }); // the keyboard goes on from the button that was pressed
</script>

<div class="ask" role="group" aria-label={change ? "Change which days?" : "Delete which days?"}>
  <p class="q">{change ? "Change which days?" : "Delete which days?"}</p>
  <button type="button" class="opt" bind:this={first} onclick={() => onpick("one")}><b>Only this one</b><span>{text(day)}</span></button>
  {#if change}
    <button type="button" class="opt" onclick={() => onpick("later")}><b>This and all after it</b><span>from {text(day)} on</span></button>
  {:else}
  <div class="opt-box" class:open>
    <button type="button" class="opt" aria-expanded={open} onclick={unfold}><b>A stretch of days</b><span>like a holiday, then it goes on</span></button>
    {#if open}
      <div class="pick">
        <input data-date class="chip" use:dateField={[from, (v) => { if (!v) { from = String(from); return; } from = v; if (to && to < v) to = ""; }, "", text]} aria-label="First day that goes" />
        <span class="to">to</span>
        <input data-date class="chip" bind:this={last} use:dateField={[to, (v) => (to = v), from, text]} placeholder="Last day" aria-label="Last day that goes" />
      </div>
      <p class="says" aria-live="polite">{says}{#if !own && n > 0} Google cannot bring them back later, only Undo can.{/if}</p>
      <button type="button" class="go" disabled={!to || !n} onclick={(e) => !badDay(e.currentTarget.parentElement) && onpick([from, to])}>{n ? `Take ${count} out` : "Take them out"}</button>
    {/if}
  </div>
  <button type="button" class="opt" onclick={() => onpick("later")}><b>This and all after it</b><span>it ends before {text(day)}</span></button>
  <button type="button" class="opt" onclick={() => onpick("all")}><b>All of them</b><span>{began ? `from ${text(began)} on` : "also the ones before"}</span></button>
  {/if}
  <button type="button" class="back" onclick={onback}>Back</button>
</div>

<style>
  .ask { display: grid; grid-template-columns: minmax(0, 1fr); gap: 6px; animation: in 200ms var(--ease-out); }
  @keyframes in { from { opacity: 0; transform: translateY(6px); } }
  .q { margin: 0 2px 2px; font-size: 14px; font-weight: 600; }
  button { transition: background-color 150ms var(--ease), transform 160ms var(--ease); }
  button:active:not(:disabled) { transform: scale(0.985); }
  .opt { display: flex; flex-wrap: wrap; align-items: baseline; align-content: center; gap: 0 10px; width: 100%; min-height: 40px; padding: 9px 12px; border-radius: 12px; background: var(--field); text-align: left; font-size: 14px; }
  .opt b { font-weight: 600; }
  .opt span { font-size: 12px; color: var(--ink-soft); }
  .opt:hover { background: var(--hover); }
  .opt-box.open { border-radius: 14px; background: var(--field); padding-bottom: 12px; }
  .open .opt { background: none; }
  .pick { display: flex; align-items: center; gap: 8px; padding: 2px 12px 0; }
  .chip { flex: 1 1 0; min-width: 0; min-height: 34px; padding: 0 12px; border: 0; border-radius: 10px; background: var(--card); font-size: 14px; font-weight: 500; }
  .chip::placeholder { font-weight: 400; }
  .to { color: var(--ink-faint); }
  .says { margin: 8px 12px 10px; min-height: 2.8em; font-size: 12.5px; line-height: 1.4; color: var(--ink-soft); }
  .go { margin-left: 12px; padding: 0 16px; min-height: 34px; border-radius: 999px; background: var(--accent); color: var(--accent-ink); font-size: 13px; font-weight: 600; }
  .go:disabled { opacity: 0.45; cursor: default; }
  .back { justify-self: end; margin-top: 2px; padding: 0 14px; min-height: 32px; border-radius: 999px; background: var(--hover); color: var(--ink-soft); font-size: 12px; font-weight: 600; }
  .back:hover { color: var(--ink); }
  @media (max-width: 720px) { .opt { min-height: 48px; font-size: 15px; } .opt span { font-size: 13px; } .chip, .go, .back { min-height: 44px; font-size: 16px; } }
</style>

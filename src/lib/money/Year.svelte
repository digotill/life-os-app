<!-- What a year brings in, and the twelfth of it that a month may cost. What the bank lines show is there by itself: student finance, and pay
     that comes each month. A change is kept in the plan and stands above the lines. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import Select from "$lib/ui/Select.svelte";
  import { stay } from "$lib/shell/typed";
  import { takeFocus } from "$lib/run";
  import { offerBack } from "$lib/undo.svelte";
  import * as api from "./money";
  import { dayLong, dayShort } from "./dates";
  import type { maybePay } from "./books";
  import type { Desk } from "./desk.svelte";
  import { esc } from "./esc";
  import { EVERY, incomeText, money, monthOf, readAmount, TERMS, type Earn, type Plan, type Year } from "./money-logic";

  let { year, plan, bills, maybe, today, loaded, desk }: { year: Year; plan: Plan; /** pay that is marked as a move or as passed on */ maybe: ReturnType<typeof maybePay>; /** what they take from a month */ bills: number; today: string; loaded: boolean; desk: Desk } = $props();
  // The typed ones stand first, in the order of the plan (year.rs).
  const line = (i: number) => (year.list[i]?.found ? undefined : plan.income[i]);

  const OFTEN = [TERMS, ...EVERY];
  let form = $state(""), f = $state({ name: "", amount: "", every: "every month", next: "" });
  const key = (e: Earn) => `${e.found ? "found" : "typed"}:${e.name}`;
  $effect(() => (phone.current && form ? onBack(() => (form = "")) : undefined));
  let card = $state<HTMLElement>();
  function start(k: string, e?: Earn) {
    if (form && stay(card)) return; // only Cancel and Escape throw typed words away
    desk.oops.at = "";
    if (form === k) { form = ""; return; }
    f = { name: e?.name ?? "", amount: e ? String(e.amount) : "", every: e ? e.every || "once" : "every month", next: e?.next ?? "" };
    form = k;
  }
  function save(ev: SubmitEvent, i = -1) {
    ev.preventDefault();
    if (desk.busy || desk.wrong("year", f.name, f.amount)) return;
    if (f.every === "once" && !f.next) { desk.oops = { at: "year", text: "Add the day it comes." }; return; }
    const text = incomeText(f.name, readAmount(f.amount), f.every, f.next), was = line(i);
    desk.run(() => (was ? api.planEdit(was, text) : api.planAdd("Income", text)), () => (form = ""));
  }
  function remove(e: Earn, i: number) {
    const was = line(i);
    desk.run(async () => {
      if (was) await api.planRemove(was);
      else { await api.setBack(e.name, "stop", today); offerBack("Removed", e.name, () => api.setBack(e.name, "keep", today)); }
    }, () => (form = ""));
  }
</script>

{#snippet fields(i: number)}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions (keys come from the fields inside) -->
  <form class="sub" onsubmit={(ev) => save(ev, i)} onkeydown={esc(() => (form = ""))}>
    <input class="field grow" bind:value={f.name} placeholder="My pay" aria-label="Name" use:takeFocus />
    <input class="field w" bind:value={f.amount} inputmode="decimal" placeholder="£300" aria-label="Amount" />
    <Select bind:value={f.every} label="How often" options={OFTEN.includes(f.every) ? OFTEN : [f.every, ...OFTEN]} />
    <input class="field" data-date use:dateField={[f.next, (v) => (f.next = v)]} aria-label="The day it comes next" />
    <button class="btn pri sm" disabled={desk.busy}>{i < 0 ? "Add" : "Save"}</button>
    <button type="button" class="btn sm" onclick={() => (form = "")}>Cancel</button>
    {#if desk.oops.at === "year" && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}
  </form>
{/snippet}

<section bind:this={card} class="card pad year rise" style="--d: 170ms" data-tell="Your income in a year, and what a month may cost">
  <div class="head"><h2>A year</h2><button class="btn sm" aria-expanded={form === "new"} onclick={() => start("new")}>Add income</button></div>
  {#if year.total}
    <p class="big"><b>{money(Math.floor(year.month))}</b> a month at most</p>
    <p class="meta sum">{money(Math.round(year.total))} in a year, divided by 12.{bills ? ` Your bills take ${money(Math.round(bills))} of it.` : ""}</p>
  {/if}
  {#if maybe}
    <div class="maybe" role="group" aria-label="Is it income?"><span><b>{maybe.name}</b> pays {money(maybe.amount)} each month. Now it counts as money that only goes through. Is it your income?</span>
      <button class="btn pri sm" disabled={desk.busy} onclick={() => desk.run(() => api.setCat(monthOf(maybe.line.date), maybe.line, `Income: ${maybe.name}`, maybe.words))}>It is income</button>
      <button class="btn sm" disabled={desk.busy} onclick={() => desk.run(() => api.setBack(maybe.words, "stop", today))}>No</button></div>
  {/if}
  {#if form === "new"}{@render fields(-1)}{/if}
  {#each year.list as e, i (key(e) + i)}
    <div class="line">
      <div class="grow"><b>{e.name}</b><span class="meta">{e.every || "once"}{e.next >= today ? `, next ${e.found ? "about " : ""}${dayLong(e.next, today)}` : ""}{e.found ? ", from your bank lines" : e.last ? `, last ${dayShort(e.last, today)}` : ""}</span></div>
      <span class="amt">{money(e.amount)}</span>
      <button class="x" aria-label="Change {e.name}" aria-expanded={form === key(e)} onclick={() => start(key(e), e)}><svg viewBox="0 0 16 16"><path d="M3 13l.6-2.8L10.8 3a1.4 1.4 0 012 2l-7.2 7.2z" /></svg></button>
      <button class="x" aria-label="Remove {e.name}" disabled={desk.busy} onclick={() => remove(e, i)}><svg viewBox="0 0 16 16"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
    </div>
    {#if form === key(e)}{@render fields(i)}{/if}
  {:else}{#if loaded}<p class="empty">No income yet. Add what comes in and how often. A twelfth of the year is then what a month may cost.</p>{/if}{/each}
</section>

<style>
  .big { margin: 2px 0 0; font-size: 17px; }
  .big b { margin-right: 4px; font-family: var(--serif); font-style: italic; font-size: 40px; font-weight: 400; line-height: 1.1; font-size-adjust: none; font-variant-numeric: tabular-nums; }
  .sum { margin: 2px 0 8px !important; font-size: 13.5px !important; }
  .maybe { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin: 8px 0; padding: 12px 14px; border-radius: 14px; background: var(--hover); font-size: 14px; line-height: 1.4; }
  .maybe span { flex: 1 1 220px; }
  .line .meta { font-size: 13px; }
</style>

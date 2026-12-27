<!-- Payments that come back each month, with one question: do you still need it? And free trials with their last day. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import { addItem } from "$lib/plan";
  import { takeFocus } from "$lib/run";
  import type { Sure } from "$lib/sure.svelte";
  import * as api from "./money";
  import { daysLeft, planned as inBills, type Repeat } from "./books";
  import { dayLong, monthLong, nth } from "./dates";
  import type { Desk } from "./desk.svelte";
  import { low, money, monthOf, type Plan } from "./money-logic";

  /** `bare`: only the form for a trial, without a card. */
  let { list, plan, today, desk, sure, bare = false }: { list: Repeat[]; plan: Plan; today: string; desk: Desk; sure: Sure; bare?: boolean } = $props();
  const trials = $derived(plan.back.filter((b) => b.what === "trial").toSorted((a, b) => (a.date < b.date ? -1 : 1)));
  const said = $derived(new Map(plan.back.filter((b) => b.what !== "trial").map((b) => [low(b.name), b])));
  // A bill of the plan is one that the user needs: it has no question.
  const planned = $derived(list.filter((r) => inBills(r, plan)));
  const asked = $derived(list.filter((r) => !planned.includes(r)).map((r) => ({ r, b: said.get(low(r.name)) })).toSorted((a, b) => Number(!!a.b) - Number(!!b.b)));
  const total = $derived(asked.reduce((a, x) => a + (x.b?.what === "stop" ? 0 : x.r.amount), 0));

  let adding = $state(false), f = $state({ name: "", date: "", remind: true });
  $effect(() => (phone.current && adding ? onBack(() => (adding = false)) : undefined));
  function add(e: SubmitEvent) {
    e.preventDefault();
    const name = f.name.trim();
    desk.oops = { at: "trial", text: !name ? "Add a name." : !f.date ? "Add the last day." : "" };
    if (desk.oops.text) return;
    const { date, remind } = f;
    // The day before, so there is still a day to stop it.
    const eve = new Date(Date.parse(date + "T00:00:00Z") - 86400000).toISOString().slice(0, 10);
    desk.run(async () => { await api.setBack(name, "trial", date); if (remind) await addItem("todo.md", `Free trial of ${name} ends: stop it or keep it`, eve < today ? today : eve); }, () => { f = { name: "", date: "", remind: true }; adding = false; });
  }
  const ends = (d: string) => { const n = daysLeft(d, today); return n < 0 ? `ended on ${dayLong(d, today)}. Did you stop it?` : n === 0 ? "ends today" : n === 1 ? "ends tomorrow" : `ends on ${dayLong(d, today)}, in ${n} days`; };
</script>

{#snippet trial()}
  {#each trials as t (t.line)}
    {@const k = "trial" + t.line}
    <div class="line"><div class="grow"><b>{t.name}</b><span class="meta">free trial, {ends(t.date)}</span></div>
      <button class="x" class:ask={sure.key === k} aria-label={sure.key === k ? `Confirm: delete ${t.name}` : `Delete ${t.name}`} onclick={() => sure.hit(k, () => desk.run(() => api.planRemove(t)))} onblur={() => sure.key === k && (sure.key = "")}>
        {#if sure.key === k}Delete?{:else}<svg viewBox="0 0 16 16"><path d="M4 4l8 8M12 4l-8 8" /></svg>{/if}
      </button>
    </div>
  {/each}
{/snippet}

{#snippet form()}
  <form class="sub" onsubmit={add}>
    <input class="grow" bind:value={f.name} placeholder="Film app" aria-label="Name of the trial" use:takeFocus={!bare} />
    <input data-date use:dateField={[f.date, (v) => (f.date = v)]} aria-label="Last day of the trial" />
    <label class="chk"><input type="checkbox" bind:checked={f.remind} />Put it on my to-do list, the day before</label>
    <button class="btn pri sm" disabled={desk.busy}>Add</button>
    {#if desk.oops.at === "trial" && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}
  </form>
{/snippet}

{#if bare}{@render form()}{:else}
  <section class="card pad backs rise" data-tell="Payments that come back each month, to keep or to stop." style="--d: 180ms">
    <div class="head"><h2>What comes back each month</h2><button class="btn sm" aria-expanded={adding} onclick={() => { desk.oops.at = ""; adding = !adding; }}>Add a free trial</button></div>
    {#if asked.some((x) => !x.b)}<p class="ask">Do you still need it?</p>{/if}
    {#if adding}{@render form()}{/if}
    {@render trial()}
    {#each asked as { r, b } (r.name)}
      {@const paid = b?.what === "stop" && r.last > b.date}
      <div class="line back">
        <div class="grow"><b>{r.name}</b><span class="meta">{money(r.amount)} each {nth(r.day)}, since {monthLong(monthOf(r.since), today)}{r.was ? `. It was ${money(r.was)}` : ""}</span>
          {#if paid}<span class="again">Paid again on {dayLong(r.last, today)}, after you said no.</span>{/if}</div>
        <span class="acts">
          <button class="btn sm" aria-label="Still need {r.name}" aria-pressed={b?.what === "keep"} disabled={desk.busy} onclick={() => desk.run(() => api.setBack(r.name, "keep", today))}>Still need it</button>
          <button class="btn sm" aria-label="Do not need {r.name}" aria-pressed={b?.what === "stop"} disabled={desk.busy} onclick={() => desk.run(() => api.setBack(r.name, "stop", today))}>No</button>
        </span>
      </div>
    {/each}
    {#if asked.length}<p class="meta">{money(Math.round(total * 100) / 100)} a month, {money(Math.round(total * 12))} a year. "No" stops nothing by itself: you stop it at the place.</p>{/if}
    {#if planned.length}<p class="meta">Also in your bills: {planned.map((r) => `${r.name} ${money(r.amount)}`).join(", ")}.</p>{/if}
  </section>
{/if}

<style>
  .acts { display: flex; gap: 6px; flex: none; }
  .acts .btn[aria-pressed="true"] { background: var(--accent-tint); border-color: var(--accent); }
  .ask { margin: 0; color: var(--ink-soft); }
  .again { font-size: 12.5px; color: var(--bad); }
  .back .grow { overflow: visible; }
  @media (max-width: 720px) {
    .back { flex-wrap: wrap; padding-block: 8px; }
    .back .grow { flex: 1 1 100%; }
  }
</style>

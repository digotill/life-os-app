<!-- The plan in money.md: the pay and bills that are expected, and what each kind may cost. Folded away under the page. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import Select from "$lib/ui/Select.svelte";
  import { takeFocus } from "$lib/run";
  import type { Sure } from "$lib/sure.svelte";
  import * as api from "./money";
  import Bar from "./Bar.svelte";
  import { dayShort, nth } from "./dates";
  import type { Desk } from "./desk.svelte";
  import { billText, billTx, catText, EVERY, readDayOfMonth, incomeText, low, money, paydays, readAmount as num, spentBy, summary, type Bill, type Cat, type Income, type Plan, type Tx } from "./money-logic";

  let { plan, /** Cashflow.xlsx has the targets */ sheet, txs, month, today, loaded, desk, sure }: { plan: Plan; sheet: boolean; txs: Tx[]; month: string; today: string; loaded: boolean; desk: Desk; sure: Sure } = $props();
  let panel = $state<"" | "income" | "bill" | "cat">("");
  let f = $state({ amount: "", name: "", every: "every 2 weeks", next: "", day: "1", group: "" });
  /** The choices for how often, and the words of the file when they are others. */
  const often = (now: string) => (EVERY.includes(now) || !now ? EVERY : [now, ...EVERY]);
  /** Says under the form that a day of the month is none. */
  function badDay(at: string, day: string) {
    if (readDayOfMonth(day) !== null) return false;
    desk.oops = { at, text: day.trim() ? `"${day.trim()}" is not a day of the month. Write 1 to 31.` : "Add the day of the month, 1 to 31." };
    return true;
  }
  type Row = (Income | Bill | Cat) & { line: number; raw: string };
  let editing = $state(""); // key of the plan line being edited, like "bills12"
  let e = $state({ name: "", amount: "", every: "", next: "", day: "1", group: "" });
  const key = (kind: string, r: Row) => kind + r.line;
  function startEdit(kind: string, r: Row) {
    const k = key(kind, r);
    desk.oops.at = "";
    if (editing === k) { editing = ""; return; }
    editing = k;
    e = { name: r.name, amount: String(r.amount), every: "every" in r ? r.every || "once" : "", next: "next" in r ? r.next : "", day: "day" in r ? String(r.day) : "1", group: "group" in r ? r.group : "" };
  }
  function saveEdit(ev: SubmitEvent, kind: string, r: Row) {
    ev.preventDefault();
    const k = key(kind, r);
    if (desk.busy || desk.wrong(k, e.name, e.amount, kind === "plan") || (kind === "bills" && badDay(k, e.day))) return;
    const text = kind === "income" ? incomeText(e.name, num(e.amount), e.every, e.next) : kind === "bills" ? billText(e.name, num(e.amount), readDayOfMonth(e.day)!, e.group) : catText(e.name, num(e.amount));
    desk.run(() => api.planEdit(r, text), () => (editing = ""));
  }
  const dropLine = (kind: string, r: Row) => sure.hit(key(kind, r), () => desk.run(() => api.planRemove(r)));
  const s = $derived(summary(plan, txs)), by = $derived(spentBy(txs, plan.bills));
  const billsDue = $derived(plan.bills.map((b) => ({ b, paid: billTx(b, txs) })).sort((a, c) => a.b.day - c.b.day));
  const open = (p: typeof panel) => { desk.oops.at = ""; panel = panel === p ? "" : p; };
  function add(ev: SubmitEvent, at: "income" | "bill" | "cat") {
    ev.preventDefault();
    if (desk.busy || desk.wrong(at, f.name, f.amount, at === "cat") || (at === "bill" && badDay(at, f.day))) return;
    const [section, text] = at === "income" ? ["Income", incomeText(f.name, num(f.amount), f.every, f.next)] as const : at === "bill" ? ["Bills", billText(f.name, num(f.amount), readDayOfMonth(f.day)!, f.group)] as const : ["Plan", catText(f.name, num(f.amount))] as const;
    desk.run(() => api.planAdd(section, text), () => { f.name = f.amount = f.next = f.group = ""; panel = ""; });
  }
  function savings(ev: Event) {
    const i = ev.target as HTMLInputElement, v = num(i.value);
    if (!(v >= 0)) { desk.problem = `"${i.value}" is not an amount, so savings stay ${money(plan.savings)}.`; i.value = String(plan.savings); return; }
    desk.run(() => api.setSavings(v));
  }
  // Android's Back closes the form opened last before it leaves the page.
  $effect(() => (phone.current && panel ? onBack(() => (panel = "")) : undefined));
  $effect(() => (phone.current && editing ? onBack(() => (editing = "")) : undefined));
</script>

{#snippet acts(kind: string, r: Row)}
  <button class="x" aria-label="Edit {r.name}" aria-expanded={editing === key(kind, r)} onclick={() => startEdit(kind, r)}><svg viewBox="0 0 16 16"><path d="M3 13l.6-2.8L10.8 3a1.4 1.4 0 012 2l-7.2 7.2z" /></svg></button>
  <button class="x" class:ask={sure.key === key(kind, r)} aria-label={sure.key === key(kind, r) ? `Confirm: delete ${r.name}` : `Delete ${r.name}`} onclick={() => dropLine(kind, r)} onblur={() => sure.key === key(kind, r) && (sure.key = "")}>
    {#if sure.key === key(kind, r)}Delete?{:else}<svg viewBox="0 0 16 16"><path d="M4 4l8 8M12 4l-8 8" /></svg>{/if}
  </button>
{/snippet}

{#snippet editForm(kind: string, r: Row)}
  {#if editing === key(kind, r)}
    <form class="sub" onsubmit={(ev) => saveEdit(ev, kind, r)}>
      <input class="field grow" bind:value={e.name} aria-label="Name" use:takeFocus />
      <input class="field w" bind:value={e.amount} inputmode="decimal" aria-label="Amount" />
      {#if kind === "income"}
        <Select bind:value={e.every} label="How often" options={often(e.every)} />
        <input class="field" data-date use:dateField={[e.next, (v) => (e.next = v)]} aria-label="Next payday" />
      {:else if kind === "bills"}
        <input class="field w" bind:value={e.day} inputmode="numeric" aria-label="Day of the month" />
        <input class="field w" bind:value={e.group} aria-label="Group" />
      {/if}
      <button class="btn pri sm" disabled={desk.busy}>Save</button>
      {@render said(key(kind, r))}
    </form>
  {/if}
{/snippet}

{#snippet said(at: string)}{#if desk.oops.at === at && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}{/snippet}

<details class="plan rise" data-tell="Open this for your pay, bills and spending plan." style="--d: 210ms">
<summary class="btn">Plan: income, bills and budget</summary>
<div class="grid">
  <section class="card pad" data-tell="Money you expect, such as your pay.">
    <div class="head"><h2>Expected income</h2><button class="btn sm" onclick={() => open("income")} aria-expanded={panel === "income"}>Add income</button></div>
    {#each plan.income as i (i.line)}
      {@const d = paydays(i, month)}
      <div class="line"><div class="grow"><b>{i.name}</b><span class="meta">{i.every}{i.next ? ` · next ${dayShort(i.next, today)}` : ""}</span></div><span class="amt">{money(i.amount)}{d.length > 1 ? ` × ${d.length}` : ""}</span>{@render acts("income", i)}</div>
      {@render editForm("income", i)}
    {:else}
      {#if loaded}<p class="empty">No income yet. Add your pay and when it arrives.</p>{/if}
    {/each}
    <label class="line sav" for="sav"><span class="grow">Planned savings each month</span><span>£</span><input class="field" id="sav" inputmode="decimal" value={plan.savings} onchange={savings} /></label>
    {#if panel === "income"}
      <form class="sub" onsubmit={(ev) => add(ev, "income")}>
        <input class="field grow" bind:value={f.name} placeholder="My pay" aria-label="Name" use:takeFocus />
        <input class="field w" bind:value={f.amount} inputmode="decimal" placeholder="£2,850" aria-label="Amount" />
        <Select bind:value={f.every} label="How often" options={EVERY} />
        <input class="field" data-date use:dateField={[f.next, (v) => (f.next = v)]} aria-label="Next payday" />
        <button class="btn pri sm" disabled={desk.busy}>Add</button>
        {@render said("income")}
      </form>
    {/if}
  </section>
</div>

<div class="grid">
  <section class="card pad" data-tell="Bills that come back, with their next date.">
    <div class="head"><h2>Bills + subscriptions</h2><button class="btn sm" onclick={() => open("bill")} aria-expanded={panel === "bill"}>Add bill</button></div>
    {#each billsDue as { b, paid } (b.line)}
      <div class="line">
        <span class="tick" class:on={!!paid} aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M3.5 8.5l3 3 6-7" /></svg></span>
        <div class="grow"><b>{b.name}</b><span class="meta">due the {nth(b.day)}{b.group ? ` · ${b.group}` : ""} · {paid ? "paid" : "not paid yet"}</span></div>
        <span class="amt">{money(b.amount)}</span>
        {@render acts("bills", b)}
      </div>
      {@render editForm("bills", b)}
    {:else}
      {#if loaded}<p class="empty">No bills yet. Add rent, phone and subscriptions.</p>{/if}
    {/each}
    {#if plan.bills.length}
      <p class="meta total">{money(s.paid)} of {money(s.bills)} paid. A bill is paid when a line this month has its name and about its sum, or a kind with its name. If the bank uses another name, give that line the kind.</p>
    {/if}
    {#if panel === "bill"}
      <form class="sub" onsubmit={(ev) => add(ev, "bill")}>
        <input class="field grow" bind:value={f.name} placeholder="Rent" aria-label="Name" use:takeFocus />
        <input class="field w" bind:value={f.amount} inputmode="decimal" placeholder="£1,650" aria-label="Amount" />
        <input class="field w" bind:value={f.day} inputmode="numeric" aria-label="Day of the month" />
        <input class="field w" bind:value={f.group} placeholder="Home" aria-label="Group" />
        <button class="btn pri sm" disabled={desk.busy}>Add</button>
        {@render said("bill")}
      </form>
    {/if}
  </section>

  <section class="card pad" data-tell="What you want to spend at most, kind by kind.">
    <div class="head"><h2>Spending plan</h2><button class="btn sm" onclick={() => open("cat")} aria-expanded={panel === "cat"}>Add a kind</button></div>
    {#if sheet}<p class="meta">Cashflow.xlsx has targets, so the page uses those and not these.</p>{/if}
    {#each plan.plan as c (c.line)}
      {@const sp = by.get(c.name) ?? [...by].find(([k]) => low(k) === low(c.name))?.[1] ?? 0}
      <div class="cat">
        <div class="line"><b class="grow">{c.name}</b><span class="amt" class:bad={sp > c.amount}>{money(sp)} <span class="of">/ {money(c.amount)}</span></span>{@render acts("plan", c)}</div>
        <Bar id="plan:{c.name}" value={c.amount ? sp / c.amount : sp ? 1 : 0} over={sp > c.amount} />
        {@render editForm("plan", c)}
      </div>
    {:else}
      {#if loaded}<p class="empty">No kinds yet. Add Groceries, Eating out and the rest, each with its amount.</p>{/if}
    {/each}
    {#if panel === "cat"}
      <form class="sub" onsubmit={(ev) => add(ev, "cat")}>
        <input class="field grow" bind:value={f.name} placeholder="Groceries" aria-label="Name of the kind" use:takeFocus />
        <input class="field w" bind:value={f.amount} inputmode="decimal" placeholder="£300" aria-label="Plan amount" />
        <button class="btn pri sm" disabled={desk.busy}>Add</button>
        {@render said("cat")}
      </form>
    {/if}
  </section>
</div>
</details>

<style>
  .plan summary { display: inline-block; min-height: 32px; padding: 6px 12px; margin-bottom: 10px; border-radius: 999px; font-weight: 600; cursor: pointer; }
  .plan .grid:last-child { margin-bottom: 0; }
  .plan[open] .grid + .grid { animation-delay: 40ms; }
  .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(380px, 1fr)); gap: 14px; margin-bottom: 14px; align-items: start; }
  .cat { padding: 8px 0 10px; display: grid; gap: 6px; }
  .cat + .cat { border-top: 1px solid var(--card-line); }
  .cat .line { min-height: 24px; padding: 0; border: 0; }
  .amt.bad { color: var(--bad); }
  .tick { flex: none; width: 22px; height: 22px; border-radius: 50%; display: grid; place-items: center; background: var(--hover); color: transparent; }
  .tick.on { background: var(--accent); color: var(--accent-ink); }
  .tick svg { width: 13px; height: 13px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .sav input { width: 80px; min-height: 28px; margin-left: 4px; padding: 2px 8px; text-align: right; font-variant-numeric: tabular-nums; }
  .total { padding-top: 8px; }
  @media (max-width: 720px) {
    .plan summary { display: inline-flex; align-items: center; min-height: 44px; }
    .grid { grid-template-columns: minmax(0, 1fr); }
  }
</style>

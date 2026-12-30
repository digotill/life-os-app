<!-- The large card. This month it leads with what a day may cost, as that decides the day. Any other month leads with what was spent.
     Then the facts, and the month as a curve. A press on what came in shows from where, a press on the balance how it adds up. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { takeFocus } from "$lib/run";
  import * as api from "./money";
  import Curve from "./Curve.svelte";
  import { coming, daysLeft, equation, isSaver, lastDay as lastOf, type Book } from "./books";
  import { dayLong, monthLong } from "./dates";
  import { notAmount, type Desk } from "./desk.svelte";
  import { daysIn, flow, money, monthOf, pounds, readAmount, reais, running, sources, summary, type Plan, type Sheet, type Tx, type Year } from "./money-logic";

  let { txs, usual, month, today, until, book, accounts, others, held, more, saved, plan, sheet, year, loaded, desk, from, onfrom, onplan }: {
    txs: Tx[]; /** a normal month, day by day */ usual: number[] | null; month: string; today: string; /** the day of the newest line */ until: string;
    book?: Book; accounts: api.Account[]; /** the accounts that only their statements know */ others: { name: string; amount: number; on: string }[]; /** in all accounts of each day, null when nobody knows */ held: number | null; /** what earlier months left */ more: number; /** in all savings */ saved: number;
    plan: Plan; sheet: Sheet | null; year: Year; loaded: boolean; desk: Desk; /** the kind of income whose payments show */ from: string; onfrom: (kind: string) => void; onplan: () => void;
  } = $props();

  const now = $derived(month === monthOf(today)), length = $derived(daysIn(month)), name = $derived(monthLong(month, today)), lastDay = $derived(lastOf(month));
  const fl = $derived(flow(txs)), out = $derived(Math.round((fl.out - fl.refunds) * 100) / 100), foreign = $derived(reais(txs));
  const known = $derived(book && book.state !== "off" && book.end !== null);
  const span = (d: string) => (d.length > 7 ? dayLong(d, today) : monthLong(d, today));
  const own = $derived(accounts.filter((a) => !isSaver(a))), day = $derived(own.filter((a) => a.months.some((m) => m.month === month)));

  const s = $derived(summary(plan, txs, sheet, year.month, month, more)), perDay = $derived(now && txs.length && s.plan ? s.left / (daysLeft(lastDay, today) + 1) : null);
  const spent = $derived(txs.length ? running(txs, plan.bills, now ? Number(today.slice(8)) : monthOf(until) === month ? Number(until.slice(8)) : length) : []);
  const sums = $derived(!known || book!.start === null || !txs.length ? "" : `${money(book!.start)} at the start ${equation(txs.filter((t) => !t.cash)).map((p) => `${p.amount < 0 ? "−" : "+"} ${money(Math.abs(p.amount))} ${p.name}`).join(" ")} = ${money(Math.round((book!.end! - (book!.state === "open" ? book!.off : 0)) * 100) / 100)}`);
  // What the plan still expects this month, and what is there after it.
  const due = $derived(now && known && txs.length ? coming({ bills: plan.bills, income: year.list }, txs, today, until, book!.on) : []);
  const any = $derived(held !== null);
  let sourcesOpen = $state(false);
  const income = $derived(sources(txs));

  // The balances for this month, typed in one form. Savings have their own card. This month it is what there is today, so all of them are of today.
  let typing = $state(false), fields: Record<string, string> = $state({});
  const was = (a: api.Account) => a.months.find((m) => m.month === month)?.amount;
  function start() { desk.oops.at = ""; fields = Object.fromEntries(own.map((a) => [a.name, was(a) === undefined ? "" : String(was(a))])); typing = !typing; }
  function save(e: SubmitEvent) {
    e.preventDefault();
    const has = (a: api.Account) => fields[a.name].trim() !== "", other = (a: api.Account) => fields[a.name].trim() !== String(was(a) ?? "");
    const gone = own.filter((a) => !has(a) && was(a) !== undefined), some = own.some((a) => has(a) && other(a));
    const changed = own.filter((a) => has(a) && some && (now || other(a))).map((a) => ({ a, v: readAmount(fields[a.name], a.months.at(-1)?.cur) }));
    const bad = changed.find((c) => Number.isNaN(c.v));
    if (bad) { desk.oops = { at: "balance", text: notAmount(fields[bad.a.name]) }; return; }
    desk.run(async () => { for (const c of changed) await api.setBalance(c.a.name, now ? today : month, c.v); for (const a of gone) await api.dropBalance(a.name, month); }, () => (typing = false));
  }
  $effect(() => (phone.current && typing ? onBack(() => (typing = false)) : undefined));
  $effect(() => { month; typing = false; });
</script>

<section class="card stat fill hero rise" style="--d: 60ms" aria-label="{name} in short">
  <div class="left" class:hide={!loaded}>
    {#if perDay !== null}
      {#if s.left >= 0}<p class="big">{pounds(Math.floor(perDay))} <small>a day</small></p><p class="until">{money(s.left)} left until {dayLong(lastDay, today)}</p>
      {:else}<p class="big">{money(-s.left)} <small>over</small></p><p class="until"><button class="toplan" onclick={onplan}>your plan</button>, until {dayLong(lastDay, today)}</p>{/if}
    {:else if txs.length}
      <p class="big">{money(out)} <small>spent</small></p>
      {#if s.plan}<p class="until">{#if s.left}{money(Math.abs(s.left))} {s.left < 0 ? "over" : "under"} <button class="toplan" onclick={onplan}>your plan</button>{:else}As planned{/if}</p>{/if}
    {:else if loaded}<p class="big text">Nothing yet</p><p class="until">No lines in {name}.</p>{/if}

    {#if txs.length}
      {#if income.length}
        <button class="fact" aria-expanded={sourcesOpen} onclick={() => (sourcesOpen = !sourcesOpen)}><span>Came in</span><b>{money(fl.moneyIn)}</b></button>
        {#if sourcesOpen}<div class="from">{#each income.toSorted((a, b) => Number(a.cat === "From savings") - Number(b.cat === "From savings")) as x (x.cat)}<button class="fact" aria-pressed={from === x.cat} onclick={() => onfrom(x.cat)}><span>{x.cat}{x.cat === "From savings" ? ", not counted above" : ""}</span><span>{money(x.amount)}</span></button>{/each}</div>{/if}
      {:else}<div class="fact"><span>Came in</span><b>{money(fl.moneyIn)}</b></div>{/if}
      {#if perDay !== null}<div class="fact"><span>Went out</span><b>{money(out)}</b></div>{/if}
      {#if fl.passedIn || fl.passedOut}<div class="fact on"><span>{fl.passedOut ? "Passed on, not counted" : "Still to pass on"}</span><b>{money(fl.passedOut || fl.passedIn)}</b></div>{/if}
    {/if}
    <button class="fact" aria-label={known ? `Change the balances for ${name}` : `Type what you had in ${name}`} aria-expanded={typing} onclick={start}>
      <span>In your {any && others.length > (known ? 0 : 1) ? "accounts" : "account"}{now || !any ? "" : " at the end"}</span><b>{held !== null ? money(held) : book?.state === "off" ? "Does not add up" : "Type it"}</b>
    </button>
    {#if typing}
      {#if others.length}
        {#if known}<div class="fact part"><span>Your account of each day</span><span>{money(book!.end!)}</span></div>{/if}
        {#each others as o (o.name)}<div class="fact part"><span>{o.name}, {dayLong(o.on, today)}</span><span>{money(o.amount)}</span></div>{/each}
      {/if}
      <form class="sub" onsubmit={save}>
        {#each own as a, i (a.name)}
          <label><span>{a.name}</span><input class="field" bind:value={fields[a.name]} inputmode="decimal" aria-label="{a.name} balance for {name}" use:takeFocus={i === 0} onkeydown={(e) => { if (e.key === "Escape") { e.stopPropagation(); typing = false; } }} /></label>
        {/each}
        <button class="btn sm" disabled={desk.busy}>Save</button>
        <button type="button" class="btn sm" onclick={() => (typing = false)}>Cancel</button>
        {#if desk.oops.at === "balance" && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}
      </form>
      {#if book?.state === "off"}
        <p class="sums">From {span(book.since)} to {span(book.upTo)} your balances and your lines differ by {money(Math.abs(book.off))}. {book.off < 0 ? "A payment has no line, or a balance is wrong." : "Money that came in has no line, or a balance is wrong."}</p>
      {:else if sums}
        <p class="sums">{sums}.
          {#if book!.state === "open" && Math.abs(book!.off) >= 0.005}Your balance is {money(Math.abs(book!.off))} {book!.off < 0 ? "less" : "more"}: the lines end on {dayLong(until, today)}.{/if}
          {#if book!.gap}{monthLong(book!.gap, today)} has no lines, so this can be wrong.{/if}
          {#if day.length > 1}In {day.map((a) => `${a.name} ${money(a.months.find((m) => m.month === month)!.amount)}`).join(", ")}.{/if}
        </p>
        {#if due.length}<p class="sums">About {money(Math.round((book!.end! + due.reduce((a, c) => a + c.amount, 0)) * 100) / 100)} on {dayLong(lastDay, today)}, after {due.map((c) => (c.late ? `${c.name} (due)` : c.name)).filter((n, i, a) => a.indexOf(n) === i).join(", ")}.</p>{/if}
      {/if}
    {/if}
    {#if held !== null && saved}<div class="fact all"><span>With your savings</span><b>{money(Math.round((held + saved) * 100) / 100)}</b></div>{/if}
    {#if foreign}<p class="sums">Not in these sums, as they are in reais: {money(foreign.moneyIn, "R$")} in, {money(foreign.out, "R$")} out.</p>{/if}
  </div>

  {#if spent.length}<div class="right"><Curve {spent} {usual} plan={Math.max(0, s.plan)} bills={plan.bills.length > 0} {length} monthName={name.split(" ")[0]} />{#if plan.bills.length}<p class="apart">Bills: {money(s.paid)} of {money(s.bills)} paid</p>{/if}</div>{/if}
</section>

<style>
  .hero { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.5fr); gap: 12px 48px; align-items: start; min-height: 300px; margin-bottom: 16px; padding: 22px 30px 20px; }
  .hero:not(:has(.right)) { grid-template-columns: minmax(0, 1fr); }
  .hide { visibility: hidden; }
  .big { margin: 0; color: var(--fill-label); font-family: var(--serif); font-style: italic; font-size: 82px; line-height: 1; font-size-adjust: none; font-variant-numeric: tabular-nums; overflow-wrap: anywhere; }
  .big small { font-size: 38px; }
  .big.text { font-size: 52px; }
  .until { margin: 6px 0 16px; font-size: 18px; }
  .fact { display: flex; align-items: center; justify-content: space-between; gap: 14px; width: 100%; min-height: 34px; font-size: 16.5px; text-align: left; color: inherit; }
  .fact b { font-size: 18px; font-weight: 700; font-variant-numeric: tabular-nums; white-space: nowrap; }
  button.fact { width: calc(100% + 20px); margin: 0 -10px; padding: 0 10px; border-radius: 10px; }
  @media (hover: hover) and (pointer: fine) { button.fact:hover { background: color-mix(in srgb, var(--accent-ink) 12%, transparent); } }
  .fact > :first-child { min-width: 0; overflow-wrap: anywhere; }
  .sums + .all { margin-top: 8px; }
  .from { padding-left: 14px; }
  .from .fact, .part { font-size: 15px; font-variant-numeric: tabular-nums; }
  .from .fact[aria-pressed="true"] { background: color-mix(in srgb, var(--accent-ink) 16%, transparent); }
  .toplan { padding: 0; font: inherit; color: inherit; text-decoration: underline; text-underline-offset: 3px; text-decoration-thickness: 1px; }
  .sums, .apart { margin: 8px 0 0; font-size: 13px; line-height: 1.45; font-variant-numeric: tabular-nums; }
  .apart { margin-top: 4px; text-align: right; }
  .sub { display: flex; flex-wrap: wrap; align-items: end; gap: 8px; padding: 6px 0; }
  .sub label { display: grid; gap: 2px; flex: 1 1 130px; font-size: 12.5px; }
  .said { flex: 1 1 100%; margin: 0; font-size: 12.5px; }
  @container money (max-width: 880px) { .hero { gap: 12px 28px; padding-inline: 22px; } .hero:has(.right) { grid-template-columns: minmax(0, 1.2fr) minmax(0, 1fr); } .big { font-size: 62px; } .big small { font-size: 30px; } }
  @container money (max-width: 620px) { .hero:is(.hero, :has(.right)) { grid-template-columns: minmax(0, 1fr); } }
  @media (max-width: 720px) {
    .hero { grid-template-columns: minmax(0, 1fr); padding: 16px; gap: 14px; }
    .fact { min-height: 38px; }
    button.fact { min-height: 44px; }
    .toplan { min-height: 44px; }
    .sub input { min-height: 44px; font-size: 16px; }
  }
</style>

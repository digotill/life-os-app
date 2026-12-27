<!-- The large card. This month it leads with what a day may cost, as that decides the day; any other month with what was there at its end.
     Then the month as a line, and how the sums get there. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { morph } from "$lib/viz/morph.svelte";
  import { takeFocus } from "$lib/run";
  import * as api from "./money";
  import Days from "./Days.svelte";
  import { coming, dayLine, daysLeft, equation, isSaver, lastDay as lastOf, type Book } from "./books";
  import { dayLong, monthLong } from "./dates";
  import { notAmount, type Desk } from "./desk.svelte";
  import { addMonth, daysIn, flow, money, monthOf, pounds, readAmount, reais, summary, untilDay, type Plan, type Sheet, type Tx } from "./money-logic";

  let { txs, before, month, today, until, book, bookBefore, accounts, plan, sheet, loaded, desk }: {
    txs: Tx[]; /** the lines of the month before */ before: Tx[]; month: string; today: string; /** the day of the newest line */ until: string;
    book?: Book; bookBefore?: Book; accounts: api.Account[]; plan: Plan; sheet: Sheet | null; loaded: boolean; desk: Desk;
  } = $props();

  const now = $derived(month === monthOf(today)), length = $derived(daysIn(month)), name = $derived(monthLong(month, today));
  const lastDay = $derived(lastOf(month));
  const part = $derived(untilDay(month, until)), named = $derived(part ? `${name}, ${part}` : name); // a month that is not whole says so
  const fl = $derived(flow(txs)), spent = $derived(Math.round((fl.out - fl.refunds) * 100) / 100), diff = $derived(Math.round((fl.moneyIn - spent) * 100) / 100);
  const foreign = $derived(reais(txs));
  const known = $derived(book && book.state !== "off" && book.end !== null);
  const at = $derived(book?.on === today ? "now" : `on ${dayLong(book?.on ?? lastDay, today)}`); // the day of the balance
  const span = (d: string) => (d.length > 7 ? dayLong(d, today) : monthLong(d, today));
  // In and Out on one scale, so the longer bar is the larger sum.
  const bars = morph(() => { const top = Math.max(fl.moneyIn, spent, 1); return [fl.moneyIn / top, Math.max(0, spent) / top]; }, "money:flows");
  const sums = $derived(book?.start == null || !txs.length ? "" : `${money(book.start)} at the start ${equation(txs).map((p) => `${p.amount < 0 ? "−" : "+"} ${money(Math.abs(p.amount))} ${p.name}`).join(" ")} = ${money(Math.round((book.end! - (book.state === "open" ? book.off : 0)) * 100) / 100)}`);
  const own = $derived(accounts.filter((a) => !isSaver(a.name))), day = $derived(own.filter((a) => a.months.some((m) => m.month === month)));

  const s = $derived(summary(plan, txs, sheet));
  const perDay = $derived(now && txs.length && s.plan ? s.left / (daysLeft(lastDay, today) + 1) : null);

  // The line starts at the balance. Without one, or when it does not add up, it starts at 0 and shows what is left over.
  const from = $derived(known && book!.start !== null ? book!.start : null);
  const steps = $derived(txs.length ? dayLine(txs, from, monthOf(until) === month ? Number(until.slice(8)) : length) : []);
  const prev = $derived(before.length && (from === null || (bookBefore?.start != null && bookBefore.state !== "off")) ? dayLine(before, from === null ? null : bookBefore!.start, Math.min(length, daysIn(addMonth(month, -1)))) : []);
  const plans = $derived(now && steps.length ? coming(plan, txs, today, until, known ? book!.on : until) : []);

  // The balances for this month, typed in one form. Savings have their own card. This month it is what there is today, so all of them are of today.
  let typing = $state(false), fields: Record<string, string> = $state({});
  const saved = (a: api.Account) => a.months.find((m) => m.month === month)?.amount;
  function start() { desk.oops.at = ""; fields = Object.fromEntries(own.map((a) => [a.name, saved(a) === undefined ? "" : String(saved(a))])); typing = !typing; }
  function save(e: SubmitEvent) {
    e.preventDefault();
    const has = (a: api.Account) => fields[a.name].trim() !== "", other = (a: api.Account) => fields[a.name].trim() !== String(saved(a) ?? "");
    const gone = own.filter((a) => !has(a) && saved(a) !== undefined), any = own.some((a) => has(a) && other(a));
    const changed = own.filter((a) => has(a) && any && (now || other(a))).map((a) => ({ a, v: readAmount(fields[a.name], a.months.at(-1)?.cur) }));
    const bad = changed.find((c) => Number.isNaN(c.v));
    if (bad) { desk.oops = { at: "balance", text: notAmount(fields[bad.a.name]) }; return; }
    desk.run(async () => { for (const c of changed) await api.setBalance(c.a.name, now ? today : month, c.v); for (const a of gone) await api.dropBalance(a.name, month); }, () => (typing = false));
  }
  $effect(() => (phone.current && typing ? onBack(() => (typing = false)) : undefined));
  $effect(() => { month; typing = false; });
</script>

{#snippet differ()}From {span(book!.since)} to {span(book!.upTo)} your balances and your lines differ by {money(Math.abs(book!.off))}. {book!.off < 0 ? "A payment has no line, or a balance is wrong." : "Money that came in has no line, or a balance is wrong."}{/snippet}

<section class="card stat fill hero rise" data-tell={loaded && !txs.length ? "What came in and went out will stand here." : "What you had, what came in and went out."} style="--d: 90ms" aria-label="{name} in short">
  <div class="left" class:hide={!loaded}>
    {#if perDay !== null}
      {#if s.left >= 0}<p class="big day">{pounds(Math.floor(perDay))} <small>a day</small></p><p class="until">to spend until {dayLong(lastDay, today)}, <b>{money(s.left)}</b> in all</p>
      {:else}<p class="big day">{money(-s.left)} <small>over</small></p><p class="until">your targets, until {dayLong(lastDay, today)}</p>{/if}
      {#if known}<button class="so" aria-label="Change the balances for {name}" aria-expanded={typing} onclick={start}><b>{money(book!.end!)}</b> in your account {at}</button>
      {:else if book?.state === "off"}<p class="so"><b>Your balance does not add up.</b> {@render differ()}</p>
      {:else}<p class="so"><b>{money(Math.abs(diff))}</b> {diff < 0 ? "more than came in" : "left over so far"}{part ? `, ${part}` : ""}</p>{/if}
    {:else if known}
      <span class="when">In your account {at}</span>
      <button class="big" aria-label="Change the balances for {name}" aria-expanded={typing} onclick={start}>{money(book!.end!)}</button>
    {:else if book?.state === "off"}
      <span class="when">{named}</span>
      <p class="big text">Does not add up</p>
      <p>{@render differ()}</p>
    {:else if txs.length}
      <span class="when">{named}</span>
      <p class="big">{money(Math.abs(diff))} <small>{diff < 0 ? "more than came in" : "left over"}</small></p>
    {:else}
      <span class="when">{name}</span>
    {/if}
    {#if loaded && !txs.length}<p>No lines in {name}{now ? " yet" : ""}.</p>{/if}

    {#if loaded && !known}<button class="btn sm" aria-expanded={typing} onclick={start}>{book?.state === "off" ? "Check the balances" : now ? "Type what is in your account" : `Type what you had on ${dayLong(lastDay, today)}`}</button>{/if}
    {#if typing}
      <form class="sub" onsubmit={save}>
        {#each own as a, i (a.name)}
          <label><span>{a.name}</span><input class="field" bind:value={fields[a.name]} inputmode="decimal" aria-label="{a.name} balance for {name}" use:takeFocus={i === 0} onkeydown={(e) => e.key === "Escape" && (typing = false)} /></label>
        {/each}
        <button class="btn sm" disabled={desk.busy}>Save</button>
        <button type="button" class="btn sm" onclick={() => (typing = false)}>Cancel</button>
        {#if desk.oops.at === "balance"}<p class="said" role="alert">{desk.oops.text}</p>{/if}
      </form>
    {/if}

    {#if txs.length || !loaded}
      {#each [["In", fl.moneyIn, "in"], ["Out", spent, "out"]] as const as [label, value, kind], i (kind)}
        <div class="flow">
          <div><b>{label}</b><span class="amt">{money(value)}</span></div>
          <div class="track" role="presentation"><i class={kind} style:transform="scaleX({bars.current[i]})"></i></div>
        </div>
      {/each}
      {#if fl.passedIn || fl.passedOut}
        <div class="flow on">
          <div><b>Passed on</b><span class="amt">{money(fl.passedOut || fl.passedIn)}</span></div>
          <small>{fl.passedIn === fl.passedOut ? "It came in and went on, so it is not in In or Out." : fl.passedOut ? `${money(fl.passedIn)} came in for it. It is not in In or Out.` : "It came in and still has to go on. It is not in In."}</small>
        </div>
      {/if}
    {/if}
  </div>

  {#if steps.length}
    <Days {steps} before={prev} beforeName={monthLong(addMonth(month, -1), today)} {length} today={now ? Number(today.slice(8)) : 0} coming={plans} from={known ? book!.end! : steps.at(-1)!.value} endName={name.split(" ")[0]} />
  {/if}

  {#if known && sums}
    <p class="sums">
      <b>{book!.state === "checked" ? "Adds up:" : book!.state === "open" ? "So far:" : "Counted from a balance you typed:"}</b> {sums}.
      {#if book!.state === "open" && Math.abs(book!.off) >= 0.005}Your balance is {money(Math.abs(book!.off))} {book!.off < 0 ? "less" : "more"}: the lines end on {dayLong(until, today)}.{/if}
      {#if book!.gap}{monthLong(book!.gap, today)} has no lines, so this can be wrong.{/if}
      {#if day.length > 1}In {day.map((a) => `${a.name} ${money(a.months.find((m) => m.month === month)!.amount)}`).join(", ")}.{/if}
    </p>
  {:else if txs.length && (fl.saved || fl.fromSaved)}
    <p class="sums">{[fl.saved && `${money(fl.saved)} went to savings`, fl.fromSaved && `${money(fl.fromSaved)} came from savings`].filter(Boolean).join(" and ")}. That is not in these sums.</p>
  {/if}
  {#if foreign}<p class="sums">Not in these sums, as they are in reais: {money(foreign.moneyIn, "R$")} in, {money(foreign.out, "R$")} out.</p>{/if}
</section>

<style>
  .hero { display: grid; grid-template-columns: minmax(260px, 2fr) minmax(0, 3fr); gap: 8px 36px; align-items: center; min-height: 268px; margin-bottom: 14px; padding: 20px 24px; }
  .hero:not(:has(:global(.days))) { grid-template-columns: minmax(0, 1fr); }
  .hide { visibility: hidden; }
  .when { display: block; font-size: 13px; font-weight: 600; color: var(--fill-label); }
  .big { display: block; margin: 2px 0 8px; padding: 0; color: inherit; text-align: left; font-family: var(--serif); font-style: italic; font-size: 56px; line-height: 1.05; font-size-adjust: none; font-variant-numeric: tabular-nums; }
  button.big { padding: 0 10px; margin-left: -10px; border-radius: 14px; }
  @media (hover: hover) and (pointer: fine) { :is(button.big, button.so):hover { background: color-mix(in srgb, var(--accent-ink) 12%, transparent); } }
  .big small { font-size: 28px; }
  .big.text { font-size: 40px; }
  .big.day { margin: 0; font-size: 62px; }
  .big.day small { font-size: 34px; }
  .until { margin: 2px 0 10px; }
  .so { display: block; margin: 0 0 4px; font-size: 13.5px; text-align: left; font-variant-numeric: tabular-nums; }
  button.so { min-height: 32px; margin: 0 0 0 -10px; padding: 0 10px; border-radius: 10px; }
  .left > p:not([class]) { margin: 0 0 10px; }
  .left > .btn { margin-bottom: 8px; }
  .flow { margin-top: 8px; }
  .flow > div:first-child { display: flex; justify-content: space-between; }
  .on small { font-size: 12.5px; color: color-mix(in srgb, var(--accent-ink) 85%, transparent); }
  .amt { font-variant-numeric: tabular-nums; font-weight: 600; }
  .track { height: 10px; margin-top: 2px; border-radius: 999px; background: var(--viz-track); overflow: hidden; }
  .track i { display: block; height: 100%; border-radius: 999px; transform-origin: left; background: var(--viz); }
  .track .in { background: var(--fill-label); }
  .sums { grid-column: 1 / -1; margin: 6px 0 0; font-size: 12.5px; line-height: 1.5; color: color-mix(in srgb, var(--accent-ink) 85%, transparent); font-variant-numeric: tabular-nums; }
  .sub { display: flex; flex-wrap: wrap; align-items: end; gap: 8px; padding-bottom: 8px; }
  .sub label { display: grid; gap: 2px; flex: 1 1 130px; font-size: 12.5px; }
  .said { flex: 1 1 100%; font-size: 12.5px; }
  @media (max-width: 720px) {
    .hero { grid-template-columns: minmax(0, 1fr); padding: 16px; gap: 14px; }
    .big { font-size: 44px; }
    .big.text { font-size: 34px; }
    .big.day { font-size: 52px; }
    button.so { min-height: 44px; }
    .big small { font-size: 22px; }
    .sub input { min-height: 44px; font-size: 16px; }
  }
</style>

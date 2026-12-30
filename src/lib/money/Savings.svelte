<!-- Savings: what is in each account now, and beside it what was put in, month by month. What is in it is the last amount the user typed and each
     payment after that day; a press types the real amount. What was put in comes from the bank lines alone. A savings account with
     statements has their last balance by itself. -->
<script lang="ts">
  import { hold } from "$lib/mind/autosave";
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { takeFocus } from "$lib/run";
  import * as api from "./money";
  import { estimate, isSaver, lastDay, notHis, place, putIn, savedIn } from "./books";
  import { dayLong, monthLong } from "./dates";
  import { notAmount, type Desk } from "./desk.svelte";
  import { esc } from "./esc";
  import { flow, isSaving, low, money, monthOf, readAmount, type Tx } from "./money-logic";

  let { accounts, papers, all, txs, month, today, desk }: { accounts: api.Account[]; /** savings accounts that the statements know */ papers: { name: string; amount: number; on: string }[]; /** every line */ all: Tx[]; /** those of the month */ txs: Tx[]; month: string; today: string; desk: Desk } = $props();

  const fl = $derived(flow(txs)), now = $derived(month === monthOf(today)), day = $derived(now ? today : lastDay(month));
  const list = $derived(accounts.filter((a) => isSaver(a)).map((a) => ({ a, e: estimate(a, all, day), put: putIn(a, all.filter((t) => t.date <= day)) })));
  const total = $derived(savedIn(accounts, all, day) + papers.reduce((n, p) => n + p.amount, 0)), many = $derived(list.filter((x) => x.e).length + papers.length);
  const FEW = 4;
  let whole = $state(""); // the account that shows every month
  // The names on the lines of savings, for an account whose own name the bank writes in another way.
  const places = $derived([...new Map(all.filter((t) => isSaving(t) && !t.cur).map((t) => [low(place(t.desc)), place(t.desc)])).values()]);

  let open = $state(""), typed = $state(""), named = $state(""), was = "";
  function edit(a: api.Account, amount: number | null) {
    desk.oops.at = "";
    if (open === a.name) { open = ""; return; }
    [open, typed, named] = [a.name, amount === null ? "" : String(amount), a.name];
    was = typed;
  }
  async function save() {
    const a = accounts.find((a) => a.name === open);
    const to = named.trim().replace(/\s+/g, " "), other = !!to && to !== open;
    if (!a || (typed === was && !other)) { open = ""; return true; }
    if (other && accounts.some((x) => x !== a && low(x.name) === low(to))) { desk.oops = { at: "saver", text: `There is a balance called ${to} already.` }; return false; }
    const v = readAmount(typed, a.months.at(-1)?.cur);
    if (typed !== was && Number.isNaN(v)) { desk.oops = { at: "saver", text: notAmount(typed) }; return false; }
    let done = false;
    await desk.run(async () => { if (typed !== was) await api.setBalance(a.name, now ? today : month, v); was = typed; if (other) await api.renameAccount(a.name, to); }, () => { done = true; open = ""; });
    return done;
  }
  $effect(() => { if (open && (typed !== was || (named.trim() && named.trim() !== open))) return hold(save); });
  $effect(() => { month; open = ""; });
  // One more balance, such as a pot or an ISA. It has the day of today, whatever month shows.
  let adding = $state(false), f = $state({ name: "", amount: "" });
  $effect(() => (phone.current && adding ? onBack(() => (adding = false)) : undefined));
  function add(ev: SubmitEvent) {
    ev.preventDefault();
    if (desk.busy || desk.wrong("account", f.name, f.amount, true)) return;
    if (accounts.some((x) => low(x.name) === low(f.name))) { desk.oops = { at: "account", text: `There is a balance called ${f.name.trim()} already.` }; return; }
    desk.run(() => api.addAccount(f.name.trim(), today, readAmount(f.amount)), () => { f = { name: "", amount: "" }; adding = false; });
  }
  const has = (a: api.Account, p: string) => (a.words ?? []).some((w) => low(w) === low(p));
  const words = (a: api.Account, p: string) => desk.run(() => api.setWords(a.name, has(a, p) ? a.words.filter((w) => low(w) !== low(p)) : [...(a.words ?? []), p]));
</script>

<section class="card pad saved rise" style="--d: 170ms" aria-label="Savings">
    <div class="head"><h2>Savings</h2><button class="btn sm" aria-expanded={adding} onclick={() => { desk.oops.at = ""; adding = !adding; }}>Add a balance</button></div>
    {#if adding}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions (keys come from the fields inside) -->
      <form class="sub" onsubmit={add} onkeydown={esc(() => (adding = false))}>
        <label class="grow"><span>Name</span><input class="field" bind:value={f.name} placeholder="Holiday pot" aria-label="Name of the balance" use:takeFocus /></label>
        <label><span>In it now</span><input class="field w" bind:value={f.amount} inputmode="decimal" placeholder="£250" aria-label="Amount in it now" /></label>
        <button class="btn pri sm" disabled={desk.busy}>Add</button>
        <button type="button" class="btn sm" onclick={() => (adding = false)}>Cancel</button>
        {#if desk.oops.at === "account" && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}
      </form>
    {/if}
    {#if fl.saved || fl.fromSaved || fl.interest}<p class="moved">{#if fl.saved}<span><b>{money(fl.saved)}</b> paid in</span>{/if}{#if fl.fromSaved}<span><b>{money(fl.fromSaved)}</b> came back</span>{/if}{#if fl.interest}<span class="int"><b>{money(fl.interest)}</b> interest, in no other sum</span>{/if}</p>{/if}
    {#each list as { a, e, put } (a.name)}
      {@const other = notHis(a, all)}
      {@const most = Math.max(1, ...put.months.map((m) => Math.abs(m.amount)))}
      <div class="account" aria-label={a.name} role="group">
        <h3>{a.name}</h3>
        <div class="two">
          <button class="fact" aria-label="Type what is in {a.name}" aria-expanded={open === a.name} onclick={() => edit(a, e?.amount ?? null)}>
            <span>In it now</span><b class:none={!e}>{e ? money(e.amount, e.from.cur) : "Type it"}</b>
            {#if e}<small>{e.paid.length ? `${money(e.from.amount, e.from.cur)} on ${dayLong(e.on, today)}, and ${e.paid.length === 1 ? "a payment" : `${e.paid.length} payments`} since` : e.from.day ? `as you typed on ${dayLong(e.on, today)}` : `at the end of ${monthLong(e.from.month, today)}`}</small>{/if}
          </button>
          {#if put.months.length}<div class="fact"><span>You put in</span><b>{money(put.total)}</b><small>since {monthLong(put.since, today)}, from your bank lines</small></div>{/if}
        </div>
        {#if other}
          <p class="ask"><span>{money(other.total)} went there as money you passed on.</span><button class="btn sm" disabled={desk.busy} onclick={() => desk.run(() => api.setCat(monthOf(other.line.date), other.line, "Savings", other.words))}>It is my savings</button></p>
        {/if}
        {#if open === a.name}
          <form class="sub" onsubmit={(ev) => { ev.preventDefault(); save(); }}>
            <label class="grow"><span>Name</span><input class="field" bind:value={named} aria-label="Name of {a.name}" maxlength="60" autocomplete="off" onkeydown={(ev) => { if (ev.key === "Escape") { ev.stopPropagation(); open = ""; } }} /></label>
            <label><span>{now ? "In it now" : `In it on ${dayLong(day, today)}`}</span><input class="field" bind:value={typed} inputmode="decimal" aria-label="{a.name} now" use:takeFocus onkeydown={(ev) => { if (ev.key === "Escape") { ev.stopPropagation(); open = ""; } }} /></label>
            <button class="btn pri sm" disabled={desk.busy}>Save</button>
            {#if desk.oops.at === "saver" && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}
            {#if places.length}
              <p class="meta which">Which payments go there?{a.words?.length ? "" : " Life OS looks for its name."}</p>
              <div class="which">{#each places as p (p)}<button type="button" class="chip" aria-pressed={has(a, p)} disabled={desk.busy} onclick={() => words(a, p)}>{p}</button>{/each}</div>
            {/if}
            <button type="button" class="btn sm away" aria-label="Delete {a.name}" disabled={desk.busy} onclick={() => desk.run(() => api.dropAccount(a.name), () => (open = ""))}>Delete this balance</button>
          </form>
        {/if}
        {#if put.months.length}
          <ul class="months" aria-label="Put into {a.name} each month">
            {#each whole === a.name ? put.months : put.months.slice(0, FEW) as m (m.month)}
              <li><span>{monthLong(m.month, today)}</span><i style:transform="scaleX({Math.abs(m.amount) / most})" class:back={m.amount < 0}></i><b>{money(m.amount)}</b></li>
            {/each}
          </ul>
          {#if put.months.length > FEW}<button class="btn sm" aria-expanded={whole === a.name} onclick={() => (whole = whole === a.name ? "" : a.name)}>{whole === a.name ? "Show less" : `Show all ${put.months.length} months`}</button>{/if}
        {/if}
      </div>
    {/each}
    {#each papers as p (p.name)}
      <div class="account" aria-label={p.name} role="group"><h3>{p.name}</h3><div class="two"><div class="fact"><span>In it now</span><b>{money(p.amount)}</b><small>on {dayLong(p.on, today)}, from its statement</small></div></div></div>
    {/each}
    {#if many > 1}<p class="all"><span>All your savings</span><b>{money(total)}</b></p>{/if}
</section>

<style>
  .account + .account { margin-top: 6px; border-top: 1px solid var(--card-line); }
  .moved { display: flex; flex-wrap: wrap; gap: 4px 20px; margin: 0 0 6px; }
  h3 { margin: 10px 0 2px; font-size: 15.5px; font-weight: 650; overflow-wrap: anywhere; }
  .moved b, .fact b, .all b { font-family: var(--serif); font-style: italic; font-size: 28px; font-weight: 400; line-height: 1.1; font-size-adjust: none; font-variant-numeric: tabular-nums; }
  .ask { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; margin: 6px 0; font-size: 14px; }
  .two { display: flex; flex-wrap: wrap; gap: 4px 28px; }
  .fact { display: grid; align-content: start; gap: 1px; flex: 1 1 170px; padding: 6px 10px; margin: 0 -10px; border-radius: 12px; color: inherit; text-align: left; }
  .fact span, .all span { font-size: 13.5px; color: var(--ink-soft); }
  .fact b { font-size: 32px; overflow-wrap: anywhere; }
  .fact b.none { font: inherit; font-size: 17px; font-weight: 600; color: var(--accent); }
  .fact small { font-size: 13px; line-height: 1.35; color: var(--ink-soft); }
  button.fact:hover { background: var(--hover); }
  .months { display: grid; gap: 7px; margin: 10px 0; padding: 0; list-style: none; font-size: 14px; }
  .months li { display: grid; grid-template-columns: 9.5em minmax(0, 1fr) auto; align-items: center; gap: 12px; }
  .months i { height: 8px; border-radius: 999px; background: var(--accent); transform-origin: left; }
  .months i.back { background: var(--ink-faint); }
  .months b { font-weight: 600; font-variant-numeric: tabular-nums; }
  .all { display: flex; align-items: baseline; justify-content: space-between; margin: 10px 0 0; padding-top: 10px; border-top: 1px solid var(--card-line); }
  .grow { overflow: visible !important; }
  .account form.sub { align-items: flex-end; }
  .sub label { display: grid; gap: 2px; font-size: 12.5px; }
  .which { flex: 1 1 100%; }
  div.which { display: flex; flex-wrap: wrap; gap: 6px; }
  .chip { min-height: 28px; padding: 2px 10px; border: 1px solid transparent; border-radius: 999px; background: var(--gold-soft); font-size: 12px; font-weight: 600; }
  .chip:hover, .chip[aria-pressed="true"] { background: var(--accent-tint); }
  .chip[aria-pressed="true"] { border-color: var(--accent); }
  @media (max-width: 720px) { .fact, .chip { min-height: 44px; } }
</style>

<!-- Savings: what moved this month, and an estimate of what is in each account. The estimate is the last amount the user typed and each
     payment after that day. A press on it types the real amount, and that is the new start. Any other balance can be added. -->
<script lang="ts">
  import Spark from "$lib/viz/Spark.svelte";
  import { hold } from "$lib/mind/autosave";
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { takeFocus } from "$lib/run";
  import type { Sure } from "$lib/sure.svelte";
  import * as api from "./money";
  import { estimate, isSaver, lastDay, place } from "./books";
  import { dayLong, monthLong } from "./dates";
  import { notAmount, type Desk } from "./desk.svelte";
  import { flow, isSaving, low, money, monthOf, readAmount, type Tx } from "./money-logic";

  let { accounts, all, txs, month, today, desk, sure }: { accounts: api.Account[]; /** every line */ all: Tx[]; /** those of the month */ txs: Tx[]; month: string; today: string; desk: Desk; sure: Sure } = $props();

  const fl = $derived(flow(txs)), now = $derived(month === monthOf(today)), day = $derived(now ? today : lastDay(month));
  const list = $derived(accounts.filter((a) => isSaver(a)).map((a) => ({ a, e: estimate(a, all, day) })));
  // The names on the lines of savings, for an account whose own name the bank writes in another way.
  const places = $derived([...new Map(all.filter((t) => isSaving(t) && !t.cur).map((t) => [low(place(t.desc)), place(t.desc)])).values()]);

  let W = $state(560); // of a card, for its line
  let open = $state(""), typed = $state(""), was = "";
  function edit(a: api.Account, amount: number | null) {
    desk.oops.at = "";
    if (open === a.name) { open = ""; return; }
    [open, typed] = [a.name, amount === null ? "" : String(amount)];
    was = typed;
  }
  async function save() {
    const a = accounts.find((a) => a.name === open);
    if (!a || typed === was) { open = ""; return true; }
    const v = readAmount(typed, a.months.at(-1)?.cur);
    if (Number.isNaN(v)) { desk.oops = { at: "saver", text: notAmount(typed) }; return false; }
    let done = false;
    await desk.run(() => api.setBalance(a.name, now ? today : month, v), () => { done = true; open = ""; });
    return done;
  }
  $effect(() => { if (open && typed !== was) return hold(save); });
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

<section class="card pad saved rise" data-tell="What you paid into savings, and about how much is there." style="--d: 170ms" aria-label="Savings">
    <div class="head"><h2>Savings</h2><button class="btn sm" aria-expanded={adding} onclick={() => { desk.oops.at = ""; adding = !adding; }}>Add a balance</button></div>
    {#if adding}
      <form class="sub" onsubmit={add}>
        <label class="grow"><span>Name</span><input class="field" bind:value={f.name} placeholder="Holiday pot" aria-label="Name of the balance" use:takeFocus /></label>
        <label><span>In it now</span><input class="field w" bind:value={f.amount} inputmode="decimal" placeholder="£250" aria-label="Amount in it now" /></label>
        <button class="btn pri sm" disabled={desk.busy}>Add</button>
        {#if desk.oops.at === "account" && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}
      </form>
    {/if}
    {#if fl.saved || fl.fromSaved || fl.interest}<p class="moved">{#if fl.saved}<span><b>{money(fl.saved)}</b> paid in</span>{/if}{#if fl.fromSaved}<span><b>{money(fl.fromSaved)}</b> came back</span>{/if}{#if fl.interest}<span class="int"><b>{money(fl.interest)}</b> interest, in no other sum</span>{/if}</p>{/if}
    {#each list as { a, e } (a.name)}
      <div class="account" aria-label={a.name} role="group">
        <div class="line">
          <div class="grow"><b>{a.name}</b>
            {#if e}<span class="meta">Estimate. You typed {money(e.from.amount, e.from.cur)} {e.from.day ? `on ${dayLong(e.on, today)}` : `for the end of ${monthLong(e.from.month, today)}`}{e.paid.length ? `, and ${e.paid.length === 1 ? "one payment came" : `${e.paid.length} payments came`} after it` : ""}.</span>
            {:else}<span class="meta">Type what is in it. Each payment after that day is added.</span>{/if}
          </div>
          <button class="sum" class:none={!e} aria-label="Type what is in {a.name}" aria-expanded={open === a.name} onclick={() => edit(a, e?.amount ?? null)}>{e ? money(e.amount, e.from.cur) : "Type it"}</button>
        </div>
        {#if open === a.name}
          <form class="sub" onsubmit={(ev) => { ev.preventDefault(); save(); }}>
            <label><span>{now ? "In it now" : `In it on ${dayLong(day, today)}`}</span><input class="field" bind:value={typed} inputmode="decimal" aria-label="{a.name} now" use:takeFocus onkeydown={(ev) => { if (ev.key === "Escape") { ev.stopPropagation(); open = ""; } }} /></label>
            <button class="btn pri sm" disabled={desk.busy}>Save</button>
            {#if desk.oops.at === "saver" && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}
            {#if places.length}
              <p class="meta which">Which payments go there?{a.words?.length ? "" : " Life OS looks for its name."}</p>
              <div class="which">{#each places as p (p)}<button type="button" class="chip" aria-pressed={has(a, p)} disabled={desk.busy} onclick={() => words(a, p)}>{p}</button>{/each}</div>
            {/if}
            <button type="button" class="btn sm away" class:bad={sure.key === "account" + a.name} aria-label={sure.key === "account" + a.name ? `Confirm: delete ${a.name}` : `Delete ${a.name}`} disabled={desk.busy} onclick={() => sure.hit("account" + a.name, () => desk.run(() => api.dropAccount(a.name), () => (open = "")))} onblur={() => sure.key === "account" + a.name && (sure.key = "")}>{sure.key === "account" + a.name ? "Delete it with all its amounts?" : "Delete this balance"}</button>
          </form>
        {/if}
        {#if a.months.length > 1}<div class="spark" bind:clientWidth={W}><Spark values={a.months.map((m) => m.amount)} width={W} height={40} label="{a.name} by month" /></div>{/if}
      </div>
    {/each}
    {#if month === monthOf(today) && list.filter((x) => x.e).length > 1}<p class="meta">{money(Math.round(list.reduce((n, x) => n + (x.e && !x.e.from.cur ? x.e.amount : 0), 0) * 100) / 100)} in all.</p>{/if}
</section>

<style>
  .away.bad { color: var(--bad); }
  .account + .account { margin-top: 6px; border-top: 1px solid var(--card-line); }
  .moved { display: flex; flex-wrap: wrap; gap: 4px 20px; margin: 0 0 6px; }
  .moved b, .sum { font-family: var(--serif); font-style: italic; font-size: 28px; font-weight: 400; line-height: 1.1; font-size-adjust: none; font-variant-numeric: tabular-nums; }
  .sum { flex: none; margin-right: -10px; padding: 4px 10px; border-radius: 12px; color: inherit; }
  .sum:hover { background: var(--hover); }
  .sum.none { font: inherit; font-weight: 600; color: var(--accent); }
  .grow { overflow: visible !important; }
  .account form.sub { align-items: flex-end; }
  .sub label { display: grid; gap: 2px; font-size: 12.5px; }
  .spark { min-width: 0; overflow: hidden; }
  .which { flex: 1 1 100%; }
  div.which { display: flex; flex-wrap: wrap; gap: 6px; }
  .chip { min-height: 28px; padding: 2px 10px; border: 1px solid transparent; border-radius: 999px; background: var(--gold-soft); font-size: 12px; font-weight: 600; }
  .chip:hover, .chip[aria-pressed="true"] { background: var(--accent-tint); }
  .chip[aria-pressed="true"] { border-color: var(--accent); }
  @media (max-width: 720px) { .sum, .chip { min-height: 44px; } }
</style>

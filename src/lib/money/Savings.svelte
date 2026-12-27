<!-- Savings: what moved this month, and an estimate of what is in each account. The estimate is the last amount the user typed and each
     payment after that day. A press on it types the real amount, and that is the new start. -->
<script lang="ts">
  import Spark from "$lib/viz/Spark.svelte";
  import { hold } from "$lib/mind/autosave";
  import { takeFocus } from "$lib/run";
  import * as api from "./money";
  import { estimate, isSaver, lastDay, place } from "./books";
  import { dayLong, monthLong } from "./dates";
  import { notAmount, type Desk } from "./desk.svelte";
  import { flow, isSaving, low, money, monthOf, readAmount, type Tx } from "./money-logic";

  let { accounts, all, txs, month, today, desk }: { accounts: api.Account[]; /** every line */ all: Tx[]; /** those of the month */ txs: Tx[]; month: string; today: string; desk: Desk } = $props();

  const fl = $derived(flow(txs)), now = $derived(month === monthOf(today)), day = $derived(now ? today : lastDay(month));
  const list = $derived(accounts.filter((a) => isSaver(a.name)).map((a) => ({ a, e: estimate(a, all, day) })));
  // The names on the lines of savings, for an account whose own name the bank writes in another way.
  const places = $derived([...new Map(all.filter((t) => isSaving(t) && !t.cur).map((t) => [low(place(t.desc)), place(t.desc)])).values()]);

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
  const has = (a: api.Account, p: string) => (a.words ?? []).some((w) => low(w) === low(p));
  const words = (a: api.Account, p: string) => desk.run(() => api.setWords(a.name, has(a, p) ? a.words.filter((w) => low(w) !== low(p)) : [...(a.words ?? []), p]));
</script>

{#if list.length || fl.saved || fl.fromSaved || fl.interest}
  <section class="card pad saved rise" data-tell="What you paid into savings, and about how much is there." style="--d: 170ms" aria-label="Savings">
    <h2>Savings</h2>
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
          </form>
        {/if}
        {#if a.months.length > 1}<Spark values={a.months.map((m) => m.amount)} width={560} height={40} label="{a.name} by month" />{/if}
      </div>
    {/each}
  </section>
{/if}

<style>
  .moved { display: flex; flex-wrap: wrap; gap: 4px 20px; margin: 0 0 6px; }
  .moved b, .sum { font-family: var(--serif); font-style: italic; font-size: 28px; font-weight: 400; line-height: 1.1; font-size-adjust: none; font-variant-numeric: tabular-nums; }
  .sum { flex: none; margin-right: -10px; padding: 4px 10px; border-radius: 12px; color: inherit; }
  .sum:hover { background: var(--hover); }
  .sum.none { font: inherit; font-weight: 600; color: var(--accent); }
  .grow { overflow: visible !important; }
  .account form.sub { align-items: flex-end; }
  .sub label { display: grid; gap: 2px; font-size: 12.5px; }
  .which { flex: 1 1 100%; }
  div.which { display: flex; flex-wrap: wrap; gap: 6px; }
  .chip { min-height: 28px; padding: 2px 10px; border: 1px solid transparent; border-radius: 999px; background: var(--gold-soft); font-size: 12px; font-weight: 600; }
  .chip:hover, .chip[aria-pressed="true"] { background: var(--accent-tint); }
  .chip[aria-pressed="true"] { border-color: var(--accent); }
  @media (max-width: 720px) { .sum, .chip { min-height: 44px; } }
</style>

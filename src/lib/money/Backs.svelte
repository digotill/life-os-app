<!-- Payments that come back each month, in the order of their next day, with one question: do you still need it? And free trials with their last day. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import { addItem } from "$lib/plan";
  import { fmtDate } from "$lib/fmt";
  import { takeFocus } from "$lib/run";
  import type { Sure } from "$lib/sure.svelte";
  import * as api from "./money";
  import { daysLeft, nextDue, planned as inBills, type Repeat } from "./books";
  import { dayLong, monthLong } from "./dates";
  import type { Desk } from "./desk.svelte";
  import { low, money, monthOf, type Plan } from "./money-logic";

  /** `bare`: only the form for a trial, without a card. */
  let { list, plan, today, desk, sure, bare = false }: { list: Repeat[]; plan: Plan; today: string; desk: Desk; sure: Sure; bare?: boolean } = $props();
  const trials = $derived(plan.back.filter((b) => b.what === "trial").toSorted((a, b) => (a.date < b.date ? -1 : 1)));
  const said = $derived(new Map(plan.back.filter((b) => b.what !== "trial").map((b) => [low(b.name), b])));
  // A bill of the plan is one that the user needs: it has no question.
  const planned = $derived(list.filter((r) => inBills(r, plan)));
  const asked = $derived(list.filter((r) => !planned.includes(r)).map((r) => ({ r, b: said.get(low(r.name)), on: nextDue(r.last, today) })).toSorted((a, b) => (a.on < b.on ? -1 : 1)));
  const total = $derived(asked.reduce((a, x) => a + (x.b?.what === "stop" ? 0 : x.r.amount), 0));

  let asking = $state(""); // the payment whose two answers show
  const say = (r: Repeat, what: "keep" | "stop") => desk.run(() => api.setBack(r.name, what, today), () => (asking = ""));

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
  const inDays = (d: string) => { const n = daysLeft(d, today); return n === 0 ? "today" : n === 1 ? "tomorrow" : `in ${n} days`; };
</script>

{#snippet when(d: string)}<span class="when"><b class="serif-i">{Number(d.slice(8))}</b>{fmtDate(new Date(`${d}T12:00:00`), { month: "long" })}</span>{/snippet}

{#snippet form()}
  <form class="sub" onsubmit={add}>
    <input class="field grow" bind:value={f.name} placeholder="Film app" aria-label="Name of the trial" use:takeFocus={!bare} />
    <input class="field" data-date use:dateField={[f.date, (v) => (f.date = v)]} aria-label="Last day of the trial" />
    <label class="chk"><input type="checkbox" bind:checked={f.remind} />Put it on my to-do list, the day before</label>
    <button class="btn pri sm" disabled={desk.busy}>Add</button>
    {#if desk.oops.at === "trial" && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}
  </form>
{/snippet}

{#if bare}{@render form()}{:else}
  <section class="card pad backs rise" data-tell="Payments that come back each month, to keep or to stop." style="--d: 150ms">
    <div class="head"><h2>Comes back each month{#if asked.length}<span class="n">{money(Math.round(total * 100) / 100)} a month, {money(Math.round(total * 12))} a year</span>{/if}</h2><button class="btn sm" aria-expanded={adding} onclick={() => { desk.oops.at = ""; adding = !adding; }}>Add a free trial</button></div>
    {#if adding}{@render form()}{/if}
    <div class="row">
      {#each trials as t (t.line)}
        {@const k = "trial" + t.line}
        {@const gone = t.date < today}
        <div class="it">
          {@render when(t.date)}
          <span class="what"><b>{t.name}</b><span class="meta">free trial, {gone ? "ended" : "ends"} {gone ? "" : inDays(t.date)}</span>{#if gone}<span class="meta hot">Did you stop it?</span>{/if}</span>
          <button class="btn sm" class:bad={sure.key === k} aria-label={sure.key === k ? `Confirm: delete ${t.name}` : `Delete ${t.name}`} onclick={() => sure.hit(k, () => desk.run(() => api.planRemove(t)))} onblur={() => sure.key === k && (sure.key = "")}>{sure.key === k ? "Delete?" : "Take it off"}</button>
        </div>
      {/each}
      {#each asked as { r, b, on } (r.name)}
        {@const paid = b?.what === "stop" && r.last > b.date}
        <div class="it">
          {@render when(on)}
          <span class="what"><b>{r.name}</b><span class="meta">{money(r.amount)}, {inDays(on)}</span>
            {#if paid}<span class="meta bad">Paid again on {dayLong(r.last, today)}, after you said no.</span>
            {:else if r.was}<span class="meta hot">It was {money(r.was)} in {monthLong(monthOf(r.since), today)}</span>{/if}</span>
          {#if asking === r.name}
            <span class="two">
              <button class="btn sm" aria-label="Still need {r.name}" aria-pressed={b?.what === "keep"} disabled={desk.busy} use:takeFocus onclick={() => say(r, "keep")}>Yes</button>
              <button class="btn sm" aria-label="Do not need {r.name}" aria-pressed={b?.what === "stop"} disabled={desk.busy} onclick={() => say(r, "stop")}>No, stop it</button>
            </span>
          {:else}
            <button class="btn sm" class:told={!!b} aria-label="Do you still need {r.name}?{b ? ` Now: ${b.what === 'stop' ? 'no' : 'yes'}` : ''}" onclick={() => (asking = r.name)}>{!b ? "Still need it?" : b.what === "stop" ? "To stop" : "You need it"}</button>
          {/if}
        </div>
      {/each}
    </div>
    {#if asked.some((x) => x.b?.what === "stop")}<p class="meta">Life OS stops nothing by itself: you stop it at the place.</p>{/if}
    {#if planned.length}<p class="meta">Also in your bills: {planned.map((r) => `${r.name} ${money(r.amount)}`).join(", ")}.</p>{/if}
  </section>
{/if}

<style>
  .head { flex-wrap: wrap; margin-bottom: 12px !important; }
  .n { margin-left: 10px; font-size: 14.5px; font-weight: 400; color: var(--ink-soft); }
  .row { display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: 12px; }
  .it { display: flex; flex-direction: column; align-items: flex-start; gap: 6px; min-width: 0; padding: 12px 16px 14px; border-radius: 16px; background: var(--hover); }
  .when { display: flex; align-items: baseline; gap: 6px; font-size: 14px; color: var(--ink-soft); }
  .when b { font-size: 34px; font-weight: 400; line-height: 1; font-size-adjust: none; color: var(--ink); }
  .what { display: grid; gap: 1px; max-width: 100%; margin-bottom: 6px; overflow-wrap: anywhere; }
  .what .meta { font-size: 13.5px; }
  .hot { color: var(--accent) !important; }
  .bad { color: var(--bad) !important; }
  .it > .btn, .two { margin-top: auto; }
  .two { display: flex; flex-wrap: wrap; gap: 6px; }
  .btn.told, .btn[aria-pressed="true"] { background: var(--accent-tint); border-color: var(--accent); }
  @media (max-width: 720px) { .row { grid-template-columns: repeat(auto-fill, minmax(145px, 1fr)); } .it { padding: 12px; } }
</style>

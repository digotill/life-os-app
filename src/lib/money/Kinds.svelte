<!-- The spending plan: each kind that has an amount or that money went on, with what is spent of it. The amounts come from the plan, else from
     the user's Cashflow.xlsx. A press on one changes its amount. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { stay } from "$lib/shell/typed";
  import { takeFocus } from "$lib/run";
  import * as api from "./money";
  import Bar from "./Bar.svelte";
  import type { Desk } from "./desk.svelte";
  import { esc } from "./esc";
  import { low, money, readAmount, type Cat, type Plan, type Row } from "./money-logic";

  let { rows, plan, /** what a month has left for all kinds together, 0 when nobody knows */ free, saved, more, from, monthName, loaded, desk }: { rows: Row[]; plan: Plan; free: number; /** some of the month went into savings */ saved: boolean; /** so much of it was left over `from` the month before */ more: number; from: string; monthName: string; loaded: boolean; desk: Desk } = $props();
  const list = $derived(rows.toSorted((a, b) => Number(b.target !== null) - Number(a.target !== null) || b.amount - a.amount));
  const planned = $derived(Math.round(list.reduce((a, k) => a + (k.target ?? 0), 0) * 100) / 100), over = $derived(free > 0 ? Math.round(planned - free) : 0);
  const typed = (name: string): Cat | undefined => plan.plan.find((c) => low(c.name) === low(name));

  let form = $state(""), f = $state({ name: "", amount: "" });
  $effect(() => (phone.current && form ? onBack(() => (form = "")) : undefined));
  let card = $state<HTMLElement>();
  function start(k: string, r?: Row) {
    if (form && stay(card)) return; // only Cancel and Escape throw typed words away
    desk.oops.at = "";
    if (form === k) { form = ""; return; }
    f = { name: r?.name ?? "", amount: r?.target != null ? String(r.target) : "" };
    form = k;
  }
  function save(ev: SubmitEvent) {
    ev.preventDefault();
    if (desk.busy || desk.wrong("kinds", f.name, f.amount, true)) return;
    desk.run(() => api.setLimit(typed(f.name), f.name.trim(), readAmount(f.amount)), () => (form = ""));
  }
</script>

{#snippet fields(name: boolean, was?: Cat)}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions (keys come from the fields inside) -->
  <form class="sub" onsubmit={save} onkeydown={esc(() => (form = ""))}>
    {#if name}<input class="field grow" bind:value={f.name} data-combo="cats" autocomplete="off" placeholder="Groceries" aria-label="Name of the kind" use:takeFocus />
      <input class="field w" bind:value={f.amount} inputmode="decimal" placeholder="£100" aria-label="Plan amount" />
    {:else}<input class="field w" bind:value={f.amount} inputmode="decimal" placeholder="£100" aria-label="Plan amount of {f.name}" use:takeFocus />{/if}
    <button class="btn pri sm" disabled={desk.busy}>{name ? "Add" : "Save"}</button>
    {#if was}<button type="button" class="btn sm" disabled={desk.busy} onclick={() => desk.run(() => api.planRemove(was), () => (form = ""))}>Remove</button>{/if}
    <button type="button" class="btn sm" onclick={() => (form = "")}>Cancel</button>
    {#if desk.oops.at === "kinds" && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}
  </form>
{/snippet}

<section bind:this={card} class="card pad kindplan rise" style="--d: 160ms" data-tell="What each kind of spending may cost in a month">
  <div class="head">
    <h2>Spending plan{#if planned}<span class="n" class:bad={over > 0}>{money(planned)} a month{free > 0 ? (over > 0 ? `, ${money(over)} more than you have` : `, of ${money(Math.floor(free))} after bills${saved ? " and savings" : ""}`) : ""}{more >= 1 ? `, with ${money(Math.floor(more))} left from ${from}` : ""}</span>{/if}</h2>
    <button class="btn sm" aria-expanded={form === "new"} onclick={() => start("new")}>Add a kind</button>
  </div>
  {#if form === "new"}{@render fields(true)}{/if}
  <div class="grid">
    {#each list as k (k.name)}
      {@const more = k.target !== null && k.amount > k.target}
      <div class="cat">
        <button class="top" aria-label="Change the plan of {k.name}" aria-expanded={form === k.name} onclick={() => start(k.name, k)}><b>{k.name}</b><span class="amt" class:bad={more}>{money(k.amount)} <span class="of">{k.target === null ? "no plan" : `of ${money(k.target)}`}</span></span></button>
        <Bar id="plan:{k.name}" value={k.target ? k.amount / k.target : k.target === 0 && k.amount ? 1 : 0} over={more} />
        {#if form === k.name}{@render fields(false, typed(k.name))}{/if}
      </div>
    {/each}
  </div>
  {#if loaded && !list.length}<p class="empty">Nothing spent in {monthName} and no plan yet. Add a kind and what it may cost.</p>{/if}
</section>

<style>
  .head { flex-wrap: wrap; }
  .n { margin-left: 10px; font-size: 14.5px; font-weight: 400; color: var(--ink-soft); }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(260px, 1fr)); gap: 6px 32px; align-items: start; }
  .cat { padding-bottom: 8px; }
  .top { display: flex; align-items: baseline; justify-content: space-between; gap: 0 12px; flex-wrap: wrap; width: calc(100% + 16px); margin: 0 -8px; padding: 8px; border-radius: 10px; text-align: left; }
  .top:hover { background: var(--hover); }
  .top b { min-width: 0; overflow-wrap: anywhere; }
  .bad { color: var(--bad) !important; }
  @media (max-width: 720px) { .top { min-height: 44px; } .grid { grid-template-columns: minmax(0, 1fr); } }
</style>

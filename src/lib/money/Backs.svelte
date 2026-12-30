<!-- Bills and subscriptions in one list, in the order of their next day: those of the plan, and what the bank lines show by themselves. What did not
     come any more leaves the list by itself. A press on one changes it; it can be removed, and one that the lines do not know yet is added here. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import Select from "$lib/ui/Select.svelte";
  import { addItem } from "$lib/plan";
  import { fmtDate } from "$lib/fmt";
  import { stay } from "$lib/shell/typed";
  import { takeFocus } from "$lib/run";
  import { offerBack } from "$lib/undo.svelte";
  import * as api from "./money";
  import { daysLeft } from "./books";
  import type { comes, Coming } from "./back";
  import { dayLong, monthLong } from "./dates";
  import type { Desk } from "./desk.svelte";
  import { esc } from "./esc";
  import { billText, money, monthOf, readAmount, type Back, type Plan } from "./money-logic";

  let { all, plan, today, loaded, desk }: { all: ReturnType<typeof comes>; plan: Plan; today: string; loaded: boolean; desk: Desk } = $props();
  const trials = $derived(plan.back.filter((b) => b.what === "trial").toSorted((a, b) => (a.date < b.date ? -1 : 1)));
  const often = (every: string) => (every === "every month" ? "" : every);

  // ---- One form for a new one and for a change ----
  const OFTEN = ["every month", "every year", "every 6 months", "every 3 months", "every week"];
  let form = $state<"" | "new" | "trial" | (string & {})>(""), f = $state({ name: "", amount: "", every: "every month", next: "", remind: true });
  const editing = $derived(all.list.find((c) => c.key === form));
  $effect(() => (phone.current && form ? onBack(() => (form = "")) : undefined));
  $effect(() => { if (form && form !== "new" && form !== "trial" && !editing) form = ""; });
  let card = $state<HTMLElement>();
  function start(what: string, c?: Coming) {
    if (form && stay(card)) return; // only Cancel and Escape throw typed words away
    desk.oops.at = "";
    if (form === what) { form = ""; return; }
    f = { name: c?.name ?? "", amount: c ? String(c.amount) : "", every: c?.every ?? "every month", next: c?.on ?? (what === "trial" ? "" : today), remind: true };
    form = what;
  }
  function save(e: SubmitEvent) {
    e.preventDefault();
    if (desk.busy || desk.wrong("back", f.name, f.amount)) return;
    if (!f.next) { desk.oops = { at: "back", text: "Add the day it comes next." }; return; }
    const c = editing, b = c?.bill, words = b?.words || (c?.raw && c.raw.toLowerCase() !== f.name.trim().toLowerCase() ? c.raw : "");
    const text = billText(f.name, readAmount(f.amount), Number(f.next.slice(8)), b?.group ?? "Subscriptions", f.every === "every month" ? { words } : { every: f.every, next: f.next, words });
    desk.run(() => (b ? api.planEdit(b, text) : api.planAdd("Bills", text)), () => (form = ""));
  }
  function trial(e: SubmitEvent) {
    e.preventDefault();
    const name = f.name.trim();
    desk.oops = { at: "back", text: !name ? "Add a name." : !f.next ? "Add the last day." : "" };
    if (desk.oops.text || desk.busy) return;
    const { next: date, remind } = f;
    // The day before, so there is still a day to stop it.
    const eve = new Date(Date.parse(date + "T00:00:00Z") - 86400000).toISOString().slice(0, 10);
    desk.run(async () => { await api.setBack(name, "trial", date); if (remind) await addItem("todo.md", `Free trial of ${name} ends: stop it or keep it`, eve < today ? today : eve); }, () => (form = ""));
  }

  // ---- Off the list, and back on it. Undo stands for both. ----
  const word = (name: string, what: "keep" | "stop") => api.setBack(name, what, today);
  function remove(c: Coming) {
    desk.run(async () => {
      if (c.raw) await word(c.raw, "stop"); // the lines still show it
      if (c.bill) await api.planRemove(c.bill);
      else offerBack("Removed", c.name, () => word(c.raw, "keep"));
    }, () => (form = ""));
  }
  const again = (c: Coming) => desk.later(() => word(c.raw || c.name, "keep")); // pressed while another write runs, it still counts
  const dropTrial = (t: Back) => desk.run(() => api.planRemove(t));

  const inDays = (d: string) => { const n = daysLeft(d, today); return n === 0 ? "today" : n === 1 ? "tomorrow" : n < 0 ? "" : n > 60 ? `in ${Math.round(n / 30.4)} months` : `in ${n} days`; };
  const FEW = 5;
  let old = $state(false); // all of the ones that are gone
</script>

{#snippet when(d: string)}<span class="when"><b class="serif-i">{Number(d.slice(8))}</b>{fmtDate(new Date(`${d}T12:00:00`), { month: "long" })}</span>{/snippet}
{#snippet x(name: string, off: () => void)}<button class="x" aria-label="Remove {name}" disabled={desk.busy} onclick={off}><svg viewBox="0 0 16 16"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>{/snippet}
{#snippet said()}{#if desk.oops.at === "back" && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}{/snippet}

<section bind:this={card} class="card pad backs rise" style="--d: 150ms" data-tell="Bills and subscriptions, found in your bank lines">
  <div class="head">
    <h2>Bills and subscriptions{#if all.list.length}<span class="n">{money(Math.round(all.month))} a month, {money(Math.round(all.month * 12))} a year</span>{/if}</h2>
    <div class="acts"><button class="btn sm" aria-expanded={form === "new"} onclick={() => start("new")}>Add one</button><button class="btn sm" aria-expanded={form === "trial"} onclick={() => start("trial")}>Add a free trial</button></div>
  </div>
  {#if form === "trial"}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions (keys come from the fields inside) -->
    <form class="sub" onsubmit={trial} onkeydown={esc(() => (form = ""))}>
      <input class="field grow" bind:value={f.name} placeholder="Film app" aria-label="Name of the trial" use:takeFocus />
      <input class="field" data-date use:dateField={[f.next, (v) => (f.next = v)]} aria-label="Last day of the trial" />
      <label class="chk"><input type="checkbox" bind:checked={f.remind} />Put it on my to-do list, the day before</label>
      <button class="btn pri sm" disabled={desk.busy}>Add</button>
      <button type="button" class="btn sm" onclick={() => (form = "")}>Cancel</button>
      {@render said()}
    </form>
  {:else if form}
    <!-- svelte-ignore a11y_no_noninteractive_element_interactions (keys come from the fields inside) -->
    <form class="sub" onsubmit={save} onkeydown={esc(() => (form = ""))}>
      {#key form}<input class="field grow" bind:value={f.name} placeholder="Music app" aria-label="Name" use:takeFocus />{/key}
      <input class="field w" bind:value={f.amount} inputmode="decimal" placeholder="£9.99" aria-label="Amount" />
      <Select bind:value={f.every} label="How often" options={OFTEN.includes(f.every) ? OFTEN : [f.every, ...OFTEN]} />
      <input class="field" data-date use:dateField={[f.next, (v) => (f.next = v)]} aria-label="The day it comes next" />
      <button class="btn pri sm" disabled={desk.busy}>{editing ? "Save" : "Add"}</button>
      <button type="button" class="btn sm" onclick={() => (form = "")}>Cancel</button>
      {@render said()}
    </form>
  {/if}
  <div class="row">
    {#each trials as t (`t${t.line}`)}
      {@const gone = t.date < today}
      <div class="it">
        {@render x(t.name, () => dropTrial(t))}
        {@render when(t.date)}
        <span class="what"><b>{t.name}</b><span class="meta">free trial, {gone ? "ended" : `ends ${inDays(t.date)}`}</span>{#if gone}<span class="meta hot">Did you stop it?</span>{/if}</span>
      </div>
    {/each}
    {#each all.list as c (c.key)}
      <div class="it" class:on={form === c.key}>
        <button class="all" aria-label="Change {c.name}" aria-expanded={form === c.key} onclick={() => start(c.key, c)}></button>
        {@render x(c.name, () => remove(c))}
        {@render when(c.on)}
        <span class="what"><b>{c.name}</b><span class="meta">{money(c.amount)}{often(c.every) ? ` ${often(c.every)}` : ""}{inDays(c.on) ? `, ${inDays(c.on)}` : ""}</span>
          {#if c.again}<span class="meta bad">Paid again on {dayLong(c.last, today)}</span>
          {:else if c.missed}<span class="meta hot">Not paid since {dayLong(c.last, today)}</span>
          {:else if c.was}<span class="meta hot">It was {money(c.was)} in {monthLong(monthOf(c.since), today)}</span>{/if}</span>
      </div>
    {/each}
  </div>
  {#if loaded && !all.list.length && !trials.length}<p class="empty">Nothing comes back yet. It shows here by itself after two or three months of bank lines.</p>{/if}
  {#if all.gone.length}
    <div class="gone" role="group" aria-label="Not paid any more">
      <span class="meta">Not paid any more</span>
      {#each old ? all.gone : all.gone.slice(0, FEW) as c (c.key)}
        <span class="was"><b>{c.name}</b>{#if c.last}<span class="meta">last on {dayLong(c.last, today)}</span>{/if}<button class="btn sm" aria-label="I still have {c.name}" onclick={() => again(c)}>I still have it</button>{#if c.bill}<button class="btn sm" aria-label="Remove {c.name}" disabled={desk.busy} onclick={() => remove(c)}>Remove</button>{/if}</span>
      {/each}
      {#if all.gone.length > FEW && !old}<button class="btn sm" onclick={() => (old = true)}>Show all {all.gone.length}</button>{/if}
    </div>
  {/if}
</section>

<style>
  .head { flex-wrap: wrap; margin-bottom: 12px !important; }
  .acts { display: flex; flex-wrap: wrap; gap: 8px; }
  .n { margin-left: 10px; font-size: 14.5px; font-weight: 400; color: var(--ink-soft); }
  form { margin-bottom: 10px; }
  .row { display: grid; grid-template-columns: repeat(auto-fill, minmax(180px, 1fr)); gap: 12px; }
  .it { position: relative; display: flex; flex-direction: column; align-items: flex-start; gap: 6px; min-width: 0; padding: 12px 16px 14px; border-radius: 16px; background: var(--hover); }
  .it.on { outline: 2px solid var(--accent); }
  .all { position: absolute; inset: 0; border-radius: 16px; }
  @media (hover: hover) and (pointer: fine) { .all:hover { background: var(--hover); } }
  .it > .x { position: absolute; top: 8px; right: 8px; width: 28px; height: 28px; }
  .when { display: flex; align-items: baseline; gap: 6px; font-size: 14px; color: var(--ink-soft); pointer-events: none; }
  .when b { font-size: 34px; font-weight: 400; line-height: 1; font-size-adjust: none; color: var(--ink); }
  .what { display: grid; gap: 1px; max-width: 100%; overflow-wrap: anywhere; pointer-events: none; }
  .what .meta { font-size: 13.5px; }
  .hot { color: var(--accent) !important; }
  .bad { color: var(--bad) !important; }
  .gone { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 18px; margin-top: 14px; }
  .was { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 8px; }
  .was b { font-weight: 600; text-decoration: line-through; text-decoration-color: var(--ink-faint); }
  @media (max-width: 720px) { .row { grid-template-columns: repeat(auto-fill, minmax(145px, 1fr)); } .it { padding: 12px; } .it > .x { top: 0; right: 0; width: 44px; height: 44px; } }
</style>

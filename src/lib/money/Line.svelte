<!-- One line of a statement. Its kind opens a form: one press gives it another one, for this line or for all from the same place.
     It is kept as a rule, the statement itself stays as the bank wrote it. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import Select from "$lib/ui/Select.svelte";
  import * as api from "./money";
  import { place } from "./books";
  import { dayShort, dayYear } from "./dates";
  import { ASIDE, kindName, low, monthOf, once, pounds, readAmount, refundFor, type Tx } from "./money-logic";
  import type { Desk } from "./desk.svelte";

  /** `pay` and `travel`: what the two ready answers give. */
  type Kinds = { out: string[]; in: string[]; pay: string; travel: string };
  let { t, desk, kinds, open = $bindable(""), at = "", today, year = false, tidy = false }: { t: Tx; desk: Desk; kinds: Kinds; open?: string; at?: string; today: string; year?: boolean; /** in the narrow list: Delete is in the form of its kind */ tidy?: boolean } = $props();
  /** With its words: after a delete the next line has the number of this one. */
  const id = $derived(`${at}${monthOf(t.date)}:${t.line}:${t.raw}`), here = $derived(open === id), mine = $derived(refundFor(t.cat) || t.cat);
  let scope = $state("place"), words = $state(""), other = $state(""), asking = $state(""); // the new kind that is earned or paid back
  /** Undo brings it back. */
  const remove = () => desk.run(() => api.removeTx(monthOf(t.date), t), () => { if (here) open = ""; });

  function toggle() {
    if (here) { open = ""; return; }
    // A first kind is for the place. A line that has one of its own, or a sure one, most often is the odd one out.
    [scope, words, other, asking] = [t.cat && !t.guess ? "line" : "place", place(t.desc), "", ""];
    if (t.cash) { desk.oops.at = ""; f = { desc: t.desc, amount: String(Math.abs(t.amount)), date: t.date }; }
    open = id;
  }
  function give(cat: string, to = scope) {
    if (!cat.trim() || (to === "place" && !words.trim())) return;
    desk.run(() => api.setCat(monthOf(t.date), t, cat, to === "line" ? "" : to === "kind" ? `kind: ${mine}` : words), () => (open = ""));
  }
  // A payment in cash was typed by hand, so its words, sum and day can change here. A line of the bank stays as the bank wrote it.
  let f = $state({ desc: "", amount: "", date: "" });
  function change(e: SubmitEvent) {
    e.preventDefault();
    if (desk.busy || desk.wrong("line", f.desc, f.amount)) return;
    if (f.date > today) { desk.oops = { at: "line", text: "That day is still to come." }; return; }
    const n = readAmount(f.amount, t.cur);
    desk.run(() => api.editTx(monthOf(t.date), t, { date: f.date, amount: t.amount < 0 ? -n : n, desc: f.desc.trim(), cat: t.guess ? "" : t.cat }), () => (open = ""));
  }
  /** Money back for a kind. A whole kind only gets another name. */
  const back = (k: string) => give(scope === "kind" ? k : `Refund: ${k}`);
  /** A kind that he typed. Nobody knows whether a new one is money he earned or money back, so it asks. */
  function type(e: SubmitEvent) {
    e.preventDefault();
    const k = other.trim(), is = (l: string[]) => l.some((x) => low(x) === low(k));
    if (t.amount < 0 || scope === "kind" || is(kinds.in) || /^(refund|income)\s*:/i.test(k)) give(k);
    else if (is(kinds.out)) back(k);
    else asking = k;
  }
  /** Escape closes it, and the kind that opened it has the focus again. A list that is open over it takes the key first. */
  let pickBtn = $state<HTMLButtonElement>();
  function esc(e: KeyboardEvent) { if (e.key === "Escape" && !e.defaultPrevented) { e.stopPropagation(); open = ""; pickBtn?.focus(); } }
  $effect(() => (phone.current && here ? onBack(() => (open = "")) : undefined));
</script>

{#snippet chips(names: string[], paid = false)}
  {#each once(names) as k (k)}<button class="chip" aria-pressed={low(kindName(mine, t.amount)) === low(k) && (t.amount < 0 || paid === !!refundFor(t.cat))} disabled={desk.busy} onclick={() => (paid ? back(k) : give(k === "From savings" ? "Savings" : k))}>{k}</button>{/each}
{/snippet}

<div class="line tx" class:tidy>
  <span class="d" class:wide={year}>{year ? dayYear(t.date) : dayShort(t.date, today)}</span>
  <b class="grow">{t.desc}</b>
  <button bind:this={pickBtn} class="pickbtn" onkeydown={(e) => here && esc(e)} onclick={toggle} aria-expanded={here} aria-label={t.cat ? `Change the kind of ${t.desc}, now ${kindName(t.cat, t.amount)}${t.guess ? ", a guess" : ""}` : undefined}>
    <span class="chip" class:none={!t.cat} class:guess={t.guess}>{kindName(t.cat, t.amount)}{#if t.guess}<i>guess</i>{/if}{#if t.cash}<i>cash</i>{/if}</span>
  </button>
  <span class="amt" class:got={t.amount > 0}>{pounds(t.amount, 2, t.cur)}</span>
  {#if !tidy}<button class="x" aria-label="Delete {t.desc}" disabled={desk.busy} onclick={remove}><svg viewBox="0 0 16 16"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>{/if}
</div>
{#if here}
  <!-- svelte-ignore a11y_no_noninteractive_element_interactions (keys come from the buttons inside) -->
  <div class="pick" role="group" aria-label="The kind of {t.desc}" onkeydown={esc}>
    {#if t.cash && !t.cur}
      <form class="sub" aria-label="Change {t.desc}" onsubmit={change}>
        <input class="field grow" bind:value={f.desc} aria-label="What it was" />
        <input class="field w" bind:value={f.amount} inputmode="decimal" aria-label="What it cost" />
        <input class="field" data-date use:dateField={[f.date, (v) => v && (f.date = v)]} aria-label="Day of the payment" />
        <button class="btn pri sm" disabled={desk.busy}>Save</button>
        {#if desk.oops.at === "line" && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}
      </form>
    {/if}
    {#if t.guess}<p class="meta">{low(t.cat) === "passed on" ? "The same sum went on to the account you named. If that is wrong, press another kind." : "This kind is a guess. Press it to keep it, or press another one."}</p>{/if}
    {#if t.amount > 0 && !t.cur}
      <div class="chips one" role="group" aria-label="What this line is">
        <span class="meta">Only this line is</span>
        <button class="chip" aria-pressed={low(t.cat) === low(kinds.pay)} disabled={desk.busy} onclick={() => give(kinds.pay, "line")}>Pay</button>
        <button class="chip" aria-pressed={low(t.cat) === low(`Refund: ${kinds.travel}`)} disabled={desk.busy} onclick={() => give(`Refund: ${kinds.travel}`, "line")}>Travel paid back</button>
        <span class="meta">or something else, below.</span>
      </div>
    {/if}
    <div class="sub">
      <Select bind:value={scope} label="Which lines" options={[{ value: "place", label: "All lines with" }, { value: "line", label: "Only this line" }, ...(mine && !ASIDE.includes(low(mine)) ? [{ value: "kind", label: `All lines in ${mine}` }] : [])]} />
      {#if scope === "place"}<input class="field grow" bind:value={words} aria-label="Words in the line" />{/if}
    </div>
    {#if t.amount > 0 && scope === "place"}<div class="chips each"><button class="chip" disabled={desk.busy} onclick={() => give("Pay or travel")}>Pay or travel: guess each line</button><span class="meta">By its day, and by the trains and taxis before it.</span></div>{/if}
    <div class="chips">{@render chips(t.amount > 0 ? kinds.in : [...kinds.out, "Savings", "Own account", "Passed on"])}</div>
    {#if t.amount > 0}
      <p class="meta">Or it was paid back, for</p>
      <div class="chips">{@render chips(kinds.out, true)}</div>
    {/if}
    <form class="sub" onsubmit={type}>
      <input class="field" bind:value={other} oninput={() => (asking = "")} data-combo="cats" autocomplete="off" placeholder="Another kind" aria-label="Another kind" />
      {#if asking}
        <span class="ask" role="status">Is “{asking}” money you earned, or was it paid back?</span>
        <button type="button" class="btn sm" disabled={desk.busy} onclick={() => give(`Income: ${asking}`)}>Earned</button>
        <button type="button" class="btn sm" disabled={desk.busy} onclick={() => back(asking)}>Paid back</button>
      {:else}<button class="btn pri sm" disabled={desk.busy || !other.trim()}>Save</button>{/if}
    </form>
    {#if tidy}<button class="btn sm away" disabled={desk.busy} aria-label="Delete {t.desc}" onclick={remove}>Delete this line</button>{/if}
  </div>
{/if}

<style>
  .d { width: 58px; flex: none; white-space: nowrap; font-size: 12.5px; color: var(--ink-soft); }
  .d.wide { width: 88px; }
  .tx .grow { display: block; overflow-wrap: anywhere; }
  /* In the list beside the kinds: the kind stands under the name as a small button. One that is missing or guessed stands out more. */
  .tidy { display: grid !important; grid-template-columns: 52px minmax(0, 1fr) auto; gap: 0 10px !important; min-height: 50px !important; }
  .tidy:has(.wide) { grid-template-columns: 76px minmax(0, 1fr) auto; }
  .tidy .d { grid-area: 1 / 1 / 3 / 2; width: auto; }
  .tidy .grow { grid-area: 1 / 2; align-self: end; line-height: 1.25; }
  .tidy .pickbtn { grid-area: 2 / 2; justify-self: start; align-self: start; min-height: 22px; max-width: 100%; padding: 0; }
  .tidy .amt { grid-area: 1 / 3 / 3 / 4; }
  .tidy .chip:not(.none, .guess) { padding: 1px 9px; border-color: var(--card-line); background: none; font-size: 13px; font-weight: 400; color: var(--ink-soft); }
  .away { margin-top: 10px; }
  .amt.got { color: var(--good); }
  .chip { flex: none; max-width: 220px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; padding: 2px 10px; border: 1px solid transparent; border-radius: 999px; background: var(--gold-soft); font-size: 12px; font-weight: 600; }
  .chip.none { background: var(--hover); color: var(--ink-soft); }
  .chip.guess { background: none; border: 1px dashed var(--ink-faint); }
  .chip i { margin-left: 6px; font-style: normal; font-weight: 400; color: var(--ink-soft); }
  .pickbtn { flex: none; display: grid; align-items: center; min-height: 24px; }
  .pickbtn .chip { transition: background-color 150ms var(--ease-out); }
  .pickbtn:hover .chip, .pickbtn[aria-expanded="true"] .chip { background: var(--accent-tint); }
  .pick { padding-bottom: 10px; }
  .pick .meta { margin: 6px 0 4px; }
  .chips { display: flex; flex-wrap: wrap; gap: 6px; }
  .chips .chip { min-height: 28px; }
  .chips .meta { align-self: center; margin: 0; }
  .each { margin-bottom: 6px; }
  .one .chip { border-color: var(--card-line); }
  .chips .chip:hover, .chips .chip[aria-pressed="true"] { background: var(--accent-tint); }
  .chips .chip[aria-pressed="true"] { border-color: var(--accent); }
  @media (max-width: 720px) {
    .pickbtn, .chips .chip { min-height: 44px; }
    .chips { gap: 8px; }
    .chips .chip { padding-inline: 14px; font-size: 14px; }
    .tx:not(.tidy) { display: grid; grid-template-columns: auto minmax(0, 1fr) auto auto; grid-template-areas: "name name amt x" "d chip chip chip"; align-items: center; gap: 0 10px; padding: 4px 0; }
    .tx:not(.tidy) .grow { grid-area: name; white-space: normal; overflow-wrap: anywhere; }
    .tx:not(.tidy) .d, .tx:not(.tidy) .d.wide { grid-area: d; width: auto; margin-top: -8px; }
    .tx:not(.tidy) .x { grid-area: x; margin-right: -14px; } /* the cross itself stands at the card's edge */
    .tx:not(.tidy) .pickbtn { grid-area: chip; justify-self: start; margin-top: -8px; }
    .tx:not(.tidy) .amt { grid-area: amt; }
    .tidy .pickbtn { min-height: 44px; margin-block: -8px; }
  }
</style>

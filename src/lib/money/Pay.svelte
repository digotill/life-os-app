<!-- One payment by hand, most often in cash: no statement has that one. One by card can be typed too, before its statement comes; the
     statement then finds it there. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { dateField } from "$lib/ui/DatePop.svelte";
  import { takeFocus } from "$lib/run";
  import * as api from "./money";
  import type { Desk } from "./desk.svelte";
  import { esc } from "./esc";
  import { monthOf, readAmount, type Tx } from "./money-logic";
  import { seen } from "./statement";

  let { have, today, desk, drawn, onadded, onclose }: { have: Tx[]; today: string; desk: Desk; /** money was taken out at a machine this month */ drawn: boolean; onadded: (month: string) => void; onclose: () => void } = $props();
  let f = $state({ name: "", amount: "", kind: "", date: "", cash: true, came: false });
  const day = $derived(f.date || today);
  $effect(() => (phone.current ? onBack(onclose) : undefined));
  function save(e: SubmitEvent) {
    e.preventDefault();
    if (desk.busy || desk.wrong("pay", f.name, f.amount)) return;
    if (day > today) { desk.oops = { at: "pay", text: "That day is still to come." }; return; }
    const line = { date: day, amount: f.came ? readAmount(f.amount) : -readAmount(f.amount), desc: f.name.trim(), cat: f.kind.trim(), cash: f.cash };
    desk.run(() => api.addLines([line], seen([line], have)), () => { onadded(monthOf(line.date)); onclose(); });
  }
</script>

<!-- svelte-ignore a11y_no_noninteractive_element_interactions (keys come from the fields inside) -->
<form class="sub pay-one" aria-label="Add a payment" onsubmit={save} onkeydown={esc(onclose)}>
  <input class="field grow" bind:value={f.name} placeholder="Coffee" aria-label="What it was" use:takeFocus />
  <input class="field w" bind:value={f.amount} inputmode="decimal" placeholder="£3.40" aria-label="What it cost" />
  <input class="field grow" bind:value={f.kind} data-combo="cats" autocomplete="off" placeholder="Kind" aria-label="Kind of the payment" />
  <input class="field" data-date use:dateField={[day, (v) => (f.date = v)]} aria-label="Day of the payment" />
  <label class="chk"><input type="checkbox" bind:checked={f.cash} />In cash</label>
  <label class="chk"><input type="checkbox" bind:checked={f.came} />Money I got</label>
  <span class="end"><button class="btn pri sm" disabled={desk.busy}>Add</button><button type="button" class="btn sm" onclick={onclose}>Cancel</button></span>
  {#if desk.oops.at === "pay" && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}
  {#if f.cash && drawn}<p class="meta">Money from a cash machine counts as spent already. Give that line the kind "Own account", so nothing counts twice.</p>{/if}
</form>

<style>
  .end { display: flex; gap: 8px; margin-left: auto; }
  .meta { flex: 1 1 100%; margin: 0 !important; }
  .field:not(.grow, .w) { width: 160px; }
</style>

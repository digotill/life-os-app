<!-- What the chosen kind may cost in a month, in the head of its payments. It saves when the field is left or with Enter, with Undo; an
     empty one takes the typed amount out of the plan. The spending plan has the same amounts. -->
<script lang="ts">
  import * as api from "./money";
  import type { Desk } from "./desk.svelte";
  import { low, readAmount, type Plan, type Row } from "./money-logic";

  let { k, plan, desk }: { k: Row; plan: Plan; desk: Desk } = $props();
  let typed = $state<string | null>(null); // until the file has it, so a reload changes nothing under the hand
  const now = $derived(k.target === null ? "" : String(k.target));
  function save() {
    const words = typed, was = plan.plan.find((c) => low(c.name) === low(k.name));
    if (words === null) return;
    desk.oops.at = "";
    if (words.trim() === now || (!words.trim() && !was)) { typed = null; return; }
    if (words.trim() && desk.wrong("limit", k.name, words, true)) return;
    desk.inTurn(() => (words.trim() ? api.setLimit(was, k.name, readAmount(words)) : api.planRemove(was!))).then((ok) => { if (ok && typed === words) typed = null; });
  }
</script>

<form class="limit" onsubmit={(e) => { e.preventDefault(); save(); }}>
  <label><span class="cur">Plan, £</span><input class="field" bind:value={() => typed ?? now, (v) => (typed = v)} onchange={save} onkeydown={(e) => { if (e.key === "Escape" && typed !== null) { e.stopPropagation(); typed = null; desk.oops.at = ""; } }} inputmode="decimal" autocomplete="off" placeholder="100" aria-label="What {k.name} may cost a month" /><span>a month</span></label>
  {#if desk.oops.at === "limit" && desk.oops.text}<p class="said" role="alert">{desk.oops.text}</p>{/if}
</form>

<style>
  .limit { margin: 2px 0 4px; }
  label { display: flex; align-items: center; gap: 8px; font-size: 14px; color: var(--ink-soft); }
  .cur { margin-right: -4px; }
  .field { width: 88px; }
</style>

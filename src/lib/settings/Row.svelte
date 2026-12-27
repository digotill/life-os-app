<!-- One setting: label and one-line help on the left, the control on the right. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  let { id, label, help = "", lead, detail, children }: { /** a link can open the page here: /settings#id */ id?: string; label: string; help?: string; lead?: Snippet; detail?: Snippet; children?: Snippet } = $props();
</script>

<div class="row" {id}>
  {@render lead?.()}
  <div class="text">
    <div class="label">{label}</div>
    {#if help}<div class="help">{help}</div>{/if}
    {@render detail?.()}
  </div>
  <div class="ctl">
    {@render children?.()}
  </div>
</div>

<style>
  .row { position: relative; display: flex; flex-wrap: wrap; align-items: center; gap: 8px 16px; min-height: 62px; padding: 13px 18px; }
  /* The rule between rows starts 18 px in. */
  .row::before { content: ""; position: absolute; top: 0; left: 18px; right: 0; height: 1px; background: var(--card-line); }
  .row:first-child::before { display: none; }
  .row[id] { scroll-margin-top: calc(var(--top) + 4px); }
  .text { flex: 1 1 300px; min-width: 0; }
  .label { font-size: 14.5px; font-weight: 600; overflow-wrap: anywhere; }
  .help { margin-top: 1px; font-size: 13px; line-height: 1.4; color: var(--ink-soft); overflow-wrap: anywhere; }
  .ctl { position: relative; display: flex; align-items: center; gap: 8px; flex: none; max-width: 100%; }
  @media (max-width: 720px) { /* a small control stays on the right, a wide one goes under the label and fits the card */
    .row { padding: 13px 14px; }
    .row::before { left: 14px; }
    .text { flex-basis: 160px; }
    .ctl { flex: 0 1 auto; flex-wrap: wrap; min-width: 0; }
  }
</style>

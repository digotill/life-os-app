<!-- The box beside a tool: words in, Send or Stop at its end. Enter sends and Shift+Enter breaks the line, as in the box of Jarvis. -->
<script lang="ts">
  import { phone } from "$lib/phone";
  import { busy, make, send, stop } from "./make.svelte";

  let { box, label, hint, field = $bindable() }: { /** the tool whose words these are, "" while it has no name */ box: string; label: string; hint: string; field?: HTMLTextAreaElement } = $props();
  const words = $derived(make.words[box] ?? "");
  const go = () => { if (words.trim() && !busy()) { send(words); if (!phone.current) field?.focus(); } };
  const keys = (e: KeyboardEvent) => { if (e.key === "Enter" && !e.shiftKey && !e.isComposing && !phone.current) { e.preventDefault(); go(); } };
</script>

<form class="say pane" onsubmit={(e) => { e.preventDefault(); go(); }}>
  <textarea data-at bind:this={field} bind:value={() => words, (v) => (make.words[box] = v)} rows="1" maxlength="20000" placeholder={hint} aria-label={label} onkeydown={keys}></textarea>
  {#if busy()}
    <button type="button" class="round go" aria-label="Stop" disabled={make.stopping} onclick={stop}><svg viewBox="0 0 20 20" aria-hidden="true"><rect x="6" y="6" width="8" height="8" rx="1.5" class="solid" /></svg></button>
  {:else}
    <button type="submit" class="round go" aria-label="Make it" disabled={!words.trim()}><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M10 16V4.5M5 9.5l5-5 5 5" /></svg></button>
  {/if}
</form>

<style>
  .say { display: flex; align-items: flex-end; gap: 6px; padding: 6px 6px 6px 18px; border-radius: 26px; background: var(--glass-see) var(--glass); border: 1px solid var(--glass-edge); box-shadow: var(--shadow), var(--glass-shine); }
  .say:focus-within { border-color: var(--accent); }
  textarea { flex: 1; min-width: 0; field-sizing: content; min-height: 40px; max-height: 160px; padding: 8px 0; border: 0; background: none; box-shadow: none; resize: none; font-size: 17px; line-height: 1.4; color: var(--ink); }
  textarea:focus-visible { outline: none; }
  .round { flex: none; width: 40px; height: 40px; display: grid; place-items: center; border-radius: 999px; background: var(--accent); color: var(--accent-ink); transition: transform 120ms var(--ease-out); }
  .round:active { transform: scale(0.94); }
  .round:disabled { opacity: 0.4; }
  svg { width: 20px; height: 20px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .solid { fill: currentColor; stroke: none; }
  @media (max-width: 720px) { .round { width: 44px; height: 44px; } }
</style>

<!-- If Windows starts an app at sign-in, on the row of the app: a small switch with its word. An entry that nobody here can change says
     how it stands, one whose file is gone can be taken out. While it is on, a line says if it is safe to turn off. -->
<script lang="ts">
  import Switch from "$lib/settings/Switch.svelte";
  import { advice, lineOf, windowless, type Row } from "./startup-logic";
  import type { Starts } from "./starts.svelte";

  let { name, entries, starts }: { /** the app's name */ name: string; entries: Row[]; starts: Starts } = $props();
</script>

{#each entries as e (e.key)}
  {@const tip = advice(e)}
  {#if windowless(e)}<!-- nothing to start: the menu of the app says it -->
  {:else if e.locked}<span class="line">{lineOf(e, name)}</span>
  {:else if e.gone}<span class="line bad">Start-up file is gone. <button class="btn sm" aria-label="Take out {e.name}" onclick={() => starts.takeOut(e)}>Take out</button></span>
  {:else}
    <label class="line"><Switch small on={e.on} label="{e.name} starts with Windows" onchange={(on) => starts.flip(e, on)} />{lineOf(e, name)}</label>
    {#if tip}<span class="tip" class:safe={tip.safe}>{tip.text}</span>{/if}
  {/if}
{/each}

<style>
  .line { display: flex; flex-wrap: wrap; align-items: center; gap: 2px 8px; min-height: 22px; font-size: 13px; line-height: 1.35; color: var(--ink-soft); }
  label.line { flex-wrap: nowrap; width: fit-content; cursor: pointer; }
  .bad { color: var(--bad); }
  .tip { display: block; font-size: 13px; font-weight: 600; line-height: 1.35; text-wrap: pretty; color: var(--ink-soft); }
  .tip.safe { color: var(--good); }
  @media (max-width: 720px) { label.line, .btn.sm { min-height: 44px; } }
</style>

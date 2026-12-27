<!-- A card in the chat for a tool that Jarvis builds: its words, how far it is, and the way to it. The card is saved with the chat, so
     it finds its tool by the words (`cameOf`). -->
<script lang="ts">
  import { money } from "$lib/claude";
  import { build, busy, enter, make, stop } from "./make.svelte";
  import { cameOf, doing, STOPPED } from "./make-logic";

  let { wish }: { wish: string } = $props();
  const job = $derived(make.job?.wish === wish.trim() ? make.job : null);
  const runs = $derived(!!job && job.step !== "done");
  const tool = $derived(make.tools ? cameOf(wish, make.tools) : undefined);
  let problem = $state(""), now = $state(Date.now());
  $effect(() => { if (!runs) return; now = Date.now(); const t = setInterval(() => (now = Date.now()), 1000); return () => clearInterval(t); });
  const again = () => { problem = ""; build(wish).catch((e) => (problem = String(e))); };
</script>

<b>{runs || !make.tools ? "Going to build this" : tool ? tool.name : "This tool"}</b>
<p>{wish}</p>
{#if problem || (!runs && job?.problem && job.problem !== STOPPED)}<p class="problem" role="alert">{problem || job?.problem}</p>{/if}
<div class="row">
  {#if runs && job}
    <span class="soft" role="status">{make.stopping ? "Stops" : doing(job, Math.floor((now - make.since) / 1000))}</span>
    <button class="btn sm" onclick={() => enter(job.tool)}>Show it</button>
    <button class="btn sm" disabled={make.stopping} onclick={stop}>Stop</button>
  {:else if tool}
    <span class="soft">Built{tool.dollars ? `, ${money(tool.dollars)}` : ""}</span>
    <button class="btn pri sm" onclick={() => enter(tool.name)}>Open it</button>
  {:else if make.tools}
    <span class="soft">{job ? "Not built" : "Not there"}</span>
    <button class="btn sm" disabled={busy()} onclick={again}>Build it again</button>
  {:else}<span class="soft">Looks for it</span>{/if}
</div>

<style>
  p { margin: 0; font-size: 16px; white-space: pre-wrap; overflow-wrap: anywhere; }
  .problem { color: var(--bad); font-size: 15px; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .soft { color: var(--ink-soft); }
  @media (max-width: 720px) { .btn { min-height: 44px; } }
</style>

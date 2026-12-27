<!-- The clip on its way to YouTube: how far it is, and at the end where it is. It floats at the bottom of Clips. -->
<script lang="ts">
  import { fly } from "svelte/transition";
  import { undo } from "$lib/undo.svelte";
  import { openLink, post, videoAt } from "./post.svelte";

  post.look();
  const j = $derived(post.job);
</script>

{#if j && j.how !== "stopped" && !undo.key}
  <div class="line float" role="group" aria-label="Post to YouTube" in:fly={{ y: 16, duration: 240 }} out:fly={{ y: 16, duration: 150 }}>
    <span class="text">
      <strong role="status">{j.how === "going" ? "Posting to YouTube" : j.how === "done" ? "Posted to YouTube" : "Not posted"}</strong>
      <span class="sub" class:bad={j.how === "failed"}>{j.how === "failed" ? j.said : j.title}</span>
    </span>
    {#if j.how === "going"}
      <progress max="100" value={j.pct} aria-label="Sent"></progress><span class="no">{j.pct}%</span>
      <button class="btn" onclick={post.stop}>Stop</button>
    {:else}
      {#if j.how === "done" && j.id}<button class="btn pri" onclick={() => openLink(videoAt(j.id))}>Open it</button>{/if}
      <button class="btn" onclick={() => post.close()}>Close</button>
    {/if}
  </div>
{/if}

<style>
  .line { position: fixed; left: 50%; bottom: 24px; translate: -50% 0; z-index: 24; display: flex; align-items: center; gap: 10px; width: max-content; max-width: min(620px, calc(100vw - 32px)); padding: 9px 10px 9px 20px; border-radius: 999px; }
  .text { display: grid; min-width: 0; margin-right: 6px; }
  strong { font-size: 14.5px; font-weight: 650; line-height: 1.3; }
  .sub { font-size: 12.5px; color: var(--ink-soft); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sub.bad { color: var(--accent); white-space: normal; }
  progress { width: 120px; accent-color: var(--accent); }
  .no { min-width: 36px; font-size: 13px; text-align: right; font-variant-numeric: tabular-nums; }
  .btn { flex: none; }
  @media (max-width: 720px) { .line { width: calc(100vw - 24px); border-radius: 28px; } progress { display: none; } }
</style>

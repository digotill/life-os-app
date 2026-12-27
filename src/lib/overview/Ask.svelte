<!-- One quiet question in the list of the day, with its answers as buttons. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  let { title, text = "", children }: { title: string; text?: string; children: Snippet } = $props();
</script>

<div class="ask" role="group" aria-label={title}>
  <div class="q"><b>{title}</b>{#if text}<span>{text}</span>{/if}</div>
  <div class="a">{@render children()}</div>
</div>

<style>
  .ask { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 16px; margin: 4px 0 8px; padding: 12px 14px; border-radius: 14px; background: var(--gold-soft); }
  .q { flex: 1 1 200px; min-width: 0; display: grid; gap: 1px; overflow-wrap: anywhere; }
  .q span { font-size: 13px; color: var(--ink-soft); }
  .a { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
</style>

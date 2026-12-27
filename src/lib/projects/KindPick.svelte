<!-- Exam, Deadline or neither: a second press on the one that is on takes it off. -->
<script lang="ts">
  import { KINDS, type Kind } from "./logic";
  let { kind = $bindable(""), label = "Kind" }: { kind?: Kind; label?: string } = $props();
</script>

<span class="kinds" role="group" aria-label={label}>
  {#each KINDS as k (k)}<button type="button" aria-pressed={kind === k} onclick={() => (kind = kind === k ? "" : k)}>{k}</button>{/each}
</span>

<style>
  .kinds { display: flex; gap: 6px; flex: none; }
  button { padding: 4px 11px; min-height: 28px; border-radius: 999px; background: var(--hover); color: var(--ink-soft); font-size: 12.5px; font-weight: 600; transition: background-color 150ms var(--ease-out), color 150ms var(--ease-out), transform 120ms var(--ease-out); }
  button:active { transform: scale(0.96); }
  button[aria-pressed="true"] { background: var(--gold); color: var(--gold-ink); }
  @media (max-width: 720px) { button { min-height: 44px; padding: 4px 16px; } }
</style>

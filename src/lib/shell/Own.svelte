<!-- A page from its own file (routes.ts), in the frame of its area. -->
<script lang="ts">
  import type { Own } from "./routes";
  let { of }: { of: Own } = $props();
</script>

{#if of.Frame}<of.Frame><of.Page /></of.Frame>{:else}<of.Page />{/if}

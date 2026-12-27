<script lang="ts">
  import { watchZone } from "$lib/calendar/zone";

  let { children } = $props();
  $effect(watchZone);
</script>

{@render children()}

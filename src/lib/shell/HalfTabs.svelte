<!-- The tabs of one half, at the right end of it: the same row as over one page (ui/PageTabs.svelte), asked for that half's page. -->
<script lang="ts">
  import PageTabs from "$lib/ui/PageTabs.svelte";
  import { isPage } from "./here";
  import type { Kept } from "./keep.svelte";
  import type { tabsFor } from "./split.svelte";

  let { page, row }: { page: Kept; row: NonNullable<ReturnType<typeof tabsFor>> } = $props();
  // svelte-ignore state_referenced_locally
  isPage(page);
</script>

<PageTabs label="{row.area.label} pages" tabs={row.tabs} />

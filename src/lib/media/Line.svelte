<!-- The line of a media page: the field that finds, and what adds something. With the menu at the left there is room for it beside the tabs, so it
     stands on their line and the page begins with its picture. Else it stands above the picture. It stays there when the page is scrolled. In full screen it goes with the tabs. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { onTabs } from "$lib/shell/line-end.svelte";
  import { strip } from "$lib/shell/strips";
  let { children }: { children: Snippet } = $props();
</script>

<div class="line stays" use:strip={".find, .btn"} use:onTabs>{@render children()}</div>

<style>
  .line { display: flex; align-items: flex-start; gap: 8px; margin: 0 0 16px; position: relative; z-index: 4; }
  .line > :global(.seek) { flex: 0 1 420px; min-width: 0; margin: 0; }
  .line :global(:is(.btn, a.btn)) { min-height: 40px; }
  @media (min-width: 721px) {
    :global(.shell.whole) .line { display: none; }
  }
  @media (min-width: 1284px) {
    :global(.shell.side:not(.whole) .stage:not(.duo)) .line { width: max-content; height: 40px; margin-top: -56px; top: 10px; }
    :global(.shell.side:not(.whole) .stage:not(.duo)) .line > :global(.seek) { flex: none; width: 236px; }
    :global(.shell.side:not(.whole) .stage:not(.duo)) .line > :global(.seek .out) { width: min(620px, 70vw); }
  }
  @media (min-width: 1404px) { :global(.shell.side:not(.whole) .stage:not(.duo)) .line > :global(.seek) { width: 340px; } }
  @media (max-width: 720px) {
    .line { flex-wrap: wrap; margin-bottom: 12px; }
    .line > :global(.seek) { flex: 1 1 200px; }
    .line :global(:is(.btn, a.btn)) { min-height: 44px; }
  }
</style>

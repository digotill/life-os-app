<!-- A large part of a page that another one stands in for, such as the wall of Watch behind the page of a title: <Behind on={!open}>…</Behind>.
     It rests as a whole page does that was left (Kept.svelte, keep.svelte.ts): out of the document, with all of its state, and nothing of it
     runs. So the way back puts it there as it was. To build the wall again took 0.2 to 0.3 seconds, in one stop. -->
<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import Inside from "./Inside.svelte";
  import { here, leaves, partOf } from "./keep.svelte";

  let { on, children }: { on: boolean; children: Snippet } = $props();
  const page = here(), part = partOf(page);
  // svelte-ignore state_referenced_locally
  part.on = on;
  let holder = $state<HTMLElement>();
  const put = (shows: boolean) => { if (shows && holder) part.show(holder); else if (!shows) part.hide(); };
  // Before a part of what comes is measured, this is out of the way, and the other way round.
  $effect.pre(() => { const now = on; untrack(() => put(now)); });
  leaves(() => { put(false); return () => put(on); }); // with its page
  $effect(() => { void page?.moved; untrack(() => part.moved++); }); // the page stands in another box that scrolls
</script>

<div bind:this={holder} onscrollcapture={(e) => part.scrolled(e.target as Element)}><Inside {part} {on} {children} /></div>

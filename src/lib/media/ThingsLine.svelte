<script lang="ts" module>
  import type { FaceState } from "$lib/people/people-logic";
  // Kept between two visits, so the line stands there at once and nothing moves.
  let last: FaceState | undefined;
</script>

<script lang="ts">
  // One line at the top of Photos: starts the search for what is in the photos, says how far it is, and goes when it is done.
  // The work is in src-tauri/src/things.
  import { invoke } from "@tauri-apps/api/core";
  import { stateSays } from "$lib/people/people-logic";

  const web = "web" in document.documentElement.dataset; // a paired phone: this runs on the laptop
  let work: FaceState | undefined = $state.raw(last);
  let problem = $state("");
  const look = async () => { const s = await invoke<FaceState | null>("things_state").catch(() => null); if (s) last = work = s; };
  const run = async (cmd: string) => { problem = ""; try { await invoke(cmd); } catch (e) { problem = String(e); } await look(); };
  if (!web) look();

  const fresh = $derived(!!work && !work.on && !work.done && !work.problem);
  const busy = $derived(!!work?.on && work.step !== "done");
  const says = $derived(problem || (work && stateSays(work, ["Getting the photo finder", "Looking at what is in your photos"])) || "");
  $effect(() => {
    if (!busy) return;
    const t = setInterval(() => { if (!document.hidden) look(); }, 3000);
    return () => clearInterval(t);
  });
</script>

{#if !web && (fresh || busy || says)}
  <div class="things" data-tell="Learns what is in your photos, on this laptop.">
    <p role="status">{fresh && !problem ? "Find photos by what is in them, like snow or pizza. They never leave this laptop. The finder is 207 MB, once." : says}</p>
    {#if busy}<button class="btn sm" onclick={() => run("things_stop")}>Pause</button>
    {:else}<button class="btn sm" class:pri={fresh} onclick={() => run("things_start")}>{fresh ? "Find things" : "Go on"}</button>{/if}
  </div>
{/if}

<style>
  .things { display: flex; align-items: center; gap: 14px; margin-bottom: 14px; }
  .things p { margin: 0; font-size: 14.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; text-wrap: pretty; }
  .things .btn { flex: none; }
</style>

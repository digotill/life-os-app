<!-- Clock: alarms and a timer. The background process rings them (src-tauri/src/clock), so they need no open window.
     /plan/clock?side=timer opens the timer, ?new a new alarm. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { fade } from "svelte/transition";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { begin, tab } from "$lib/alarms/draft.svelte";
  import List from "$lib/alarms/List.svelte";
  import { alarms } from "$lib/alarms/store.svelte";
  import { opensAt, opensOnNew } from "$lib/shell/new.svelte";
  import Timers from "$lib/alarms/Timers.svelte";

  opensAt("side", (v) => (tab.side = v === "timer" ? "timer" : "alarms"));
  opensOnNew(() => { tab.side = "alarms"; begin(); });
  onMount(() => { alarms.load(); }); // later the layout reads it again, with each focus
</script>

<header class="page-head">
  <div><h1 class="page-title rise">Clock</h1></div>
  <div class="which"><Segmented label="Alarms or timers" value={tab.side} options={[{ v: "alarms", label: "Alarms" }, { v: "timer", label: "Timers" }]} onchange={(v) => (tab.side = v)} /></div>
  <HeadArt name="empty/clock" />
</header>

{#if alarms.problem}<p class="problem" role="alert">{alarms.problem}</p>{/if}

{#if !alarms.data}<div class="card pad"><Skeleton id="clock" lines={6} /></div>
{:else if tab.side === "timer"}<div class="room" in:fade={{ duration: 160 }}><Timers /></div>
{:else}<div class="room" in:fade={{ duration: 160 }}><List /></div>{/if}

<style>
  .which { width: 260px; }
  .room { container: clock / inline-size; } /* a page in a half is as narrow as a small window */
  .problem { margin: 0 0 12px; color: var(--accent); }
  @media (max-width: 720px) { .which { width: 100%; } }
</style>

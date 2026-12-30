<!-- The quiet question when the user comes back from a service: "Watched episode 5?", one press. It asks at the first return after a few minutes,
     never over a film or a dialog, goes by itself so it covers nothing for long, and is gone after a day. Watch asks for films and
     episodes, Read for chapters. -->
<script lang="ts">
  import { fly } from "svelte/transition";
  import { undo } from "$lib/undo.svelte";
  import { after, drop, loadPlaces, yes } from "./where.svelte";
  import { isDue, pageOf, question } from "./where-logic";

  let { page }: { page: "watch" | "read" } = $props();
  const STAYS = 15_000; // then it waits for the next return
  let now = $state(Date.now()), over = $state(false);
  loadPlaces(); // how far the user is, for the whole page
  const back = () => { if (document.visibilityState === "visible") { now = Date.now(); over = false; loadPlaces(); } };
  const a = $derived(isDue(after.asked, now) && pageOf(after.asked!.kind) === page ? after.asked : undefined);
  let busy = $state(false), problem = $state("");
  const shows = $derived(!!a && !over && !undo.key);
  $effect(() => { if (!shows || busy || problem) return; const t = setTimeout(() => (over = true), STAYS); return () => clearTimeout(t); });
  async function sure() {
    if (!a || busy) return;
    busy = true; problem = "";
    try { await yes(a); } catch (e) { problem = String(e); }
    busy = false;
  }
</script>

<svelte:window onfocus={back} />
<svelte:document onvisibilitychange={back} />

{#if a && shows}
  <div class="ask float" role="group" aria-label={question(a)} in:fly={{ y: 16, duration: 240 }} out:fly={{ y: 16, duration: 150 }}>
    <span class="text">
      <strong role="status">{question(a)}</strong>
      <span class="sub" class:bad={problem}>{problem || (a.kind === "movie" ? "It goes to what you have watched." : a.title)}</span>
    </span>
    <button class="btn pri" disabled={busy} onclick={sure}>Yes</button>
    <button class="btn" onclick={drop}>Not yet</button>
  </div>
{/if}

<style>
  .ask {
    position: fixed; left: 50%; bottom: 24px; translate: -50% 0; z-index: 25;
    display: flex; align-items: center; gap: 8px; width: max-content; max-width: min(560px, calc(100vw - 32px)); padding: 9px 10px 9px 20px; border-radius: 999px;
  }
  .text { display: grid; min-width: 0; margin-right: 10px; }
  strong { font-size: 14.5px; font-weight: 650; line-height: 1.3; }
  strong, .sub { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sub { font-size: 12.5px; color: var(--ink-soft); }
  .sub.bad { color: var(--accent); white-space: normal; }
  .btn { flex: none; }
  /* Phone size: over the bar at the bottom, as the Undo bar does. */
  @media (max-width: 720px) {
    .ask { bottom: calc(max(8px, env(safe-area-inset-bottom, 0px) - 10px) + 126px); width: calc(100vw - 24px); max-width: none; padding-left: 18px; border-radius: 30px; }
    .text { flex: 1; margin-right: 2px; }
    strong { white-space: normal; }
    .btn { min-height: 44px; }
  }
</style>

<!-- The way back from full screen (whole.svelte.ts): an X that comes down from the top edge for a moment, at
     first with the word that Escape does it too, and again when the mouse goes up
     there or Tab reaches it. -->
<script lang="ts">
  import { onBack } from "$lib/ui/back";
  import { spotOf } from "./half-place";
  import { fill } from "./whole.svelte";

  const STAYS = 3200; // long enough to be read after the window has grown
  const EDGE = 8, NEAR = 84; // the mouse calls it at the edge, and keeps it as long as it is about there
  let shows = $state(false), first = $state(true), timer: ReturnType<typeof setTimeout>;
  let x: HTMLButtonElement;
  const later = (ms: number) => { clearTimeout(timer); timer = setTimeout(() => (shows = false), ms); };
  $effect(() => {
    const start = setTimeout(() => { shows = true; later(STAYS); }, 200);
    return () => { clearTimeout(start); clearTimeout(timer); };
  });
  function move(e: PointerEvent) {
    const { x: at, y } = spotOf(e);
    if (y <= EDGE) { if (!shows) first = false; shows = true; clearTimeout(timer); timer = 0 as never; }
    else if (shows && !timer && (y > NEAR || Math.abs(at - document.documentElement.clientWidth / 2) > 420)) later(300);
  }

  // The one Escape closes what was opened last, so a photo or a menu goes first (ui/back.ts). A field with words in it is left first.
  let typed = false;
  const field = "input, textarea, select, [contenteditable='true']";
  function keys(e: KeyboardEvent) { if (e.key === "Escape") { const at = document.activeElement as HTMLInputElement | null; typed = !!at?.matches(field) && !!(at.value || at.textContent); } }
  $effect(() => onBack(() => { if (typed) { typed = false; (document.activeElement as HTMLElement | null)?.blur(); return false; } fill(false); }));
</script>

<svelte:window onpointermovecapture={move} onkeydowncapture={keys} />

<button class="back float" class:shows class:first bind:this={x} aria-label="Leave full screen" onclick={() => fill(false)} onfocus={() => { if (x.matches(":focus-visible")) shows = true; }} onblur={() => later(0)}>
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg>
  {#if first}<span>Esc brings the menu back</span>{/if}
</button>

<style>
  /* Under what covers the window, such as an open photo: that has an X of its own. */
  .back { position: absolute; z-index: 30; top: 14px; left: 50%; translate: -50%; min-width: 48px; height: 48px; display: flex; align-items: center; justify-content: center; gap: 8px; white-space: nowrap; font-weight: 600; border-radius: 999px; color: var(--ink); visibility: hidden; opacity: 0; transform: translateY(-72px); transition: transform 240ms var(--ease-out), opacity 160ms var(--ease-out), visibility 0s 240ms; }
  .back.shows { visibility: visible; opacity: 1; transform: none; transition-delay: 0s; }
  .back.first { padding: 0 20px 0 14px; }
  .back svg { width: 22px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; }
  .back:active { transform: scale(0.94); }
  @media (hover: hover) and (pointer: fine) { .back:hover { color: var(--accent); } }
</style>

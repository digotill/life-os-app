<!-- A page of Settings that fills the window: its name, then nothing over the picture behind it, what there is to pick along the bottom
     (`.gal`) and the choices at the right (`.ed`). Wallpapers and Screensaver stand on it. -->
<script lang="ts">
  import type { Snippet } from "svelte";

  let { name, away = false, said, children }: { name: string; /** seven slow scenes to pick from, and the one that is tried in a card over them */ away?: boolean; said: string; children: Snippet } = $props();
</script>

<div class="wp" class:away>
  <header><h1 class="serif-i">{name}</h1></header>
  {@render children()}
  <p class="say float" class:on={said} role="status">{said}</p>
</div>

<style>
  /* It fills the window: the name on the line of the tabs, nothing over the picture itself, what there is to pick under it, and the choices beside it. */
  .wp { position: absolute; inset: var(--top) 12px 12px 24px; display: grid; grid: 48px minmax(0, 1fr) auto / minmax(0, 1fr) 372px; gap: 12px; }
  :global(.side .main:not(.duo *)) .wp { top: 6px; }
  header { display: flex; align-items: center; gap: 18px; padding-left: 8px; justify-self: start; }
  h1 { margin: 0; font-size: 42px; line-height: 1; font-weight: 400; font-size-adjust: none; color: var(--accent); white-space: nowrap; }
  .wp :global(.gal) { grid-area: 3 / 1; display: grid; grid-template-columns: repeat(8, minmax(0, 1fr)); gap: 10px; align-items: start; max-height: 240px; overflow-y: auto; padding: 14px; }
  .away :global(.gal) { grid-template-columns: repeat(7, minmax(0, 1fr)); }
  .wp :global(.ed) { grid-column: 2; grid-row: 2 / 4; align-self: end; max-height: 100%; overflow-y: auto; padding: 18px 20px; }
  .wp :global(.ed [role=radio]) { padding-inline: 2px; } /* five in one row: "Never" was cut */
  .wp :global(.ed > h2) { margin: 22px 0 8px; font-size: 17px; font-weight: 700; }
  .wp :global(.ed > h2:first-child) { margin-top: 0; }
  .wp :global(.ed .foot) { margin-top: 16px; }
  .wp :global(.gal .tile) { min-width: 0; padding: 0; text-align: left; font-size: 14px; color: var(--ink-soft); }
  .wp :global(.gal .tile > i) { display: grid; place-items: center; aspect-ratio: 16 / 9; overflow: hidden; border-radius: 12px; border: 1px solid var(--card-line); background: var(--bg) center / cover; }
  .wp :global(.gal .tile > span) { display: block; overflow-wrap: anywhere; padding: 6px 2px 0; line-height: 1.15; letter-spacing: -0.035em; }
  .wp :global(.gal .tile svg) { width: 22px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .wp :global(.gal .tile[aria-pressed="true"]) { color: var(--ink); font-weight: 700; }
  .wp :global(.gal .tile[aria-pressed="true"] > i) { outline: 3px solid var(--accent); outline-offset: 1px; }
  @media (max-width: 1500px) { h1 { font-size: 36px; } .wp :global(.gal) { column-gap: 5px; } .wp :global(.gal .tile) { font-size: 12px; } .wp :global(.gal .tile > span) { padding-inline: 1px 0; letter-spacing: -0.06em; font-weight: 500; } } /* no bold name: it would break in its middle */
  /* The tabs of the app stand on the same line. In a small window the name goes: the one that is chosen says it in the pictures too. */
  @media (max-width: 1290px) and (min-width: 721px) { :global(.side .main:not(.duo *)) h1 { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); } }
  @media (max-width: 1290px) and (min-width: 721px) { .wp { grid-template-columns: minmax(0, 1fr) 310px; } .wp :global(.ed) { padding-inline: 14px; } .wp :global(.gal) { gap: 10px 3px; padding: 12px 10px; } .wp :global(.gal .tile) { font-size: 11px; } }
  .wp :global(.gal .tile[data-wall] > span) { overflow-wrap: normal; } /* "Scratched" stays one word in a small window */
  @media (hover: hover) and (pointer: fine) { .wp :global(.gal .tile:not(:disabled):hover) { color: var(--ink); } }
  .say { position: fixed; z-index: 30; left: 50%; bottom: 24px; translate: -50%; margin: 0; padding: 10px 20px; border-radius: 999px; opacity: 0; pointer-events: none; transition: opacity 180ms var(--ease-out); }
  .say.on { opacity: 1; }
  @media (max-width: 720px) {
    .wp { position: static; display: grid; grid: none; gap: 12px; }
    header { padding: 0; }
    .wp :global(.gal), .wp :global(.ed) { grid-area: auto; max-height: none; }
    .wp :global(.gal), .away :global(.gal) { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  }
  /* In a half the wallpaper stands around the page anyway, so the pictures get that room. */
  @container half (max-width: 1000px) {
    .wp { grid-template-columns: minmax(0, 1fr) 320px; }
    .wp:not(.away) :global(.gal) { grid-area: 2 / 1 / 4; align-content: start; grid-template-columns: repeat(3, minmax(0, 1fr)); max-height: none; }
    .away :global(.gal) { grid-template-columns: repeat(4, minmax(0, 1fr)); }
  }
</style>

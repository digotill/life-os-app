<!-- One title on a shelf: the cover is the button. Its actions lie on the cover while the mouse is over it or it has the focus. -->
<script module lang="ts">
  const menu = $state({ at: "" }); // the one tile that shows its buttons on a touch screen
</script>

<script lang="ts">
  import type { Snippet } from "svelte";
  import { onBack } from "$lib/ui/back";
  import Cover from "./Cover.svelte";

  let { title, note = "", kind = "", label = title, progress = -1, done = "", art = "", steam = "", icon = "", bad = false, still = false, soon = false, onopen, onmenu, pic, acts, grow, tall = false, square = false, foot }: {
    title: string; note?: string; kind?: string; /** what the button says to a screen reader */ label?: string;
    progress?: number; /** the word on the corner of a finished title */ done?: string; art?: string; steam?: string; /** see Cover */ icon?: string; /** it will not play: the note is a warning */ bad?: boolean; /** a click does not play it */ still?: boolean; /** see Cover */ soon?: boolean;
    onopen: () => void; /** right-click, for a tile with a picture of its own: a Cover does this itself */ onmenu?: () => void; pic?: Snippet; acts?: Snippet; /** see Cover */ grow?: string; /** a picture of its own as tall as a cover */ tall?: boolean; /** or a square one */ square?: boolean; /** in place of the note */ foot?: Snippet;
  } = $props();

  // A finger cannot hover: a small button on the cover brings the actions, and a tap anywhere else or Back puts them away.
  const me = $props.id();
  const out = $derived(menu.at === me);
  let face = $state<HTMLElement>();
  $effect(() => {
    if (!out) return;
    const shut = () => (menu.at = ""), off = (e: Event) => { if (!face?.contains(e.target as Node)) shut(); };
    addEventListener("pointerdown", off, true);
    const free = onBack(shut);
    return () => { removeEventListener("pointerdown", off, true); free(); };
  });
</script>

<div class="tile">
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="face" bind:this={face} oncontextmenu={onmenu && ((e) => { e.preventDefault(); onmenu(); })}>
    <button class="open" aria-label={label} onclick={onopen}>
      {#if pic}<span class="pic" class:tall class:square>{@render pic()}</span>{:else}<Cover {title} {kind} {progress} {art} {steam} {icon} {soon} {grow} fill />{/if}
      {#if !still}<span class="go" aria-hidden="true"><svg viewBox="0 0 16 16"><path d="M5.5 3.6v8.8L12.4 8z" /></svg></span>{/if}
    </button>
    {#if done}<span class="done"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg>{done}</span>{/if}
    {#if acts}
      <span class="shade" class:out aria-hidden="true"></span><span class="acts" class:stay={bad} class:out>{@render acts()}</span>
      {#if !bad}<button class="dots" aria-label="{out ? "Hide" : "Show"} choices for {title}" aria-expanded={out} onclick={() => (menu.at = out ? "" : me)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={out ? "M4.5 4.5l7 7M11.5 4.5l-7 7" : "M3.5 8h.01M8 8h.01M12.5 8h.01"} /></svg></button>{/if}
    {/if}
  </div>
  <span class="cap">
    <span class="name">{title}</span>
    {#if foot}{@render foot()}{:else}<span class="note" class:bad>{note}</span>{/if}
  </span>
</div>

<style>
  .tile { min-width: 0; display: grid; grid-template-columns: minmax(0, 1fr); scroll-snap-align: start; }
  .face { position: relative; border-radius: 12px; transition: transform 200ms var(--ease-out); }
  .open { display: block; width: 100%; padding: 0; border-radius: 12px; }
  .open:focus-visible { outline-offset: 3px; }
  .pic { display: block; aspect-ratio: 16 / 9; border-radius: 12px; overflow: hidden; background: var(--hover); box-shadow: var(--shadow); }
  .pic.tall { aspect-ratio: 2 / 3; }
  .pic.square { aspect-ratio: 1; }
  .pic :global(img), .pic :global(video) { display: block; width: 100%; height: 100%; object-fit: cover; pointer-events: none; }
  .go { position: absolute; left: 50%; top: 50%; width: 46px; height: 46px; margin: -23px 0 0 -23px; display: grid; place-items: center; border-radius: 50%; background: var(--accent); color: var(--accent-ink); opacity: 0; transform: scale(0.86); transition: opacity 160ms var(--ease-out), transform 200ms var(--ease-out); pointer-events: none; }
  .go svg { width: 20px; fill: currentColor; }
  .shade { position: absolute; inset: 45% 0 0; border-radius: 0 0 12px 12px; background: linear-gradient(transparent, color-mix(in srgb, var(--ink) 62%, transparent)); opacity: 0; transition: opacity 160ms var(--ease-out); pointer-events: none; }
  :global([data-scheme="dark"]) .shade { background: linear-gradient(transparent, color-mix(in srgb, var(--bg) 80%, transparent)); }
  .acts { position: absolute; inset: auto 0 0; display: flex; flex-wrap: wrap; justify-content: center; gap: 6px; padding: 8px; opacity: 0; transform: translateY(4px); transition: opacity 160ms var(--ease-out), transform 200ms var(--ease-out); pointer-events: none; }
  .acts > :global(*) { pointer-events: auto; }
  .face:has(:focus-visible) .acts, .face:has(:focus-visible) .shade, .acts.stay { opacity: 1; transform: none; }
  @media (hover: hover) and (pointer: fine) {
    .face:hover { transform: translateY(-4px); }
    .face:hover .go, .face:hover .acts, .face:hover .shade { opacity: 1; transform: none; }
  }
  .face:has(.open:active) { transform: scale(0.98); }
  .dots { display: none; }
  @media (hover: none) {
    .acts:not(.stay, .out) { visibility: hidden; }
    .acts.out, .shade.out { opacity: 1; transform: none; }
    .shade.out { inset: 0; border-radius: 12px; background: color-mix(in srgb, var(--ink) 55%, transparent); }
    :global([data-scheme="dark"]) .shade.out { background: color-mix(in srgb, var(--bg) 70%, transparent); }
    .dots { position: absolute; top: 0; right: 0; display: grid; place-items: center; width: 44px; height: 44px; padding: 0; }
    .dots svg { width: 30px; height: 30px; padding: 7px; border-radius: 50%; background: color-mix(in srgb, var(--card) 88%, transparent); fill: none; stroke: var(--ink); stroke-width: 2; stroke-linecap: round; }
    .done { right: auto; left: 8px; }
  }
  .done { position: absolute; top: 8px; right: 8px; display: flex; align-items: center; gap: 4px; padding: 2px 9px 2px 7px; border-radius: 999px; font-size: 12px; font-weight: 600; background: var(--card); color: var(--ink); pointer-events: none; }
  .done svg { width: 11px; fill: none; stroke: var(--good); stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  .acts :global(.btn) { --glass: var(--glass-solid); } /* over a cover, see-through words are hard to read */
  /* Room for a two line name whether it needs it or not, so nothing moves when the titles arrive (.hold in Shelf.svelte is as tall). */
  .cap { display: block; margin-top: 8px; min-height: calc(2 * 15px * 1.4 + 13px * 1.35); }
  .name { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; font-size: 15px; font-weight: 600; line-height: 1.4; margin-top: -2px; padding-top: 2px; overflow: hidden; overflow-wrap: anywhere; } /* Japanese letters stand taller than the line: room for the first */
  .note { display: block; min-height: 1lh; font-size: 13px; line-height: 1.35; color: var(--ink-soft); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-variant-numeric: tabular-nums; }
  /* Two covers across leave no room for "Stopped at 1:25:00" on one line. The place for it is there: most names take one line of their two. */
  @media (max-width: 720px) { .note { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; white-space: normal; } }
  .note.bad { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; white-space: normal; color: var(--accent); }
</style>

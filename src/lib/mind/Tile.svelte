<!-- The frame of one card on the wall of Notes and Lists: its pin, and an arrow that opens it to its whole height, or shuts it again.
     A press anywhere else opens the note or the list itself. A card with nothing more to show has no arrow. -->
<script module lang="ts">
  // One ear for all cards: a scroll brings many near the view in one frame. Each is read before one of them draws its arrow; with an
  // ear of its own each card had the wall laid out again for its read alone.
  const asks = new WeakMap<Element, () => () => void>();
  const ears = typeof ResizeObserver === "undefined" ? undefined : new ResizeObserver((all) => { for (const say of all.filter((e) => e.target.isConnected).map((e) => asks.get(e.target)?.())) say?.(); });
</script>
<script lang="ts">
  import { flushSync, untrack, type Snippet } from "svelte";
  import { edge, go, height, seen } from "./move";

  let { file, title, pinned, tall, open, more = false, text, rise, delay, onopen, onpin, onturn, children }: {
    file: string; title: string; pinned: boolean; /** about how high it is, for as long as it was never on screen */ tall: number; /** it stands at its whole height */ open: boolean; /** something is left out, whatever fits */ more?: boolean; /** changes with the words on it */ text: unknown;
    rise: boolean; delay: number; onopen: () => void; /** without it the card has no pin */ onpin?: () => void; onturn: () => void; children: Snippet<[full: boolean]>;
  } = $props();
  const first = untrack(() => rise); // it comes in once, with the page, and not again in its new place
  let card = $state<HTMLElement>()!;
  let full = $state(untrack(() => open)); // the whole text is laid out: also while the card shuts

  // ---- Is there more to show? Each part that is cut says after how many lines, in `data-cut`. ----
  let cut = $state(false);
  function look(box: HTMLElement) {
    const is = [...box.querySelectorAll<HTMLElement>("[data-cut]")].some((e) => (full ? e.clientHeight > parseFloat(getComputedStyle(e).lineHeight) * (+e.dataset.cut! + 0.5) : e.scrollHeight > e.clientHeight + 1));
    return () => { cut = is; };
  }
  function fits(box: HTMLElement, _: unknown) {
    asks.set(box, () => look(box));
    ears?.observe(box); // it tells nothing before the card is near the view
    return { update: () => look(box)(), destroy: () => { ears?.unobserve(box); asks.delete(box); } };
  }

  /** The page takes its new layout at once. The card shows as much of itself as before, and its lower edge runs to the new place. */
  function turn() {
    const wall = card.closest<HTMLElement>("[data-wall]") ?? undefined, was = seen(wall), from = height(card), to = !open;
    onturn();
    card.style.marginBottom = "";
    full = true; flushSync();
    const tall = card.offsetHeight;
    let end = tall;
    if (!to) {
      full = false; flushSync();
      end = card.offsetHeight;
      full = true; flushSync();
      card.style.marginBottom = `${end - tall}px`; // what stands under it is in its place already
    }
    go(wall, was);
    edge(card, tall, from, end, () => { if (!to) { full = false; flushSync(); card.style.marginBottom = ""; } });
  }
</script>

<article class="card tile selfglass" class:rise={first} class:full data-file={file} data-moves={file} style:--d="{delay}ms" style:--tall="{tall}px" bind:this={card}>
  <button class="open" aria-haspopup="dialog" aria-label="Open {title}" onclick={onopen}></button>
  <div class="in" use:fits={text}>{@render children(full)}</div>
  <div class="tools">
    {#if more || cut}<button class="tool arrow" data-stays aria-expanded={open} aria-label={open ? `Show less of ${title}` : `Show all of ${title}`} onclick={turn}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6.2l4 4l4-4" /></svg>
    </button>{/if}
    {#if onpin}<button class="tool pin" class:on={pinned} role="switch" aria-checked={pinned} aria-label={pinned ? `Unpin ${title}` : `Pin ${title}`} onclick={onpin}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 2.5h4l-.6 4 2.1 2.2H4.5l2.1-2.2zM8 8.7V13.5" /></svg>
    </button>{/if}
  </div>
</article>

<style>
  .tile { position: relative; content-visibility: auto; contain-intrinsic-height: auto var(--tall); transition: background-color 150ms var(--ease-out), scale 160ms var(--ease-out); } /* out of sight a card is not styled or laid out */
  .tile:has(.open:active) { scale: 0.98; }
  .tile::before { content: ""; position: absolute; inset: 0; border-radius: inherit; border-bottom: 1px solid var(--glass-edge); opacity: 0; pointer-events: none; } /* its lower edge on the way (move.ts) */
  .open { position: absolute; inset: 0; border-radius: inherit; }
  .in { padding: 17px 20px 18px; }
  .in, .in :global(*) { pointer-events: none; }
  .in :global(button) { pointer-events: auto; }
  .in :global(h2) { margin: 0 62px 0 0; font-size: 17px; font-weight: 700; line-height: 1.3; overflow-wrap: anywhere; }
  .tile:not(.full) .in :global([data-cut]) { display: -webkit-box; -webkit-box-orient: vertical; overflow: hidden; }
  .tile:not(.full) .in :global([data-cut="2"]) { -webkit-line-clamp: 2; line-clamp: 2; }
  .tile:not(.full) .in :global([data-cut="5"]) { -webkit-line-clamp: 5; line-clamp: 5; }
  .tools { position: absolute; top: 9px; right: 9px; display: flex; }
  .tool { width: 36px; height: 36px; border-radius: 50%; display: grid; place-items: center; color: var(--ink-faint); transition: background-color 120ms var(--ease-out), color 120ms var(--ease-out); }
  .tool svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .arrow { margin-right: -6px; }
  .arrow svg { width: 18px; stroke-width: 1.7; transition: transform 220ms var(--ease-out); }
  .arrow[aria-expanded="true"] svg { transform: rotate(180deg); }
  .pin.on { color: var(--accent); }
  .pin.on svg { fill: currentColor; }
  @media (hover: hover) and (pointer: fine) { .tile:hover { background: color-mix(in oklab, var(--glass) 92%, var(--accent)); } .tool:hover { background: var(--hover); } }
  @media (max-width: 720px) {
    .in { padding: 14px 16px 15px; }
    .in :global(h2) { margin-right: 76px; }
    .tools { top: 3px; right: 3px; }
    .tool { width: 44px; height: 44px; }
    .arrow { margin-right: -4px; }
  }
</style>

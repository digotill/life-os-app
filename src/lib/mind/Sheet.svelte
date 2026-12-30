<!-- One note or one list, open over its page. `onclose` gives false when something is not saved: then it stays open. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { fade } from "svelte/transition";
  import { dialog } from "$lib/media/dialog";
  import { portal } from "$lib/media/portal";
  import { phone } from "$lib/phone";
  import { grows } from "$lib/shell/plate";
  import { onBack } from "$lib/ui/back";
  import { sheet } from "$lib/ui/pop";

  let { label, card, wide = false, onclose, head, foot, children }: { label: string; /** the `data-file` of the card it opens out of */ card?: string; /** for columns side by side */ wide?: boolean; onclose: () => unknown; head: Snippet; foot: Snippet; children: Snippet } = $props();

  $effect(() => (phone.current ? onBack(() => onclose()) : undefined));
  function keys(e: KeyboardEvent) {
    if (e.key === "Escape" && !e.defaultPrevented) { e.preventDefault(); onclose(); }
    else if ((e.ctrlKey || e.metaKey) && /^[fk]$/i.test(e.key)) onclose(); // the search of the app opens, and it is under this
  }
  /** The field with `data-first` has the cursor at once. After `portal`: a node that is moved loses the focus. After `dialog`: it notes what had the focus before. */
  const first = (node: HTMLElement) => node.querySelector<HTMLElement>("[data-first]")?.focus({ preventScroll: true }); // a found line further down keeps its place
</script>

<svelte:window onkeydown={keys} />

<div class="layer scrim clear" data-enters use:portal use:dialog use:first role="dialog" aria-modal="true" aria-label={label}>
  <button class="shut scrim" aria-label="Close" tabindex="-1" onclick={() => onclose()} transition:fade={{ duration: 150 }}></button>
  <div class="sheet float" class:wide transition:sheet>
    <header>
      {@render head()}
      <button class="round" aria-label="Close" onclick={() => onclose()}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
    </header>
    <div class="body scrolls">{@render children()}</div>
    <footer use:grows={card}>{@render foot()}</footer>
  </div>
</div>

<style>
  .layer { position: fixed; inset: 0; z-index: 50; display: grid; grid-template-columns: minmax(0, 1fr); place-items: center; padding: 24px; }
  .shut { position: absolute; inset: 0; cursor: default; }
  .layer.clear { pointer-events: none; } /* so a press on the page works again as soon as it closes */
  .layer.clear > * { pointer-events: auto; }
  .sheet { position: relative; display: flex; flex-direction: column; width: min(680px, 100%); max-height: 100%; min-height: 0; padding: 20px 26px 18px; --edge: 26px; border-radius: 24px; }
  .sheet.wide { width: min(1040px, 100%); }
  header { flex: none; display: flex; align-items: flex-start; gap: 4px; margin-right: -10px; }
  .body { flex: 0 1 auto; min-height: 0; display: flex; flex-direction: column; overflow: hidden auto; overscroll-behavior: contain; margin: -4px 0 0 -26px; padding: 4px 0 0 26px; } /* 4px: the ring of a field on top is whole */
  footer { flex: none; display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 8px; margin-top: 14px; }
  .sheet :global(.round) { flex: none; display: grid; place-items: center; width: 40px; height: 40px; border-radius: 50%; color: var(--ink-soft); transition: background-color 120ms var(--ease-out), color 120ms var(--ease-out); }
  .sheet :global(.round svg) { width: 17px; height: 17px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; stroke-linejoin: round; }
  .sheet :global(.round.on) { color: var(--accent); }
  .sheet :global(.round.on svg) { fill: currentColor; }
  .sheet :global(input.name) { flex: 1; min-width: 0; min-height: 40px; padding: 0; border: 0; background: none; font-size: 26px; font-weight: 700; }
  .sheet :global(input.name:focus-visible) { outline: none; } /* the caret says where you are */
  footer :global(.left) { flex: 1 1 auto; font-size: 13px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  footer :global(.btn svg) { margin-left: -2px; }
  @media (hover: hover) and (pointer: fine) { .sheet :global(.round:hover) { background: var(--hover); } }
  @media (max-width: 720px) {
    .layer { place-items: end stretch; padding: max(10px, env(safe-area-inset-top, 0px)) 0 0; }
    .sheet, .sheet.wide { width: 100%; --edge: 16px; padding: 12px 16px calc(14px + env(safe-area-inset-bottom, 0px)); border-radius: 26px 26px 0 0; border-bottom: 0; }
    .body { margin-left: -16px; padding-left: 16px; }
    .sheet :global(.round) { width: 44px; height: 44px; }
    .sheet :global(input.name) { font-size: 22px; min-height: 44px; }
    footer { gap: 6px; }
    footer :global(.btn) { flex: 1 1 auto; padding-inline: 8px; font-size: 14px; }
    footer :global(.btn svg) { display: none; } /* so all of them fit one row */
  }
</style>

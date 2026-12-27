<!-- A small pop-up at a thing on the page, or at the mouse: the question before an app is forced to close, and what a file can do.
     It lives on <body>, so the page's scroller does not cut it. A press outside, Escape or a scroll shuts it, and the focus goes back. -->
<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import { portal } from "$lib/media/portal";
  import { onBack } from "$lib/ui/back";
  import { pop } from "$lib/ui/pop";

  let { at, point, label, question = false, onclose, children }: {
    at: HTMLElement; /** where the mouse was */ point?: { x: number; y: number }; label: string; /** it asks for a yes: a screen reader reads it all */ question?: boolean;
    onclose: () => void; children: Snippet;
  } = $props();
  const home = untrack(() => at), from = untrack(() => point); // the page forgets them as soon as it closes
  let box = $state<HTMLElement>();
  const id = $props.id();

  let stood = 0;
  /** Under the thing or the mouse, or over it when there is more room, and never out of the window. */
  function place(node: HTMLElement) {
    const go = () => {
      const t = home.getBoundingClientRect(), r = from ? new DOMRect(from.x, from.y) : t, w = node.offsetWidth, h = node.offsetHeight, up = r.bottom + h + 14 > innerHeight && r.top > innerHeight - r.bottom;
      const x = Math.max(8, Math.min(from ? r.left : r.right - w, innerWidth - w - 8)), y = Math.max(8, Math.min(up ? r.top - h - 6 : r.bottom + 6, innerHeight - h - 8));
      stood = t.top;
      node.style.translate = `${Math.round(x)}px ${Math.round(y)}px`;
      node.style.transformOrigin = `${r.left + r.width / 2 - x}px ${up ? "100%" : "0"}`;
    };
    go();
    const ro = new ResizeObserver(go);
    ro.observe(node);
    return { destroy: () => ro.disconnect() };
  }
  const shut = (back: boolean) => { onclose(); if (back) home.focus({ preventScroll: true }); };
  $effect(() => onBack(() => shut(true)));
  $effect(() => { question; (box?.querySelector<HTMLElement>("[data-first]") ?? box)?.focus({ preventScroll: true }); });
  function key(e: KeyboardEvent) {
    if (e.key === "Escape") { e.stopPropagation(); shut(true); return; }
    const step = { ArrowDown: 1, ArrowUp: -1, ArrowRight: 1, ArrowLeft: -1 }[e.key], all = [...(box?.querySelectorAll<HTMLElement>("button:not(:disabled), a") ?? [])];
    if (!step || !all.length) return;
    e.preventDefault(); e.stopPropagation();
    all[(all.indexOf(document.activeElement as HTMLElement) + step + all.length) % all.length].focus();
  }
  const outside = (e: PointerEvent) => { const t = e.target as Node; if (!box?.contains(t) && !home.contains(t)) shut(false); };
</script>

<svelte:window onpointerdown={outside} onresize={() => shut(false)} onscrollcapture={() => { if (Math.abs(home.getBoundingClientRect().top - stood) > 60) shut(false); }} />

<div class="menu float" role={question ? "alertdialog" : "dialog"} aria-label={label} aria-describedby={question ? id : undefined} tabindex="-1" bind:this={box} use:portal use:place transition:pop onkeydown={key}
  onfocusout={(e) => { const to = e.relatedTarget as Node | null; if (to && !box?.contains(to) && to !== home) shut(false); }}>
  <div {id}>{@render children()}</div>
</div>

<style>
  .menu { position: fixed; top: 0; left: 0; z-index: 90; width: min(340px, calc(100vw - 16px)); padding: 8px; border-radius: 20px; outline: none; }
  .menu :global(p) { margin: 0; padding: 8px 12px 12px; font-size: 14.5px; line-height: 1.45; color: var(--ink-soft); overflow-wrap: anywhere; }
  .menu :global(p b) { color: var(--ink); }
  .menu :global(.two) { display: flex; flex-wrap: wrap; gap: 8px; padding: 0 8px 8px; }
  .menu :global(.two .btn) { flex: 1; }
  .menu :global(.li) { display: flex; align-items: center; width: 100%; min-height: 40px; padding: 6px 12px; border-radius: 12px; text-align: left; text-decoration: none; font-size: 14.5px; font-weight: 600; color: var(--ink); }
  .menu :global(.li:focus-visible) { outline-offset: -2px; }
  @media (hover: hover) and (pointer: fine) { .menu :global(.li:hover) { background: var(--hover); } }
  @media (max-width: 720px) { .menu :global(.li), .menu :global(.btn) { min-height: 44px; } }
</style>

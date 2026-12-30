<!-- What opens over Updates: a story, the weather or the topics. `pic`: a picture on top, from edge to edge. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { fade } from "svelte/transition";
  import { dialog } from "$lib/media/dialog";
  import { portal } from "$lib/media/portal";
  import { phone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { sheet } from "$lib/ui/pop";

  let { label, pic, foot, at = "", onclose, onstep, children }: { label: string; pic?: Snippet; /** stays in sight under what scrolls */ foot?: Snippet; /** another one begins at its top */ at?: string; onclose: () => void; /** the arrow keys: 1 or -1 */ onstep?: (by: number) => void; children: Snippet } = $props();
  let body = $state<HTMLElement>();
  $effect(() => { void at; body?.scrollTo(0, 0); });
  $effect(() => (phone.current ? onBack(onclose) : undefined));
  function keys(e: KeyboardEvent) {
    if (e.defaultPrevented) return;
    const by = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (e.key === "Escape") { e.preventDefault(); onclose(); }
    else if ((e.ctrlKey || e.metaKey) && /^[fk]$/i.test(e.key)) onclose(); // the search of the app opens, and it is under this
    else if (by && onstep && !e.altKey && !e.ctrlKey && !e.metaKey) { e.preventDefault(); onstep(by); }
  }
</script>

<svelte:window onkeydown={keys} />

<div class="layer scrim clear" data-enters use:portal use:dialog role="dialog" aria-modal="true" aria-label={label}>
  <button class="shut scrim" aria-label="Close" tabindex="-1" onclick={onclose} transition:fade={{ duration: 150 }}></button>
  <div class="sheet float" class:has={pic} transition:sheet>
    <button class="round" class:onpic={pic} aria-label="Close" onclick={onclose}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
    {#if pic}<div class="pic">{@render pic()}</div>{/if} <!-- it stands above what scrolls, so the room for the bar never cuts it -->
    <div class="body scrolls" bind:this={body}>
      <div class="in">{@render children()}</div>
    </div>
    {#if foot}<footer>{@render foot()}</footer>{/if}
  </div>
</div>

<style>
  .layer { position: fixed; inset: 0; z-index: 50; display: grid; grid-template-columns: minmax(0, 1fr); place-items: center; padding: 24px; pointer-events: none; }
  .layer > * { pointer-events: auto; }
  .shut { position: absolute; inset: 0; cursor: default; }
  .sheet { position: relative; display: flex; flex-direction: column; width: min(860px, 100%); max-height: 100%; min-height: 0; border-radius: 26px; overflow: hidden; }
  .body { min-height: 0; overflow: hidden auto; overscroll-behavior: contain; }
  .in { padding: 26px 34px 28px; }
  .pic { flex: none; height: min(400px, 36vh); }
  footer { flex: none; display: flex; flex-wrap: wrap; gap: 10px; padding: 14px 34px 22px; }
  .sheet:has(footer) .in { padding-bottom: 8px; }
  .round { position: absolute; z-index: 2; top: 16px; right: 16px; display: grid; place-items: center; width: 44px; height: 44px; border-radius: 50%; color: var(--ink); transition: background-color 120ms var(--ease-out); }
  .round svg { width: 17px; height: 17px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .in :global(h2) { margin: 0 44px 16px 0; font-family: var(--serif); font-size-adjust: none; font-weight: 400; font-size: 42px; line-height: 1.08; letter-spacing: -0.01em; text-wrap: balance; overflow-wrap: anywhere; }
  @media (hover: hover) and (pointer: fine) { .round:not(.onpic):hover { background: var(--hover); } }
  @media (max-width: 720px) {
    .layer { place-items: end stretch; padding: max(10px, env(safe-area-inset-top, 0px)) 0 0; }
    .sheet { border-radius: 26px 26px 0 0; border-bottom: 0; }
    .in { padding: 18px 16px calc(16px + env(safe-area-inset-bottom, 0px)); }
    .pic { height: 190px; }
    footer { gap: 8px; padding: 10px 16px calc(14px + env(safe-area-inset-bottom, 0px)); }
    .round { top: 10px; right: 10px; }
    .in :global(h2) { font-size: 29px; margin-bottom: 12px; }
  }
</style>

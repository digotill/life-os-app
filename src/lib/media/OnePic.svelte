<!-- One picture of a page, large: it opens out of its own place there and goes back into it (fly.ts). `href` leads to where it lives. -->
<script lang="ts">
  import { onBack } from "$lib/ui/back";
  import BigPic from "./BigPic.svelte";
  import IconBar from "./IconBar.svelte";
  import { dialog, stands } from "./dialog";
  import { fly, home } from "./fly";
  import { portal } from "./portal";
  import { swipeView } from "./swipeview";

  let { src, pic, name, href, where, onclose }: { src: string; /** the picture on the page */ pic: () => HTMLImageElement | undefined; name: string; href: string; /** the words on the way there */ where: string; onclose: () => void } = $props();
  // svelte-ignore state_referenced_locally
  const own = pic(); // it is loaded there already, so its size is known
  function close() { home(pic()); onclose(); }
  $effect(() => onBack(close));
  function key(e: KeyboardEvent) { if (e.defaultPrevented || e.key !== "Escape") return; e.preventDefault(); close(); }
</script>

<svelte:window onkeydown={key} />

<div class="view" use:portal use:stands use:dialog use:swipeView={{ key: src, can: () => false, go: () => {}, close, zoom: true, flies: true }} use:fly={{ key: src, tile: pic, close }} role="dialog" aria-modal="true" aria-label={name} data-scheme="dark">
  <button class="shut" aria-label="Close" tabindex="-1" onclick={close}></button>
  <div class="frame" data-swipe><BigPic {src} small={src} ratio={own?.naturalWidth ? own.naturalWidth / own.naturalHeight : 0} wide={own?.naturalWidth} alt={name} /></div>
  <div class="cap"><span class="ttl">{name}</span><a class="btn" {href} onclick={onclose}>{where}</a><IconBar tools={[{ icon: "close", name: "Close", run: close }]} /></div>
</div>

<style>
  /* As a big photo on the Photos page. */
  .view { position: fixed; inset: 0; z-index: 50; display: grid; place-items: center; padding: 64px 84px 24px; color: var(--ink); background: rgb(12 6 8 / 0.94); }
  .shut { position: absolute; inset: 0; cursor: default; }
  .frame { position: relative; z-index: 1; display: grid; max-width: 100%; max-height: 100%; min-height: 0; border-radius: 14px; --bp-w: calc(100vw - 168px); --bp-h: calc(100vh - 88px); }
  .cap { position: absolute; z-index: 2; top: 12px; left: 16px; right: 16px; display: flex; align-items: center; gap: 12px; font-size: 14px; }
  .ttl { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  @media (max-width: 720px) {
    .view { padding: 0; background: rgb(12 6 8); }
    .frame { border-radius: 0; --bp-w: 100vw; --bp-h: calc(100dvh - 170px); }
    .cap { top: calc(10px + env(safe-area-inset-top)); left: 12px; right: 12px; }
    .cap .btn { min-height: 44px; }
  }
</style>

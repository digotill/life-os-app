<!-- The photo of a thing. The bytes come from Rust as a data URL (the CSP allows no file URLs), fetched when it scrolls into view. -->
<script module lang="ts">
  // The photos seen last, so a second visit shows them at once. In memory only, about 60 MB at most.
  const seen = new Map<string, string>();
  let size = 0;
  function keep(file: string, url: string) {
    seen.set(file, url);
    size += url.length;
    for (const [f, u] of seen) { if (size <= 60e6 || f === file) break; seen.delete(f); size -= u.length; }
  }
</script>

<script lang="ts">
  import { shoppingPhotoUrl } from "./shopping";

  let { file, alt, onlost }: { file: string; alt: string; onlost: () => void } = $props();
  // svelte-ignore state_referenced_locally
  let src = $state(seen.get(file) ?? "");
  // svelte-ignore state_referenced_locally
  let ready = $state(!!src); // a photo that is here shows at once, a new one fades in

  function lazy(node: HTMLElement) {
    if (src) return;
    const io = new IntersectionObserver((hit) => {
      if (!hit.some((h) => h.isIntersecting)) return;
      io.disconnect();
      shoppingPhotoUrl(file).then((u) => { keep(file, u); src = u; }, onlost);
    }, { rootMargin: "200px" });
    io.observe(node);
    return { destroy: () => io.disconnect() };
  }
</script>

<div class="ph" use:lazy>
  {#if src}<img {src} {alt} class:in={ready} draggable="false" decoding="async" onload={() => (ready = true)} onerror={onlost} />{/if}
</div>

<style>
  .ph { position: absolute; inset: 0; }
  img { display: block; width: 100%; height: 100%; object-fit: cover; opacity: 0; transition: opacity 220ms var(--ease-out); }
  img.in { opacity: 1; }
</style>

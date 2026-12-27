<!-- A photo of the closet, or of a thing in Shopping. The bytes come from Rust as a data URL (the CSP allows no file URLs), fetched when it scrolls into view. -->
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
  import { closetPhotoUrl } from "$lib/home/home";

  let { file, alt, read = closetPhotoUrl, of = "" }: { file: string; alt: string; /** where the bytes come from */ read?: (file: string) => Promise<string>; /** its folder, when that is not the closet: two folders can hold the same name */ of?: string } = $props();
  const key = $derived(of + file);
  // svelte-ignore state_referenced_locally
  let src = $state(seen.get(key) ?? "");
  // svelte-ignore state_referenced_locally
  let ready = $state(!!src); // a photo that is here shows at once, a new one fades in
  let gone = $state(false);

  function lazy(node: HTMLElement) {
    if (src) return;
    const io = new IntersectionObserver((hit) => {
      if (!hit.some((h) => h.isIntersecting)) return;
      io.disconnect();
      read(file).then((u) => { keep(key, u); src = u; }, () => (gone = true));
    }, { rootMargin: "200px" });
    io.observe(node);
    return { destroy: () => io.disconnect() };
  }
</script>

<div class="ph" use:lazy>
  {#if src && !gone}<img {src} {alt} class:in={ready} draggable="false" decoding="async" onload={() => (ready = true)} onerror={() => (gone = true)} />{:else if gone}<span class="gone">Photo not found</span>{/if}
</div>

<style>
  .ph { position: absolute; inset: 0; }
  img { display: block; width: 100%; height: 100%; object-fit: cover; opacity: 0; transition: opacity 220ms var(--ease-out); }
  img.in { opacity: 1; }
  .gone { position: absolute; inset: auto 6px 8px; font-size: 12.5px; text-align: center; color: var(--ink-soft); }
</style>

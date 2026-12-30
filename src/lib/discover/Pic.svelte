<!-- One picture of a game. What is on the disk shows at once, any other one is fetched when it comes near. -->
<script lang="ts">
  import { near } from "$lib/media/near";
  import { picture, pictureHere, type Game } from "./api";

  let { g, what, now = false }: { g: Game; what: string; /** not only when it comes near */ now?: boolean } = $props();
  let src = $state<string>(), of = "", came = false, ready = $state(false);
  // Another game or another picture in the same place: the old one stays until the new one is there.
  $effect.pre(() => {
    const key = `${g.id}-${what}`;
    if (key === of) return;
    of = key;
    const has = pictureHere(g, what);
    if (has) src = has;
    else if (now || came) go();
  });
  function go() { const key = of; came = true; void picture(g, what).then((u) => { if (key === of) src = u; }); }
  const loaded = (i: HTMLImageElement) => { if (i.complete && i.naturalWidth) ready = true; };
</script>

<span class="p" use:near={() => { came = true; if (!src) go(); }}>
  {#if src}<img {src} alt="" class:ready draggable="false" decoding="async" {@attach loaded} onload={() => (ready = true)} onerror={() => (src = "")} />
  {:else if src === ""}<b>{g.name}</b>{/if}
</span>

<style>
  .p { position: absolute; inset: 0; display: grid; place-items: center; overflow: hidden; border-radius: inherit; background: var(--hover); }
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; opacity: 0; transition: opacity 220ms var(--ease-out); pointer-events: none; }
  img.ready { opacity: 1; }
  b { padding: 14px; font-family: var(--serif); font-style: italic; font-weight: 400; font-size-adjust: none; font-size: 26px; line-height: 1.1; text-align: center; text-wrap: balance; overflow-wrap: anywhere; color: var(--ink-soft); }
</style>

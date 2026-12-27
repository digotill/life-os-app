<!-- A print on the board. The bytes come from Rust as a data URL (the CSP allows no file URLs), fetched when it comes near the screen.
     Its room has the shape of the photo from the start, so nothing moves when it comes. -->
<script lang="ts">
  import { near } from "$lib/media/near";
  import { photoUrl } from "$lib/projects";

  let { file, caption }: { file: string; caption: string } = $props();
  let src = $state(""), here = $state(false), problem = $state("");
  const get = () => void photoUrl(file).then((u) => (src = u), (e) => (problem = String(e)));
</script>

<span class="pic" use:near={get}>
  {#if src}<img {src} class:here alt={caption || "A photo on your board"} draggable="false" decoding="async" onload={() => (here = true)} onerror={() => (problem = "This photo cannot be shown.")} />{/if}
  {#if problem}<span class="problem" role="alert">{problem}</span>{/if}
</span>

<style>
  .pic { display: grid; width: 100%; height: 100%; overflow: hidden; background: color-mix(in oklab, var(--art-i) 14%, var(--art-w)); }
  img { grid-area: 1 / 1; display: block; width: 100%; height: 100%; object-fit: cover; opacity: 0; transition: opacity 260ms var(--ease-out); -webkit-user-drag: none; }
  .here { opacity: 1; }
  .problem { grid-area: 1 / 1; align-self: center; padding: 12px; font-size: 13px; text-align: center; overflow-wrap: anywhere; color: var(--art-i); }
</style>

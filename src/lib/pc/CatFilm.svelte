<!-- One move of the cat, going round: a film made ahead by scripts/cat, always with Coal, so nothing is drawn while he waits. It plays only
     while it is in sight. -->
<script lang="ts">
  import { here, shows } from "$lib/shell/keep.svelte";

  let { of }: { of: string } = $props();
  const mine = here();
  let film = $state<HTMLVideoElement>(), seen = $state(false), ready = $state(false);

  $effect(() => {
    if (!film) return;
    const eye = new IntersectionObserver((e) => (seen = e[e.length - 1].isIntersecting), { rootMargin: "120px" });
    eye.observe(film);
    return () => eye.disconnect();
  });
  $effect(() => {
    if (!film) return;
    if (seen && shows(mine)) film.play().catch(() => {}); // it went away before it began
    else film.pause();
  });
</script>

<span class="film" class:here={ready}>
  <!-- svelte-ignore a11y_media_has_caption -->
  <video bind:this={film} src="/cat/{of}.webm" muted loop playsinline preload="auto" disablepictureinpicture aria-hidden="true" tabindex="-1" onloadeddata={() => (ready = true)}></video>
</span>

<style>
  .film { position: relative; display: grid; place-items: center; width: 100%; aspect-ratio: 1; }
  .film::before { content: ""; position: absolute; inset: 14%; border-radius: 50%; background: color-mix(in oklab, var(--ink) 7%, transparent); transition: opacity 200ms var(--ease-out); }
  .film.here::before { opacity: 0; }
  video { position: relative; width: 100%; height: 100%; opacity: 0; transition: opacity 200ms var(--ease-out); pointer-events: none; }
  .here video { opacity: 1; }
</style>

<!-- The film of a live photo, over its picture in the big view. It plays once without sound when the picture stands there, and with sound
     when he asks (`play`). A film that cannot be played here leaves the picture as it is. -->
<script lang="ts">
  import { landed } from "./fly";

  let { src, auto, playing = $bindable(false), can = $bindable(true) }: { src: string; /** plays once by itself: not one that is only in the cloud */ auto: boolean; playing?: boolean; can?: boolean } = $props();
  let video = $state<HTMLVideoElement>(), shows = $state(false), own = false; // own: his press or the end of it, so it does not begin by itself any more
  export function play(sound = true) {
    if (!video) return;
    own ||= sound;
    if (playing && !video.muted) return stop();
    video.muted = !sound;
    video.currentTime = 0;
    playing = true;
    video.play().catch(done);
  }
  export function stop() { own = true; video?.pause(); done(); }
  const done = () => { shows = playing = false; };
  $effect(() => {
    const v = video;
    if (!v || !auto) return;
    let gone = false;
    const t = setTimeout(async () => { await landed(v); setTimeout(() => { if (!gone && !own) play(false); }, 250); }, 300); // he may only pass by
    return () => { gone = true; clearTimeout(t); };
  });
</script>

<!-- svelte-ignore a11y_media_has_caption -->
<video class:shows bind:this={video} {src} preload="none" playsinline onplaying={() => (shows = playing)} onended={done} onerror={() => { done(); can = false; }}></video>

<style>
  video { position: absolute; z-index: 2; opacity: 0; pointer-events: none; transition: opacity 180ms var(--ease-out); }
  .shows { opacity: 1; }
</style>

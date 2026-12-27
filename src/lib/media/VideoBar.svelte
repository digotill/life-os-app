<!-- The app's own video controls, in place of the browser's bar: play, place, time and sound. -->
<script lang="ts">
  import { clock } from "./lib-logic";

  let { video }: { video: HTMLVideoElement | undefined } = $props();
  let at = $state(0), long = $state(0), paused = $state(true), muted = $state(false), loud = $state(1);

  $effect(() => {
    const v = video;
    if (!v) return;
    const read = () => { at = v.currentTime; long = Number.isFinite(v.duration) ? v.duration : 0; paused = v.paused; muted = v.muted; loud = v.volume; };
    const on = ["timeupdate", "durationchange", "play", "pause", "volumechange", "emptied"];
    const click = () => (v.paused ? v.play().catch(() => {}) : v.pause());
    for (const e of on) v.addEventListener(e, read);
    v.addEventListener("click", click);
    read();
    return () => { for (const e of on) v.removeEventListener(e, read); v.removeEventListener("click", click); };
  });
  // a mouse drag must not leave the focus on a slider, or Ctrl+Z and the other keys would act on it
  const letGo = (e: PointerEvent) => (e.currentTarget as HTMLElement).blur();
</script>

<div class="vb" data-nohold>
  <button class="btn sm play" onclick={() => video && (video.paused ? video.play().catch(() => {}) : video.pause())}>{paused ? "Play" : "Pause"}</button>
  <span class="t">{clock(at)}</span>
  <input class="seek" type="range" min="0" max={long || 1} step="0.1" value={at} aria-label="Place in the video" oninput={(e) => video && (video.currentTime = +e.currentTarget.value)} onpointerup={letGo} />
  <span class="t">{clock(long)}</span>
  <button class="btn sm mute" aria-pressed={muted} onclick={() => video && (video.muted = !video.muted)}>{muted ? "Sound off" : "Sound on"}</button>
  <input class="vol" type="range" min="0" max="1" step="0.05" value={muted ? 0 : loud} aria-label="Volume" oninput={(e) => { if (video) { video.volume = +e.currentTarget.value; video.muted = false; } }} onpointerup={letGo} />
</div>

<style>
  .vb { display: flex; align-items: center; gap: 10px; min-width: 0; }
  .play { min-width: 64px; }
  .mute { min-width: 82px; }
  .seek { flex: 1; min-width: 60px; }
  .vol { width: 90px; }
  .t { font-size: 12px; color: var(--ink-soft); font-variant-numeric: tabular-nums; min-width: 34px; text-align: center; }
  /* A phone sets its own volume. */
  @media (max-width: 720px) { .vb .btn { min-height: 44px; } .vb .seek { height: 44px; } .vb .vol { display: none; } }
</style>

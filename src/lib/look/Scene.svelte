<!-- The slow scene that is tried in Settings > Wallpapers. It comes over the wallpaper as it does when he is away, plays
     behind the page, and stands still when nobody can see the window. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { scenes } from "$lib/idle/scenes";
  import type { SceneName } from "$lib/idle/idle-logic";
  import { idle } from "$lib/idle/away.svelte";
  import { onPhone } from "$lib/phone";
  import { fade } from "svelte/transition";

  let { name, wall }: { name: SceneName; /** the wallpaper under it, which the black hole pulls in */ wall?: HTMLElement } = $props();
  const TRY = 30 * 60_000; // it is only a try: a page left open does not draw all night
  let ground = $state(""), under: Animation | undefined; // full: nothing of the wallpaper shows. plain: no scene could come, its picture stands there
  function show(el: HTMLCanvasElement) {
    const film = scenes(el, {
      pull: (transform) => { const was = under; under = wall?.animate({ transform: [transform, transform] }, { duration: 1, fill: "forwards" }); was?.cancel(); },
      covered: () => { ground = "full"; under?.cancel(); },
      plain: () => (ground = "plain"),
    }, { only: name }), born = performance.now();
    const watch = setInterval(async () => {
      const seen = document.visibilityState === "visible" && !idle.open && performance.now() - born < TRY && (onPhone() || await invoke<boolean>("window_seen").catch(() => true));
      film.still(!seen);
    }, 1000);
    const off = $effect.root(() => { $effect(() => { if (idle.open) film.still(true); }); }); // the same scene over the whole window takes all of the drawing
    return { destroy() { off(); clearInterval(watch); under?.cancel(); film.stop(); } };
  }
</script>

<div class="scene {ground}" out:fade|global={{ duration: 250 }} style:--still="url('/wall/scene-{name}.jpg')" aria-hidden="true"><canvas use:show></canvas></div>

<style>
  .scene { position: fixed; z-index: -1; inset: 0; overflow: hidden; }
  .full { background: #000; }
  .plain { background: #000 var(--still) center / cover; }
  canvas { display: block; min-width: 100%; min-height: 100%; }
</style>

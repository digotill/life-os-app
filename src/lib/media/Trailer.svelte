<!-- A trailer, played in the app by YouTube's own player, over the whole window as a film is. Nothing is downloaded. "Open on YouTube" is
     for a video that may not play here. The mouse over YouTube's player is not seen here, so the bars stand above and below it and stay. -->
<script lang="ts">
  import { onBack } from "$lib/ui/back";
  import { onDestroy } from "svelte";
  import { leaves } from "$lib/shell/keep.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { dialog, stands } from "./dialog";
  import { comesOut, goesIn } from "./case";
  import { portal } from "./portal";
  import { trailer } from "./open.svelte";
  import WatchOn from "./WatchOn.svelte";
  import { onPhone } from "$lib/phone";
  import VideoBar from "./VideoBar.svelte";
  import { kindOf } from "./where-logic";

  const open = $derived(trailer.open);
  let film = $state<HTMLElement>();
  const close = () => (trailer.open = null);
  const back = () => { goesIn(film); close(); };
  $effect(() => (trailer.open ? onBack(back) : undefined));
  const link = $derived(open?.id ? `https://www.youtube.com/watch?v=${open.id}` : (open?.link ?? ""));
  const away = () => { invoke("open_link", { url: link }); close(); };
  function key(e: KeyboardEvent) { if (open && e.key === "Escape" && !document.querySelector(".selmenu")) { e.preventDefault(); e.stopPropagation(); back(); } }
  // The player says why it stopped: 101 and 150 mean the video may not play inside other apps.
  function said(e: MessageEvent) {
    if (!open?.id || e.source !== frame?.contentWindow) return;
    try {
      const m = JSON.parse(e.data);
      if (m.info?.currentTime) at = m.info.currentTime;
      if (m.event === "onError" && [101, 150, 153].includes(m.info)) away();
    } catch { /* not from the player */ }
  }
  let frame = $state<HTMLIFrameElement>();
  let video = $state<HTMLVideoElement>();
  /** Steam's film does not play here: YouTube has the trailer too. */
  async function other() {
    const was = trailer.open;
    if (!was?.film) return;
    trailer.open = { ...was, film: undefined };
    const id = onPhone() ? null : await invoke<string | null>("trailer_find", { title: was.title, kind: "game" }).catch(() => null);
    if (trailer.open?.title === was.title) trailer.open = { ...trailer.open, id: id ?? "", none: !id };
  }
  const listen = () => frame?.contentWindow?.postMessage(JSON.stringify({ event: "listening" }), "*");
  const src = (id: string, more: string) => `https://www.youtube-nocookie.com/embed/${id}?${more}&enablejsapi=1&rel=0`;
  let at = 0; // the second it plays
  $effect(() => { open?.id; at = 0; });
  onDestroy(close);
  // One trailer for all pages: this page takes its own along. When he is back it stands still, at the second he left it.
  leaves(() => {
    const was = trailer.open;
    if (was?.id && frame) frame.src = src(was.id, `start=${Math.floor(at)}`);
    close();
    return () => { trailer.open = was; };
  });
</script>

<svelte:window onkeydowncapture={key} onmessage={said} />

{#if open}
  <div class="film" bind:this={film} data-scheme="dark" use:portal use:stands use:comesOut={".screen"} use:dialog role="dialog" tabindex="-1" aria-modal="true" aria-label="Trailer for {open.title}">
    <header data-tauri-drag-region="deep">
      <h2>{open.title}</h2>
      <button class="btn sm" onclick={away}>{open.link.includes("steampowered") && !open.id ? "Open on Steam" : "Open on YouTube"}</button>
      <button class="x" aria-label="Close" onclick={back}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
    </header>
    <div class="screen">
      {#if open.id}
        <!-- svelte-ignore a11y_missing_attribute (a title would be a tooltip over the film) -->
        <iframe bind:this={frame} aria-label="Trailer for {open.title}" src={src(open.id, "autoplay=1")} allow="autoplay; encrypted-media; fullscreen; picture-in-picture" allowfullscreen referrerpolicy="strict-origin-when-cross-origin" onload={listen}></iframe>
      {:else if open.film}
        <!-- svelte-ignore a11y_media_has_caption -->
        <video bind:this={video} src={open.film} aria-label="Trailer for {open.title}" autoplay playsinline onerror={other}></video>
      {:else}
        <p role="status">{open.none ? "No trailer found." : "Looking for the trailer…"}</p>
      {/if}
    </div>
    {#if open.film}<div class="foot"><VideoBar {video} /></div>{/if}
    {#if open.kind && kindOf(open.kind)}<div class="foot"><WatchOn title={open.title} kind={open.kind} /></div>{/if}
  </div>
{/if}

<style>
  .film { position: fixed; inset: 0; z-index: 50; display: grid; grid-template: auto minmax(0, 1fr) auto / minmax(0, 1fr); color: var(--ink); background: #000; box-shadow: var(--over) #000; }
  header { display: flex; align-items: center; gap: 10px; padding: 8px 16px 8px 20px; }
  h2 { flex: 1; min-width: 0; margin: 0; font-family: var(--serif); font-style: italic; font-weight: 400; font-size-adjust: none; font-size: 26px; color: var(--accent); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .x { flex: none; display: grid; place-items: center; width: 44px; height: 44px; border-radius: 50%; }
  .x svg { width: 18px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  @media (hover: hover) and (pointer: fine) { .x:hover { background: rgb(255 255 255 / 0.2); } }
  .screen { display: grid; place-items: center; min-height: 0; }
  .foot { padding: 12px 20px 14px; }
  video { width: 100%; height: 100%; object-fit: contain; }
  iframe { width: 100%; height: 100%; border: 0; }
  p { margin: 0; }
  @media (max-width: 720px) { header { padding: calc(4px + env(safe-area-inset-top)) 6px 4px 14px; } .foot { padding: 10px 14px calc(12px + env(safe-area-inset-bottom)); } }
</style>

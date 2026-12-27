<!-- One title that the user has no file of: where to read or watch it, and how far they are. Read opens it for every manga; on a phone, Watch does too,
     as a trailer opens in the phone's own YouTube there. On the laptop the trailer has the same button under it (Trailer.svelte). -->
<script lang="ts">
  import { onDestroy } from "svelte";
  import { leaves } from "$lib/shell/keep.svelte";
  import { fade, scale } from "svelte/transition";
  import { invoke } from "@tauri-apps/api/core";
  import { onBack } from "$lib/ui/back";
  import { portal } from "./portal";
  import { comesOut, goesIn, pressed } from "./case";
  import Cover from "./Cover.svelte";
  import WatchOn from "./WatchOn.svelte";
  import { knownOf, titlePage } from "./where.svelte";
  import { about, kindOf } from "./where-logic";

  const open = $derived(titlePage.open);
  let box = $state<HTMLElement>();
  const close = () => (titlePage.open = null);
  const back = () => { goesIn(box); close(); };
  $effect(() => (titlePage.open ? onBack(back) : undefined));
  onDestroy(close);
  // One title for all pages: this page takes its own along and puts it back.
  leaves(() => { const was = titlePage.open; close(); return () => { titlePage.open = was; }; });
  const kind = $derived(open ? kindOf(open.kind) : "");
  const f = $derived(open && knownOf(open.title, kind)?.found);
  const look = () => { if (open) invoke("open_link", { url: open.link }).catch(() => {}); };
  function key(e: KeyboardEvent) { if (open && e.key === "Escape" && !e.defaultPrevented) { e.preventDefault(); e.stopPropagation(); back(); } }
  // The panel takes the focus as it opens and gives it back as it goes.
  function hold(el: HTMLElement) { const from = document.activeElement as HTMLElement | null; el.focus({ preventScroll: true }); return () => from?.focus({ preventScroll: true }); }
</script>

<svelte:window onkeydown={key} />

{#if open}
  <div class="scrim" bind:this={box} use:portal use:comesOut={".panel"} in:fade={{ duration: 140 }} role="presentation" onclick={(e) => e.target === e.currentTarget && back()}>
    <div class="panel scrolls whole float" role="dialog" aria-modal="true" aria-label={open.title} tabindex="-1" {@attach hold} in:scale={{ start: 0.97, duration: pressed() ? 0 : 180 }}>
      <div class="cov"><Cover title={open.title} kind={open.kind} fill /></div>
      <div class="who">
        <h2>{open.title}</h2>
        <p class="about">{(f?.state === "" && about(f)) || { movie: "Film", series: "Series", anime: "Anime", manga: "Manga", "": "" }[kind]}</p>
        <WatchOn title={open.title} {kind} />
        <div class="acts">
          <button class="btn sm" onclick={look}>{kind === "manga" ? "Look it up" : "Trailer"}</button>
          <button class="btn sm" onclick={back}>Close</button>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; display: grid; place-items: center; }
  .panel { display: flex; gap: 28px; width: min(760px, calc(100vw - 64px)); max-height: calc(100dvh - 64px); padding: 26px 28px; --edge: 28px; overflow-y: auto; border-radius: 22px; }
  .panel:focus-visible { outline: none; }
  .cov { flex: none; align-self: flex-start; width: 150px; }
  .who { flex: 1; min-width: 0; display: flex; flex-direction: column; }
  h2 { margin: 0; font-family: var(--serif); font-style: italic; font-weight: 400; font-size-adjust: none; font-size: 38px; line-height: 1.1; color: var(--accent); overflow-wrap: anywhere; }
  .about { margin: 6px 0 18px; font-size: 14px; color: var(--ink-soft); }
  .acts { display: flex; gap: 8px; margin-top: auto; padding-top: 18px; }
  @media (max-width: 720px) {
    .scrim { place-items: end stretch; }
    .panel { gap: 16px; width: 100%; max-height: calc(100dvh - 48px); padding: 20px 16px max(20px, env(safe-area-inset-bottom, 0px)); --edge: 16px; border-radius: 28px 28px 0 0; flex-wrap: wrap; }
    .cov { width: 84px; }
    .who { display: contents; }
    h2 { flex: 1 1 calc(100% - 100px); align-self: center; font-size: 28px; }
    .about { flex: 1 1 100%; margin: -6px 0 0; }
    .panel :global(.on) { flex: 1 1 100%; }
    .acts { flex: 1 1 100%; margin: 0; padding-top: 4px; }
    .acts .btn { flex: 1; min-height: 44px; font-size: 14px; }
  }
</style>

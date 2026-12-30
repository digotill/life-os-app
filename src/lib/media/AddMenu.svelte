<!-- The button "Add photos" with what can be done behind it: some photos, or folders with all that is in them. It says where they go, and
     turns on that photos from the phone come in by themselves. The work itself is AddPhotos.svelte's. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import Switch from "$lib/settings/Switch.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { onBack } from "$lib/ui/back";
  import { pop } from "$lib/ui/pop";
  import { room } from "$lib/ui/room";
  import { phoneSays } from "./review-logic";
  import { review, start } from "./review.svelte";

  let { into = "", secret = false, onpick, onchoose }: { /** an album can take what is in Photos already */ onchoose?: () => void; /** the open album, or none */ into?: string; secret?: boolean; onpick: (folders: boolean) => void } = $props();
  let open = $state(false), right = $state(false), problem = $state("");
  let el = $state<HTMLElement>();
  $effect(() => (open ? onBack(() => (open = false)) : undefined));
  const pick = (folders: boolean) => { open = false; onpick(folders); };
  async function phone(on: boolean) {
    problem = "";
    try { await setPref("phonePhotos", on); if (on && review.now?.roll) await start(); } catch (e) { problem = String(e); }
  }
  const show = () => invoke("settings_open", { what: "photos" }).then(() => (open = false), (e) => (problem = String(e)));
</script>

<svelte:window
  onpointerdown={(e) => { if (open && !el!.contains(e.target as Node)) open = false; }}
  onkeydowncapture={(e) => { if (open && e.key === "Escape") { open = false; e.preventDefault(); e.stopPropagation(); } }}
/>

<div class="adds" bind:this={el}>
  <button class="btn" aria-haspopup="dialog" aria-expanded={open} onclick={(e) => { right = e.currentTarget.getBoundingClientRect().left + 372 > innerWidth; open = !open; problem = ""; }}>Add photos</button>
  {#if open}
    <div class="pop float" class:right role="dialog" aria-label="Add photos" use:room transition:pop>
      <div class="two">
        <button class="btn" onclick={() => pick(false)}>Some photos</button>
        <button class="btn pri" onclick={() => pick(true)}>Whole folders</button>
      </div>
      <p>{secret ? "They are added hidden." : into ? `They go into ${into} too.` : "All your photos are in one place, sorted by the day they were taken."} What you have already is left out, and your originals stay.</p>
      <p class="soft">Or drop photos and folders on this page.</p>
      {#if onchoose}
        <button class="btn have" onclick={() => { open = false; onchoose(); }}>Choose from Photos</button>
      {/if}
      {#if !secret && !into}
        <div class="row">
          <span><b>Photos from my phone</b><i>{phoneSays(prefs.phonePhotos, review.now?.roll ?? 0)}</i></span>
          <Switch label="Photos from my phone" on={prefs.phonePhotos} onchange={phone} />
        </div>
        <button class="link" onclick={show}>Open the folder with my photos</button>
      {/if}
      {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
    </div>
  {/if}
</div>

<style>
  .adds { position: relative; flex: none; }
  .pop { position: absolute; top: calc(100% + 8px); left: 0; z-index: 20; display: grid; gap: 10px; width: min(360px, calc(100vw - 32px)); padding: 14px 16px; border-radius: 22px; transform-origin: 0 0; font-size: 14.5px; color: var(--ink); }
  .right { left: auto; right: 0; transform-origin: 100% 0; }
  .two { display: grid; grid-template-columns: 1fr 1fr; gap: 8px; }
  .two .btn { min-height: 44px; justify-content: center; font-size: 15px; }
  p { margin: 0; text-wrap: pretty; }
  .soft, i { color: var(--ink-soft); }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 14px; padding-top: 10px; border-top: 1px solid var(--line); }
  .have { min-height: 44px; justify-content: center; font-size: 15px; }
  .row span { display: grid; gap: 2px; }
  i { font-style: normal; font-size: 13.5px; }
  .link { justify-self: start; min-height: 32px; padding: 0; color: var(--accent); font-weight: 600; }
  .problem { color: var(--accent); }
</style>

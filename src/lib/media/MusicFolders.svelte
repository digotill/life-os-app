<!-- The folders your own songs are in, in a window of Music. Nothing is looked at before one is chosen, and no file in them is ever changed. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { inDialog } from "$lib/idle/dialogs";
  import { mine, type Folders } from "./mine.svelte";

  let now = $state.raw<Folders>(), busy = $state(false), problem = $state("");
  invoke<Folders>("music_folders").then((f) => (now = f), (e) => (problem = String(e)));
  async function change(cmd: "music_folder_add" | "music_folder_remove", args: Record<string, unknown>) {
    if (busy) return;
    busy = true;
    try { now = await inDialog(invoke<Folders>(cmd, args)); problem = ""; mine.loadSongs(); } catch (e) { problem = String(e); }
    busy = false;
  }
</script>

<div id="music">
  {#if now?.chosen.length}
    <ul>
      {#each now.chosen as f (f.path)}
        <li><span class="path">{f.path}{#if !f.there}<small>It is not there now. Is its drive plugged in?</small>{/if}</span><button class="btn sm" aria-label="Remove the folder {f.path}" onclick={() => change("music_folder_remove", { folder: f.path })}>Remove</button></li>
      {/each}
    </ul>
  {:else if now || !mine.shelf?.folders}<p>Choose where your songs are. They stay there.</p>
  {:else if !problem}<div class="wait" style:height="{mine.shelf.folders * 48}px"></div>{/if}
  {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
  <div class="acts">
    <button class="btn" class:pri={!now?.first} disabled={busy} onclick={() => change("music_folder_add", { first: false })}>Choose a folder</button>
    {#if now?.first}<button class="btn pri" disabled={busy} onclick={() => change("music_folder_add", { first: true })}>Use my Music folder</button>{/if}
  </div>
</div>

<style>
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; gap: 12px; min-height: 48px; padding: 6px 0; }
  li + li { border-top: 1px solid var(--card-line); }
  li .btn { flex: none; }
  .path { flex: 1; min-width: 0; font-weight: 600; overflow-wrap: anywhere; }
  small { display: block; font-size: 13px; font-weight: 400; color: var(--accent); }
  p { margin: 0; color: var(--ink-soft); }
  .bad { margin-top: 10px; color: var(--accent); }
  .acts { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 10px; margin-top: 18px; }
  .acts .btn { min-height: 42px; }
</style>

<!-- Settings: the folders your own songs are in. Nothing is looked at before one is chosen, and no file in them is ever changed. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { inDialog } from "$lib/idle/dialogs";
  import Row from "$lib/settings/Row.svelte";
  import { mine, type Folders } from "./mine.svelte";

  let { onerror }: { onerror: (e: unknown) => void } = $props();
  let now = $state.raw<Folders>(), busy = $state(false);
  invoke<Folders>("music_folders").then((f) => (now = f), (e) => onerror(e));
  async function change(cmd: "music_folder_add" | "music_folder_remove", args: Record<string, unknown>) {
    if (busy) return;
    busy = true;
    try { now = await inDialog(invoke<Folders>(cmd, args)); onerror(""); mine.loadSongs(); } catch (e) { onerror(e); }
    busy = false;
  }
</script>

<Row id="music" label="Folders with your songs" help="Life OS reads the songs in them and plays them in Media, Music. It never changes a file.">
  {#snippet detail()}
    {#if now?.chosen.length}
      <ul>
        {#each now.chosen as f (f.path)}
          <li><span class="path">{f.path}{#if !f.there}<small>It is not there now. Is its drive plugged in?</small>{/if}</span><button class="quiet" aria-label="Remove the folder {f.path}" onclick={() => change("music_folder_remove", { folder: f.path })}>Remove</button></li>
        {/each}
      </ul>
    {/if}
  {/snippet}
  {#if now?.first}<button class="btn sm" disabled={busy} onclick={() => change("music_folder_add", { first: true })}>Use the Windows folder Music</button>{/if}
  <button class="btn sm" disabled={busy} onclick={() => change("music_folder_add", { first: false })}>{now?.first ? "Another folder" : "Add a folder"}</button>
</Row>

<style>
  ul { list-style: none; margin: 4px 0 0; padding: 0; }
  li { display: flex; align-items: center; gap: 12px; min-height: 34px; font-size: 14px; }
  .path { min-width: 0; font-weight: 600; overflow-wrap: anywhere; }
  small { display: block; font-size: 12.5px; font-weight: 400; color: var(--accent); }
  .quiet { flex: none; min-height: 30px; padding: 0 10px; border-radius: 999px; font-size: 12.5px; font-weight: 600; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .quiet:hover { background: var(--hover); color: var(--ink); } }
</style>

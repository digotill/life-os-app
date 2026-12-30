<!-- Jarvis > Settings: the folders that Claude and OpenCode may be opened in (make/open.rs). Windows' own picker
     chooses them, and Rust takes none that holds the Life OS files or stands in them. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { inDialog } from "$lib/idle/dialogs";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { offerBack } from "$lib/undo.svelte";
  import Row from "./Row.svelte";

  let problem = $state(""); // said in the row itself: the top of the page can be out of sight
  const onerror = (e: unknown) => (problem = String(e));
  const save = (f: string[]) => setPref("makeFolders", f).then(() => onerror(""));

  async function add() {
    try {
      const f = await inDialog(invoke<string | null>("make_folder_pick"));
      if (f && !prefs.makeFolders.includes(f)) await save([...prefs.makeFolders, f]);
    } catch (e) { onerror(e); }
  }
  async function take(f: string) {
    const i = prefs.makeFolders.indexOf(f);
    try {
      await save(prefs.makeFolders.filter((x) => x !== f));
      offerBack("Removed", f, () => save(prefs.makeFolders.toSpliced(i, 0, f)));
    } catch (e) { onerror(e); }
  }
</script>

<Row id="s-make" label="Folders for Claude and OpenCode" help="Jarvis can open these two apps in a folder you choose here. The folder itself stays where it is.">
  {#snippet detail()}
    {#each prefs.makeFolders as f (f)}<p class="path"><span>{f}</span><button class="btn sm" aria-label="Remove {f}" onclick={() => take(f)}>Remove</button></p>{/each}
    {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  {/snippet}
  <button class="btn sm" onclick={add}>Add a folder</button>
</Row>

<style>
  .path { display: flex; flex-wrap: wrap; align-items: center; gap: 4px 10px; margin: 6px 0 0; font-size: 13.5px; }
  .problem { margin: 6px 0 0; color: var(--bad); font-size: 14px; }
  span { min-width: 0; overflow-wrap: anywhere; }
</style>

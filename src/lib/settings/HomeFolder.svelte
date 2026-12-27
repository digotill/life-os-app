<!-- Settings > Files and backup: the folder that all files hang in (homedir.rs). The window starts afresh after a change: what the
     pages hold comes from the old folder, and may not be saved into the new one. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import { inDialog } from "$lib/idle/dialogs";
  import { saveAll } from "$lib/mind/autosave";
  import Row from "$lib/settings/Row.svelte";

  let { path = $bindable(""), onerror }: { path?: string; onerror: (e: unknown) => void } = $props();
  let busy = $state(false);
  $effect(() => { untrack(() => invoke<{ path: string }>("home_folder").then((h) => (path = h.path), onerror)); });

  async function change() {
    busy = true;
    try {
      const to = await inDialog(invoke<string | null>("home_folder_pick"));
      if (to && to !== path) {
        if (!(await saveAll())) throw "Some words are not saved yet. Try again in a moment.";
        await invoke("home_folder_set", { path: to });
        location.reload();
        return;
      }
      onerror("");
    } catch (e) { onerror(e); }
    busy = false;
  }
</script>

<Row id="s-home" label="Your files" help="Files are not moved: what you have stays in the old folder, and Life OS uses the new one at once.">
  {#snippet detail()}<p class="path">{path || "…"}</p>{/snippet}
  <button class="btn sm" aria-label="Change the folder of your files" disabled={busy || !path} onclick={change}>Change</button>
</Row>

<style>
  .path { margin: 4px 0 0; font-size: 12px; color: var(--ink-faint); overflow-wrap: anywhere; }
</style>

<!-- The folders whose child folders are games: `Games` on each drive, and the ones the user added. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { inDialog } from "$lib/idle/dialogs";
  import type { Folder } from "./app-rows";

  let { folders, onchange, onproblem }: { folders: Folder[]; onchange: (now: Folder[]) => void; onproblem: (text: string) => void } = $props();
  let busy = $state(false);
  async function change(command: "apps_folder_add" | "apps_folder_remove", args?: { path: string }) {
    if (busy) return;
    busy = true;
    try { onchange(await inDialog(invoke<Folder[]>(command, args))); } catch (e) { onproblem(String(e)); }
    busy = false;
  }
</script>

<ul>
  {#each folders as f (f.path)}
    <li>
      <span class="path">{f.path}</span>
      {#if f.mine}<button class="quiet" aria-label="Remove the folder {f.path}" onclick={() => change("apps_folder_remove", { path: f.path })}>Remove</button>{:else}<span class="own">Always looked at</span>{/if}
    </li>
  {:else}<li class="own">No folder yet. The games of Steam, Epic and other launchers are found without one.</li>{/each}
</ul>
<div class="foot"><button class="btn sm" disabled={busy} onclick={() => change("apps_folder_add")}>Add a folder</button></div>

<style>
  ul { list-style: none; margin: 0; padding: 4px var(--in, 18px) 0; }
  li { display: flex; align-items: center; gap: 12px; min-height: 44px; font-size: 14.5px; }
  .path { flex: 1 1 0; min-width: 0; font-weight: 600; overflow-wrap: anywhere; }
  .own { font-size: 12.5px; color: var(--ink-soft); }
  .quiet { flex: none; min-height: 30px; padding: 0 10px; border-radius: 999px; font-size: 12.5px; font-weight: 600; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .quiet:hover { background: var(--hover); color: var(--ink); } }
  .foot { padding: 6px var(--in, 18px) 14px; }
  @media (max-width: 720px) {
    ul, .foot { padding-inline: var(--in, 14px); }
    .quiet, .foot .btn { min-height: 44px; }
  }
</style>

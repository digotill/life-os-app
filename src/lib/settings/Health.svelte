<!-- Settings > Files and backup: the health check (health.rs). Finds OneDrive conflict copies, files the app can't read and
     leftover temp files, and fixes them here. A fix moves a file to the bin, never deletes it. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { fade } from "svelte/transition";
  import Row from "$lib/settings/Row.svelte";
  import { Sure } from "$lib/sure.svelte";

  type Issue = { kind: "conflict" | "temp" | "unreadable"; path: string; main: string; why: string; size: number; at: number; text: string; main_text: string };
  let { onerror }: { onerror: (e: unknown) => void } = $props();
  let issues = $state<Issue[] | null>(null);
  let busy = $state(false);
  let open = $state("");
  const sure = new Sure();

  async function check() {
    busy = true;
    try { issues = await invoke<Issue[]>("health_check"); onerror(""); } catch (e) { onerror(e); }
    busy = false;
  }
  async function fix(i: Issue, how: "bin" | "use") {
    try { await invoke("health_fix", { path: i.path, how }); } catch (e) { onerror(e); return; }
    await check();
  }
  const NAMES = { conflict: "Second copy from OneDrive", temp: "Unfinished save", unreadable: "Can't be read" };
</script>

<Row label="Health check" help="Looks for second copies that OneDrive made, files the app can't read, and saves that did not finish.">
  {#snippet detail()}
    {#if issues && !issues.length}<p class="ok" in:fade={{ duration: 120 }}>Nothing to fix.</p>{/if}
  {/snippet}
  <button class="btn sm" onclick={check} disabled={busy}>{busy ? "Checking…" : issues ? "Check again" : "Check now"}</button>
</Row>
{#if issues?.length}
  <div class="issues">
    {#each issues as i (i.path)}
      <div class="item" out:fade={{ duration: 150 }}>
        <div class="top">
          <div class="tx">
            <span class="nm">{i.path}</span>
            <span class="meta"><b>{NAMES[i.kind]}</b> · {i.why}</span>
          </div>
          {#if i.kind === "conflict"}
            <button class="btn sm" aria-expanded={open === i.path} onclick={() => (open = open === i.path ? "" : i.path)}>{open === i.path ? "Hide" : "Compare"}</button>
            <button class="btn sm" aria-label={sure.key === "main" + i.path ? `Confirm: keep ${i.main}` : `Keep ${i.main}`} onclick={() => sure.hit("main" + i.path, () => fix(i, "bin"))}>{sure.key === "main" + i.path ? "Sure?" : "Keep the main file"}</button>
            <button class="btn sm" aria-label={sure.key === "use" + i.path ? `Confirm: keep ${i.path}` : `Keep ${i.path}`} onclick={() => sure.hit("use" + i.path, () => fix(i, "use"))}>{sure.key === "use" + i.path ? "Sure?" : "Keep this copy"}</button>
          {:else if i.kind === "temp"}
            <button class="btn sm" aria-label={sure.key === i.path ? `Confirm: move ${i.path} to the bin` : `Move ${i.path} to the bin`} onclick={() => sure.hit(i.path, () => fix(i, "bin"))}>{sure.key === i.path ? "Sure?" : "Move to bin"}</button>
          {/if}
        </div>
        {#if open === i.path}
          <div class="both">
            <div><p class="cap">{i.main} (main)</p><pre class="scrolls whole">{i.main_text}</pre></div>
            <div><p class="cap">{i.path} (copy)</p><pre class="scrolls whole">{i.text}</pre></div>
          </div>
        {/if}
      </div>
    {/each}
    <p class="note">The file you don't keep waits in the bin for 7 days.</p>
  </div>
{/if}

<style>
  .ok { margin: 4px 0 0; font-size: 12px; color: var(--ink-soft); }
  .issues { padding: 0 16px 12px; }
  .item { border-top: 1px solid var(--card-line); padding: 8px 0; }
  .top { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; min-height: 40px; }
  .tx { flex: 1 1 260px; min-width: 0; display: grid; }
  .nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 13.5px; font-weight: 550; }
  .meta { font-size: 12px; color: var(--ink-faint); }
  .meta b { color: var(--accent); font-weight: 600; }
  .both { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin-top: 8px; }
  .cap { margin: 0 0 4px; font-size: 11.5px; color: var(--ink-faint); overflow-wrap: anywhere; }
  pre { margin: 0; max-height: 260px; overflow: auto; padding: 10px 14px; --edge: 14px; border-radius: 10px; background: var(--card-2); font: 12px/1.5 ui-monospace, Consolas, monospace; white-space: pre-wrap; word-break: break-word; }
  .note { margin: 8px 0 0; font-size: 12px; color: var(--ink-faint); }
</style>

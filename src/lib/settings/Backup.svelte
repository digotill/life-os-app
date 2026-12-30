<!-- Settings > Files and backup: when the last copy of the Life OS folder was made, one now, and the folder it goes to. One is made
     each day by itself (health.rs `daily`): the last 7 days and one for each of the last 4 weeks stay. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { inDialog } from "$lib/idle/dialogs";
  import { fade } from "svelte/transition";
  import Row from "$lib/settings/Row.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { bytes } from "$lib/media/lib-logic";
  import { fmtDate, fmtTime } from "$lib/fmt";

  type Backup = { path: string; size: number; at: number; files: number };
  let { home, onerror }: { /** the folder of all files: a backup in it is lost with them */ home: string; onerror: (e: unknown) => void } = $props();
  const low = (p: string) => p.replaceAll("/", "\\").replace(/\\+$/, "").toLowerCase() + "\\";
  let dir = $state("");
  let last = $state<Backup | null>(null);
  let failed = $state(0), why = $state(""); // the one of today did not work
  let busy = $state(false);
  let said = $state("");

  async function load() {
    try { ({ dir, last, failed = 0, why = "" } = await invoke<{ dir: string; last: Backup | null; failed?: number; why?: string }>("backup_info", { dir: prefs.backupDir || null })); } catch (e) { onerror(e); }
  }
  $effect(() => { prefs.backupDir; load(); });

  async function pick() {
    try {
      const d = await inDialog(invoke<string | null>("backup_pick"));
      if (d) { await setPref("backupDir", d); onerror(""); }
    } catch (e) { onerror(e); }
  }
  async function now() {
    busy = true; said = "";
    try {
      const b = await invoke<Backup>("backup_now", { dir: prefs.backupDir || null });
      last = b; failed = 0; why = "";
      onerror("");
      said = `Saved ${b.files} files, ${bytes(b.size)}.`;
    } catch (e) { onerror(e); }
    busy = false;
  }
  const when = (ms: number) => {
    const d = new Date(ms), n = Math.round((new Date().setHours(0, 0, 0, 0) - new Date(ms).setHours(0, 0, 0, 0)) / 864e5);
    return `${n === 0 ? "Today" : n === 1 ? "Yesterday" : fmtDate(d, { day: "numeric", month: "short", year: "numeric" })} at ${fmtTime(d, { hour: "2-digit", minute: "2-digit" })}`;
  };
</script>

<Row label="Backup" help={last ? when(last.at) : "None yet"}>
  {#snippet detail()}
    <p class="path">{dir || "…"} <button class="quiet" onclick={pick}>Change folder</button></p>
    {#if failed}<p class="last old" role="alert">None since {when(failed).replace(/^[TY]/, (c) => c.toLowerCase())}. {why}</p>{/if}
    {#if home && dir && low(dir).startsWith(low(home))}<p class="last old">This folder is beside your files. One outside {home} is safer.</p>{/if}
    {#if said}<p class="said" role="status" in:fade={{ duration: 120 }}>{said}</p>{/if}
  {/snippet}
  <button class="btn sm pri" onclick={now} disabled={busy}>{busy ? "Backing up…" : "Back up now"}</button>
</Row>

<style>
  .path { margin: 4px 0 0; font-size: 12px; color: var(--ink-faint); overflow-wrap: anywhere; }
  .quiet { min-height: 24px; padding: 0 8px; border-radius: 999px; font-size: 12px; font-weight: 600; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .quiet:hover { background: var(--hover); color: var(--ink); } }
  @media (max-width: 720px) { .quiet { min-height: 44px; } }
  .last, .said { margin: 2px 0 0; font-size: 12px; color: var(--ink-soft); }
  .last.old { color: var(--accent); font-weight: 600; }
</style>

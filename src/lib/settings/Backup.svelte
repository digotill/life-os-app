<!-- Settings > Files and backup: back up the Life OS folder as one zip, in a folder you pick (health.rs). -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { inDialog } from "$lib/idle/dialogs";
  import { fade } from "svelte/transition";
  import { BACKUP_DAYS } from "$lib/shell/bell-logic";
  import Row from "$lib/settings/Row.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { bytes } from "$lib/media/lib-logic";
  import { fmtDate, fmtTime } from "$lib/fmt";

  type Backup = { path: string; size: number; at: number; files: number };
  let { home, onerror }: { /** the folder of all files: a backup in it is lost with them */ home: string; onerror: (e: unknown) => void } = $props();
  const low = (p: string) => p.replaceAll("/", "\\").replace(/\\+$/, "").toLowerCase() + "\\";
  let dir = $state("");
  let last = $state<Backup | null>(null);
  let busy = $state(false);
  let said = $state("");

  async function load() {
    try { ({ dir, last } = await invoke<{ dir: string; last: Backup | null }>("backup_info", { dir: prefs.backupDir || null })); } catch (e) { onerror(e); }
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
      last = b;
      onerror("");
      said = `Saved ${b.files} files, ${bytes(b.size)}.`;
    } catch (e) { onerror(e); }
    busy = false;
  }
  const days = (ms: number) => Math.floor((Date.now() - ms) / 864e5);
  const when = (ms: number) => { const d = new Date(ms); return `${fmtDate(d, { day: "numeric", month: "short", year: "numeric" })} at ${fmtTime(d, { hour: "2-digit", minute: "2-digit" })}`; };
</script>

<Row label="Backup" help="A copy of the whole Life OS folder, as one file. Keep it outside the folder above, so one mistake there can't take both.">
  {#snippet detail()}
    <p class="path">{dir || "…"}</p>
    <p class="last" class:old={last && days(last.at) >= BACKUP_DAYS}>
      {#if last}Last backup {when(last.at)} · {bytes(last.size)}{#if days(last.at) >= BACKUP_DAYS} · {days(last.at)} days ago{/if}{:else}No backup here yet.{/if}
    </p>
    {#if home && dir && low(dir).startsWith(low(home))}<p class="last old">This folder is beside your files. One outside {home} is safer.</p>{/if}
    {#if said}<p class="said" role="status" in:fade={{ duration: 120 }}>{said}</p>{/if}
  {/snippet}
  <button class="btn sm" onclick={pick}>Change folder</button>
  <button class="btn sm pri" onclick={now} disabled={busy}>{busy ? "Backing up…" : "Back up now"}</button>
</Row>

<style>
  .path { margin: 4px 0 0; font-size: 12px; color: var(--ink-faint); overflow-wrap: anywhere; }
  .last, .said { margin: 2px 0 0; font-size: 12px; color: var(--ink-soft); }
  .last.old { color: var(--accent); font-weight: 600; }
</style>

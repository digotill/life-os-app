<!-- The scripts of small jobs that wait for your answer (tasks.rs): folded at the end of the bell. Nothing runs until you say so. -->
<script module lang="ts">
  export type Script = { space: string; name: string; /** what it does, in the words of its first comment */ what?: string; hash: string; admin: boolean; kind: string; text: string; cut: boolean; admin_wait?: boolean };
</script>

<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { fade } from "svelte/transition";

  let { items, onerror, ondone }: { items: Script[]; onerror: (e: unknown) => void; ondone: () => void } = $props();
  let open = $state(""); // the script whose text is shown
  let busy = $state("");
  let said = $state("");
  let no = $state.raw<Script>(); // the one he just said no to, for Undo

  const where = (s: string) => (s === "onedrive" ? "OneDrive" : s === "dropbox" ? "Dropbox" : s);

  // An admin script needs two yeses: yours here, then the Windows admin prompt, which only an administrator can answer.
  async function decide(s: Script, run: boolean) {
    busy = s.name; no = undefined;
    try {
      if (!s.admin_wait || !run) await invoke("task_decide", { space: s.space, name: s.name, hash: s.hash, run });
      if (run && s.admin) await invoke("task_admin_approve", { space: s.space, name: s.name, hash: s.hash });
      said = run ? `${s.name} will run in a moment.` : `${s.name} will not run.`;
      if (!run) no = s;
      ondone();
    } catch (e) { onerror(e); ondone(); }
    busy = "";
  }
  async function back() {
    const s = no!;
    no = undefined; said = "";
    await invoke("task_decide", { space: s.space, name: s.name, hash: s.hash, run: null }).catch(onerror);
    ondone();
  }
</script>

{#if items.length || said}
  <div class="wait">
    {#each items as s (s.space + s.name)}
      <div class="item" out:fade={{ duration: 150 }}>
        <div class="top">
          <div class="tx">
            {#if s.what}<span class="what">{s.what}</span>{/if}
            <span class="nm" class:under={s.what}>{s.name}</span>
            <span class="meta">{where(s.space)} · {s.kind === "every" ? "runs every hour" : "runs once"}{#if s.admin}{" · "}<b class="admin">needs Windows permission</b>{s.admin_wait ? " · waits for your yes to Windows" : " · Windows will ask you"}{/if}</span>
          </div>
          <button class="btn sm" aria-expanded={open === s.name} onclick={() => (open = open === s.name ? "" : s.name)}>{open === s.name ? "Hide" : "Read it"}</button>
          <button class="btn sm" disabled={busy === s.name} aria-label="Don't run {s.name}" onclick={() => decide(s, false)}>Don't run</button>
          <button class="btn sm pri" disabled={busy === s.name} aria-label="Run {s.name}" onclick={() => decide(s, true)}>{s.admin_wait ? "Let Windows ask" : "Run it"}</button>
        </div>
        {#if open === s.name}
          <pre class="code scrolls whole">{s.text}{#if s.cut}{"\n"}…{/if}</pre>
        {/if}
      </div>
    {/each}
    {#if said}<p class="said" role="status" in:fade={{ duration: 120 }}>{said}{#if no}{" "}<button class="btn sm" onclick={back}>Undo</button>{/if}</p>{/if}
  </div>
{/if}

<style>
  .wait { padding: 4px 18px 12px; }
  .item { border-bottom: 1px solid var(--card-line); padding: 8px 0; }
  .item:last-of-type { border-bottom: 0; }
  .top { display: flex; align-items: center; gap: 8px; min-height: 40px; }
  .tx { flex: 1; min-width: 0; display: grid; }
  .nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 14px; font-weight: 550; font-family: ui-monospace, Consolas, monospace; }
  .what { font-size: 14px; font-weight: 600; overflow-wrap: anywhere; }
  .nm.under { font-size: 12px; font-weight: 400; color: var(--ink-soft); }
  .meta { font-size: 12px; color: var(--ink-faint); }
  @media (max-width: 720px) { .top { flex-wrap: wrap; } .tx { flex: 1 0 100%; } } /* the whole name, before he says yes */
  .admin { color: var(--accent); font-weight: 600; }
  .code { margin: 8px 0 0; max-height: 320px; overflow: auto; padding: 12px 14px; --edge: 14px; border-radius: 10px; background: var(--card-2); font: 12px/1.5 ui-monospace, Consolas, monospace; white-space: pre-wrap; word-break: break-word; }
  .said { margin: 10px 0 4px; font-size: 13px; color: var(--ink-faint); }
</style>

<!-- An Add button for a media page: the Windows picker opens, and the chosen files or folders are copied into the
     folder the page reads (addfiles.rs). Originals stay. Clips and screenshots first ask which game they are from. -->
<script lang="ts">
  import Combo from "$lib/ui/Combo.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { inDialog } from "$lib/idle/dialogs";
  import { onPhone } from "$lib/phone";
  import { fade } from "svelte/transition";

  type Added = { copied: number; skipped: number; into: string };
  let { kind, label, games, game = "", onadded }: {
    kind: "movies" | "series" | "anime" | "manga" | "comics" | "clips" | "shots" | "photos"; label: string;
    games?: string[]; game?: string; onadded: () => unknown;
  } = $props();
  let busy = $state(false);
  let asking = $state(false); // the game field is open
  let which = $state("");
  let said = $state("");
  let problem = $state("");
  const here = $derived(!onPhone() || ["clips", "shots", "photos"].includes(kind)); // films and manga are added on the laptop
  const many = (n: number, one: string) => `${n} ${n === 1 ? one : one + "s"}`;

  async function go() {
    if (games && !asking) { which = game; asking = true; return; }
    busy = true; said = ""; problem = "";
    try {
      const got = await inDialog(invoke<Added | null>("media_add_files", { kind, game: games ? which.trim() : "" }));
      asking = false;
      if (got) {
        said = got.copied ? `Copied ${many(got.copied, "file")}.${got.skipped ? ` ${many(got.skipped, "file")} ${got.skipped === 1 ? "was" : "were"} there already.` : ""}` : "Those files are there already.";
        await onadded();
      }
    } catch (e) { problem = String(e); }
    busy = false;
  }
</script>

{#if here}
<span class="add">
  {#if asking}
    <input class="field gm" data-combo="add-games-{kind}" autocomplete="off" bind:value={which} placeholder="Which game?" aria-label="Game the files are from" disabled={busy} />
    <Combo id="add-games-{kind}" options={games ?? []} />
  {/if}
  <button class="btn sm" onclick={go} disabled={busy} aria-busy={busy}>
    {#if busy}Copying…{:else if asking}Choose files{:else}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>{label}{/if}
  </button>
  {#if asking && !busy}<button class="btn sm" onclick={() => (asking = false)}>Cancel</button>{/if}
  {#if said}<span class="said" role="status" in:fade={{ duration: 120 }}>{said}</span>{/if}
  {#if problem}<span class="problem" role="alert">{problem}</span>{/if}
</span>
{/if}

<style>
  .add { display: inline-flex; align-items: center; gap: 8px; flex-wrap: wrap; }
  .add svg { width: 13px; margin-left: -2px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .gm { width: 160px; }
  .said { font-size: 12px; color: var(--ink-faint); }
  .problem { font-size: 12px; color: var(--accent); }
  @media (max-width: 720px) { .gm { flex: 1 1 120px; min-height: 44px; } }
</style>

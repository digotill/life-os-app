<!-- The lock on all that is private (vault.rs), beside what the PIN has opened: the rescue file that has to be saved first, and how many
     things still wait for their lock. Without anything to say it is not there. -->
<script lang="ts">
  import { privateRescueSave, privateState, type Private } from "$lib/media/library";

  let { state: now, onchange, onleft }: { state: Private; onchange: () => unknown; onleft?: (n: number) => void } = $props();
  let busy = $state(false), saved = $state(""), problem = $state(""), left = $state<number>(), why = $state("");
  const waits = $derived(left ?? now.left);

  export async function save() {
    if (busy) return;
    busy = true;
    problem = "";
    try {
      const at = await privateRescueSave();
      if (at) { saved = at; await onchange(); }
    } catch (e) { problem = String(e); }
    busy = false;
  }

  // The number goes down by itself while they are locked.
  $effect(() => {
    if (!now.open || now.lock !== "on") return;
    const look = async () => { const s = await privateState().catch(() => null); if (s?.open) { left = s.left; why = s.why; onleft?.(left); } };
    const t = setInterval(() => { if (!document.hidden && waits > 0) look(); }, 2000);
    look();
    return () => clearInterval(t);
  });
</script>

{#if now.lock === "off" && !saved}
  <section class="card rise" aria-label="Rescue file">
    <h2>Encrypt all that is private</h2>
    <p>For now the PIN only hides it. Save one small rescue file, then your private photos, clips and documents are encrypted. You need the file only if the laptop is gone or you forget the PIN.</p>
    <button class="btn pri" disabled={busy} onclick={save}>Save the rescue file</button>
    {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
  </section>
{:else if saved}
  <section class="card rise" role="status">
    <h2>The rescue file is saved</h2>
    <p class="at">{saved}</p>
    <p>Send it to your phone, then delete it here. Anyone who has it can open everything.</p>
    <button class="btn" onclick={() => (saved = "")}>OK</button>
  </section>
{:else if problem}<p class="line bad" role="alert">{problem}</p>{/if}
{#if now.lock === "on" && waits > 0}<p class="line" role="status">{waits.toLocaleString("en-GB")} still {waits === 1 ? "waits" : "wait"} to be encrypted. {why}</p>{/if}

<style>
  section { display: grid; justify-items: start; gap: 8px; max-width: 640px; margin-bottom: 16px; padding: 20px 22px; }
  h2 { margin: 0; font-size: 18px; font-weight: 700; letter-spacing: -0.01em; text-transform: none; color: var(--ink); }
  p { margin: 0; font-size: 15px; color: var(--ink-soft); }
  .at { overflow-wrap: anywhere; color: var(--ink); }
  .btn { margin-top: 6px; }
  .line { margin: 0 0 14px; }
  .bad { color: var(--bad); }
</style>

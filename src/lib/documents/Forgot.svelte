<!-- A new PIN by the rescue file: the PIN is forgotten, or this is another laptop (vault.rs). -->
<script lang="ts">
  import { privateRescueUse } from "$lib/media/library";

  let { lost, onopen, onback }: { /** no PIN helps here */ lost: boolean; onopen: () => unknown; onback: () => void } = $props();
  let pin = $state(""), again = $state(""), problem = $state(""), busy = $state(false);
  export const clear = () => { pin = again = ""; };
  async function use(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    problem = "";
    if (pin !== again) { problem = "The two PINs are not the same."; return; }
    busy = true;
    try { if (await privateRescueUse(pin)) { clear(); await onopen(); } } catch (err) { problem = String(err); }
    busy = false;
  }
</script>

<form class="card rise" onsubmit={use} aria-label="Use the rescue file">
  <h2>{lost ? "The rescue file opens this" : "Forgot the PIN?"}</h2>
  <p>Choose a new PIN, then the rescue file that you saved.</p>
  <div class="row">
    <!-- svelte-ignore a11y_autofocus -->
    <input class="field" type="password" bind:value={pin} placeholder="New PIN" aria-label="New PIN" autocomplete="off" autofocus />
    <input class="field" type="password" bind:value={again} placeholder="Once more" aria-label="New PIN again" autocomplete="off" />
  </div>
  <div class="row">
    {#if !lost}<button type="button" class="btn" onclick={onback}>Back</button>{/if}
    <button class="btn pri" disabled={busy || pin.length < 4}>Use the rescue file</button>
  </div>
  {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
</form>

<style>
  form { display: grid; grid-template-columns: minmax(0, 1fr); justify-items: center; gap: 6px; max-width: 520px; margin: 5vh auto 0; padding: 34px; text-align: center; }
  h2 { margin: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.015em; text-transform: none; color: var(--ink); }
  p { margin: 0; font-size: 15px; color: var(--ink-soft); }
  .row { display: flex; flex-wrap: wrap; justify-content: center; gap: 10px; width: 100%; margin-top: 12px; }
  input { flex: 1 1 150px; min-width: 0; min-height: 42px; }
  .btn { min-height: 42px; padding-inline: 22px; }
  .bad { margin-top: 8px; color: var(--bad); }
</style>

<!-- The door of Documents: the PIN of the private photos, or the code that he wrote down when this PC has no key for the papers. -->
<script lang="ts">
  import { privateSetPin, privateUnlock } from "$lib/media/library";
  import { here } from "$lib/shell/here";
  import { useCode, type Lock } from "./api";

  let { lock, onopen }: { lock: Lock; onopen: () => unknown } = $props();

  const first = !here()?.quiet; // it locked because the other half of the window changed: the keys stay there
  let pin = $state(""), again = $state(""), code = $state(""), problem = $state(""), busy = $state(false);
  /** The page is shut: what was typed and not sent goes too. */
  export const clear = () => { pin = again = code = ""; };
  async function open(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    problem = "";
    if (!lock.open && !lock.has_pin && pin !== again) { problem = "The two PINs are not the same."; return; }
    busy = true;
    try {
      if (lock.open) await useCode(code);
      else if (lock.has_pin) await privateUnlock(pin);
      else await privateSetPin(null, pin);
      pin = again = code = "";
      await onopen();
    } catch (err) { problem = String(err); }
    busy = false;
  }
</script>

<form class="card door rise" data-tell="Your papers open only with your PIN." onsubmit={open} aria-label="Open Documents">
  <svg class="lock" viewBox="0 0 24 24" aria-hidden="true"><path d="M7 10.4Q12 10.2 17 10.4C18.7 10.4 19.8 11.5 19.9 13.2Q20.1 15.7 19.9 18.2C19.8 19.9 18.7 21 17 21Q12 21.2 7 21C5.3 21 4.2 19.9 4.1 18.2Q3.9 15.7 4.1 13.2C4.2 11.5 5.3 10.4 7 10.4zM7.8 10.2L7.8 7.6C7.8 4.8 9.3 3.1 12 3.1C14.7 3.1 16.2 4.8 16.2 7.6L16.2 10.2" /><path class="in" d="M12 14.2L12 17" /></svg>
  {#if lock.open}
    <h2>Type the code of your documents</h2>
    <p>A new PC, a new Windows or a forgotten PIN needs it once. You wrote it down before the first paper went in.</p>
    <!-- svelte-ignore a11y_autofocus -->
    <div class="row"><input class="field code" bind:value={code} placeholder="ABCD-1234-ABCD-1234-ABCD" aria-label="The code" autocomplete="off" spellcheck="false" autofocus={first} /><button class="btn pri" disabled={busy || code.trim().length < 20}>Open</button></div>
  {:else}
    <h2>{lock.has_pin ? "Documents are locked" : "Set one PIN for all that is private"}</h2>
    <p>{lock.has_pin ? "The PIN of your private photos opens them." : "It opens your documents and your private photos."}</p>
    <div class="row">
      <!-- svelte-ignore a11y_autofocus -->
      <input class="field" type="password" bind:value={pin} placeholder={lock.has_pin ? "PIN" : "New PIN"} aria-label={lock.has_pin ? "PIN" : "New PIN"} autocomplete="off" autofocus={first} />
      {#if !lock.has_pin}<input class="field" type="password" bind:value={again} placeholder="Once more" aria-label="New PIN again" autocomplete="off" />{/if}
      <button class="btn pri" disabled={busy || pin.length < 4}>{lock.has_pin ? "Open" : "Save PIN"}</button>
    </div>
    <p class="tip">A PIN of 8 or more signs is safer.{lock.has_pin ? " You can change it in your private photos." : ""}</p>
  {/if}
  {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
</form>

<style>
  .door { display: grid; justify-items: center; gap: 6px; max-width: 520px; margin: 5vh auto 0; padding: 34px 34px 32px; text-align: center; }
  .lock { width: 52px; margin-bottom: 8px; fill: none; stroke: var(--ink); stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; }
  .in { stroke: var(--accent); stroke-width: 2.4; }
  h2 { margin: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.015em; text-transform: none; color: var(--ink); text-wrap: balance; }
  p { margin: 0; font-size: 15px; color: var(--ink-soft); text-wrap: balance; }
  .row { display: flex; flex-wrap: wrap; justify-content: center; gap: 10px; width: 100%; margin-top: 16px; }
  input { flex: 1 1 150px; min-height: 42px; }
  .code { letter-spacing: 0.04em; text-transform: uppercase; }
  .code::placeholder { letter-spacing: 0; color: var(--ink-faint); }
  .btn { min-height: 42px; padding-inline: 22px; }
  .tip { margin-top: 10px; font-size: 14px; }
  .bad { margin-top: 8px; color: var(--bad); }
</style>

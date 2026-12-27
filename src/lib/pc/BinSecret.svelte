<!-- The private things of the bin: one line with a number, and nothing else before the PIN. Open, it says how to lock them again. -->
<script lang="ts">
  import { privateSetPin, privateState, privateUnlock } from "$lib/media/library";
  import { onBack } from "$lib/ui/back";
  import { many } from "./bin-logic";

  let { count, open, onopen, onlock }: { count: number; open: boolean; /** the PIN was right */ onopen: () => unknown; onlock: () => unknown } = $props();
  let asks = $state(false), set = $state(false), pin = $state(""), again = $state(""), problem = $state(""), busy = $state(false);
  let button = $state<HTMLElement>(), lock = $state<HTMLElement>();
  /** The button that had the focus is gone: the one in its place has it now. */
  const onto = (b: () => HTMLElement | undefined) => requestAnimationFrame(() => { if (document.activeElement === document.body) b()?.focus({ preventScroll: true }); });

  /** The page locks: what was typed and not sent goes too. */
  export const clear = () => { asks = busy = false; pin = again = problem = ""; };
  const away = () => { clear(); requestAnimationFrame(() => button?.focus()); };
  $effect(() => (asks ? onBack(away) : undefined));

  async function ask() {
    problem = "";
    try { set = (await privateState()).has_pin; asks = true; } catch (e) { problem = String(e); }
  }
  async function send(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    problem = "";
    if (!set && pin !== again) { problem = "The two PINs are not the same."; return; }
    busy = true;
    try {
      if (set) await privateUnlock(pin); else await privateSetPin(null, pin);
      clear();
      await onopen();
      onto(() => lock);
    } catch (err) { problem = String(err); }
    busy = false;
  }
</script>

<div class="secret" class:open data-tell="Private things show only after your PIN.">
  <svg viewBox="0 0 24 24" aria-hidden="true"><path d={open ? "M7 10.4Q12 10.2 17 10.4C18.7 10.4 19.8 11.5 19.9 13.2Q20.1 15.7 19.9 18.2C19.8 19.9 18.7 21 17 21Q12 21.2 7 21C5.3 21 4.2 19.9 4.1 18.2Q3.9 15.7 4.1 13.2C4.2 11.5 5.3 10.4 7 10.4zM7.8 10.2L7.8 7.6C7.8 4.8 9.3 3.1 12 3.1C14 3.1 15.4 4.1 16 5.8" : "M7 10.4Q12 10.2 17 10.4C18.7 10.4 19.8 11.5 19.9 13.2Q20.1 15.7 19.9 18.2C19.8 19.9 18.7 21 17 21Q12 21.2 7 21C5.3 21 4.2 19.9 4.1 18.2Q3.9 15.7 4.1 13.2C4.2 11.5 5.3 10.4 7 10.4zM7.8 10.2L7.8 7.6C7.8 4.8 9.3 3.1 12 3.1C14.7 3.1 16.2 4.8 16.2 7.6L16.2 10.2"} /></svg>
  {#if asks && !open}
    <form onsubmit={send} aria-label="Open the private things">
      <!-- svelte-ignore a11y_autofocus -->
      <input class="field" type="password" bind:value={pin} placeholder={set ? "PIN of your private photos" : "New PIN, 4 or more"} aria-label={set ? "PIN" : "New PIN"} autocomplete="off" autofocus />
      {#if !set}<input class="field" type="password" bind:value={again} placeholder="Once more" aria-label="New PIN again" autocomplete="off" />{/if}
      <button class="btn pri sm" disabled={busy || pin.length < 4}>{set ? "Open" : "Save PIN"}</button>
      <button type="button" class="btn sm" onclick={away}>Cancel</button>
      {#if problem}<p class="bad" role="alert">{problem}</p>{/if}
    </form>
  {:else}
    <p><b>{many(count, "private thing")}</b>{#if open}<span>{" "}{count === 1 ? "is" : "are"} open. {count === 1 ? "It locks" : "They lock"} again after 5 minutes, or when you leave this page.</span>{/if}{#if problem}<span class="bad" role="alert"> {problem}</span>{/if}</p>
    {#if open}<button class="btn sm" bind:this={lock} onclick={() => { onlock(); onto(() => button); }}>Lock</button>{:else}<button class="btn sm" bind:this={button} onclick={ask}>Open with PIN</button>{/if}
  {/if}
</div>

<style>
  .secret { display: flex; align-items: center; gap: 12px; min-height: 58px; margin-bottom: 14px; padding: 8px 12px 8px 18px; border-radius: 18px; background: var(--glass-gold); }
  svg { flex: none; width: 22px; fill: none; stroke: var(--ink); stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  p { flex: 1; min-width: 0; margin: 0; font-size: 15px; color: var(--ink-soft); }
  b { color: var(--ink); }
  form { flex: 1; min-width: 0; display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  input { flex: 1 1 180px; max-width: 280px; min-height: 40px; }
  .btn { flex: none; min-height: 38px; }
  .bad { flex: 1 1 100%; font-size: 14px; color: var(--bad); }
  @media (max-width: 720px) { .secret { padding-left: 14px; } input { max-width: none; min-height: 44px; } .btn { min-height: 44px; } }
</style>

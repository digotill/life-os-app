<!-- The card that brings the calendar out of Google: in the view Details of the calendar and on Start here, and on no other page. It stands until the events are in
     Life OS, and then with the counts until it is closed. -->
<script lang="ts">
  import { onPhone } from "$lib/phone";
  import { copyWords, countWords, sharedWords, trouble } from "./copy-words";
  import type { Cal } from "./EventPopover.svelte";
  import { bringIn, closeCard, home, signIn, startEmpty } from "./home.svelte";

  let { why, cals }: { /** why there is no list of calendars, "" when there is one */ why: string; cals: Cal[] } = $props();
  let sure = $state(false);
  const wrong = $derived(trouble(home));
  const readable = $derived(!/^not (set up|signed in)$/.test(why));
</script>

{#snippet lines(all: string[])}<ul>{#each all as l, i (i)}<li>{l}</li>{/each}</ul>{/snippet}

<div class="gate">
  <div class="text scrolls">
    {#if home.own}
      <h2>Life OS keeps your calendar now</h2>
      <p>Every event was compared with Google and is here. Nothing asks Google any more, and a change here does not show there. Your other computer follows when OneDrive is done: change no event there before that.</p>
      <ul class="counts">{#each home.rows as r, i (i)}<li><b>{r.name}</b> {countWords(r)}</li>{/each}</ul>
      <p class="small">The days are from three years ago to three years from now.</p>
      {#if home.notes.length}<p>Not kept as in Google:</p>{@render lines(home.notes)}{/if}
    {:else}
      <h2>Bring your Google Calendar into Life OS</h2>
      {#if wrong.length && !onPhone()}<div class="wrong" role="status"><p>{wrong[0]}</p>{#if wrong.length > 1}{@render lines(wrong.slice(1))}{/if}</div>{/if}
      <p aria-live="polite">{copyWords(why, home, onPhone())}</p>
      {#if !onPhone() && readable && !home.busy}{#each sharedWords(cals) as l (l)}<p>{l}</p>{/each}{/if}
    {/if}
  </div>
  {#if !onPhone()}
    {#if home.own}<button class="btn sm" onclick={closeCard}>Close</button>
    {:else if readable}<button class="btn sm pri" disabled={!!home.busy} onclick={bringIn}>{home.busy === "copy" ? "Bringing it in" : "Bring it in"}</button>
    {:else if why === "not signed in"}<button class="btn sm pri" onclick={signIn}>{home.busy === "sign" ? "Start again" : "Sign in with Google"}</button>
    {:else if home.empty}<button class="btn sm" disabled={!!home.busy} onclick={() => (sure ? startEmpty() : (sure = true))}>{sure ? "Really start empty?" : "Start with an empty calendar"}</button>{/if}
  {/if}
</div>

<style>
  .gate { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 12px 20px; margin: 4px 0 10px; padding: 14px 16px; border-radius: 14px; background: var(--card-2); box-shadow: inset 0 0 0 1px var(--card-line); }
  .text { flex: 1 1 320px; min-width: 0; max-height: max(170px, 28vh); overflow-y: auto; overflow-wrap: anywhere; font-size: 13.5px; line-height: 1.45; color: var(--ink-soft); }
  h2 { margin: 0 0 3px; font-size: 16px; font-weight: 700; color: var(--ink); }
  p { margin: 0; }
  p + p, ul { margin-top: 6px; }
  .wrong { margin-bottom: 6px; }
  ul { margin-bottom: 0; padding-left: 18px; }
  .counts { display: flex; flex-wrap: wrap; gap: 6px; padding: 0; list-style: none; }
  .counts li { padding: 4px 11px; border-radius: 999px; background: var(--hover); font-variant-numeric: tabular-nums; }
  .counts b { margin-right: 4px; color: var(--ink); }
  .small { font-size: 12.5px; }
  .wrong { color: var(--ink); }
  .btn { flex: none; }
</style>

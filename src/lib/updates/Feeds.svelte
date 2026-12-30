<!-- In the window Topics: websites he follows himself. Their newest lines stand under the topics of Updates. -->
<script lang="ts">
  import { onDestroy } from "svelte";
  import { prefs } from "$lib/prefs.svelte";
  import { offerBack, undo } from "$lib/undo.svelte";
  import { feedOf, siteOf } from "./logic";
  import { setFeeds } from "./updates.svelte";

  let text = $state(""), wrong = $state(""), busy = $state(false);
  async function save(list: string[]) {
    busy = true;
    try { await setFeeds(list); return true; } catch (e) { wrong = String(e); return false; } finally { busy = false; }
  }
  async function add(e: SubmitEvent) {
    e.preventDefault();
    if (busy || !text.trim()) return;
    const got = feedOf(text, prefs.feeds);
    wrong = got.wrong;
    if (!got.wrong && (await save([...prefs.feeds, got.url]))) text = "";
  }
  // The window is left with an address in the field: it is added all the same.
  onDestroy(() => {
    if (!text.trim() || busy) return;
    const got = feedOf(text, prefs.feeds);
    if (got.wrong) undo.problem = `Not added. ${got.wrong}`; else setFeeds([...prefs.feeds, got.url]).catch((e) => (undo.problem = `Not added. ${e}`));
  });
  async function remove(url: string) {
    const was = [...prefs.feeds];
    if (await save(was.filter((f) => f !== url))) offerBack("Removed", siteOf(url), () => setFeeds(was));
  }
</script>

<section id="s-feeds">
  <h3>Websites you follow</h3>
    <form onsubmit={add}>
      <input class="field" aria-label="Address of a website" placeholder="theverge.com" maxlength="500" autocomplete="off" spellcheck="false" bind:value={text} oninput={() => (wrong = "")} />
      <button class="btn sm pri" disabled={busy || !text.trim()}>Add</button>
    </form>
    {#if wrong}<p class="wrong" role="alert">{wrong}</p>{/if}
    {#if prefs.feeds.length}
      <ul>
        {#each prefs.feeds as f (f)}
          <li><span class="site"><b>{siteOf(f)}</b><small>{f}</small></span><button class="btn sm" disabled={busy} aria-label="Remove {siteOf(f)}" onclick={() => remove(f)}>Remove</button></li>
        {/each}
      </ul>
    {/if}
</section>

<style>
  h3 { margin: 24px 0 0; font-size: 14.5px; font-weight: 700; color: var(--ink-soft); }
  form { display: flex; gap: 8px; align-items: center; margin-top: 10px; }
  .field { flex: 1; min-width: 0; }
  .wrong { margin: 6px 0 0; font-size: 13px; color: var(--bad); }
  ul { margin: 8px 0 0; padding: 0; list-style: none; }
  li { display: flex; align-items: center; gap: 12px; min-height: 50px; }
  li + li { border-top: 1px solid var(--card-line); }
  .site { flex: 1; min-width: 0; overflow-wrap: anywhere; }
  b { display: block; font-size: 14.5px; font-weight: 600; }
  small { display: block; font-size: 12.5px; color: var(--ink-soft); }
</style>

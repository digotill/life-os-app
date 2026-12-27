<!-- The key for the picture picker's search, and how many searches of this month are used. The key goes to covers/brave.rs, which seals
     it on this PC. It never comes back to the page. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { seekAgain } from "$lib/media/covers.svelte";
  import Row from "./Row.svelte";

  let { onerror = () => {} }: { onerror?: (e: unknown) => void } = $props();
  let has = $state<{ on: boolean; used: number; of: number }>();
  let typed = $state(""), busy = $state(false), said = $state("");
  const load = () => invoke<typeof has>("cover_key").then((k) => (has = k), () => {});
  load();
  async function put(key: string) {
    if (busy) return;
    busy = true; said = "";
    try { await invoke("cover_key_set", { key }); typed = ""; if (key) seekAgain(); } catch (e) { said = String(e); }
    await load();
    busy = false;
  }
</script>

<Row label="Picture search" help={has?.on ? `${has.used} of ${has.of} this month. The key is saved on this PC, and sealed by Windows.` : "With a free Brave key the picture picker finds pictures of the whole web."}>
  {#snippet detail()}
    {#if has && !has.on}
      <ol>
        <li><button class="link" onclick={() => invoke("open_link", { url: "https://api-dashboard.search.brave.com/app/keys" }).catch(onerror)}>Open the key page</button> of Brave and make an account.</li>
        <li>Take the plan with free searches each month, and make a key.</li>
        <li>Copy the key and paste it here. Life OS stops at {has.of} searches a month, so it stays free.</li>
      </ol>
    {/if}
    {#if said}<p class="bad" role="alert">{said}</p>{/if}
  {/snippet}
  {#if has?.on}
    <button class="btn sm" disabled={busy} onclick={() => put("")}>Take it out</button>
  {:else if has}
    <form onsubmit={(e) => { e.preventDefault(); if (typed.trim()) put(typed); }}>
      <input class="field" type="password" aria-label="Brave key" placeholder="Paste the key" autocomplete="off" spellcheck="false" maxlength="200" bind:value={typed} />
      <button class="btn sm pri" disabled={busy || !typed.trim()}>{busy ? "Asking Brave" : "Save"}</button>
    </form>
  {/if}
</Row>

<style>
  ol { margin: 8px 0 0; padding-left: 24px; font-size: 13px; line-height: 1.6; color: var(--ink-soft); }
  .link { padding: 0; color: var(--ink); font-size: inherit; text-decoration: underline; text-underline-offset: 3px; }
  .bad { margin: 8px 0 0; font-size: 13px; color: var(--accent); }
  form { display: flex; align-items: center; gap: 8px; max-width: 100%; }
  form input { width: 220px; }
  @media (max-width: 720px) {
    .link { padding: 10px 0; margin: -10px 0; }
    form { flex: 1; }
    form input { flex: 1; }
    .btn { min-height: 44px; }
  }
</style>

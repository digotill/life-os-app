<!-- A free key, asked for where it is missed: a press opens the steps and the field. The Rust side seals it on this PC, and it never comes back
     to the page. A paired phone can't save one. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onPhone } from "$lib/phone";
  import { seekAgain } from "./covers.svelte";
  import { forget } from "./where.svelte";

  let { of, ondone }: { of: "tmdb" | "brave"; /** the key is saved: ask again */ ondone: () => void } = $props();
  const K = $derived({
    tmdb: { name: "TMDB", save: "services_key_set", page: "https://www.themoviedb.org/settings/api", how: "Make a free account, ask for a key for your own use, and copy the API key." },
    brave: { name: "Brave", save: "cover_key_set", page: "https://api-dashboard.search.brave.com/app/keys", how: "Make an account, take the plan with free searches, and copy the key. Life OS stops before it costs anything." },
  }[of]);

  let open = $state(false), typed = $state(""), busy = $state(false), said = $state("");
  async function put(e: SubmitEvent) {
    e.preventDefault();
    if (busy || !typed.trim()) return;
    busy = true; said = "";
    try { await invoke(K.save, { key: typed }); typed = ""; open = false; forget(); seekAgain(); ondone(); } catch (err) { said = String(err); }
    busy = false;
  }
</script>

{#if onPhone()}<span>Add it on the laptop.</span>
{:else if !open}<button type="button" class="link" onclick={() => (open = true)}>Get the free key</button>
{:else}
  <div class="ask">
    <p>{K.how} <button type="button" class="link" onclick={() => invoke("open_link", { url: K.page }).catch((e) => (said = String(e)))}>Open the key page</button></p>
    <form onsubmit={put}>
      <input class="field" type="password" aria-label="{K.name} key" placeholder="Paste the key" autocomplete="off" spellcheck="false" maxlength="1300" bind:value={typed} />
      <button class="btn sm pri" disabled={busy || !typed.trim()}>{busy ? `Asking ${K.name}` : "Save"}</button>
    </form>
    {#if said}<p class="bad" role="alert">{said}</p>{/if}
    {#if of === "tmdb"}<p>This product uses the TMDB API but is not endorsed or certified by TMDB.</p>{/if}
  </div>
{/if}

<style>
  .link { padding: 0; color: var(--ink); font-size: inherit; text-decoration: underline; text-underline-offset: 3px; }
  .ask { display: grid; gap: 8px; margin-top: 8px; }
  p { margin: 0; font-size: 13px; line-height: 1.5; color: var(--ink-soft); }
  .bad { color: var(--accent); }
  form { display: flex; align-items: center; gap: 8px; max-width: 100%; }
  form input { flex: 0 1 220px; min-width: 0; }
  @media (max-width: 720px) { .link { padding: 12px 0; margin: -12px 0; } }
</style>

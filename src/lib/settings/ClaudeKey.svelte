<!-- The key for Claude, and what each feature used this month. The key goes to claude/key.rs, which seals it on this PC. It never comes
     back to the page. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { money, total, type Used } from "$lib/claude";
  import Row from "./Row.svelte";

  let { onerror = () => {} }: { onerror?: (e: unknown) => void } = $props();
  let has = $state<{ on: boolean; month: Used[] }>();
  let typed = $state(""), busy = $state(""), said = $state(""), bad = $state(false);
  const load = () => invoke<typeof has>("claude_key").then((k) => (has = k), onerror);
  load();
  async function put(key: string) {
    if (busy) return;
    busy = "put"; said = "";
    try { await invoke("claude_key_set", { key }); typed = ""; } catch (e) { bad = true; said = String(e); key = ""; }
    await load();
    busy = "";
    if (key) check(); // a wrong key shows at once
  }
  async function check() {
    if (busy) return;
    busy = "check"; said = "";
    try { said = await invoke<string>("claude_key_check"); bad = false; } catch (e) { said = String(e); bad = true; }
    await load();
    busy = "";
  }
</script>

<Row id="s-key" label="Key for Claude" help={has?.on ? "The key is saved on this PC, and sealed by Windows." : "Jarvis, For you, Updates and the lessons ask Claude with a key of your own."}>
  {#snippet detail()}
    {#if has && !has.on}
      <ol>
        <li><button class="link" onclick={() => invoke("open_link", { url: "https://platform.claude.com/keys/api-keys" }).catch(onerror)}>Open platform.claude.com, API keys</button> and make a key for one workspace.</li>
        <li>Paste it here, and nowhere else. Life OS never shows it again.</li>
      </ol>
    {/if}
    {#if said}<p class:bad role={bad ? "alert" : "status"}>{said}</p>{/if}
  {/snippet}
  {#if has?.on}
    <button class="btn sm" disabled={!!busy} onclick={check}>{busy === "check" ? "Asking Claude" : "Check"}</button>
    <button class="btn sm" disabled={!!busy} onclick={() => put("")}>Take out</button>
  {:else if has}
    <form onsubmit={(e) => { e.preventDefault(); if (typed.trim()) put(typed); }}>
      <input class="field" type="password" aria-label="Key for Claude" placeholder="Paste the key" autocomplete="off" spellcheck="false" maxlength="420" bind:value={typed} />
      <button class="btn sm pri" disabled={!!busy || !typed.trim()}>Save</button>
    </form>
  {/if}
</Row>
{#if has?.month.length}
  <div class="used">
    <p>This month {money(total(has.month))}, counted from Claude's answers. The bill is on platform.claude.com.</p>
    <ul>
      {#each has.month as l (l.name)}<li><span>{l.name === "Make" ? "Tools" : l.name}</span><span>{l.asks} {l.asks === 1 ? "answer" : "answers"}</span><span>{money(l.dollars)}</span></li>{/each}
    </ul>
  </div>
{/if}

<style>
  ol { margin: 8px 0 0; padding-left: 24px; font-size: 13px; line-height: 1.6; color: var(--ink-soft); }
  .link { padding: 0; color: var(--ink); font-size: inherit; text-decoration: underline; text-underline-offset: 3px; }
  p { margin: 8px 0 0; font-size: 13px; color: var(--ink-soft); }
  .bad { color: var(--accent); }
  form { display: flex; align-items: center; gap: 8px; max-width: 100%; }
  form input { width: 220px; }
  .used { padding-bottom: 14px; font-variant-numeric: tabular-nums; }
  .used p { margin: 0; line-height: 1.4; }
  ul { display: grid; grid-template-columns: max-content max-content max-content; gap: 2px 24px; margin: 6px 0 0; padding: 0; list-style: none; font-size: 13px; color: var(--ink-soft); }
  ul li { display: grid; grid-template-columns: subgrid; grid-column: 1 / -1; }
  ul li span:first-child { color: var(--ink); }
  ul li span:not(:first-child) { text-align: right; }
  @media (max-width: 720px) {
    .link { padding: 10px 0; margin: -10px 0; text-align: left; }
    form { flex: 1; }
    form input { flex: 1; }
    .btn { min-height: 44px; }
    ul { grid-template-columns: 1fr max-content max-content; column-gap: 16px; }
  }
</style>

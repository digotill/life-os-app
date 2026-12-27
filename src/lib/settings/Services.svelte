<!-- What the user has to watch and read with: ticked here, free ones first, for the country they are in. The TMDB key goes to services.rs,
     which seals it on this PC. It never comes back to the page. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onPhone } from "$lib/phone";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { country, forget, openInfo } from "$lib/media/where.svelte";
  import { countryOf, offered, type Service } from "$lib/media/where-logic";
  import PictureSearch from "./PictureSearch.svelte";
  import Row from "./Row.svelte";
  import Select from "$lib/ui/Select.svelte";
  import { COUNTRIES, landOf } from "$lib/updates/countries";

  let { onerror = () => {} }: { onerror?: (e: unknown) => void } = $props();
  const here = $derived(country()), zone = Intl.DateTimeFormat().resolvedOptions().timeZone;
  const groups = $derived((["watch", "read"] as const).flatMap((page) => {
    const all = offered(page, here), what = page === "watch" ? "To watch" : "To read";
    return [{ name: `${what}, free`, list: all.filter((s) => s.free) }, { name: `${what}, paid`, list: all.filter((s) => !s.free) }];
  }));
  const flip = (s: Service, on: boolean) => setPref("services", on ? [...prefs.services, s.id] : prefs.services.filter((x) => x !== s.id)).catch(onerror);

  let saved = $state<boolean>();
  let typed = $state(""), busy = $state(false), said = $state("");
  const load = () => invoke<boolean>("services_key").then((on) => (saved = on), () => {});
  if (!onPhone()) load();
  async function put(key: string) {
    if (busy) return;
    busy = true; said = "";
    try { await invoke("services_key_set", { key }); typed = ""; forget(); await load(); } catch (e) { said = String(e); }
    busy = false;
  }
</script>

<Row label="Country" help="What a service shows depends on it. Auto goes by the clock: {landOf(countryOf("auto", zone))} now.">
  <Select label="Country" options={[{ value: "auto", label: "Auto" }, ...COUNTRIES.map((c) => ({ value: c.id, label: c.label }))]} value={prefs.country} onchange={(v) => setPref("country", v).catch(onerror)} />
</Row>
<div class="mine">
  <p class="help">Tick what you have. The button on a title opens these first.</p>
  {#each groups as g (g.name)}
    <fieldset>
      <legend>{g.name}</legend>
      <div class="list">
        {#each g.list as s (s.id)}
          <label><input type="checkbox" checked={prefs.services.includes(s.id)} onchange={(e) => flip(s, e.currentTarget.checked)} /><span>{s.name}{#if s.note}<small>{s.note}</small>{/if}</span></label>
        {/each}
      </div>
    </fieldset>
  {/each}
</div>
{#if !onPhone()}
  <Row label="TMDB key" help={saved ? "Saved on this PC, and sealed by Windows. Films and series know who has them." : "Films and series need it to know who has them. Anime and manga do not. It is free."}>
    {#snippet detail()}
      {#if saved === false}
        <ol>
          <li>Make a free account at TMDB and press the link in its email.</li>
          <li><button class="link" onclick={() => openInfo("https://www.themoviedb.org/settings/api").catch(onerror)}>Open the key page</button>, and ask for a key for your own use.</li>
          <li>Copy the API key and paste it here.</li>
        </ol>
      {/if}
      {#if said}<p class="bad" role="alert">{said}</p>{/if}
      <p class="credit">Who has a film or series comes from TMDB and JustWatch. This product uses the TMDB API but is not endorsed or certified by TMDB.</p>
    {/snippet}
    {#if saved}
      <button class="btn sm" disabled={busy} onclick={() => put("")}>Take it out</button>
    {:else if saved === false}
      <form onsubmit={(e) => { e.preventDefault(); if (typed.trim()) put(typed); }}>
        <input class="field" type="password" aria-label="TMDB key" placeholder="Paste the key" autocomplete="off" spellcheck="false" maxlength="1300" bind:value={typed} />
        <button class="btn sm pri" disabled={busy || !typed.trim()}>{busy ? "Asking TMDB" : "Save"}</button>
      </form>
    {/if}
  </Row>
  <PictureSearch {onerror} />
{/if}

<style>
  .mine { position: relative; padding: 14px 18px 16px; border-top: 1px solid var(--card-line); }
  .help { margin: 0; font-size: 12px; color: var(--ink-soft); }
  fieldset { margin: 14px 0 0; padding: 0; border: 0; }
  legend { padding: 0; font-size: 13px; font-weight: 600; color: var(--ink-soft); }
  .list { display: grid; grid-template-columns: repeat(auto-fill, minmax(190px, 1fr)); gap: 4px 14px; margin-top: 4px; }
  label { display: flex; align-items: center; gap: 10px; min-height: 40px; font-size: 14px; font-weight: 550; cursor: pointer; }
  label input { flex: none; width: 18px; height: 18px; margin: 0; accent-color: var(--accent); }
  small { display: block; font-size: 12px; font-weight: 400; color: var(--ink-soft); }
  ol { margin: 8px 0 0; padding-left: 24px; font-size: 13px; line-height: 1.6; color: var(--ink-soft); }
  .link { padding: 0; color: var(--ink); font-size: inherit; text-decoration: underline; text-underline-offset: 3px; }
  .credit { margin: 8px 0 0; font-size: 12px; color: var(--ink-soft); }
  .bad { margin: 8px 0 0; font-size: 13px; color: var(--accent); }
  form { display: flex; align-items: center; gap: 8px; max-width: 100%; }
  form input { width: 220px; }
  @media (max-width: 720px) {
    .mine { padding: 14px 14px 12px; }
    .list { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    label { min-height: 48px; }
    label input { width: 20px; height: 20px; }
    .link { padding: 10px 0; margin: -10px 0; }
    form { flex: 1; }
    form input { flex: 1; }
    .btn { min-height: 44px; }
  }
</style>

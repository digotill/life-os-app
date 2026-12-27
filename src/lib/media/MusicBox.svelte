<!-- The small window of Music: a link with its name, a new name for a tile, or the search for a station. What is typed stays when a save fails. -->
<script module lang="ts">
  import type { Link } from "./mine.svelte";
  import type { Station } from "./own.svelte";
  export type Ask = { what: "link" } | { what: "station" } | { what: "name"; of: Link | Station; kind: "links" | "stations" };
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { invoke } from "@tauri-apps/api/core";
  import Segmented from "$lib/settings/Segmented.svelte";
  import { onBack } from "$lib/ui/back";
  import { many } from "./channels-logic";
  import { dialog } from "./dialog";
  import { mine } from "./mine.svelte";
  import { portal } from "./portal";

  type Found = { name: string; url: string; country: string; kind: string; rate: number };
  type By = "name" | "country" | "kind";
  let { ask, back, onclose }: { ask: Ask; /** what has the focus again at the end */ back: () => HTMLElement | null | undefined; onclose: () => void } = $props();
  $effect(() => onBack(onclose));

  let name = $state(untrack(() => (ask.what === "name" ? ask.of.name : ""))), link = $state(""), problem = $state(""), wrong = $state<"" | "link" | "name">("");
  let busy = $state(false);
  let first = $state<HTMLInputElement>(), second = $state<HTMLInputElement>();

  async function save(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    problem = wrong = "";
    if (ask.what === "link" && !link.trim()) { problem = "Paste the link of a playlist, an album or a song."; wrong = "link"; first?.focus(); return; }
    if (!name.trim()) { problem = "Give it a name."; wrong = "name"; second?.focus(); return; }
    if (ask.what === "name" && name.trim() === ask.of.name) return onclose();
    busy = true;
    try {
      if (ask.what === "name") { if (!(await mine.rename(ask.of.url, ask.kind, name))) throw mine.problem || "The file changed. Try again."; }
      else { await invoke("music_start_add", { name, url: link }); await mine.loadLists(true); }
      onclose();
    } catch (x) {
      problem = String(x); mine.problem = "";
      if (/link/i.test(problem)) { wrong = "link"; first?.focus(); }
    }
    busy = false;
  }

  // ---- Stations ----

  let q = $state(""), by = $state<By>("name");
  let found = $state.raw<{ list: Found[]; mute: number }>(), sought = $state("");
  let shown = $state(20);
  let asks = 0;
  const had = $derived(new Set(mine.lists?.stations.map((s) => s.url)));
  let adding = $state<Record<string, true>>({});
  async function seek(e?: Event) {
    e?.preventDefault();
    const text = q.trim(), n = ++asks;
    problem = "";
    if (text.length < 2) { problem = "Write 2 letters or more."; first?.focus(); return; }
    busy = true;
    try {
      const r = await invoke<{ list: Found[]; mute: number }>("music_radio_find", { text, by });
      if (n === asks) { found = r; sought = text; shown = 20; }
    } catch (x) { if (n === asks) problem = String(x); }
    if (n === asks) busy = false;
  }
  async function keep(f: Found) {
    if (adding[f.url] || had.has(f.url)) return;
    adding[f.url] = true;
    problem = "";
    try { await invoke("music_station_add", { name: f.name, url: f.url, country: f.country, kind: f.kind }); await mine.loadLists(); } catch (x) { problem = String(x); }
    delete adding[f.url];
  }
  const T = $derived(ask.what === "link" ? "Add a link" : ask.what === "station" ? "Find a station" : "Rename");
  const HOW = { name: "Harbour FM", country: "Portugal", kind: "jazz" };
  const key = (e: KeyboardEvent) => { if (e.key === "Escape" && !e.defaultPrevented) { e.preventDefault(); e.stopPropagation(); onclose(); } };
</script>

<svelte:window onkeydowncapture={key} />

<div class="scrim" use:portal transition:fade={{ duration: 140 }} role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="panel scrolls whole float" class:tall={ask.what === "station"} role="dialog" aria-modal="true" aria-label={T} use:dialog={back} in:scale={{ start: 0.97, duration: 180 }}>
    <header><h2>{T}</h2><button class="btn sm" onclick={onclose}>Close</button></header>
    {#if ask.what === "station"}
      <Segmented label="Find by" options={[{ v: "name", label: "Name" }, { v: "country", label: "Country" }, { v: "kind", label: "Kind" }]} value={by} onchange={(v: By) => { by = v; if (q.trim().length > 1) seek(); }} />
      <form onsubmit={seek}>
        <!-- svelte-ignore a11y_autofocus -->
        <input class="field" autofocus bind:this={first} bind:value={q} placeholder={HOW[by]} aria-label="{{ name: "Name", country: "Country", kind: "Kind" }[by]} of the station" maxlength="60" autocomplete="off" spellcheck="false" enterkeyhint="search" />
        <button class="btn pri">Find</button>
      </form>
      <p class="say" class:bad={problem} role="status">{#if problem}{problem}{:else if busy}Looking on Radio Browser…{:else if !found}Radio Browser is an open list. It gets the words you type, nothing else.
        {:else if !found.list.length}{found.mute ? `${many(found.mute, "station")} fit, and none of them can play here.` : `No station matches "${sought}".`}{:else}{many(found.list.length, "station")} for "{sought}".{found.mute ? ` ${found.mute} more cannot play here.` : ""}{/if}</p>
      <div class="list" aria-busy={busy}>
        {#each found?.list.slice(0, shown) ?? [] as f (f.url)}
          <div class="row" class:old={busy}>
            <span class="text"><b>{f.name}</b><small>{[f.country, f.kind].filter(Boolean).join(", ")}</small></span>
            <button class="btn sm" disabled={had.has(f.url) || adding[f.url]} aria-label="{had.has(f.url) ? "Kept" : "Keep"}: {f.name}" onclick={() => keep(f)}>{had.has(f.url) ? "Kept" : "Keep"}</button>
          </div>
        {/each}
        {#if (found?.list.length ?? 0) > shown}<button class="btn sm all" onclick={() => (shown = 80)}>Show all {found!.list.length}</button>{/if}
      </div>
    {:else}
      <form class="two" onsubmit={save}>
        {#if ask.what === "link"}
          <!-- svelte-ignore a11y_autofocus -->
          <label>Link<input class="field" autofocus bind:this={first} bind:value={link} placeholder="https://open.spotify.com/playlist/…" aria-invalid={wrong === "link"} aria-describedby="music-box-say" maxlength="500" autocomplete="off" autocapitalize="none" spellcheck="false" enterkeyhint="next" /></label>
        {/if}
        <!-- svelte-ignore a11y_autofocus -->
        <label>Name<input class="field" autofocus={ask.what === "name"} onfocus={(e) => ask.what === "name" && e.currentTarget.select()} bind:this={second} bind:value={name} placeholder="Morning run" aria-invalid={wrong === "name"} aria-describedby="music-box-say" maxlength="80" autocomplete="off" enterkeyhint="done" /></label>
        <div class="end"><p id="music-box-say" class="say" class:bad={problem} role="status">{problem || (ask.what === "link" ? "From Spotify, YouTube Music or another service. It opens there." : "")}</p><button class="btn pri">{ask.what === "link" ? "Add link" : "Save name"}</button></div>
      </form>
    {/if}
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; display: grid; place-items: start center; --from: 14vh; padding-top: 14vh; }
  .panel { width: min(520px, calc(100vw - 64px)); max-height: calc(86vh - 32px); padding: 22px 26px; --edge: 26px; overflow-y: auto; overscroll-behavior: contain; border-radius: 22px; }
  .tall { height: 560px; }
  header { display: flex; align-items: center; gap: 12px; margin-bottom: 14px; }
  h2 { flex: 1; margin: 0; font-size: 24px; font-weight: 700; letter-spacing: -0.02em; }
  form { display: flex; gap: 10px; margin-top: 12px; }
  form.two { display: grid; gap: 14px; margin: 0; }
  label { display: grid; gap: 5px; font-size: 14px; font-weight: 600; }
  input { flex: 1; width: 100%; min-height: 42px; padding: 6px 16px; border-radius: 999px; font-weight: 400; }
  .end { display: flex; align-items: center; gap: 14px; }
  .end .btn { flex: none; min-height: 42px; }
  .say { flex: 1; min-height: 40px; margin: 0; padding: 10px 0; font-size: 14px; line-height: 1.4; color: var(--ink-soft); overflow-wrap: anywhere; }
  .say.bad { color: var(--accent); }
  .row { display: flex; align-items: center; gap: 14px; min-height: 56px; padding: 6px 0; transition: opacity 160ms var(--ease-out); }
  .row + .row { border-top: 1px solid var(--card-line); }
  .row.old { opacity: 0.5; }
  .row .btn { flex: none; min-width: 62px; }
  .text { flex: 1; min-width: 0; display: grid; gap: 1px; }
  .text b { font-weight: 650; overflow-wrap: anywhere; }
  .text small { font-size: 13px; color: var(--ink-soft); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .all { margin-top: 10px; }
  @media (max-width: 720px) {
    .scrim { place-items: end stretch; padding-top: 0; }
    .panel { width: 100%; max-height: calc(100dvh - 48px); padding: 20px 16px max(20px, env(safe-area-inset-bottom, 0px)); --edge: 16px; border-radius: 28px 28px 0 0; }
    input { min-height: 46px; font-size: 16px; }
    .panel :global(.btn) { min-height: 44px; }
  }
</style>

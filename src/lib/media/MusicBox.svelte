<!-- The small window of Music: a new playlist, by its name or by a link; a new name; the folders with songs; and which playlists come out of
     the file from Spotify. What is typed stays when a save fails. -->
<script module lang="ts">
  import type { Brought } from "./mine.svelte";
  import type { Track } from "./playlist-logic";
  export type Ask =
    | { what: "new"; /** these go into it */ songs?: Track[]; /** the cursor begins in the link */ link?: boolean }
    | { what: "name"; name: string; /** gives false when it was not saved */ save: (name: string) => Promise<unknown> }
    | { what: "folders" }
    | { what: "spotify"; found: Brought[] };
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { fade, scale } from "svelte/transition";
  import { invoke } from "@tauri-apps/api/core";
  import { inDialog } from "$lib/idle/dialogs";
  import { onPhone } from "$lib/phone";
  import { onBack } from "$lib/ui/back";
  import { many } from "./channels-logic";
  import { dialog } from "./dialog";
  import { mine } from "./mine.svelte";
  import MusicFolders from "./MusicFolders.svelte";
  import { linkKind } from "./playlist-logic";
  import { portal } from "./portal";

  let { ask = $bindable(), back, onmade, onclose }: { ask: Ask; /** what has the focus again at the end */ back: () => HTMLElement | null | undefined; /** a playlist was made: its id */ onmade: (id: string) => void; onclose: () => void } = $props();
  $effect(() => onBack(onclose));

  const laptop = !onPhone();
  let name = $state(untrack(() => (ask.what === "name" ? ask.name : ""))), link = $state(""), problem = $state(""), wrong = $state<"" | "link" | "name">("");
  let busy = $state(false), gone = false;
  $effect(() => () => { gone = true; });
  let first = $state<HTMLInputElement>(), second = $state<HTMLInputElement>();
  const kind = $derived(linkKind(link));
  const plain = $derived(ask.what === "new" && !ask.songs), byLink = untrack(() => ask.what === "new" && !!ask.link);

  const refuse = (why: string, where: "" | "link" | "name" = "") => { problem = why; wrong = where; ({ link: second, name: first, "": undefined })[where]?.focus(); };
  async function save(e: SubmitEvent) {
    e.preventDefault();
    if (busy) return;
    problem = wrong = "";
    if (ask.what === "name") {
      if (!name.trim()) return refuse("Give it a name.", "name");
      if (name.trim() === ask.name) return onclose();
      busy = true;
      if (await ask.save(name)) onclose(); else { refuse(mine.problem || "The file changed. Try again."); mine.problem = ""; }
      busy = false;
      return;
    }
    if (ask.what !== "new") return;
    if (link.trim() && !kind) return refuse("That is not a link. It begins with https://", "link");
    if (kind !== "youtube" && !name.trim()) return refuse(kind ? "Give the link a name." : "Give it a name.", "name");
    busy = true;
    try {
      if (kind === "youtube") {
        const got = await invoke<Brought>("music_link_look", { url: link });
        if (gone) return; // closed while YouTube was asked: nothing is made
        await made(name.trim() || got.name || "Playlist", got.songs, got.from);
      } else if (kind) { await invoke("music_start_add", { name, url: link }); await mine.loadLists(true); onclose(); }
      else await made(name, ask.songs ?? [], "");
    } catch (x) { refuse(String(x), /name/i.test(String(x)) ? "name" : link.trim() ? "link" : ""); }
    busy = false;
  }
  async function made(name: string, songs: Track[], from: string) {
    const id = await mine.make(name, songs, from);
    if (id === undefined) { const why = mine.problem; mine.problem = ""; throw why; }
    onclose();
    onmade(id);
  }

  // ---- The file from Spotify ----

  let off = $state<Record<number, true>>({});
  const picked = $derived(ask.what === "spotify" ? ask.found.filter((_, i) => !off[i]) : []);
  async function file() {
    if (busy) return;
    busy = true; problem = wrong = "";
    try { const found = await inDialog(invoke<Brought[]>("music_spotify_file")); if (found.length) ask = { what: "spotify", found }; } catch (x) { problem = String(x); }
    busy = false;
  }
  async function bring() {
    if (busy || !picked.length) return;
    busy = true; problem = "";
    if (await mine.makeAll(picked)) onclose(); else { problem = mine.problem; mine.problem = ""; }
    busy = false;
  }
  const open = (url: string) => invoke("music_open", { url }).catch((x) => (problem = String(x)));

  const T = $derived(({ new: "New playlist", name: "Rename", folders: "Folders with songs", spotify: "From Spotify" })[ask.what]);
  const does = $derived(ask.what === "name" ? "Save name" : kind === "youtube" ? "Bring in the songs" : kind ? "Keep the link" : "Make playlist");
  const key = (e: KeyboardEvent) => { if (e.key === "Escape" && !e.defaultPrevented) { e.preventDefault(); e.stopPropagation(); onclose(); } };
</script>

<svelte:window onkeydowncapture={key} />

<div class="scrim" use:portal transition:fade={{ duration: 140 }} role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="panel scrolls whole float" role="dialog" aria-modal="true" aria-label={T} use:dialog={back} in:scale={{ start: 0.97, duration: 180 }}>
    <header><h2>{T}</h2><button class="btn sm" onclick={onclose}>Close</button></header>
    {#if ask.what === "folders"}<MusicFolders />
    {:else if ask.what === "spotify"}
      <ul>
        {#each ask.found as b, i (i)}
          <li><label><input type="checkbox" checked={!off[i]} onchange={() => { if (off[i]) delete off[i]; else off[i] = true; }} /><b>{b.name}</b><small>{many(b.songs.length, "song")}</small></label></li>
        {/each}
      </ul>
      <div class="end"><p class="say" class:bad={problem} role="status">{problem}</p><button class="btn pri" disabled={busy || !picked.length} onclick={bring}>{busy ? "Adding…" : `Add ${many(picked.length, "playlist")}`}</button></div>
    {:else}
      <form onsubmit={save} oninput={() => (problem = wrong = "")} aria-busy={busy}>
        <!-- svelte-ignore a11y_autofocus -->
        <label>Name<input class="field" autofocus={!byLink} onfocus={(e) => ask.what === "name" && e.currentTarget.select()} bind:this={first} bind:value={name} placeholder={kind === "youtube" ? "As it is called there" : "Morning run"} aria-invalid={wrong === "name"} aria-describedby="music-box-say" maxlength="80" autocomplete="off" enterkeyhint="done" /></label>
        {#if plain}
          <!-- svelte-ignore a11y_autofocus -->
          <label>Or a link<input class="field" autofocus={byLink} bind:this={second} bind:value={link} placeholder="https://music.youtube.com/playlist?list=…" aria-invalid={wrong === "link"} aria-describedby="music-box-say" maxlength="500" autocomplete="off" autocapitalize="none" spellcheck="false" enterkeyhint="done" /></label>
        {/if}
        {#if kind === "spotify"}
          <div class="how">
            <p>Spotify does not let other apps read a playlist by its link. It does send you a file with all your playlists, within some days.</p>
            {#if laptop}<span><button type="button" class="btn sm" onclick={() => open("https://www.spotify.com/account/privacy/")}>Ask Spotify for it</button><button type="button" class="btn sm" onclick={file}>Choose the file</button></span>{/if}
          </div>
        {/if}
        <div class="end">
          <p id="music-box-say" class="say" class:bad={problem} role="status">{#if problem}{problem}{:else if busy && kind === "youtube"}Reading the list on YouTube…{:else if kind === "youtube"}Your own songs are matched by name.{:else if kind}The link opens there.{/if}</p>
          <button class="btn pri" disabled={busy}>{does}</button>
        </div>
      </form>
      {#if plain && laptop && !kind}<button class="quiet" onclick={file}>I have the file from Spotify</button>{/if}
    {/if}
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; display: grid; place-items: start center; --from: 14vh; padding-top: 14vh; }
  .panel { width: min(520px, calc(100vw - 64px)); max-height: calc(86vh - 32px); padding: 22px 26px; --edge: 26px; overflow-y: auto; overscroll-behavior: contain; border-radius: 22px; }
  header { display: flex; align-items: center; gap: 12px; margin-bottom: 14px; }
  h2 { flex: 1; margin: 0; font-size: 24px; font-weight: 700; letter-spacing: -0.02em; }
  form { display: grid; gap: 14px; }
  form > label { display: grid; gap: 5px; font-size: 14px; font-weight: 600; }
  .field { width: 100%; min-height: 42px; padding: 6px 16px; border-radius: 999px; font-weight: 400; }
  .end { display: flex; align-items: center; gap: 14px; }
  .end .btn { flex: none; min-height: 42px; }
  .say { flex: 1; min-height: 40px; margin: 0; padding: 10px 0; font-size: 14px; line-height: 1.4; color: var(--ink-soft); overflow-wrap: anywhere; }
  .say.bad { color: var(--accent); }
  .how { display: grid; gap: 10px; font-size: 14.5px; line-height: 1.45; }
  .how p { margin: 0; }
  .how span { display: flex; flex-wrap: wrap; gap: 8px; }
  .quiet { min-height: 32px; margin: 2px -10px -8px; padding: 0 10px; border-radius: 999px; font-size: 13.5px; font-weight: 600; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .quiet:hover { background: var(--hover); color: var(--ink); } }
  ul { list-style: none; margin: 0; padding: 0; }
  li + li { border-top: 1px solid var(--card-line); }
  li label { display: flex; align-items: center; gap: 12px; min-height: 46px; cursor: pointer; }
  li b { flex: 1; min-width: 0; font-weight: 650; overflow-wrap: anywhere; }
  li small { flex: none; font-size: 13.5px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  @media (max-width: 720px) {
    .scrim { place-items: end stretch; padding-top: 0; }
    .panel { width: 100%; max-height: calc(100dvh - 48px); padding: 20px 16px max(20px, env(safe-area-inset-bottom, 0px)); --edge: 16px; border-radius: 28px 28px 0 0; }
    .field { min-height: 46px; font-size: 16px; }
    .panel :global(.btn) { min-height: 44px; }
  }
</style>

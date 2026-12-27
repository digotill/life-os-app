<!-- The small window behind each choice of Add. A film, a series, an anime, a manga, a comic or a game is added by its name and goes on
     the plan; AniList and TMDB say which one it is. Files of his own are copied in from here too. A video, and a channel or a playlist,
     are added by their link (AddLink.svelte). -->
<script module lang="ts">
  export type What = "movie" | "series" | "anime" | "manga" | "comic" | "game" | "video" | "channel";
</script>

<script lang="ts">
  import { fade, scale } from "svelte/transition";
  import { onBack } from "$lib/ui/back";
  import { add } from "./api";
  import AddFiles from "./AddFiles.svelte";
  import AddLink from "./AddLink.svelte";
  import Cover from "./Cover.svelte";
  import { dialog } from "./dialog";
  import { planAs } from "./foryou-logic";
  import { listsChanged } from "./lists";
  import { Names } from "./names.svelte";
  import { inPlan } from "./open.svelte";
  import { portal } from "./portal";
  import { about } from "./where-logic";

  let { what, back, load, onclose }: { what: What; /** what has the focus again at the end */ back: () => HTMLElement | null | undefined; /** reads the files of the page again */ load: () => unknown; onclose: () => void } = $props();

  const T = $derived({
    movie: { h: "a", it: "film", ask: "watch", files: "movies", have: "Is it a file on this PC?", btn: "Copy it in" },
    series: { h: "a", it: "series", ask: "watch", files: "series", have: "Are the episodes on this PC? One folder for each show.", btn: "Copy the folder in" },
    anime: { h: "an", it: "anime", ask: "watch", files: "anime", have: "Are the episodes on this PC? One folder for each show.", btn: "Copy the folder in" },
    manga: { h: "a", it: "manga", ask: "read", files: "manga", have: "Are the chapters on this PC? One folder for each series. A chapter is a .cbz file, or a folder of pictures.", btn: "Copy the folder in" },
    comic: { h: "a", it: "comic", ask: "", files: "comics", have: "Are the chapters on this PC? One folder for each series. A chapter is a .cbz file, or a folder of pictures.", btn: "Copy the folder in" },
    game: { h: "a", it: "game", ask: "", files: "", have: "", btn: "" },
    video: { h: "a", it: "video", ask: "", files: "", have: "", btn: "" },
    channel: { h: "a", it: "channel or playlist", ask: "", files: "", have: "", btn: "" },
  }[what] as { h: string; it: string; ask: "watch" | "read" | ""; files: "movies" | "series" | "anime" | "manga" | "comics" | ""; have: string; btn: string });

  const n = new Names(() => T.ask);
  $effect(() => () => n.stop());
  $effect(() => onBack(onclose));
  // The answer has every kind of title: the window shows its own.
  const rows = $derived(n.hits?.rows.filter((f) => f.kind === what) ?? []);
  const typed = $derived(n.q.trim());
  const there = $derived(rows.some((f) => f.name.toLowerCase() === typed.toLowerCase()));
  const on = $derived(inPlan(typed, what));

  /** On the plan under the name he typed: no list knows every comic and game. */
  async function wish() {
    const { file, tag } = planAs(what), title = typed;
    n.problem = "";
    try { await add(file, title, tag); listsChanged(); } catch (e) { n.problem = String(e); }
  }
  const key = (e: KeyboardEvent) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); onclose(); } };
</script>

<svelte:window onkeydowncapture={key} />

<div class="scrim" use:portal transition:fade={{ duration: 140 }} role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="panel scrolls whole float" role="dialog" aria-modal="true" aria-label="Add {T.h} {T.it}" use:dialog={back} in:scale={{ start: 0.97, duration: 180 }}>
    <header><h2>Add {T.h} {T.it}</h2><button class="btn sm" onclick={onclose}>Close</button></header>
    {#if what === "video" || what === "channel"}
      <AddLink {what} />
    {:else}
      <form onsubmit={(e) => { e.preventDefault(); if (n.enough && !T.ask) wish(); else n.typed(0); }}>
        <!-- svelte-ignore a11y_autofocus -->
        <input class="field" autofocus bind:value={n.q} oninput={() => n.typed()} placeholder="Name of the {T.it}" aria-label="Name of the {T.it}" maxlength="100" autocomplete="off" enterkeyhint="search" />
      </form>
      {#if n.problem}<p class="say bad" role="alert">{n.problem}</p>{/if}
      <div class="list" class:asks={!!T.ask} aria-busy={n.busy}>
        {#each rows as f (f.id)}
          {@const have = n.added[f.id] === "yes" || inPlan(f.name, f.kind)}
          <div class="row" class:old={n.busy}>
            <Cover title={f.name} w={40} like={f.kind} art={n.pics[f.id] ?? ""} />
            <span class="text"><b>{f.name}</b><small>{about(f)}</small></span>
            <button class="btn sm" disabled={have || !!n.added[f.id]} aria-label="{have ? "On your plan" : "Add"}: {f.name}" onclick={() => n.add(f)}>{have ? "Planned" : "Add"}</button>
          </div>
        {:else}
          {#if n.busy && T.ask}{#each { length: 3 } as _, i (i)}<div class="row" data-skel aria-hidden="true"><i class="skel pic"></i><span class="text"><i class="skel" style:width="{[52, 66, 44][i]}%"></i><i class="skel" style:width="26%"></i></span></div>{/each}{/if}
        {/each}
        {#if n.enough && !there && !(n.busy && T.ask)}
          <div class="row own"><span class="text"><b>{typed}</b><small>{T.ask && n.hits?.rows.length ? "Just as you typed it" : "Goes on your plan"}</small></span><button class="btn sm" disabled={on} aria-label="{on ? "On your plan" : "Add"}: {typed}, as typed" onclick={wish}>{on ? "Planned" : "Add"}</button></div>
        {:else if !n.enough}<p class="say">{T.ask ? "Type its name. It goes on your plan." : "Type its name and press Enter. It goes on your plan."}</p>{/if}
      </div>
      {#if n.hits?.problem}<p class="say">{n.hits.problem}</p>{/if}
      {#if n.hits?.key && what !== "anime"}<p class="say">Finding films and series needs a free TMDB key. <a href="/settings#s-watch" onclick={onclose}>Get the free key</a></p>{/if}
      {#if T.files}<div class="files"><p>{T.have}</p><AddFiles kind={T.files} label={T.btn} onadded={load} /></div>{/if}
    {/if}
  </div>
</div>

<style>
  .scrim { position: fixed; inset: 0; z-index: 60; display: grid; place-items: start center; --from: 14vh; padding-top: 14vh; }
  .panel { width: min(520px, calc(100vw - 64px)); max-height: calc(86vh - 32px); padding: 22px 26px; --edge: 26px; overflow-y: auto; border-radius: 22px; }
  header { display: flex; align-items: center; gap: 12px; margin-bottom: 14px; }
  h2 { flex: 1; margin: 0; font-size: 24px; font-weight: 700; letter-spacing: -0.02em; }
  input { width: 100%; min-height: 42px; padding: 6px 16px; border-radius: 999px; }
  .list { margin-top: 10px; }
  .list.asks { min-height: calc(3 * 76px); } /* room for three answers, so the window keeps its size while they come */
  .row { display: flex; align-items: center; gap: 14px; min-height: 76px; padding: 8px 0; transition: opacity 160ms var(--ease-out); }
  .row.old { opacity: 0.5; }
  .row.own { min-height: 56px; }
  .text { flex: 1; min-width: 0; display: grid; gap: 2px; }
  .text b { font-weight: 650; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .text small { font-size: 13px; color: var(--ink-soft); }
  .text .skel { height: 11px; margin: 3px 0; border-radius: 999px; }
  .pic { flex: none; width: 40px; height: 60px; border-radius: 6px; }
  .say { margin: 0; padding: 10px 0; font-size: 14px; color: var(--ink-soft); }
  .say.bad { color: var(--accent); }
  .say a { color: var(--ink); text-decoration: underline; text-underline-offset: 3px; }
  .files { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 16px; margin-top: 8px; padding-top: 14px; border-top: 1px solid var(--card-line); }
  .files p { flex: 1 1 220px; margin: 0; font-size: 14px; color: var(--ink-soft); }
  @media (max-width: 720px) {
    .scrim { place-items: end stretch; padding-top: 0; }
    .panel { width: 100%; max-height: calc(100dvh - 48px); padding: 20px 16px max(20px, env(safe-area-inset-bottom, 0px)); --edge: 16px; border-radius: 28px 28px 0 0; }
    input { min-height: 46px; font-size: 16px; }
    .panel :global(.btn) { min-height: 44px; }
  }
</style>

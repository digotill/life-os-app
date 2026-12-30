<!-- The in-app video player. It covers the whole window, both pages and the menu, from the first moment: a film needs the room. Keeps
     where he stopped per file. -->
<script lang="ts">
  import { flushSync, onDestroy, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { leaves } from "$lib/shell/keep.svelte";
  import { intro, url, subs } from "./library";
  import { sponsors } from "./library";
  import { prog, lengths } from "./progress.svelte";
  import { nearEnd, resumeAt, skipEnd } from "./lib-logic";
  import { sponsorAt, type Sponsor } from "./lib-logic";
  import { portal } from "./portal";
  import { dialog, stands } from "./dialog";
  import { comesOut, goesIn } from "./case";
  import { fly, home, type Fly } from "./fly";
  import { Bars } from "./bars.svelte";
  import { convert } from "./convert.svelte";
  import { Sure } from "$lib/sure.svelte";
  import Rename from "./Rename.svelte";
  import VideoBar from "./VideoBar.svelte";
  import { swipeView } from "./swipeview";
  import { onBack } from "$lib/ui/back";
  import { onPhone } from "$lib/phone";
  import { coverScreen } from "$lib/shell/whole.svelte";
  import { invoke } from "@tauri-apps/api/core";

  type Playable = { name: string; sub?: string; path: string; rel: string };
  // `track` is off for clips, which keep no place. Clips can also be copied, renamed, added to an album and hidden.
  // `back` gives what gets the focus when the player closes, for the video that was on last.
  let { items, start = 0, track = true, once = false, onclose, ondelete, onadd, onhide, oncopy, onrename, onedit, onpost, back, said = "" }: { items: Playable[]; start?: number; track?: boolean; /** Delete is one press: Undo brings it back */ once?: boolean; onclose: () => void; ondelete?: (item: Playable) => void; onadd?: (item: Playable) => void; onhide?: (item: Playable) => void; oncopy?: (item: Playable) => void; onedit?: (item: Playable) => void; onpost?: (item: Playable) => void; onrename?: (item: Playable, to: string) => Promise<unknown>; back?: (item: Playable) => HTMLElement | null | undefined; said?: string } = $props();
  let at = 0; // where the video was when its file got a new name
  async function rename(to: string) {
    at = v?.currentTime ?? 0;
    try { await onrename!(cur, to); } catch (e) { at = 0; throw e; }
  }
  const sure = new Sure();
  const del = () => (once ? ondelete!(cur) : sure.hit("del", () => ondelete!(cur)));

  // svelte-ignore state_referenced_locally
  let i = $state(start);
  let v = $state<HTMLVideoElement>(), film = $state<HTMLElement>();
  let full = $state(false);
  let failed = $state(false);
  let saved = 0;
  let wrote = ""; // the line written last: the same one is not written again
  const cur = $derived(items[i]);
  // A library file can be made playable here; once it is, the new mp4 replaces it in the player.
  const src = $derived(convert.fixed(cur.path) ?? cur.path);
  // His place goes to the new file too: it has the same folder and another name.
  const rel = $derived(src === cur.path ? cur.rel : cur.rel.replace(/[^/]*$/, "") + src.split("/").pop());
  const place = () => prog.map[rel] ?? prog.map[cur.rel];
  const fixable = $derived(/^(Movies|Series|Anime|YouTube)\//.test(cur.rel));
  $effect(() => { if (convert.fixed(cur.path)) failed = false; });
  // Full means the whole screen: Windows drops the window's rounded corners and the taskbar. Closing leaves it.
  $effect(() => coverScreen(full));
  onDestroy(() => { if (full) coverScreen(false); });

  // The bars stay while the video stands still, and on a phone held upright, where they do not lie over the film.
  let still = $state(true), foot = $state(0);
  const bars = new Bars(() => { void full; return still || failed || (onPhone() && matchMedia("(orientation: portrait)").matches); });

  // The sound stays as he left it: from one video to the next, and next time. A video starts muted only while this player is open.
  let loud = Math.min(1, Math.max(0.05, Number(localStorage.getItem("lo.volume")) || 1)), quiet = false;
  $effect(() => { if (v) { v.volume = loud; v.muted = quiet; } });
  function heard() {
    if (!v) return;
    loud = v.volume; quiet = v.muted;
    if (loud > 0) localStorage.setItem("lo.volume", String(Math.round(loud * 100) / 100));
  }

  // Subtitles: a `<name>.vtt` saved next to the video. On or off and the size stay between videos.
  let subUrl = $state("");
  let subsOn = $state(localStorage.getItem("lo.subs") !== "off");
  let subSize = $state(Number(localStorage.getItem("lo.subs.size")) || 100);
  $effect(() => {
    const p = src;
    let gone = false, made = "";
    subUrl = "";
    subs(p).then((t) => { if (!gone && t) subUrl = made = URL.createObjectURL(new Blob([t], { type: "text/vtt" })); }).catch(() => {});
    return () => { gone = true; if (made) URL.revokeObjectURL(made); };
  });
  // The intro: a Skip button while it plays. The sound of two episodes is compared on the laptop, so a phone has no button.
  let part = $state<[number, number] | null>(null), now = $state(0);
  $effect(() => {
    const { path, rel } = cur;
    let gone = false;
    part = null;
    if (track && /^(Series|Anime)\//.test(rel) && !onPhone()) intro(path).then((p) => { if (!gone) part = p; }, () => {});
    return () => { gone = true; };
  });
  const inIntro = $derived(!!part && now >= part[0] - 0.5 && now < part[1] - 1);
  // The same for the sponsor of a YouTube video, which other people marked.
  let paid = $state.raw<Sponsor[]>([]);
  $effect(() => {
    const { path, rel } = cur;
    let gone = false;
    paid = [];
    if (track && /^(YouTube|Channels)\//.test(rel) && !onPhone()) sponsors(path).then((l) => { if (!gone) paid = l; }, () => {});
    return () => { gone = true; };
  });
  const ad = $derived(sponsorAt(paid, now, v?.duration ?? 0));
  const skip = () => { const to = ad?.to ?? (inIntro ? part?.[1] : undefined); if (v && to !== undefined) v.currentTime = now = Math.min(to, v.duration || to); };

  const showSubs = () => { if (v) for (const t of v.textTracks) t.mode = subsOn ? "showing" : "hidden"; };
  $effect(() => { subsOn; subUrl; showSubs(); localStorage.setItem("lo.subs", subsOn ? "on" : "off"); });
  $effect(() => localStorage.setItem("lo.subs.size", String(subSize)));
  const size = (d: number) => (subSize = Math.min(200, Math.max(60, subSize + d)));

  /** Saves the place; a finished video starts again from 0. Pausing, going on and closing all ask for it, so the same place is written once. */
  function save(finished = false) {
    if (!track || !v || !rel || !(v.duration > 0)) return;
    finished ||= v.ended;
    const pos = finished ? 0 : Math.floor(v.currentTime), done = finished || !!place()?.done || nearEnd(v.currentTime, v.duration);
    saved = v.currentTime;
    const line = `${rel}|${pos}|${done}`;
    if (line === wrote) return;
    wrote = line;
    prog.set(rel, pos, done);
  }
  function go(n: number) {
    if (n < 0 || n >= items.length) return;
    save(n === i + 1 && !!v && skipEnd(v.currentTime, v.duration));
    failed = false;
    saved = 0;
    i = n;
  }
  // The row of its cover can change with the place that is saved, so the page has that first.
  function close() { save(); if (back) home(back(cur)); else { flushSync(); goesIn(film); } onclose(); }
  /** A clip flies out of its tile and back. A film has none: it comes out of its cover, and black covers the window from the first frame. */
  const outOfTile = (node: HTMLElement, o: Fly) => (back ? fly(node, o) : undefined);
  onDestroy(() => save());
  $effect(() => onBack(close));
  /** Heavy background work waits while a video plays (foryou.rs). */
  const playing = (on: boolean) => { invoke("foryou_playing", { on }).catch(() => {}); };
  onDestroy(() => playing(false));
  // Another page: the video stops by itself, as it is out of the window. The window gets its frame back.
  leaves(() => { save(); playing(false); if (full) { full = false; coverScreen(false); } });

  const seek = (d: number) => v && (v.currentTime = Math.min(Math.max(0, v.currentTime + d), v.duration || 0));
  const toggle = () => v && (v.paused ? v.play().catch(() => {}) : v.pause()); // a second press stops the first; what cannot play comes as `error`;
  const louder = (d: number) => { if (v) { v.volume = loud = Math.min(1, Math.max(0, v.volume + d)); if (d > 0) v.muted = quiet = false; } };
  function onkey(e: KeyboardEvent) {
    if (e.target instanceof HTMLInputElement && e.target.type !== "range") return;
    if (oncopy && (e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "c" && !getSelection()?.toString()) { e.preventDefault(); oncopy(cur); return; }
    if (ondelete && e.key === "Delete") { e.preventDefault(); if (!e.repeat) del(); return; }
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    if (e.key === "Escape") { e.preventDefault(); if (full) full = false; else close(); return; } // the first one leaves the full screen
    if (e.key === " " && e.target instanceof HTMLButtonElement && e.target.tabIndex >= 0) return; // Space on a button he tabbed to presses it
    const key = e.key.length === 1 ? e.key.toLowerCase() : e.key; // Caps Lock changes nothing
    const held: Record<string, () => unknown> = { // a held key goes on
      ArrowLeft: () => seek(-5), ArrowRight: () => seek(5), j: () => seek(-10), l: () => seek(10), ArrowUp: () => louder(0.1), ArrowDown: () => louder(-0.1),
      "+": () => subUrl && size(10), "=": () => subUrl && size(10), "-": () => subUrl && size(-10),
    };
    const once: Record<string, () => unknown> = {
      " ": toggle, k: toggle, m: () => v && (v.muted = !v.muted), c: () => subUrl && (subsOn = !subsOn), f: () => (full = !full), s: skip, n: () => go(i + 1), p: () => go(i - 1),
      Home: () => v && (v.currentTime = 0),
    };
    const run = held[key] ?? once[key];
    if (!run) return;
    e.preventDefault();
    bars.wake();
    if (held[key] || !e.repeat) run();
  }
</script>

<svelte:window onkeydown={onkey} />

<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
<div class="film" bind:this={film} class:calm={bars.calm} data-scheme="dark" style:--foot="{foot}px" use:portal use:stands={!back} use:comesOut={back ? "" : ".stage"} use:dialog={() => back?.(cur)} onpointermove={bars.move} onpointerdown={bars.press} onclickcapture={bars.tap} onfocusin={bars.wake} use:swipeView={{ key: i, can: (d) => !!items[i + d], go: (d) => go(i + d), close, flies: !!back }} use:outOfTile={{ key: i, tile: () => back?.(cur), close }} role="dialog" tabindex="-1" aria-modal="true" aria-label={cur.name}>
  <div class="stage" data-swipe>
    {#key src}
      <!-- svelte-ignore a11y_media_has_caption -->
      <video
        data-flies bind:this={v} src={url(src)} autoplay style:--cue="{subSize}%"
        onloadedmetadata={() => { if (track && v) lengths.set(rel, v.duration); if (track && v) v.currentTime = resumeAt(place(), v.duration); else if (at && v) v.currentTime = at; at = 0; }}
        ondblclick={() => (full = !full)} onvolumechange={heard}
        ontimeupdate={() => { if (!v) return; now = v.currentTime; if (Math.abs(now - saved) >= 10) save(); }}
        onplay={() => { still = false; playing(true); }} onplaying={() => (failed = false)} onpause={() => { still = true; save(); playing(false); }} onended={() => { save(true); if (!film?.querySelector(".ttl input")) go(i + 1); /* not while its name is typed */ }} onerror={() => (failed = true)}
      >{#if subUrl}<track kind="subtitles" srclang="en" label="English" src={subUrl} default={subsOn} onload={showSubs} />{/if}</video>
    {/key}
  </div>
  <header class="bar" bind:this={bars.head} data-tauri-drag-region={full ? "false" : "deep"}>
    <div class="ttl"><span class="name">{#if onrename}{#key cur.path}<Rename name={cur.name} of={cur.path} onrename={rename} />{/key}{:else}{cur.name}{/if}</span>{#if cur.sub}<span class="sub">{cur.sub}</span>{/if}</div>
    <button class="x" aria-label="Close" onclick={close}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
  </header>
  <div class="foot">
    {#if inIntro}<button class="btn skip" data-nohold transition:fade={{ duration: 160 }} onclick={skip}>Skip intro</button>{/if}
    {#if ad}<button class="btn skip" data-nohold transition:fade={{ duration: 160 }} onclick={skip}>Skip sponsor</button>{/if}
    {#if failed}
      <p class="fail" role="alert">
        This video cannot play in Life OS yet.
        {#if fixable && onPhone()}Press Make playable on the laptop first.
        {:else if fixable}
          Make a playable copy. Your original stays.
          {#if convert.working(cur.path)}
            <progress max="100" value={convert.st.current === cur.path ? convert.st.pct : 0} aria-label="Progress"></progress>
            {convert.st.current === cur.path ? `${convert.st.pct}%` : "Waiting"}
            <button class="btn sm" onclick={() => convert.cancel(cur.path)}>Cancel</button>
          {:else}
            <button class="btn sm" onclick={() => convert.start([cur.path])}>Make playable</button>
            {convert.failure(cur.path) ?? convert.problem}
          {/if}
        {/if}
      </p>
    {/if}
    <div class="bar bars" data-nohold bind:this={bars.foot} bind:clientHeight={foot}>
      <VideoBar video={v} />
      <div class="more">
        {#if items.length > 1}
          <button class="btn sm" disabled={i === 0} onclick={() => go(i - 1)}>Previous</button>
          <button class="btn sm" disabled={i === items.length - 1} onclick={() => go(i + 1)}>Next</button>
        {/if}
        <span class="gap"></span>
        {#if subUrl}
          <button class="btn sm" aria-pressed={subsOn} onclick={() => (subsOn = !subsOn)}>{subsOn ? "Subtitles on" : "Subtitles off"}</button>
          <button class="btn sm" disabled={!subsOn || subSize <= 60} aria-label="Smaller subtitles" onclick={() => size(-10)}>A−</button>
          <button class="btn sm" disabled={!subsOn || subSize >= 200} aria-label="Bigger subtitles" onclick={() => size(10)}>A+</button>
        {/if}
        {#if oncopy && !onPhone()}<span class="sub" role="status">{said}</span><button class="btn sm" onclick={() => oncopy(cur)}>Copy</button>{/if}
        {#if onedit}<button class="btn sm" onclick={() => onedit(cur)}>Cut</button>{/if}
        {#if onpost}<button class="btn sm" onclick={() => onpost(cur)}>Post to YouTube</button>{/if}
        {#if onadd}<button class="btn sm" onclick={() => onadd(cur)}>Add to album</button>{/if}
        {#if onhide}<button class="btn sm" onclick={() => onhide(cur)}>Make private</button>{/if}
        {#if ondelete}<button class="btn sm" onclick={del}>{sure.key ? "Sure?" : "Delete"}</button>{/if}
        {#if !onPhone()}<button class="btn sm" aria-pressed={full} onclick={() => (full = !full)}>{full ? "Exit full screen" : "Full screen"}</button>{/if}
      </div>
    </div>
  </div>
</div>

<style>
  .film { position: fixed; inset: 0; z-index: 50; overflow: hidden; color: #fff; background: #000; box-shadow: var(--over) #000; }
  .stage, video { position: absolute; inset: 0; width: 100%; height: 100%; }
  video { object-fit: contain; animation: come 200ms var(--ease-out); }
  @keyframes come { from { opacity: 0; } }
  video::cue { font-size: var(--cue, 100%); background: rgb(0 0 0 / 0.62); }
  /* The lines stand above the bars while they show. */
  .film:not(.calm) video::-webkit-media-text-track-container { transform: translateY(calc(32px - var(--foot))); }

  /* The bars lie on a soft shadow over the film. */
  .bar { transition: opacity 200ms var(--ease-out); }
  .calm { cursor: none; }
  .calm .bar { opacity: 0; pointer-events: none; }
  header { position: absolute; z-index: 2; inset: 0 0 auto; display: flex; align-items: flex-start; gap: 12px; padding: 14px 16px 44px 20px; background: linear-gradient(rgb(0 0 0 / 0.72), transparent); }
  .ttl { flex: 1; min-width: 0; display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 10px; padding-top: 8px; }
  .name { min-width: 0; font-size: 17px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sub, .film :global(.t) { color: rgb(255 255 255 / 0.82); }
  .sub { font-size: 12px; white-space: nowrap; }
  .x { flex: none; display: grid; place-items: center; width: 44px; height: 44px; border-radius: 50%; color: #fff; background: rgb(0 0 0 / 0.45); }
  .x svg { width: 18px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  @media (hover: hover) and (pointer: fine) { .x:hover { background: rgb(255 255 255 / 0.2); } }

  .foot { position: absolute; z-index: 2; inset: auto 0 0; display: grid; grid-template-columns: minmax(0, 1fr); pointer-events: none; }
  .foot > * { pointer-events: auto; }
  .bars { display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; padding: 48px 20px 16px; background: linear-gradient(transparent, rgb(0 0 0 / 0.78)); }
  .more { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .gap { flex: 1; }
  .skip { justify-self: end; min-height: 44px; margin: 0 24px -32px; padding: 0 20px; z-index: 1; }
  .fail { justify-self: center; max-width: calc(100% - 32px); margin: 0 16px -32px; z-index: 1; padding: 10px 16px; border-radius: 14px; background: var(--card); color: var(--accent); font-size: 12px; display: flex; align-items: center; gap: 10px; flex-wrap: wrap; }
  .fail progress { width: 160px; accent-color: var(--accent); }
  /* Phone: room for its own bars, and a name that may take two lines. */
  @media (max-width: 720px) {
    header { padding: calc(8px + env(safe-area-inset-top)) 8px 32px 14px; }
    .name { white-space: normal; } /* a clip's own title can be long */
    .bars { padding: 40px 12px calc(12px + env(safe-area-inset-bottom)); }
  }
</style>

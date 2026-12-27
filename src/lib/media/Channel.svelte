<!-- One YouTube channel or playlist, opened like a series: its picture, how far he is, and every video with its date, length and state. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { inner } from "./dialog";
  import { leftAt } from "$lib/motion";
  import Meter from "$lib/viz/Meter.svelte";
  import Select from "$lib/ui/Select.svelte";
  import { onPhone } from "$lib/phone";
  import { Sure } from "$lib/sure.svelte";
  import { chan } from "./chan.svelte";
  import { facts, newOf, playable, standing, watchedOf, type Source, type Vid } from "./channels-logic";
  import { bytes, newestIndex, resumeIndex } from "./lib-logic";
  import { lengths, prog } from "./progress.svelte";
  import { url } from "./library";
  import { near } from "./near";
  import TubePic from "./TubePic.svelte";

  let { source: s, onback, onplay }: { source: Source; onback: () => void; onplay: (title: string, items: ReturnType<typeof playable>[], start: number, art: string) => void } = $props();
  const list = $derived(s.kind === "playlist"), left = $derived(s.kind === "others");
  const here = $derived(s.videos.filter((v) => v.state === "here"));
  const n = $derived(watchedOf(s, prog.map)), ready = $derived(newOf(s, prog.map, !!chan.view?.here).length);
  const missing = $derived(s.videos.filter((v) => v.mark === "" && (v.state === "gone" || v.state === "failed")).length);
  const waits = $derived(s.videos.some((v) => v.state === "wait"));
  // A channel goes on with the video he stopped in, else with the newest he has not seen, a playlist with the next one.
  const next = $derived(here[list ? resumeIndex(here, prog.map) : newestIndex(here, prog.map)]);
  const over = $derived(here.length > 0 && here.every((v) => prog.map[v.rel]?.done));
  const begun = $derived(list ? here.some((v) => prog.map[v.rel]) : !!next && !prog.map[next.rel]?.done && (prog.map[next.rel]?.pos ?? 0) >= 5);
  const face = $derived(s.videos.find((v) => v.art));
  let shown = $state(60);
  const sure = new Sure();
  let busy = $state(""); // the video that moves to the library now

  function play(v: Vid) {
    if (list) onplay(s.name, here.map((x) => playable(x, s.name)), here.indexOf(v), v.art);
    else onplay(v.title, [playable(v, s.name)], 0, v.art);
  }
  async function keep(v: Vid) { busy = v.id; await chan.keep(v.id); busy = ""; }
  const share = (v: Vid) => { const p = prog.map[v.rel], long = v.secs || lengths.get(v.rel) || 0; return p && !p.done && p.pos >= 5 && long ? p.pos / long : -1; };
  const nums = (has: number, all: number[]) => [...new Set([...all, has])].sort((a, b) => a - b).map(String);

  onMount(() => chan.watch());
</script>

<section class="show" use:inner={{ was: leftAt(), grow: `tube:${s.id}` }} aria-label={s.name}>
  <div class="hero">
    <div class="cov"><TubePic src={face ? url(face.art) : ""} title={s.name} grow="tube:{s.id}" /></div>
    <div class="who" data-line>
      <button class="btn sm back" onclick={onback}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>
      <h2>{s.name}</h2>
      {#if list}
        <p>{n} of {s.videos.length} watched</p>
        <div class="met"><Meter value={s.videos.length ? n / s.videos.length : 0} height={6} label="{n} of {s.videos.length} watched" /></div>
      {:else if left}<p>From channels you follow no more</p>
      {:else}<p>{ready ? `${ready} to watch` : "Nothing new"} · {n} watched</p>{/if}
      <div class="acts">
        {#if next}<button class="btn pri" onclick={() => play(next)}>{over ? "Watch again" : begun ? "Continue" : "Start"}</button>{/if}
        {#if !onPhone()}
          {#if waits}<button class="btn" onclick={() => chan.stop(s.id)}>Stop downloads</button>
          {:else if list && missing}<button class="btn" class:pri={!next} onclick={() => chan.all(s.id)}>Download all ({missing})</button>{/if}
          {#if !left}<button class="btn" onclick={() => sure.hit("out", () => { onback(); chan.remove(s.id, s.name); })}>{sure.key === "out" ? "Sure? Its videos stay" : list ? "Remove from the list" : "Stop following"}</button>{/if}
        {/if}
      </div>
      {#if !list && !left && !onPhone()}
        <div class="nums">
          <span>Starts with the newest <Select class="sm" label="Newest videos at the start" value={String(s.first)} options={nums(s.first, [0, 1, 3, 5, 10])} onchange={(x) => chan.set(s.id, +x, null)} /></span>
          <span>At most <Select class="sm" label="Videos that wait to be watched" value={String(s.most)} options={nums(s.most, [3, 5, 10, 20, 50])} onchange={(x) => chan.set(s.id, null, +x)} /> wait to be watched</span>
        </div>
      {/if}
      {#if chan.problem || s.why}<p class="problem" role="alert">{chan.problem || s.why}</p>{/if}
    </div>
  </div>
  {#if s.videos.length}
    <div class="card eps" data-tell="Its videos; press one to play it.">
      {#each s.videos.slice(0, shown) as v (v.id)}
        {@const said = standing(v, prog.map, chan.now)}
        <div class="row" class:off={v.state !== "here"}>
          <button class="play" disabled={v.state !== "here"} aria-label={v.state === "here" ? `Play ${v.title}` : v.title} onclick={() => play(v)}>
            <span class="th"><TubePic src={v.art ? url(v.art) : ""} title={v.title} secs={v.secs} at={share(v)} /></span>
            <span class="txt">
              <span class="name">{v.title}</span>
              <span class="sub">{[facts(v), v.state === "here" && bytes(v.size)].filter(Boolean).join(" · ")}</span>
              {#if said}<span class="state" class:done={prog.map[v.rel]?.done} class:bad={v.state === "failed"}>{said}</span>{/if}
            </span>
          </button>
          <span class="do">
            {#if !onPhone()}
              {#if v.state === "wait" || (chan.now.id === v.id && !chan.now.link)}<button class="btn sm" aria-label="Stop {v.title}" onclick={() => chan.stop(v.id)}>Stop</button>
              {:else if v.state !== "here" && v.mark !== "live"}<button class="btn sm" aria-label="Download {v.title}" onclick={() => chan.get(v.id)}>{v.state === "failed" ? "Try again" : "Download"}</button>
              {:else if v.state === "here" && v.mark !== "kept"}
                <button class="btn sm quiet" aria-label="Keep {v.title}" disabled={busy === v.id} onclick={() => keep(v)}>{busy === v.id ? "Moving" : "Keep"}</button>
                <button class="btn sm quiet" aria-label="Delete {v.title}" onclick={() => sure.hit(v.id, () => chan.drop(v.id))}>{sure.key === v.id ? "Sure?" : "Delete"}</button>
              {/if}
            {/if}
            <button class="btn sm" aria-label="Mark {v.title} as {prog.map[v.rel]?.done ? "unwatched" : "watched"}" onclick={() => chan.mark(v)}>{prog.map[v.rel]?.done ? "Mark unwatched" : "Mark watched"}</button>
          </span>
        </div>
      {/each}
      {#if s.videos.length > shown}{#key shown}<span class="more" use:near={() => (shown += 60)}></span>{/key}{/if}
    </div>
  {:else}<p>{s.why || "Its videos come with the next check."}</p>{/if}
</section>

<style>
  .show { margin-bottom: 34px; animation: rise 300ms var(--ease-out) backwards; }
  .hero { display: flex; gap: 28px; align-items: flex-end; margin-bottom: 20px; }
  .cov { flex: none; width: 340px; box-shadow: var(--shadow); border-radius: 12px; }
  .who { flex: 1; min-width: 0; padding-bottom: 4px; }
  .back { margin-bottom: 14px; }
  h2 { margin: 0; font-family: var(--serif); font-style: italic; font-weight: 400; font-size-adjust: none; font-size: 44px; line-height: 1.08; color: var(--accent); overflow-wrap: anywhere; }
  p { margin: 6px 0 10px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .met { max-width: 340px; }
  .acts { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 16px; }
  .nums { display: flex; flex-wrap: wrap; gap: 8px 20px; margin-top: 14px; font-size: 13px; color: var(--ink-soft); }
  .nums span { display: flex; align-items: center; gap: 8px; }
  .problem { color: var(--accent); font-size: 13px; }
  .eps { padding: 6px 22px; }
  .row { display: flex; align-items: center; gap: 14px; padding: 10px 0; border-bottom: 1px solid var(--card-line); }
  .row:last-of-type { border-bottom: 0; }
  .play { flex: 1; min-width: 0; display: flex; align-items: center; gap: 16px; padding: 0; text-align: left; }
  .play:disabled { cursor: default; }
  .th { flex: none; width: 142px; }
  .off .th { opacity: 0.62; }
  .txt { min-width: 0; display: grid; gap: 3px; }
  .name { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; overflow-wrap: anywhere; font-size: 16px; line-height: 1.35; }
  .sub, .state { font-size: 13px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .state.done { color: var(--good); }
  .state.bad { color: var(--accent); }
  .do { flex: none; display: flex; flex-wrap: wrap; justify-content: flex-end; gap: 8px; }
  .more { display: block; height: 1px; }
  /* Keep and Delete come up under the mouse, so a long list stays calm. */
  @media (hover: hover) and (pointer: fine) {
    .quiet { opacity: 0; transition: opacity 160ms var(--ease-out); }
    .row:hover .quiet, .row:focus-within .quiet { opacity: 1; }
  }
  @media (max-width: 720px) {
    .hero { flex-direction: column; align-items: stretch; gap: 14px; }
    .cov { width: 100%; }
    h2 { font-size: 28px; }
    .eps { padding: 4px 14px; }
    .row { flex-direction: column; align-items: stretch; gap: 8px; }
    .play { align-items: flex-start; gap: 12px; }
    .th { width: 124px; }
    .name { font-size: 15px; }
    .do { justify-content: flex-start; }
  }
</style>

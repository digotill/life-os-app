<!-- "Your clips and screenshots" on the page of a game: the newest six of what was captured while it ran. A press opens one large. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import { afterSwap } from "$lib/motion";
  import { leaves } from "$lib/shell/keep.svelte";
  import { tick, untrack } from "svelte";
  import { keep, lists, look, looked, made, onCapture, saved } from "./captures.svelte";
  import { groupOf, kindOf, sameFile } from "./clips-logic";
  import GamePic from "./GamePic.svelte";
  import { capturesOf } from "./games-logic";
  import { clock, sameFiles } from "./lib-logic";
  import { clips, url, type Clip } from "./library";
  import { clipName, whenSays } from "./names";
  import OnePic from "./OnePic.svelte";
  import Player from "./Player.svelte";
  import Thumb from "./Thumb.svelte";
  import { makeThumbs, probeLengths } from "./thumbs";

  let { name }: { name: string } = $props();
  const held = () => (lists.clips && lists.shots ? [...lists.clips, ...lists.shots] : undefined);
  let all = $state.raw<Clip[] | undefined>(held());
  let problem = $state("");
  const lens = $state<Record<string, number>>(saved("lifeos.clips.len", {}));
  let playing = $state.raw<{ items: { name: string; sub: string; path: string; rel: string }[]; start: number }>(), large = $state.raw<Clip>();
  let box = $state<HTMLElement>();

  async function load() {
    try {
      const [c, s] = await Promise.all([clips("clips"), clips("shots")]), next = [...c, ...s];
      lists.clips = c; lists.shots = s; problem = "";
      if (!all || !sameFiles(all, next)) all = next;
    } catch (e) { problem = `Your clips could not be read. ${e}`; }
  }
  $effect(() => {
    let on = true;
    afterSwap().then(() => { if (on) load(); });
    window.addEventListener("focus", load);
    return () => { on = false; window.removeEventListener("focus", load); };
  });
  $effect(() => onCapture(load));
  leaves(() => { playing = large = undefined; return () => { all = held(); }; }); // one that was hidden meanwhile never shows again

  const mine = $derived(all && capturesOf(all, name)), six = $derived(mine?.slice(0, 6) ?? []);
  const isClip = (c: Clip) => kindOf(c.path) === "clips", film = $derived(six.filter(isClip));
  // The pictures and lengths that are missing are made here, as on the pages of Photos.
  $effect(() => {
    const now = six;
    return untrack(() => {
      const seen = new Set(now.map((c) => c.key)), done = (key: string, p: string) => { made[key] = p; };
      const stops = [makeThumbs(now.filter(isClip), true, seen, looked, done, look), makeThumbs(now.filter((c) => !isClip(c)), false, seen, looked, done, look), probeLengths(now.filter(isClip), lens, (key, s) => { lens[key] = s; keep("lifeos.clips.len", { ...saved("lifeos.clips.len", {}), [key]: s }); })];
      return () => { for (const stop of stops) stop(); };
    });
  });
  const pic = (c: Clip) => (looked[c.key] === 1 ? "" : (made[c.key] ?? c.thumb));
  const tileOf = (path: string) => box?.querySelectorAll<HTMLElement>("button.one")[six.findIndex((c) => sameFile(c.path, path))];
  function open(c: Clip) {
    if (isClip(c)) playing = { items: film.map((x) => ({ name: clipName(x), sub: whenSays(x.mtime), path: x.path, rel: "" })), start: film.indexOf(c) };
    else large = c;
  }
  async function shut() { const c = large; large = undefined; await tick(); if (c) tileOf(c.path)?.focus({ preventScroll: true }); }
  /** The folder of this game on Clips, else the screenshots. */
  const more = () => { const c = mine?.find(isClip); goto(c ? "/photos/clips" : "/photos/screenshots", c ? { state: { clips: { game: groupOf(c.game) } } as App.PageState } : {}); };
</script>

<section class="card caps" data-tell="What you captured in this game; press one to see it." aria-label="Your clips and screenshots" bind:this={box}>
  <header><h2 class="media-h">Your clips and screenshots{#if mine?.length}<span class="n">{mine.length}</span>{/if}</h2>{#if mine?.length}<button class="btn sm" onclick={more}>Show all</button>{/if}</header>
  {#if problem && !mine}<p role="alert">{problem}</p>
  {:else if mine && !mine.length}<p>What you capture while you play stands here.</p>
  {:else}
    <div class="six" aria-busy={!mine}>
      {#each six as c (c.path)}
        <button class="one" aria-label="Open {clipName(c)}, {whenSays(c.mtime)}" onclick={() => open(c)}>
          {#if pic(c)}<Thumb src={pic(c)} fill />{:else}<GamePic game={groupOf(c.game)} />{/if}
          {#if isClip(c)}<span class="len">{#if lens[c.key]}{clock(lens[c.key])}{:else}Clip{/if}</span>{/if}
        </button>
      {:else}{#each { length: 3 } as _, i (i)}<span class="one skel"></span>{/each}{/each}
    </div>
  {/if}
</section>

{#if playing}<Player items={playing.items} start={playing.start} track={false} back={(it) => tileOf(it.path)} onclose={() => (playing = undefined)} />{/if}
{#if large}<OnePic src={url(large.path)} pic={() => (large && tileOf(large.path)?.querySelector("img")) || undefined} name="{clipName(large)}, {whenSays(large.mtime)}" href="/photos/screenshots" where="Screenshots" onclose={shut} />{/if}

<style>
  .caps { padding: 18px 20px 20px; }
  header { display: flex; align-items: center; gap: 12px; min-height: 36px; margin-bottom: 12px; }
  h2 { flex: 1; min-width: 0; }
  .n { margin-left: 8px; font-size: 15px; font-weight: 400; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  p { margin: 0; color: var(--ink-soft); }
  .six { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 12px; }
  .one { position: relative; display: block; min-width: 0; padding: 0; aspect-ratio: 16 / 9; border-radius: 13px; overflow: hidden; }
  .one:active { transform: scale(0.985); }
  .len { position: absolute; right: 8px; bottom: 8px; padding: 2px 10px; border-radius: 99px; font-size: 13px; font-weight: 700; color: var(--ink); background: var(--glass-solid); font-variant-numeric: tabular-nums; }
  @media (max-width: 720px) { .caps { padding: 14px; } .six { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; } header :global(.btn) { min-height: 44px; } }
</style>

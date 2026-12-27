<!-- The calm sound of the clock: a saved beat, your own songs, a kept station, or the player that is open already.
     It lives in $lib/focus.svelte.ts, so it plays on when this page is left. -->
<script lang="ts">
  import { music } from "$lib/focus.svelte";
  import { kept, type Kind } from "$lib/focus-sound";
  import { mine } from "$lib/media/mine.svelte";
  import { now } from "$lib/media/now.svelte";
  import { onPhone } from "$lib/phone";
  import Switch from "$lib/settings/Switch.svelte";
  import { whileShown } from "$lib/shell/keep.svelte";
  import Glide from "$lib/ui/Glide.svelte";
  import Select from "$lib/ui/Select.svelte";

  mine.loadLists();
  mine.loadSongs();
  whileShown(() => now.watch());

  const at = $derived(music.sound), albums = $derived(mine.shelf?.albums ?? []), stations = $derived(mine.lists?.stations ?? []);
  let asks = $state<Kind>(); // a press on songs or radio while there are none: the line says how to get some
  const auto = (on: boolean) => { music.auto = on; music.save(); };
  function choose(kind: Kind, id = "") {
    asks = (kind === "songs" && !albums.length) || (kind === "radio" && !stations.length) ? kind : undefined;
    if (!asks) music.pick(kept(kind, kind === "radio" ? id || stations[0].url : id));
  }
  const KINDS: [Kind, string][] = [["songs", "Your music"], ...(onPhone() ? [] : [["radio", "Radio"], ["now", "What I already play"]] as [Kind, string][])];
  const open = $derived(now.there);
</script>

<section class="music pane bare rise" style="--d: 130ms" data-tell="A calm sound that can start and stop with the clock.">
  <div class="row">
    <button class="play" disabled={!at} aria-label={music.playing ? "Pause the sound" : "Play the sound"} aria-pressed={music.playing} onclick={() => (music.playing ? music.pause() : music.play())}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d={music.playing ? "M4.5 3.5h2.4v9H4.5zM9.1 3.5h2.4v9H9.1z" : "M5 3.4v9.2l7.4-4.6z"} /></svg>
    </button>
    <div class="what"><h2>Calm sound</h2><small>{#if at}{music.name}. {music.auto ? "It starts and stops with the clock." : "It plays when you press play."}{:else}Pick what plays.{/if}</small></div>
    <Switch on={music.auto} label="Play and pause with the clock" onchange={auto} />
  </div>
  <div class="beats" role="radiogroup" aria-label="Sound">
    <Glide />
    {#each music.beats as s (s.id)}<button class="glide-chip" role="radio" aria-checked={at?.kind === "beat" && at.id === s.id} onclick={() => choose("beat", s.id)}>{s.name}</button>{/each}
    {#each KINDS as [kind, name] (kind)}<button class="glide-chip" role="radio" aria-checked={at?.kind === kind} onclick={() => at?.kind === kind || choose(kind)}>{name}</button>{/each}
  </div>
  <div class="more">
    {#if music.problem}<p class="problem" role="alert">{music.problem}</p>
    {:else if asks === "songs"}<p role="status">{#if onPhone()}You have no songs in Life OS yet.{:else}You have no songs in Life OS yet. <a href="/settings#music">Choose a folder</a>{/if}</p>
    {:else if asks === "radio"}<p role="status">You keep no station yet. <a href="/media/music">Find one in Music</a></p>
    {:else if at?.kind === "songs"}<Select label="Album" value={at.id} options={[{ value: "", label: "All songs" }, ...albums.map((a) => ({ value: a.id, label: a.name }))]} onchange={(id) => choose("songs", id)} />
    {:else if at?.kind === "radio"}<Select label="Station" value={at.id} options={stations.map((s) => ({ value: s.url, label: s.name }))} onchange={(id) => choose("radio", id)} />
    {:else if at?.kind === "now"}<p>{#if !now.known}Looking for the player that is open.{:else if open}Start presses play and the end presses pause in {open.app}{open.title ? `: ${open.title}` : ""}.{:else}No player is open now. Play something first, then Start goes on with it.{/if}</p>
    {:else if at}<p>It is kept with your data and needs no internet.</p>
    {:else if music.beats.length}<p>The saved sounds need no internet.</p>{/if}
  </div>
  {#if at?.kind === "now"}<p class="vol">Set the volume in the player itself.</p>
  {:else}<label class="vol">Volume<input type="range" min="0" max="100" value={music.volume} oninput={(e) => music.setVolume(+e.currentTarget.value)} aria-label="Volume" /></label>{/if}
</section>

<style>
  .row { display: flex; align-items: center; gap: 14px; }
  .play { flex: none; display: grid; place-items: center; width: 40px; height: 40px; border-radius: 50%; background: var(--accent-tint); color: var(--accent); transition: transform 130ms var(--ease-out); }
  .play:active { transform: scale(0.94); }
  .play:disabled { opacity: 0.5; cursor: default; transform: none; }
  .play svg { width: 16px; fill: currentColor; }
  .what { flex: 1; min-width: 0; }
  h2 { margin: 0; font-size: 20px; font-weight: 700; }
  small { font-size: 14.5px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .beats { --glide: var(--accent); --glide-shadow: none; --rest: var(--accent-tint); display: flex; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
  .beats button { flex: none; min-height: 34px; padding: 4px 14px; border-radius: 999px; font-weight: 600; transition: color 150ms var(--ease-out); }
  .beats button[aria-checked="true"] { color: var(--accent-ink); }
  /* One line for every choice, so nothing under it moves. */
  .more { display: flex; align-items: center; min-height: 46px; margin-top: 8px; }
  .more p { margin: 0; font-size: 14.5px; line-height: 1.4; color: var(--ink-soft); display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; overflow-wrap: anywhere; }
  .more .problem { color: var(--accent); }
  .more a { color: var(--accent); }
  .more :global(.sel) { max-width: 100%; }
  .vol { display: flex; align-items: center; gap: 12px; min-height: 28px; margin: 4px 0 0; color: var(--ink-soft); }
  .vol input { flex: 1; min-height: 28px; accent-color: var(--accent); }
  @media (max-width: 720px) { .play { width: 44px; height: 44px; } .beats button, .vol, .vol input { min-height: 44px; } }
</style>

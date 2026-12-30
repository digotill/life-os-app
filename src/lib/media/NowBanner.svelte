<!-- The top of Music: what plays, in the colours of its cover, with the buttons its player allows. Our own player has a place that can be
     moved, Shuffle, Repeat and a volume of its own. Nothing plays: a low one with one calm line, or the last song with "Go on" while its
     player is open. `tall`: something played last time, so the page keeps the room until the players have answered.
     The place of another player is counted here, once a second, from what Windows said last. -->
<script lang="ts">
  import { onPhone } from "$lib/phone";
  import Select from "$lib/ui/Select.svelte";
  import { whileShown } from "$lib/shell/keep.svelte";
  import { clock } from "./lib-logic";
  import { mine } from "./mine.svelte";
  import { now } from "./now.svelte";
  import PicMenu, { menuAt, type Menu } from "./PicMenu.svelte";
  import { byLine, namesOf, placeNow } from "./play-logic";
  import { OWN, player } from "./own.svelte";
  import Sleeve from "./Sleeve.svelte";
  import Art from "$lib/art/Art.svelte";

  let { tall = false }: { tall?: boolean } = $props();
  whileShown(() => now.watch());
  $effect(() => now.own(player.playing));

  const p = $derived(now.one), own = $derived(p?.id === OWN);
  let held = { pic: "", tint: "" }; // the last ones that were ready
  const look = $derived.by(() => { const l = now.lookOf(p); return l.ready ? (held = l) : held; });
  let at = $state(Date.now());
  $effect(() => {
    if (!p?.playing || own || !p.len) return;
    at = Date.now();
    const t = setInterval(() => (at = Date.now()), 1000);
    return () => clearInterval(t);
  });
  const place = $derived(!p ? 0 : own ? p.pos : placeNow(p, Math.max(at, p.at)));
  const from = $derived(own ? "from" : "in");
  const line = $derived(p?.playing ? "Playing" : now.list.some((o) => o.playing) ? "Paused, last" : "Nothing plays now, last");
  const problem = $derived(own ? player.problem : now.problem);
  const press = (what: "play" | "pause" | "next" | "prev") => { if (p) now.press(p.id, what).catch(() => {}); };
  const track = $derived(p && { title: p.title, artist: p.artist, album: p.album, link: "" }), liked = $derived(!!track && mine.likes(track));
  let menu = $state<Menu>();
  const next = (e: MouseEvent) => (menu = menuAt(e, "Up next", player.coming.map((c) => ({ label: c.song.artist ? `${c.song.title} · ${c.song.artist}` : c.song.title, run: () => player.jump(c.at) })), true, ["Up next"]));
  // A drag with the mouse leaves no focus on a slider, or the keys would act on it.
  const letGo = (e: PointerEvent) => (e.currentTarget as HTMLElement).blur();
</script>

<section class="banner pane selfglass dyed rise" class:low={now.known ? !p : !tall} style={look.tint} aria-label={p ? `${p.playing ? "Playing now" : "Last"}: ${p.title || p.app}` : "Music"} aria-busy={!now.known}>
  <div class="who" class:onpic={p}>
    {#if p}
      <div class="top">
        <span>{line} {from}</span>
        {#if now.list.length > 1}<Select class="sm" label="Player" value={p.id} options={namesOf(now.list)} onchange={(id) => (now.pick = id)} />{:else}<b>{p.app}</b>{/if}
        {#if own && !onPhone()}<label class="vol"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4.5 9.8h3L12 6v12l-4.5-3.8h-3zM15.5 9.4c1.5 1.5 1.5 3.7 0 5.2M18 7c2.9 2.9 2.9 7.1 0 10" /></svg><input type="range" min="0" max="100" value={player.volume} style:--at={player.volume / 100} aria-label="Volume of this player" oninput={(e) => player.setVolume(+e.currentTarget.value)} onpointerup={letGo} /></label>{/if}
      </div>
      <h2 class:long={(p.title || p.app).length > 22}>{p.title || p.app}</h2>
      <p role="status">{#if problem}{problem}{:else}{byLine(p)}{/if}</p>
      <div class="place">
        {#if p.len}
          <span>{clock(place)}</span>
          {#if own}<input type="range" min="0" max={p.len} step="1" value={place} style:--at={place / p.len} aria-label="Place in the song" aria-valuetext="{clock(place)} of {clock(p.len)}" oninput={(e) => player.seek(+e.currentTarget.value)} onpointerup={letGo} />
          {:else}<span class="bar"><i style:transform="scaleX({place / p.len})"></i></span>{/if}
          <span>{clock(p.len)}</span>
        {/if}
      </div>
      <div class="keys">
        {#if own}<button class="k" class:on={player.shuffle} aria-label="Shuffle" aria-pressed={player.shuffle} onclick={() => player.setShuffle(!player.shuffle)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 7h3.4c1.4 0 2.4.6 3.2 1.8l3.2 6.4c.7 1.2 1.7 1.8 3.1 1.8H20M4 17h3.4c1.4 0 2.4-.6 3.2-1.8M13.8 8.8C14.5 7.6 15.5 7 16.9 7H20M17.6 4.4L20.2 7l-2.6 2.6M17.6 14.4l2.6 2.6-2.6 2.6" /></svg></button>{/if}
        {#if p.can.prev}<button class="k" aria-label="Previous song" onclick={() => press("prev")}><svg class="fill" viewBox="0 0 24 24" aria-hidden="true"><path d="M18.5 6.3v11.4L9.2 12zM6 6h2.3v12H6z" /></svg></button>{/if}
        {#if p.playing ? p.can.pause : p.can.play}
          <button class="go" aria-label={p.playing ? "Pause" : `Go on with ${p.title || p.app}`} onclick={() => press(p.playing ? "pause" : "play")}>
            <svg class="fill" viewBox="0 0 16 16" aria-hidden="true"><path d={p.playing ? "M4 3.2h2.8v9.6H4zM9.2 3.2H12v9.6H9.2z" : "M5 3.2v9.6L12.6 8z"} /></svg>
            <span class="words"><span class:off={!p.playing}>Pause</span><span class:off={p.playing}>Go on</span></span>
          </button>
        {/if}
        {#if p.can.next}<button class="k" aria-label="Next song" onclick={() => press("next")}><svg class="fill" viewBox="0 0 24 24" aria-hidden="true"><path d="M5.5 6.3v11.4l9.3-5.7zM15.7 6H18v12h-2.3z" /></svg></button>{/if}
        {#if own}<button class="k" class:on={player.repeat !== "off"} aria-label={player.repeat === "one" ? "Repeat this song" : "Repeat"} aria-pressed={player.repeat !== "off"} onclick={() => player.turnRepeat()}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 11.5V10c0-2 1.2-3 3-3h10.2M16 4.4L18.6 7 16 9.6M19 12.5V14c0 2-1.2 3-3 3H5.8M8 14.4L5.4 17 8 19.6" />{#if player.repeat === "one"}<path class="one" d="M11 10.7l1.3-.8v4.3" />{/if}</svg></button>{/if}
        {#if track?.title && (own || p.artist) && mine.playlists}<button class="k heart" class:liked aria-label={liked ? "Take it out of Liked songs" : "Like this song"} aria-pressed={liked} onclick={() => mine.like(track)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 19.6C7 16 4 13 4 9.4A4.3 4.3 0 0 1 8.3 5c1.6 0 2.9.8 3.7 2.2C12.8 5.8 14.1 5 15.7 5A4.3 4.3 0 0 1 20 9.4c0 3.6-3 6.6-8 10.2z" /></svg></button>{/if}
        {#if own && player.coming.length}<button class="k" aria-label="Up next" aria-haspopup="menu" onclick={next}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 6.5h16M4 12h9M4 17.5h9M17 11.6v6.8l4-3.4z" /></svg></button>{/if}
        {#if !onPhone()}<a class="k" href="/media/lyrics" aria-label="Show the lyrics"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 4.2h12a3.2 3.2 0 0 1 3.2 3.2v6.2a3.2 3.2 0 0 1-3.2 3.2h-5.8L7.6 20.9v-4.1H6a3.2 3.2 0 0 1-3.2-3.2V7.4A3.2 3.2 0 0 1 6 4.2zM7.2 8.6h6M7.2 12.4h9" /></svg></a>{/if}
      </div>
    {:else if now.known}
      <h2>Music</h2>
      <p>{onPhone() ? "Nothing plays on this phone." : "Nothing plays now."}</p>
    {/if}
  </div>
  <div class="beside art-host" data-scheme="dark">
    <div class="room"><Art name="scenes/music" width={600} /></div>
    {#if p && look.pic}<div class="own"><Sleeve name={p.title || p.app} src={look.pic} /></div>{/if}
  </div>
</section>
{#if menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/if}

<style>
  /* The ground, the height and the letters are those of Banner.svelte, so the tabs of Media change without a move. */
  .banner {
    overflow-anchor: none; /* its words change in a box that keeps its height: the page must not hold on to them */
    --deep: oklch(from var(--p) 0.27 min(c, 0.085) h); --dye: var(--deep);
    container-type: inline-size; position: relative; display: flex; align-items: stretch; justify-content: space-between; gap: 32px; height: clamp(340px, 42vh, 430px); margin-bottom: 16px; padding: 20px;
    border-radius: 26px; overflow: hidden; isolation: isolate; background: var(--deep); box-shadow: var(--shadow), 0 26px 50px -30px var(--deep);
  }
  .who { position: relative; z-index: 1; min-width: 0; width: min(560px, 100%); align-self: flex-end; padding: 16px 24px 20px; border-radius: 22px; color: var(--ink); display: flex; flex-direction: column; align-items: flex-start; justify-content: flex-end; }
  .top { display: flex; align-items: center; gap: 9px; min-width: 0; width: 100%; min-height: 28px; font-size: 15px; font-weight: 700; color: var(--gold); }
  .top > span { flex: none; }
  .top b { font-weight: 700; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .top :global(.sel) { min-width: 0; color: var(--ink); }
  h2 { max-width: 100%; margin: 4px 0 2px; font-family: var(--serif); font-style: italic; font-weight: 400; font-size-adjust: none; font-size: 60px; line-height: 1.12; letter-spacing: -0.01em; text-wrap: balance; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; padding-right: 0.08em; }
  h2.long { font-size: 38px; }
  p { max-width: 100%; min-height: 1.4em; margin: 0; font-size: 17px; line-height: 1.4; color: var(--ink-soft); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .place { display: flex; align-items: center; gap: 12px; width: min(460px, 100%); height: 24px; margin-top: 8px; font-size: 13.5px; font-variant-numeric: tabular-nums; color: var(--ink-soft); }
  .place > span:not(.bar) { min-width: 4ch; }
  .bar { position: relative; flex: 1; height: 5px; border-radius: 99px; overflow: hidden; background: color-mix(in srgb, var(--ink) 20%, transparent); }
  .bar i { position: absolute; inset: 0; border-radius: inherit; background: var(--accent); transform-origin: left; }

  .keys { display: flex; align-items: center; gap: 6px; min-height: 46px; margin-top: 12px; }
  .k { display: grid; color: inherit; place-items: center; width: 42px; height: 42px; border-radius: 50%; transition: transform 140ms var(--ease-out), background-color 140ms var(--ease-out); }
  .k:active { transform: scale(0.94); }
  .k.on { background: color-mix(in srgb, var(--ink) 16%, transparent); }
  svg { fill: none; stroke: currentColor; stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
  svg.fill { fill: currentColor; stroke: none; }
  .k svg { width: 24px; height: 24px; }
  .one { stroke-width: 1.7; }
  .liked { color: var(--accent); }
  .liked svg { fill: currentColor; }
  .go { display: inline-flex; align-items: center; gap: 9px; min-height: 46px; margin: 0 4px; white-space: nowrap; padding: 8px 24px 8px 20px; border-radius: 999px; font-size: 18px; font-weight: 700; background: var(--accent); color: var(--accent-ink); transition: transform 140ms var(--ease-out); outline-offset: 3px; }
  .keys > .go:first-child { margin-left: 0; }
  .keys > .k:first-child { margin-left: -11px; } /* its drawing stands under the words, not its round ground */
  .go svg { width: 18px; }
  .go:active { transform: scale(0.97); }
  .words { display: grid; }
  .words > * { grid-area: 1 / 1; }
  .off { visibility: hidden; }
  @media (hover: hover) and (pointer: fine) { .k:hover { background: var(--hover); } .k.on:hover { background: color-mix(in srgb, var(--ink) 24%, transparent); } .go:hover { transform: translateY(-1px); } .go:hover:active { transform: scale(0.97); } }
  .vol { display: flex; align-items: center; gap: 8px; margin-left: auto; color: var(--ink); }
  .vol svg { width: 22px; height: 22px; }
  .vol input { width: 96px; }
  .banner input { flex: 1; min-width: 0; height: 24px; margin: 0; appearance: none; background: none; cursor: pointer; }
  .banner input::-webkit-slider-runnable-track { height: 5px; border-radius: 99px; background: linear-gradient(90deg, var(--accent) calc(var(--at) * 100%), color-mix(in srgb, var(--ink) 20%, transparent) 0); }
  .banner input::-webkit-slider-thumb { appearance: none; width: 15px; height: 15px; margin-top: -5px; border-radius: 50%; background: var(--accent); box-shadow: 0 2px 6px rgb(0 0 0 / 0.35); }

  /* Nothing plays: the room of the music and one line, no more (the user). */
  .low { height: 150px; }
  .low .who { flex: 1; padding: 0 16px 6px; color: #fff; }
  .low p { color: rgb(255 255 255 / 0.92); }
  .beside { flex: none; position: relative; width: clamp(240px, 42%, 600px); margin: -20px -20px -20px 0; }
  .room { position: absolute; inset: 0; }
  .room :global(.art), .room :global(svg) { height: 100%; aspect-ratio: auto; }
  .own { position: absolute; left: -24px; bottom: 34px; height: 52%; aspect-ratio: 1; border-radius: 12px; box-shadow: 0 22px 44px -18px rgb(0 0 0 / 0.75), 0 0 0 1px rgb(255 255 255 / 0.12); }
  @container (max-width: 820px) { .own { display: none; } }
  @container (max-width: 640px) { .banner:not(.low) .beside { display: none; } }
  @media (max-width: 720px) {
    .banner:not(.low) { height: 290px; padding: 10px; }
    .who { padding: 10px 14px 12px; border-radius: 16px; }
    .banner { margin-bottom: 12px; padding: 16px 18px; border-radius: 22px; }
    h2 { margin: 2px 0 0; font-size: 42px; }
    h2.long { font-size: 26px; }
    p { font-size: 16px; }
    .low { gap: 12px; }
    .low p { white-space: normal; }
    .low .beside { width: 50%; margin: -16px -18px -16px 0; }
    .place { margin-top: 4px; }
    .keys { margin-top: 6px; gap: 2px; max-width: 100%; }
    .k { width: 44px; height: 44px; }
    .go { padding: 8px 20px 8px 16px; margin: 0 2px; }
    .vol { display: none; }
    .banner input { height: 44px; }
  }
</style>

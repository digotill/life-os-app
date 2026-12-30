<!-- Music > Lyrics: the words of the song that plays, at the moment they are sung, on a dark stage with one light in the colours of its cover.
     All of it is drawn by stage.ts. When the mouse rests, the menu and the buttons go, and only the name of the song stays, small.
     Nothing is drawn while nobody can see it, or while the song stands. The words come from LRCLIB (music/lyrics.rs) and stay on this PC. -->
<script lang="ts">
  import "./lyrics.css";
  import { invoke } from "@tauri-apps/api/core";
  import { moving, whenStill } from "$lib/motion";
  import { onPhone } from "$lib/phone";
  import { boxOf, windowSize } from "$lib/shell/half-place";
  import { here, whileShown } from "$lib/shell/keep.svelte";
  import { split } from "$lib/shell/split.svelte";
  import { prefs } from "$lib/prefs.svelte";
  import { stayAwake } from "$lib/wellbeing/awake";
  import { now } from "../now.svelte";
  import { OWN, player } from "../own.svelte";
  import { byLine, placeNow } from "../play-logic";
  import Sleeve from "../Sleeve.svelte";
  import { oklch, type Colour } from "../tint-logic";
  import { pairOf } from "../tints.svelte";
  import { Lead, restAt, SongClock } from "./clock";
  import { FACES, stage } from "./stage";
  import { linesOf, nameLine, type Lyrics } from "./words";

  whileShown(() => now.watch());
  $effect(() => now.own(player.playing));

  const p = $derived(now.one), own = $derived(p?.id === OWN);
  /** One song, whatever else changes in its player. */
  const song = $derived(p ? JSON.stringify([p.title, p.artist, Math.round(p.len)]) : "");

  // ---- The words ----

  let words = $state.raw<{ song: string; lyrics?: Lyrics; problem?: string }>({ song: "" });
  const got = $derived(words.song === song ? words.lyrics : undefined), problem = $derived(words.song === song ? words.problem : undefined);
  async function ask(of: string, other = false) {
    const [title, artist, len] = JSON.parse(of) as [string, string, number];
    if (other) words = { song: of };
    try {
      const lyrics = await invoke<Lyrics>("music_lyrics", { title, artist, len, other });
      if (of === song) words = { song: of, lyrics };
    } catch (e) { if (of === song) words = { song: of, problem: String(e) }; }
  }
  // A player says the title, the artist and the length one after the other, so it waits until they stand. A talk or a film has no lyrics.
  $effect(() => {
    if (!song || words.song === song || onPhone()) return;
    const of = song, len = (JSON.parse(of) as [string, string, number])[2]; // never `p`: our own player tells its place four times a second, and each time the wait began again
    if (len > 15 * 60) { words = { song: of, lyrics: { id: 0, found: false, quiet: false, plain: "", lines: [] } }; return; }
    let off = () => {};
    const t = setTimeout(() => (off = whenStill(() => ask(of))), 450);
    return () => { clearTimeout(t); off(); };
  });

  // Some players are a little late, and some recordings begin later than the words say: kept for each text.
  const SHIFT = "lyrics.shift", CALM = "lyrics.calm";
  let shifts = $state.raw<Record<string, number>>((() => { try { return JSON.parse(localStorage.getItem(SHIFT) ?? "{}") ?? {}; } catch { return {}; } })());
  const shift = $derived(got ? (shifts[got.id] ?? 0) : 0);
  function nudge(by: number) {
    if (!got) return;
    const to = Math.round((shift + by) * 4) / 4, { [got.id]: _, ...rest } = shifts;
    shifts = to ? { ...Object.fromEntries(Object.entries(rest).slice(-199)), [got.id]: to } : rest;
    try { localStorage.setItem(SHIFT, JSON.stringify(shifts)); } catch { /* full: for this time only */ }
  }
  let calm = $state(localStorage.getItem(CALM) === "1");
  function turnCalm() { calm = !calm; localStorage.setItem(CALM, calm ? "1" : "0"); }

  const timed = $derived(!!got?.lines.length && !!p?.len);
  /** Words without times: they can be read, and do not move. */
  const plain = $derived(got && !timed ? got.plain || got.lines.map((l) => l.text).join("\n") : "");
  /** The whole text to read, in place of the stage, until the next song. */
  let reads = $state("");
  const reading = $derived(timed && !!song && reads === song), text = $derived(reading ? got!.lines.map((l) => l.text).join("\n") : plain);
  /** Among all words: the line that is sung. A press on one leads there, for a song of his own only. */
  const sings = $derived(reading && own ? got!.lines.findLastIndex((l) => l.at <= player.pos + shift + 0.1) : -1);
  const name = $derived(p?.title || p?.app || "");
  /** On the stage without what stands in brackets, such as "(Official Video)". */
  const short = $derived(name.replace(/\s*[([][^)\]]*[)\]]/g, "").trim() || name);
  const lines = $derived(!p || plain ? [] : timed ? linesOf(got!.lines, { title: short }) : [nameLine(short, 0, Infinity)]);
  const said = $derived(!p ? "" : problem ? problem : own && player.problem ? player.problem : !got ? "Looking for the words…" : got.quiet ? "This one has no singing." : !got.found ? "No words found for this song." : plain ? "These words have no times." : "");

  // ---- The colours ----

  const pic = $derived(now.picOf(p));
  let cover = $state.raw<{ src: string; two?: readonly [Colour, Colour] }>({ src: "" });
  $effect(() => {
    const src = pic;
    if (src) pairOf(src).then((two) => { if (src === pic) cover = { src, two }; }, () => {});
  });
  /** Those of the palette, for a song with a grey cover or with none. */
  function palette(): readonly [Colour, Colour] {
    const g = new OffscreenCanvas(1, 1).getContext("2d", { willReadFrequently: true })!, css = getComputedStyle(document.documentElement);
    const of = (name: string) => { g.fillStyle = css.getPropertyValue(name).trim() || "#7a2f3b"; g.fillRect(0, 0, 1, 1); const d = g.getImageData(0, 0, 1, 1).data; return oklch(d[0], d[1], d[2]); };
    return [of("--p"), of("--g")];
  }

  // ---- The stage ----

  let hall = $state<HTMLElement>(), poor = $state(false); // no graphics card: the words stand as text
  let kick = (soft?: boolean) => {}, sets: () => void = () => {}, moved = () => {}, clears = (menu: boolean) => {}, under = $state(0);
  let line = $state(""); // the one that is sung, for a screen reader and for a window without a graphics card
  // The page moves in first, with its dark ground, and the stage is built when it stands: the graphics card needs a moment for it. While
  // another page comes it keeps its last picture.
  whileShown(() => { let end: (() => void) | void; const off = whenStill(() => (end = build())); return () => { off(); end?.(); }; });
  function build() {
    if (!hall) return;
    const canvas = document.createElement("canvas"), clock = new SongClock(), lead = new Lead(), room = hall;
    canvas.setAttribute("aria-hidden", "true");
    room.prepend(canvas);
    const s = stage(canvas);
    poor = !s;
    let frame = 0, last = 0, flow = Math.random() * 600, free = 0, until = 0, seen = true, ended = false, scale = 1, late = 0, drawn = 0, stood = 0, plugged = true;
    const playing = () => !!p?.playing && !document.hidden && seen && !reading;
    function draw(at: number) {
      frame = 0;
      if (ended || reading) return;
      if (moving()) { last = at; frame = requestAnimationFrame(draw); return; }
      const go = playing(), dt = Math.min(0.25, (at - last) / 1000), sung = timed ? place(dt, go) : (free += dt), rest = timed && !p?.playing ? restAt(lines, sung) : sung, t0 = lead.next(sung, dt, go, rest);
      // Fast letters get 60 pictures in a second, a line that stands gets half of them.
      const every = s?.lively(t0) || at < until ? 1000 / 60 : plugged ? 1000 / 30 : 1000 / 20;
      if (at - drawn >= every - 3) {
        // Really late, picture after picture: fewer points then.
        if (s && every < 17 && at - drawn > 40 && drawn && at - drawn < 200) { if (++late > 24 && scale > 0.6) { scale *= 0.8; late = 0; size(); } } else late = Math.max(0, late - 0.25);
        flow += Math.min(0.1, (at - drawn) / 1000);
        drawn = at;
        s?.draw((stood = t0), flow);
        s?.ready(t0);
        let i = -1;
        if (timed) for (const l of got!.lines) { if (l.at > sung + 0.1) break; i++; }
        const text = i < 0 ? "" : got!.lines[i].text;
        if (text !== line) line = text;
      }
      last = at;
      if (go || ((at < until || t0 < rest || drawn !== at) && !document.hidden)) frame = requestAnimationFrame(draw);
    }
    const place = (dt: number, go: boolean) => clock.next((own ? player.time : placeNow(p!, Date.now())) + shift, dt, go, p!.rate || 1);
    // `soft`: the player told its place, four times a second for our own. What moves already goes on as it does.
    kick = (soft) => { if (soft && frame) return; until = performance.now() + 1500; if (!frame && !ended) { last = performance.now(); drawn = 0; frame = requestAnimationFrame(draw); } };
    canvas.addEventListener("webglcontextrestored", () => kick()); // after sleep, also while the song stands
    let of = "";
    sets = () => {
      const colours = pic && cover.src === pic && cover.two ? cover.two : pic && cover.src !== pic ? undefined : palette(); // a cover that still loads keeps the colours of before
      s?.set({ lines, calm, ...(colours && { colours }) }, flow);
      const key = `${song}${timed}`;
      if (key !== of) { of = key; free = 0; clock.again(); }
      kick();
    };
    function size() {
      const r = box, k = Math.min(devicePixelRatio, 2880 / Math.max(1, r.width)) * scale, top = parseFloat(getComputedStyle(room).getPropertyValue("--top")) || 90;
      if (r.width > 0) { s?.size(Math.max(2, Math.round(r.width * k)), Math.max(2, Math.round(r.height * k)), Math.round((r.height - under) * k), Math.min(top, 110) * k, 150 * k, drawn ? stood : undefined); if (drawn) s?.draw(stood, flow); kick(); } // a canvas of another size is black until it is drawn
    }
    let box = { width: 0, height: 0 };
    // While the line between two halves moves, the page goes on under the window (split.svelte.ts). The words and the bar stay in what is seen.
    moved = () => {
      const r = boxOf(room), now = split.held && r.width ? Math.max(0, Math.round(((r.bottom - windowSize().h) * room.offsetWidth) / r.width)) : 0;
      if (now !== under) { under = now; size(); }
    };
    // With one page and the menu at the left, the stage goes on under it: while the menu shows, the words stand beside it.
    clears = (shows) => { const wide = !shows || split.on ? 0 : parseFloat(getComputedStyle(document.querySelector(".shell")!).getPropertyValue("--side")) || 0; s?.clear(wide / Math.max(1, room.offsetWidth)); kick(); };
    const sized = new ResizeObserver(([e]) => { box = e.contentRect; moved(); size(); });
    sized.observe(room);
    // The web view draws on behind another window and on a dark screen, so Windows is asked, as for the slow scenes.
    const look = setInterval(async () => { const is = onPhone() || (await invoke<boolean>("window_seen").catch(() => true)); if (is !== seen) { seen = is; if (is) kick(); } }, 1500);
    const back = () => { if (!document.hidden) kick(); };
    document.addEventListener("visibilitychange", back);
    (navigator as Navigator & { getBattery?: () => Promise<{ charging: boolean }> }).getBattery?.().then((b) => { plugged = b.charging; }, () => {});
    sets();
    canvas.animate({ opacity: [0, 1] }, { duration: 420, easing: "ease-out" });
    Promise.all(FACES.map((f) => document.fonts.load(f))).then(() => { if (!ended) { s?.fresh(); sets(); clears(shows); } });
    return () => {
      ended = true; cancelAnimationFrame(frame); clearInterval(look); sized.disconnect(); document.removeEventListener("visibilitychange", back);
      canvas.remove(); kick = sets = moved = clears = () => {};
      whenStill(() => s?.stop()); // to give the graphics card back what it holds takes a moment too
    };
  }
  $effect(() => { void [split.places, split.held]; moved(); });
  $effect(() => { void [lines, calm, cover, pic, timed, song]; sets(); });
  $effect(() => { void [p?.playing, p?.pos, p?.at, shift]; kick(true); });
  $effect(() => { if (!reading) kick(); });
  // The words are there to be looked at, so the screen stays on while they move.
  const lit = $derived(!!p?.playing && timed); // by itself: `p` is new with every tick of a song, and the lock was given back and asked for again each time
  const page = here();
  // It ends as the page is left: behind another one no effect runs, and the screen would stay on there. `page.on` runs it again when the page is back.
  $effect(() => { if (!lit || page?.on === false) return; const end = stayAwake(), off = page?.leaves(end); return () => { off?.(); end(); }; });

  // ---- The bar ----

  let stirred = $state(true), rests: ReturnType<typeof setTimeout> | undefined, inBar = $state(false);
  function stir(ms = 2600) { stirred = true; clearTimeout(rests); rests = setTimeout(() => (stirred = false), ms); }
  $effect(() => { void song; stir(4500); return () => clearTimeout(rests); });
  const shows = $derived(stirred || inBar || !p?.playing || !!problem || reading);
  $effect(() => { void [split.on, prefs.menu]; clears(shows); });
  const press = (what: "play" | "pause" | "next" | "prev") => { if (p) now.press(p.id, what).catch(() => {}); };
</script>

<svelte:window onpointermove={() => stir()} onpointerdown={() => stir()} onkeydown={() => stir()} />

<h1 class="sr">Lyrics</h1>
<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<section class="hall" data-scheme="dark" class:hides={!shows} class:reading data-watched={p?.playing ? "" : undefined} aria-label="Lyrics" style:--under="{-under}px" bind:this={hall}>
  {#if !p}
    {#if now.known}<div class="none"><p class="big">Play a song</p><p>Its words come here as they are sung. Any player on this PC will do.</p></div>{/if}
  {:else if text}
    {#key song}<div class="plain nobar"><h2>{name}</h2>{#if reading && own}<div class="jump">{#each got!.lines as l, i (i)}{#if l.text}<button aria-current={i === sings ? "true" : undefined} onclick={() => player.seek(Math.max(0, l.at - shift))}>{l.text}</button>{:else}<br />{/if}{/each}</div>{:else}<p>{text}</p>{/if}</div>{/key}
  {:else if poor}
    <div class="none"><p class="big">{line || name}</p></div>
  {/if}
  <p class="sr" aria-live="off">{line}</p>

  {#if p}
    <div class="song">
      <div class="pic"><Sleeve name={name} src={pic} /></div>
      <div class="who"><b>{name}</b><span role="status" class:said={said || now.problem}>{said || now.problem || byLine(p)}</span></div>
    </div>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="bar" onpointerenter={() => (inBar = true)} onpointerleave={() => (inBar = false)} onfocusin={(e) => (inBar = (e.target as Element).matches(":focus-visible"))} onfocusout={() => (inBar = false)}>
      <div class="keys">
        {#if p.can.prev}<button class="k" aria-label="Previous song" onclick={() => press("prev")}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M18.5 6.3v11.4L9.2 12zM6 6h2.3v12H6z" /></svg></button>{/if}
        {#if p.playing ? p.can.pause : p.can.play}<button class="k go" aria-label={p.playing ? "Pause" : "Play"} onclick={() => press(p.playing ? "pause" : "play")}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={p.playing ? "M4 3.2h2.8v9.6H4zM9.2 3.2H12v9.6H9.2z" : "M5 3.2v9.6L12.6 8z"} /></svg></button>{/if}
        {#if p.can.next}<button class="k" aria-label="Next song" onclick={() => press("next")}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5.5 6.3v11.4l9.3-5.7zM15.7 6H18v12h-2.3z" /></svg></button>{/if}
      </div>
      <div class="more">
        {#if timed}<button class="btn sm" aria-pressed={reading} onclick={() => (reads = reading ? "" : song)}>All words</button>{/if}
        {#if timed && !reading}
          <div class="when" role="group" aria-label="When the words come">
            <button class="k" aria-label="Words earlier" onclick={() => nudge(0.25)}><svg viewBox="0 0 24 24" aria-hidden="true"><path class="arrow" d="M14.5 6 8.5 12l6 6" /></svg></button>
            <span aria-live="polite">{shift ? `${Math.abs(shift)} s ${shift > 0 ? "earlier" : "later"}` : "Timing"}</span>
            <button class="k" aria-label="Words later" onclick={() => nudge(-0.25)}><svg viewBox="0 0 24 24" aria-hidden="true"><path class="arrow" d="m9.5 6 6 6-6 6" /></svg></button>
          </div>
        {/if}
        {#if problem}<button class="btn sm" onclick={() => { words = { song: "" }; }}>Try again</button>
        {:else if got?.found}<button class="btn sm" onclick={() => ask(song, true)}>Wrong words</button>{/if}
        {#if !text}<button class="btn sm" aria-pressed={calm} onclick={turnCalm}>Calm</button>{/if}
      </div>
    </div>
  {/if}
</section>

<style>
  .sr { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  /* It fills the page, under the menu and the tabs too. */
  .hall { --side: inherit; container: hall / inline-size; position: absolute; inset: 0; overflow: hidden; background: #0b0706; color: #fff; text-shadow: none; } /* the app puts a light behind bare words on a picture: here the ground is dark */
  .hall > :global(canvas) { position: absolute; inset: 0; width: 100%; height: 100%; display: block; }
  .reading > :global(canvas) { visibility: hidden; }
  /* The tabs have words on glass, and the light of the stage goes by under them. */
  :global(html[data-holds~="hall"] .shell .subs) { background: var(--glass-solid) !important; } /* glass goes grey over the dark stage */
  /* The stage has the window for itself while the mouse rests. In two halves the menu belongs to the other page too, so it stays. */
  :global(html[data-holds~="hall"] .shell :is(.chrome, .winbar)) { transition: opacity 320ms var(--ease-out); }
  :global(html[data-holds~="hall"][data-holds~="bare"]:not([data-holds~="duo"]) .shell :is(.chrome, .winbar):not(:hover, :focus-within, :has([aria-expanded="true"]))) { opacity: 0; }
  /* With the menu at the left side the stage goes on under it. Only there --side is a width. */
  :global(.shell.side .stage:not(.duo) > main:has(.hall)) { left: calc(-1 * var(--side)); }
  :global(.shell.side .stage:not(.duo)) .song { left: calc(26px + var(--side)); transition: transform 320ms var(--ease-out); }
  :global(.shell.side .stage:not(.duo)) .hides .song { transform: translateX(calc(-1 * var(--side))); }
  :global(.shell.side .stage:not(.duo)) :is(.none, .plain) { left: var(--side); }
  .none, .plain { position: absolute; inset: var(--top) 0 0; display: grid; align-content: center; justify-items: center; gap: 10px; padding: 0 60px 90px; text-align: center; color: #fff; font-size: 20px; }
  .none p, .plain p, h2 { margin: 0; }
  .none .big, h2 { font-family: var(--serif); font-style: italic; font-weight: 400; font-size-adjust: none; line-height: 1.05; font-size: clamp(56px, 9vw, 150px); text-wrap: balance; overflow-wrap: anywhere; }
  .plain { align-content: start; overflow-y: auto; padding-top: 30px; padding-bottom: 170px; }
  h2 { font-size: clamp(40px, 5vw, 76px); margin-bottom: 18px; }
  .plain p { white-space: pre-line; overflow-wrap: anywhere; font-family: var(--serif); font-size-adjust: none; font-size: 27px; line-height: 1.5; }

  .jump { display: grid; justify-items: center; justify-self: stretch; }
  .jump button { max-width: 100%; min-height: 44px; padding: 2px 20px; border-radius: 14px; font-family: var(--serif); font-size-adjust: none; font-size: 27px; line-height: 1.5; color: #fff; opacity: 0.68; overflow-wrap: anywhere; transition: opacity 200ms var(--ease-out); }
  .jump button[aria-current] { opacity: 1; }
  @media (hover: hover) and (pointer: fine) { .jump button:hover { opacity: 1; background: rgb(255 255 255 / 0.1); } }

  .bar { position: absolute; z-index: 2; right: 26px; bottom: 22px; translate: 0 var(--under, 0); display: flex; align-items: center; gap: 16px; width: max-content; max-width: calc(100% - 48px); padding: 8px 14px 8px 10px; border-radius: 20px; color: var(--ink); background: var(--glass-solid); border: 1px solid var(--glass-edge); box-shadow: var(--shadow); transition: opacity 260ms var(--ease-out), transform 260ms var(--ease-out); }
  .hides { cursor: none; }
  .hides .bar { opacity: 0; transform: translateY(14px); pointer-events: none; }
  .hides .bar:has(:focus-visible) { opacity: 1; transform: none; pointer-events: auto; }
  .song::before { content: ""; position: absolute; z-index: -1; inset: -90px -120px -60px -60px; background: radial-gradient(closest-side, rgb(0 0 0 / 0.55), transparent); pointer-events: none; } /* a large word can go by behind it */
  .song { position: absolute; z-index: 1; left: 26px; bottom: 26px; translate: 0 var(--under, 0); display: flex; align-items: center; gap: 12px; max-width: calc(100% - 52px); }
  .pic { flex: none; position: relative; width: 46px; height: 46px; border-radius: 10px; overflow: hidden; }
  .who { display: grid; min-width: 0; max-width: 340px; line-height: 1.3; }
  .who > * { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .who b { font-size: 18px; }
  .who span { font-size: 15.5px; opacity: 0.78; }
  .who .said { white-space: normal; }
  .keys, .more { flex: none; display: flex; align-items: center; gap: 6px; } /* 705 px in all: a half is 800 (split-logic.ts) */
  .when { display: flex; align-items: center; }
  .when span { width: 104px; text-align: center; font-size: 15px; white-space: nowrap; } /* one width, so the arrows stay under the hand */
  .k .arrow { fill: none; stroke: currentColor; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  .k { display: grid; place-items: center; width: 42px; height: 42px; border-radius: 50%; transition: transform 140ms var(--ease-out), background-color 140ms var(--ease-out); }
  .k:active { transform: scale(0.94); }
  .k svg { width: 24px; height: 24px; fill: currentColor; }
  .go { background: var(--accent); color: var(--accent-ink); }
  .go svg { width: 19px; height: 19px; }
  .more .btn { min-height: 34px; font-size: 15px; }
  .more .btn[aria-pressed="true"] { background: var(--accent); color: var(--accent-ink); border-color: var(--accent); }
  @media (hover: hover) and (pointer: fine) { .k:not(.go):hover { background: var(--hover); } }
  @container hall (max-width: 1340px) { .song { bottom: 92px; } }
  @container hall (max-width: 1564px) { :global(.shell.side .stage:not(.duo)) .song { bottom: 92px; } } /* the menu takes 224 of it */
</style>

<!-- Settings > Wallpapers: the picture behind every page, its colours and the glass on it, tried on a piece of Overview. Colour, glass and
     picture never change each other. The second half is what plays when nobody is here. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import Away from "$lib/look/Away.svelte";
  import Mine from "$lib/look/Mine.svelte";
  import Sample from "$lib/look/Sample.svelte";
  import Slide from "$lib/look/Slide.svelte";
  import { clearNow, edgesNow, fileOf, idNow, keepTune, kindNow, prepare, tuneNow, wall } from "$lib/look/wall.svelte";
  import { facesOf, FONTS } from "$lib/look/font-logic";
  import { GLASSES, SMALL, WALLS, isFlat, isFresh, wallOf, FRESH, type Tune } from "$lib/look/wall-logic";
  import { NAMES } from "$lib/idle/idle-logic";
  import { onPhone } from "$lib/phone";
  import { leaves } from "$lib/shell/keep.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import { choosePalette, palettes, reveal, schemeIsDark, setScheme, theme, type SchemePick } from "$lib/theme.svelte";

  let mode = $state<"wall" | "away">("wall"), mine = $state(false); // `mine`: the gallery shows your own pictures
  let said = $state(""), hush: ReturnType<typeof setTimeout> | undefined;
  const say = (text: string) => { said = text; clearTimeout(hush); hush = setTimeout(() => (said = ""), 4000); };
  const save = (k: Parameters<typeof setPref>[0], v: never) => setPref(k, v).catch((e) => say(String(e)));
  const phone = onPhone();
  const schemes: { v: SchemePick; label: string }[] = [{ v: "dark", label: "Dark" }, { v: "light", label: "Light" }, { v: "auto", label: "Auto" }];

  const id = $derived(prefs.background), pic = $derived(!!fileOf(id, true)), tune = $derived(tuneNow());
  const walls = $derived(WALLS.filter((w) => w.id !== "own" || !phone || prefs.wallOwn));
  const name = $derived(mode === "away" ? NAMES.find(([n]) => n === wall.scene)?.[1] : wallOf(id).label);
  $effect(() => { wall.scene = mode === "away" ? wall.scene || NAMES.find(([n]) => !prefs.idleOut.includes(n))![0] : ""; });
  leaves(() => { const was = wall.scene; wall.scene = ""; wall.trial = {}; return () => { wall.scene = was; }; }); // the page waits behind another one: that one has the wallpaper
  $effect(() => () => { wall.scene = ""; wall.trial = {}; clearTimeout(hush); });

  const whole = () => { wall.back = true; void goto("/"); };
  let newest = 0, newestFont = 0;
  /** The new wallpaper is read first, then it fades in: nothing blinks. A second press while it is read wins. */
  async function pick(next: string) {
    const me = ++newest;
    await prepare(schemeIsDark(), next);
    if (me === newest) void reveal(() => { wall.trial = {}; void save("background", next as never); });
  }
  /** Read first, then one crossfade: no line of the page breaks twice. */
  async function pickFont(f: string) {
    const me = ++newestFont;
    await Promise.race([Promise.all(facesOf(f).map((x) => document.fonts.load(x, "a0"))), new Promise((r) => setTimeout(r, 900))]).catch(() => {});
    if (me === newestFont && f !== prefs.font) void reveal(() => void save("font", f as never));
  }
  function press(w: string) {
    if (w === "own" && !phone && (id === "own" || !prefs.wallOwn)) mine = true;
    else if (w !== id) void pick(w);
  }
  // A slider shows what it does at once, and saves when it is let go.
  const turn = (t: Partial<Tune>) => { wall.trial = { ...wall.trial, id, tune: { ...tune, ...t } }; };
  const kept = () => { const t = wall.trial; wall.trial = {}; if (t.tune) keepTune(id, t.tune).catch((e) => say(String(e))); if (t.edges !== undefined) void save("wallEdges", t.edges as never); if (t.clear !== undefined) void save("glassClear", t.clear as never); };
  const fresh = () => { void keepTune(id, FRESH).catch((e) => say(String(e))); if (prefs.wallEdges) void save("wallEdges", 0 as never); };

  function keys(e: KeyboardEvent) {
    const by = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!by || e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey || e.shiftKey || mine || (e.target as Element).closest?.("input, textarea, [role=radiogroup], .subs, .areas, .rail, [role=dialog]")) return;
    const all: string[] = mode === "away" ? NAMES.map(([n]) => n) : walls.filter((w) => w.id !== "own" || prefs.wallOwn).map((w) => w.id), to = all[(all.indexOf(mode === "away" ? wall.scene : id) + by + all.length) % all.length];
    e.preventDefault();
    if (mode === "away") wall.scene = to; else void pick(to);
  }
  const strip = $derived(schemeIsDark() ? "d" : "l");
  const small = (w: string) => { const i = SMALL.indexOf(w); return i < 0 ? undefined : `url(/wall/small-${strip}.jpg) 0 ${(100 * i) / (SMALL.length - 1)}% / 100% auto`; };
</script>

<svelte:window onkeydown={keys} />

<div class="wp" class:away={mode === "away"}>
  <header>
    <h1 class="serif-i">{name}</h1>
    <div class="pane pick"><Segmented label="What to change" options={[{ v: "wall", label: "Wallpaper" }, { v: "away", label: "When away" }]} value={mode} onchange={(v) => (mode = v)} /></div>
    {#if mode === "wall"}<button class="btn whole pane selfglass" onclick={whole}>See the whole app</button>{/if}
  </header>

  {#if mode === "wall"}<Sample />{:else}<div class="sample"></div>{/if}

  <section class="card gal nobar" class:seven={mode === "away"} data-tell={mode === "wall" ? "A press puts a picture behind every page." : "The slow scenes, and which of them play."} aria-label={mode === "wall" ? "Wallpapers" : "Slow scenes"}>
    {#if mode === "away"}<Away part="scenes" {save} onsay={say} />
    {:else if mine}<Mine onback={() => (mine = false)} ontaken={() => { if (id !== "own") void pick("own"); }} onsay={say} />
    {:else}
      {#each walls as w (w.id)}
        <button class="tile" aria-pressed={w.id === id} data-wall={w.id} onclick={() => press(w.id)}>
          <i class={w.id} style:background={w.id === "own" && prefs.wallOwn ? `url("${fileOf("own", true)}") center / cover` : small(w.id)}>{#if w.id === "own" && !prefs.wallOwn}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>{/if}</i>
          <span>{w.label}</span>
        </button>
      {/each}
    {/if}
  </section>

  <section class="card ed nobar" data-tell="The colour, the font, the glass and the picture, each by itself." aria-label="The look">
    {#if mode === "away"}<Away part="rows" {save} onsay={say} />
    {:else}
      <h2>Colour</h2>
      <Segmented label="Light or dark" options={schemes} value={theme.scheme} onchange={setScheme} />
      <div class="dots" role="group" aria-label="Palette">
        {#each palettes() as t (t.id)}
          <button aria-pressed={t.id === theme.palette} onclick={(e) => choosePalette(t.id, e)}><i data-palette={t.id} data-scheme={schemeIsDark() ? "dark" : "light"}></i>{t.label}</button>
        {/each}
      </div>
      <h2>Font</h2>
      <div class="fonts" role="group" aria-label="Font">
        {#each FONTS as f (f.id)}<button aria-pressed={f.id === prefs.font} data-font-of={f.id} style:font-family={`"${f.family}"`} onclick={() => pickFont(f.id)}>{f.label}</button>{/each}
      </div>
      {#if pic}<div class="glow"><span>Light behind words<small>Only in light mode</small></span><Switch on={prefs.wordGlow} label="Light behind words" onchange={(on) => save("wordGlow", on as never)} /></div>{/if}
      <h2>Glass</h2>
      <Segmented label="Glass" options={GLASSES.map(([v, label]) => ({ v, label }))} value={kindNow()} onchange={(v) => save("glassKind", v as never)} />
      <Slide label="See through" value={clearNow()} oninput={(clear) => (wall.trial = { ...wall.trial, clear })} ondone={kept} />
      {#if pic}
        <h2>Picture</h2>
        <Slide label="Brightness" sign min={-20} max={20} value={tune.bright} oninput={(bright) => turn({ bright })} ondone={kept} />
        <Slide label="Contrast" sign min={-20} max={20} value={tune.contrast} oninput={(contrast) => turn({ contrast })} ondone={kept} />
        <Slide label="Dark edges" value={edgesNow()} oninput={(edges) => (wall.trial = { ...wall.trial, edges })} ondone={kept} />
        {#if wallOf(idNow()).lit}<Slide label="Light" max={150} value={tune.shine} oninput={(shine) => turn({ shine })} ondone={kept} />{/if}
        <button class="btn foot" disabled={isFresh(tune) && !edgesNow()} onclick={fresh}>Put it back</button>
      {/if}
      <button class="btn foot low" onclick={whole}>See the whole app</button>
    {/if}
  </section>
  <p class="say float" class:on={said} role="status">{said}</p>
</div>

<style>
  /* It fills the window: the name on the line of the tabs, a page to try it on, the pictures under it, and the choices beside it. */
  .wp { position: absolute; inset: var(--top) 12px 12px 24px; display: grid; grid: 48px minmax(0, 1fr) auto / minmax(0, 1fr) 348px; gap: 12px; }
  :global(.side .main:not(.duo *)) .wp { top: 6px; }
  header { display: flex; align-items: center; gap: 18px; padding-left: 8px; justify-self: start; }
  h1 { margin: 0; font-size: 42px; line-height: 1; font-weight: 400; font-size-adjust: none; color: var(--accent); white-space: nowrap; }
  .away h1 { color: #fff; text-shadow: 0 1px 12px #000; }
  .pick { border-radius: 999px; }
  :global([data-bg="pic"]) .pick { background: var(--glass); }
  .whole { font-size: 15px; }
  .wp > :global(.sample) { grid-area: 2 / 1; }
  .low { display: none; }
  @media (max-width: 1500px) { header .whole { display: none; } .low { display: inline-flex; } h1 { font-size: 36px; } .wp .gal { column-gap: 5px; } .gal :global(.tile) { font-size: 12px; } .wp .gal :global(.tile > span) { margin-right: -4px; padding-inline: 1px 0; letter-spacing: -0.06em; font-weight: 500; } } /* no bold name: it would break in its middle */
  /* The tabs of the app stand on the same line. In a small window the name goes: the one that is chosen says it in the pictures too. */
  @media (max-width: 1290px) and (min-width: 721px) { :global(.side .main:not(.duo *)) h1 { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); } }
  @media (max-width: 1290px) and (min-width: 721px) { .wp { grid-template-columns: minmax(0, 1fr) 310px; } .wp .ed { padding-inline: 14px; } .wp .gal { gap: 10px 3px; padding: 12px 10px; } }
  .gal { grid-area: 3 / 1; display: grid; grid-template-columns: repeat(8, minmax(0, 1fr)); gap: 10px; align-items: start; max-height: 240px; overflow-y: auto; padding: 14px; }
  .seven { grid-template-columns: repeat(7, minmax(0, 1fr)); }
  .ed { grid-column: 2; grid-row: 2 / 4; overflow-y: auto; padding: 18px 20px; }
  .ed :global([role=radio]) { padding-inline: 2px; } /* five in one row: "Never" was cut */
  .ed h2 { margin: 22px 0 8px; font-size: 17px; font-weight: 700; }
  .ed h2:first-child { margin-top: 0; }
  .foot { margin-top: 16px; }
  .gal :global(.tile) { min-width: 0; padding: 0; text-align: left; font-size: 14px; color: var(--ink-soft); }
  .gal :global(.tile > i) { display: grid; place-items: center; aspect-ratio: 16 / 9; overflow: hidden; border-radius: 12px; border: 1px solid var(--card-line); background: var(--bg) center / cover; }
  .gal :global(.tile > span) { display: block; overflow-wrap: anywhere; padding: 6px 2px 0; line-height: 1.15; letter-spacing: -0.035em; }
  .gal :global(.tile svg) { width: 22px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .gal :global(.tile[aria-pressed="true"]) { color: var(--ink); font-weight: 700; }
  .gal :global(.tile[aria-pressed="true"] > i) { outline: 3px solid var(--accent); outline-offset: 1px; }
  @media (hover: hover) and (pointer: fine) { .gal :global(.tile:not(:disabled):hover) { color: var(--ink); } }
  .gal i.tint { background: radial-gradient(circle at 20% 25%, color-mix(in srgb, var(--accent) 45%, transparent), transparent 60%), radial-gradient(circle at 85% 70%, color-mix(in srgb, var(--gold) 38%, transparent), transparent 60%), var(--bg); }
  .gal i.grain { background: url("/grain.png") 0 0 / 128px, var(--bg); }
  .dots { display: grid; grid-template-columns: repeat(5, auto); justify-content: space-between; gap: 8px 2px; margin-top: 14px; }
  .dots button { display: grid; justify-items: center; gap: 4px; padding: 3px 0 0; font-size: 13px; letter-spacing: -0.03em; color: var(--ink-soft); white-space: nowrap; }
  .dots i { width: 34px; height: 34px; border-radius: 50%; border: 1px solid var(--card-line); background: linear-gradient(135deg, var(--accent) 50%, var(--fill) 50%); }
  .dots button[aria-pressed="true"] { color: var(--ink); font-weight: 700; }
  .dots button[aria-pressed="true"] i { outline: 3px solid var(--accent); outline-offset: 2px; }
  .fonts { display: grid; grid-template-columns: 1fr 1fr; gap: 6px; }
  .fonts button { min-height: 40px; padding: 4px 12px; border: 1px solid var(--card-line); border-radius: 999px; font-size: 15px; color: var(--ink-soft); white-space: nowrap; }
  .fonts button[aria-pressed="true"] { border-color: transparent; background: var(--accent); color: var(--accent-ink); }
  @media (hover: hover) and (pointer: fine) { .fonts button:not([aria-pressed="true"]):hover { color: var(--ink); } }
  .glow { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 44px; margin-top: 10px; }
  .glow small { display: block; font-size: 13px; line-height: 1.2; color: var(--ink-soft); }
  .say { position: fixed; z-index: 30; left: 50%; bottom: 24px; translate: -50%; margin: 0; padding: 10px 20px; border-radius: 999px; opacity: 0; pointer-events: none; transition: opacity 180ms var(--ease-out); }
  .say.on { opacity: 1; }
  @media (max-width: 720px) {
    .fonts button { min-height: 44px; }
    .wp { position: static; display: grid; grid: none; gap: 12px; }
    header { flex-wrap: wrap; gap: 8px 14px; padding: 0; }
    .wp > :global(.sample) { display: none; }
    .gal, .ed { grid-area: auto; max-height: none; }
    .gal, .seven { grid-template-columns: repeat(3, minmax(0, 1fr)); }
  }
  /* A half has no room for the page to try it on. The wallpaper stands around it anyway, so the pictures get that room. */
  @container half (max-width: 1000px) {
    .wp { grid-template-columns: minmax(0, 1fr) 320px; }
    .wp > :global(.sample) { display: none; }
    .gal, .seven { grid-area: 2 / 1 / 4; align-content: start; grid-template-columns: repeat(3, minmax(0, 1fr)); max-height: none; }
    .pick { white-space: nowrap; }
  }
</style>

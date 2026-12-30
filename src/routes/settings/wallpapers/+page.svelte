<!-- Settings > Wallpapers: the picture behind every page, its colours and the glass. Each is seen at once, on the window itself.
     Colour, glass and picture never change each other. -->
<script lang="ts">
  import Board from "$lib/look/Board.svelte";
  import Mine from "$lib/look/Mine.svelte";
  import Slide from "$lib/look/Slide.svelte";
  import { edgesNow, fileOf, kindNow, prepare, wall } from "$lib/look/wall.svelte";
  import { GLASSES, SMALL, WALLS, wallOf } from "$lib/look/wall-logic";
  import { onPhone } from "$lib/phone";
  import { leaves } from "$lib/shell/keep.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import { choosePalette, palettes, reveal, schemeIsDark, setScheme, theme, type SchemePick } from "$lib/theme.svelte";

  let mine = $state(false); // `mine`: the gallery shows your own pictures
  let said = $state(""), hush: ReturnType<typeof setTimeout> | undefined;
  const say = (text: string) => { said = text; clearTimeout(hush); hush = setTimeout(() => (said = ""), 4000); };
  const save = (k: Parameters<typeof setPref>[0], v: never) => setPref(k, v).catch((e) => say(String(e)));
  const phone = onPhone();
  const schemes: { v: SchemePick; label: string }[] = [{ v: "dark", label: "Dark" }, { v: "light", label: "Light" }, { v: "auto", label: "Auto" }];

  const id = $derived(prefs.background), pic = $derived(!!fileOf(id, true));
  const walls = $derived(WALLS.filter((w) => w.id !== "own" || !phone || prefs.wallOwn));
  leaves(() => { wall.trial = {}; }); // the page waits behind another one: that one has the wallpaper
  $effect(() => () => { wall.trial = {}; clearTimeout(hush); });

  let newest = 0;
  /** The new wallpaper is read first, then it fades in: nothing blinks. A second press while it is read wins. */
  async function pick(next: string) {
    const me = ++newest;
    await prepare(schemeIsDark(), next);
    if (me === newest) void reveal(() => { wall.trial = {}; void save("background", next as never); });
  }
  function press(w: string) {
    if (w === "own" && !phone && (id === "own" || !prefs.wallOwn)) mine = true;
    else if (w !== id) void pick(w);
  }
  // The slider shows what it does at once, and saves when it is let go. It has the number of the look that is on.
  const kept = () => { const tried = wall.trial; wall.trial = {}; if (Object.keys(tried).length) void save("wallEdges", { ...prefs.wallEdges, ...tried } as never); };

  function keys(e: KeyboardEvent) {
    const by = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!by || e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey || e.shiftKey || mine || (e.target as Element).closest?.("input, textarea, [role=radiogroup], .subs, .areas, .rail, [role=dialog]")) return;
    const all: string[] = walls.filter((w) => w.id !== "own" || prefs.wallOwn).map((w) => w.id), to = all[(all.indexOf(id) + by + all.length) % all.length];
    e.preventDefault();
    void pick(to);
  }
  const strip = $derived(schemeIsDark() ? "d" : "l");
  const small = (w: string) => { const i = SMALL.indexOf(w); return i < 0 ? undefined : `url(/wall/small-${strip}.jpg) 0 ${(100 * i) / (SMALL.length - 1)}% / 100% auto`; };
</script>

<svelte:window onkeydown={keys} />

<Board name={wallOf(id).label} {said}>
  <section class="card gal nobar" aria-label="Wallpapers">
    {#if mine}<Mine on={id === "own"} onback={() => (mine = false)} ontaken={() => { if (id !== "own") void pick("own"); }} onsay={say} />
    {:else}
      {#each walls as w (w.id)}
        <button class="tile" aria-pressed={w.id === id} data-wall={w.id} onclick={() => press(w.id)}>
          <i class={w.id} style:background={w.id === "own" && prefs.wallOwn ? `url("${fileOf("own", true)}") center / cover` : small(w.id)}>{#if w.id === "own" && !prefs.wallOwn}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>{/if}</i>
          <span>{w.label}</span>
        </button>
      {/each}
    {/if}
  </section>
  <section class="card ed nobar" aria-label="The look">
    <h2>Colour</h2>
    <Segmented label="Light or dark" options={schemes} value={theme.scheme} onchange={setScheme} />
    <div class="dots" role="group" aria-label="Palette">
      {#each palettes() as t (t.id)}
        <button aria-pressed={t.id === theme.palette} onclick={(e) => choosePalette(t.id, e)}><i data-palette={t.id} data-scheme={schemeIsDark() ? "dark" : "light"}></i>{t.label}</button>
      {/each}
    </div>
    <h2>Glass</h2>
    <Segmented label="Glass" options={GLASSES.map(([v, label]) => ({ v, label }))} value={kindNow()} onchange={(v) => save("glassKind", v as never)} />
    {#if pic}
      <h2>Picture</h2>
      <Slide label="Dark edges" value={edgesNow()} oninput={(n) => (wall.trial = { [schemeIsDark() ? "dark" : "light"]: n })} ondone={kept} />
    {/if}
  </section>
</Board>

<style>
  .gal button.tile > i.tint { background: radial-gradient(circle at 20% 25%, color-mix(in srgb, var(--accent) 45%, transparent), transparent 60%), radial-gradient(circle at 85% 70%, color-mix(in srgb, var(--gold) 38%, transparent), transparent 60%), var(--bg); }
  .gal button.tile > i.grain { background: url("/grain.png") 0 0 / 128px, var(--bg); }
  .dots { display: grid; grid-template-columns: repeat(5, minmax(0, 1fr)); gap: 8px 0; margin-top: 14px; }
  .dots button { display: grid; grid-template-columns: 100%; justify-items: center; gap: 4px; padding: 3px 0 0; font-size: 12.5px; letter-spacing: -0.03em; color: var(--ink-soft); white-space: nowrap; }
  .dots i { width: 34px; height: 34px; border-radius: 50%; border: 1px solid var(--card-line); background: linear-gradient(135deg, var(--accent) 50%, var(--fill) 50%); }
  .dots button[aria-pressed="true"] { color: var(--ink); }
  .dots button[aria-pressed="true"] i { outline: 3px solid var(--accent); outline-offset: 2px; }
  @media (min-width: 721px) and (max-width: 1290px) { .dots button { font-size: 11px; } }
  @container half (max-width: 1000px) { .dots button { font-size: 11px; } }
</style>

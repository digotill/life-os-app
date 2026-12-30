<!-- The episodes or chapters of one title, a season at a time: wide pictures side by side, chapters in columns. A press plays one. An episode shows a
     frame of its video, made while it is on screen and never from a file that is online only. All rows are the same height, so of a long list only
     the ones in view are there. On the phone each episode is a line. -->
<script lang="ts">
  import { untrack, type Snippet } from "svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Select from "$lib/ui/Select.svelte";
  import { onPhone, phone } from "$lib/phone";
  import { inBox } from "$lib/shell/keep.svelte";
  import { looked, look, made } from "./captures.svelte";
  import { url, type Clip, type Entry } from "./library";
  import { lengths, prog } from "./progress.svelte";
  import { isRead, rowName, rowSaid, rowsIn, seasonsOf } from "./said-logic";
  import { makeThumbs, probeLengths } from "./thumbs";

  let { kind, items, now, wide, why, off, fix, onplay, onmark }: {
    kind: string; items: Entry[]; /** the file he is in, -1 for none */ now: number; /** the wide picture of the title, "" for none */ wide: string; /** why a file cannot be opened */ why: (e: Entry) => string; off: (e: Entry) => boolean;
    /** what mends such a file */ fix?: Snippet<[Entry]>; onplay: (n: number) => void; onmark?: (e: Entry) => void;
  } = $props();

  const plain = $derived(isRead(kind));
  // The grid as the CSS lays it: how many stand side by side, and the height of a row with its gap.
  let size = $state<DOMRectReadOnly>();
  const least = $derived(plain ? 330 : 270), gap = $derived(plain ? 12 : 18), width = $derived(size?.width ?? 0);
  const cols = $derived(phone.current || !width ? 1 : Math.max(1, Math.floor((width + gap) / (least + gap))));
  const H = $derived(plain ? (phone.current ? 56 : 52) : phone.current ? 84 : Math.max(150, (((width + gap) / cols - gap) * 9) / 16) + 84);
  const seasons = $derived(seasonsOf(items)), named = $derived(seasons.map((v) => ({ v, label: v || "Other" })));
  let picked = $state<string>();
  const season = $derived(picked !== undefined && seasons.includes(picked) ? picked : (items[Math.max(0, now)]?.sub ?? ""));
  const rows = $derived(items.map((e, i) => ({ e, i })).filter(({ e }) => !seasons.length || e.sub === season));

  // Where the list stands in the box that scrolls it, in whole rows: a small move builds nothing.
  let list = $state<HTMLElement>(), top = $state(0), view = $state(innerHeight);
  inBox(() => list, (box) => {
    let asked = 0;
    const read = () => {
      asked = 0;
      if (!list || !box) return;
      const r = list.getBoundingClientRect(), b = box.getBoundingClientRect(), z = r.width / list.offsetWidth || 1; // a half of the window is drawn smaller
      top = Math.floor((b.top - r.top) / z / H) * H; view = b.height / z + H;
    };
    const soon = () => { asked ||= requestAnimationFrame(read); };
    soon();
    const ro = new ResizeObserver(soon); // the window, or something above that grew
    if (list) ro.observe(list);
    if (box) ro.observe(box);
    box?.addEventListener("scroll", soon, { passive: true });
    return () => { cancelAnimationFrame(asked); ro.disconnect(); box?.removeEventListener("scroll", soon); };
  });
  const lines = $derived(Math.ceil(rows.length / cols));
  const inRows = $derived(width ? rowsIn(lines, top, view, H, cols) : ([0, Math.min(lines, 24)] as [number, number])); // before the first layout: what can be in view
  const built = $derived([inRows[0] * cols, Math.min(rows.length, inRows[1] * cols)] as const);
  const seen = $derived(rows.slice(Math.max(0, Math.floor(top / H)) * cols, Math.max(0, Math.ceil((top + view) / H)) * cols).map(({ e }) => e));

  // The pictures and the lengths of what is on screen. A file that is online only is never read: that would download it.
  const tried = new Set<string>();
  const pic = (e: Entry) => (e.art && url(e.art)) || (e.key && looked[e.key] !== 1 && (made[e.key] || e.thumb) ? url(made[e.key] || e.thumb!) : "") || wide;
  $effect(() => {
    if (plain || onPhone()) return;
    const here = seen.filter((e) => e.key && e.cloud === false && !e.bad);
    if (!here.length) return;
    let stops: (() => void)[] = [];
    const t = setTimeout(() => untrack(() => {
      const bare = here.filter((e) => !e.art && !e.thumb && !made[e.key!]).map((e): Clip => ({ game: "", name: e.name, path: e.path, size: e.size, mtime: e.mtime, key: e.key!, thumb: "", cloud: false }));
      stops = [
        makeThumbs(bare, true, new Set(bare.map((c) => c.key)), looked, (key, path) => (made[key] = path), look, tried),
        probeLengths(here.filter((e) => !lengths.get(e.rel)).map((e) => ({ path: e.path, key: e.rel, cloud: false }) as Clip), {}, (rel, sec) => lengths.set(rel, sec)),
      ];
    }), 300);
    return () => { clearTimeout(t); stops.forEach((s) => s()); };
  });
  const long = (rel: string) => { lengths.ver; return lengths.get(rel) ?? 0; };
</script>

<section class="eps" class:plain aria-label={plain ? "Chapters" : "Episodes"}>
  <header>
    <h2 class="media-h">{plain ? "Chapters" : "Episodes"}</h2>
    {#if seasons.length > 4}<Select label="Season" options={named.map(({ v, label }) => ({ value: v, label }))} bind:value={() => season, (v) => (picked = v)} />
    {:else if seasons.length}<Segmented label="Season" options={named} value={season} onchange={(v) => (picked = v)} />{/if}
  </header>
  <div class="list" bind:this={list} bind:contentRect={size} style:padding-top="{inRows[0] * H}px" style:padding-bottom="{(lines - inRows[1]) * H}px">
    {#each rows.slice(...built) as { e, i }, n (e.rel)}
      {@const p = prog.map[e.rel]}{@const s = rowSaid(kind, p, plain ? 0 : long(e.rel))}{@const src = plain ? "" : pic(e)}{@const no = why(e)}
      <div class="row" class:now={i === now} class:off={off(e)}>
        <button class="play" disabled={off(e)} aria-current={i === now ? "true" : undefined} aria-label={[plain ? e.name : rowName(e.name, built[0] + n + 1), no || s.note].filter(Boolean).join(", ")} onclick={() => onplay(i)}>
          {#if !plain}<span class="shot">{#if src}<img {src} alt="" draggable="false" decoding="async" loading="lazy" />{:else}<i>{built[0] + n + 1}</i>{/if}{#if s.ratio >= 0}<span class="bar"><span style:transform="scaleX({s.ratio})"></span></span>{/if}</span>{/if}
          <span class="txt"><span class="name">{plain ? e.name : rowName(e.name, built[0] + n + 1)}</span>{#if no || s.note}<span class="note" class:bad={!!no}>{no || s.note}</span>{/if}</span>
          {#if i === now}<svg class="go" viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.2v9.6L12.6 8z" /></svg>{/if}
        </button>
        {@render fix?.(e)}
        {#if onmark}<button class="tick" class:done={p?.done} aria-label="{p?.done ? "Mark unwatched" : "Mark watched"}: {e.name}" onclick={() => onmark(e)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg></button>
        {:else if p?.done}<span class="tick done"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg></span>{/if}
      </div>
    {/each}
  </div>
</section>

<style>
  .eps { margin-bottom: 26px; }
  header { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 18px; min-height: 40px; margin-bottom: 12px; }
  .media-h { font-size: 23px; }
  /* They lie on the wallpaper, so the choice has a ground of its own. */
  header :global(.seg) { background: var(--glass-solid); }
  header :global(.seg button:not([aria-checked="true"])) { color: var(--ink); }
  .list { display: grid; grid-template-columns: repeat(auto-fill, minmax(270px, 1fr)); gap: 0 18px; overflow-anchor: none; }
  .row { position: relative; min-width: 0; }
  .play { display: grid; grid-template-columns: minmax(0, 1fr); align-content: start; gap: 9px; width: 100%; height: 100%; padding: 0; border-radius: 14px; text-align: left; }
  .play:disabled { cursor: default; }
  .off .shot, .off .name { opacity: 0.6; }
  .shot { position: relative; display: grid; place-items: center; width: 100%; aspect-ratio: 16 / 9; border-radius: 14px; overflow: hidden; background: color-mix(in oklab, var(--card) 88%, transparent); box-shadow: var(--shadow); }
  .shot img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
  .shot i { font-family: var(--serif); font-size: 44px; color: var(--ink-soft); }
  .now .shot { outline: 3px solid var(--accent); outline-offset: 2px; }
  .bar { position: absolute; left: 10px; right: 10px; bottom: 10px; height: 5px; border-radius: 99px; overflow: hidden; background: rgb(255 255 255 / 0.4); box-shadow: 0 0 6px rgb(0 0 0 / 0.4); }
  .bar span { position: absolute; inset: 0; border-radius: inherit; background: #fff; transform-origin: left; }
  .txt { min-width: 0; display: grid; gap: 1px; height: 57px; align-content: start; }
  .name { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 1; line-clamp: 1; overflow: hidden; overflow-wrap: anywhere; font-size: 17px; font-weight: 700; line-height: 1.35; }
  .note { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 15px; color: var(--ink); opacity: 0.85; font-variant-numeric: tabular-nums; }
  .note.bad { color: var(--accent); opacity: 1; font-size: 14px; line-height: 1.2; white-space: normal; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; }
  .go { position: absolute; left: 50%; top: calc(50% - 33px); width: 46px; height: 46px; padding: 14px; margin: -23px; border-radius: 50%; background: var(--accent); fill: var(--accent-ink); }
  .row > :global(.btn) { position: absolute; left: 10px; bottom: 74px; --glass: var(--glass-solid); }
  .tick { position: absolute; top: 8px; right: 8px; display: grid; place-items: center; width: 36px; height: 36px; padding: 0; border-radius: 50%; }
  .tick svg { width: 28px; height: 28px; padding: 6px; border-radius: 50%; border: 1.5px solid rgb(255 255 255 / 0.7); background: rgb(0 0 0 / 0.5); fill: none; stroke: #fff; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .tick.done svg { border-color: transparent; background: var(--card); stroke: var(--good); }

  /* Chapters: a name in a line, in as many columns as fit. */
  .plain .list { grid-template-columns: repeat(auto-fill, minmax(330px, 1fr)); gap: 0 12px; }
  .plain .row { display: flex; align-items: center; height: 48px; margin-bottom: 4px; padding-right: 10px; border-radius: 14px; background: color-mix(in oklab, var(--bg) 58%, transparent); }
  .plain .now { background: var(--accent); --ink: var(--accent-ink); }
  .plain .play { display: flex; align-items: center; gap: 12px; padding: 0 0 0 16px; }
  .plain .txt { flex: 1; height: auto; grid-template-columns: minmax(0, 1fr) auto; align-items: baseline; gap: 14px; }
  .plain .name { font-size: 16px; font-weight: 600; color: var(--ink); }
  .plain .go { position: static; width: 14px; height: 14px; margin: 0; padding: 0; background: none; fill: currentColor; color: var(--ink); }
  .plain .tick { position: static; width: 26px; }
  .plain .tick svg { width: 20px; height: 20px; padding: 1px; background: none; }
  @media (hover: hover) and (pointer: fine) {
    .shot img { transition: transform 260ms var(--ease-out); }
    .row:has(.play:enabled):hover .shot img { transform: scale(1.04); }
    .plain .row:has(.play:enabled):not(.now):hover { background: color-mix(in oklab, var(--bg) 78%, transparent); }
    /* An episode he has not seen keeps its ring to itself until the mouse or a key is there. */
    .tick:not(.done) { opacity: 0; transition: opacity 160ms var(--ease-out); }
    .row:hover .tick, .tick:focus-visible, .play:focus-visible ~ .tick { opacity: 1; }
    button.tick:hover svg { border-color: #fff; background: rgb(0 0 0 / 0.75); stroke: #fff; }
  }
  @media (max-width: 720px) {
    .media-h { font-size: 20px; }
    .list, .plain .list { grid-template-columns: minmax(0, 1fr); }
    .row { display: flex; align-items: center; gap: 4px; height: 80px; margin-bottom: 4px; }
    .plain .row { height: 52px; }
    .play { flex: 1; min-width: 0; display: flex; align-items: center; gap: 12px; }
    .shot { flex: none; width: 124px; }
    .shot i { font-size: 30px; }
    .bar { left: 6px; right: 6px; bottom: 6px; }
    .txt { flex: 1; height: auto; }
    .name { -webkit-line-clamp: 2; line-clamp: 2; font-size: 16px; }
    .note { font-size: 14px; }
    .go { display: none; }
    .row > :global(.btn) { position: static; }
    .tick { position: static; flex: none; width: 44px; height: 44px; }
    .tick:not(.done) svg { border-color: var(--ink-soft); background: none; stroke: var(--ink-soft); }
  }
</style>

<!-- The episodes or chapters of one title, a season at a time. A press plays the row. An episode shows a frame of its video, made while its row is on
     screen and never from a file that is online only. All rows are the same height, so of a long list only the ones in view are there. -->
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

  const plain = $derived(isRead(kind)), H = $derived(plain ? (phone.current ? 56 : 52) : phone.current ? 84 : 98); // as in the CSS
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
  const built = $derived(rowsIn(rows.length, top, view, H));
  const seen = $derived(rows.slice(Math.max(0, top / H), Math.max(0, Math.ceil((top + view) / H))).map(({ e }) => e));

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

<section class="card eps" class:plain aria-label={plain ? "Chapters" : "Episodes"} data-tell={plain ? "Its chapters; press one to read it." : "Its episodes; press one to play it."}>
  <header>
    <h2 class="media-h">{plain ? "Chapters" : "Episodes"}</h2>
    {#if seasons.length > 4}<Select label="Season" options={named.map(({ v, label }) => ({ value: v, label }))} bind:value={() => season, (v) => (picked = v)} />
    {:else if seasons.length}<Segmented label="Season" options={named} value={season} onchange={(v) => (picked = v)} />{/if}
  </header>
  <div class="list" bind:this={list} style:padding-top="{built[0] * H}px" style:padding-bottom="{(rows.length - built[1]) * H}px">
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
  .eps { padding: 18px 20px 14px; }
  header { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 14px; min-height: 36px; margin-bottom: 12px; }
  .list { --h: 98px; margin: 0 -10px; overflow-anchor: none; } /* the rows lie a little out of the line, so their pictures stand on it */
  .plain .list { --h: 52px; }
  .row { position: relative; display: flex; align-items: center; gap: 10px; height: calc(var(--h) - 4px); margin-bottom: 4px; padding-right: 12px; border-radius: 16px; }
  .now { background: color-mix(in oklab, var(--accent) 16%, transparent); }
  .play { flex: 1; min-width: 0; height: 100%; display: flex; align-items: center; gap: 16px; padding: 0 0 0 10px; border-radius: 16px; text-align: left; }
  .play:disabled { cursor: default; }
  .off .shot, .off .name { opacity: 0.6; }
  .shot { position: relative; flex: none; display: grid; place-items: center; width: 148px; height: 80px; border-radius: 11px; overflow: hidden; background: color-mix(in oklab, var(--ink) 9%, transparent); }
  .shot img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; }
  .shot i { font-family: var(--serif); font-size: 32px; color: var(--ink-soft); }
  .bar { position: absolute; left: 8px; right: 8px; bottom: 8px; height: 5px; border-radius: 99px; overflow: hidden; background: rgb(255 255 255 / 0.4); box-shadow: 0 0 6px rgb(0 0 0 / 0.4); }
  .bar span { position: absolute; inset: 0; border-radius: inherit; background: #fff; transform-origin: left; }
  .txt { flex: 1; min-width: 0; display: grid; gap: 1px; }
  .plain .txt { grid-template-columns: minmax(0, 1fr) auto; align-items: baseline; gap: 14px; }
  .name { display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; overflow-wrap: anywhere; font-size: 17px; font-weight: 700; line-height: 1.3; }
  .plain .name { -webkit-line-clamp: 1; line-clamp: 1; font-size: 16px; font-weight: 600; }
  .note { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 15px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .note.bad { color: var(--accent); }
  .go { flex: none; width: 16px; fill: currentColor; }
  .tick { flex: none; display: grid; place-items: center; width: 36px; height: 36px; padding: 0; border-radius: 50%; }
  .tick svg { width: 20px; height: 20px; padding: 3px; border-radius: 50%; border: 1.5px solid color-mix(in oklab, var(--ink) 34%, transparent); fill: none; stroke: var(--ink-soft); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  .tick.done svg { padding: 1px; border-color: transparent; stroke: var(--good); }
  @media (hover: hover) and (pointer: fine) {
    .row:has(.play:enabled):not(.now):hover { background: var(--hover); }
    /* An episode he has not seen keeps its ring to itself until the mouse or a key is there. */
    .tick:not(.done) { opacity: 0; transition: opacity 160ms var(--ease-out); }
    .row:hover .tick, .tick:focus-visible, .play:focus-visible ~ .tick { opacity: 1; }
    button.tick:hover svg { border-color: var(--good); stroke: var(--good); }
  }
  @media (max-width: 720px) {
    .eps { padding: 14px 14px 10px; }
    .list { --h: 84px; margin: 0 -8px; }
    .plain .list { --h: 56px; }
    .row { gap: 4px; padding-right: 2px; }
    .plain .row { padding-right: 8px; }
    .play { gap: 12px; padding-left: 8px; }
    .shot { width: 112px; height: 63px; }
    .bar { left: 6px; right: 6px; bottom: 6px; }
    .name { font-size: 16px; }
    .note { font-size: 14px; }
    .go { display: none; }
    .tick { width: 44px; height: 44px; }
  }
</style>

<!-- Photos, Review: new photos from a Google Takeout or the old Camera Roll wait here until he keeps or deletes them. The wall, the marks and the ways to pick are
     those of Photos. Shots of one moment are one tile, the sharpest on top. What is in the library already does not stand here, only its
     number. The files are the work of src-tauri/src/review; they lie on this computer, not in OneDrive. -->
<script lang="ts">
  import { flushSync, untrack } from "svelte";
  import { goto } from "$app/navigation";
  import Art from "$lib/art/Art.svelte";
  import AddTo from "$lib/media/AddTo.svelte";
  import { home, onScreen } from "$lib/media/fly";
  import { holdSelect } from "$lib/media/holdselect";
  import Justified from "$lib/media/Justified.svelte";
  import { ROW_HEIGHTS, stretch, tileSize, type TileSize } from "$lib/media/lib-logic";
  import { albumsList, url, type Album, type Clip } from "$lib/media/library";
  import PicMenu, { menuAt, type Act, type Menu } from "$lib/media/PicMenu.svelte";
  import { makePreviews } from "$lib/media/previews";
  import { ratios } from "$lib/media/ratios.svelte";
  import ReviewBig from "$lib/media/ReviewBig.svelte";
  import ReviewLine from "$lib/media/ReviewLine.svelte";
  import { betterSays, canReplace, countOf, doubtSays, FILTERS, groupsOf, haveSays, isFilm, isLarger, mayHaveSays, momentSays, monthSays, nextAfter, restSays, sizeSays, takesSays, waitSays, whatSays, wholeDays, type Better, type Filter, type Group, type Item, type Tile } from "$lib/media/review-logic";
  import { act, back, better, canGoBack, have, keepOnly, list, look, replace, replaceAll, review, small, swap, type List } from "$lib/media/review.svelte";
  import { breakUp, fadeOut, redraws, riseOut } from "$lib/media/signs";
  import Thumb from "$lib/media/Thumb.svelte";
  import TimeBar from "$lib/media/TimeBar.svelte";
  import ViewMenu from "$lib/media/ViewMenu.svelte";
  import { afterSwap } from "$lib/motion";
  import Pop from "$lib/pc/Pop.svelte";
  import { onPhone, phone } from "$lib/phone";
  import Segmented from "$lib/settings/Segmented.svelte";
  import { closes } from "$lib/shell/first.svelte";
  import { here as keptPage, leaves, shows, whileShown } from "$lib/shell/keep.svelte";
  import { onBack } from "$lib/ui/back";
  import { lift } from "$lib/ui/pop";
  import { undo } from "$lib/undo.svelte";

  const mine = keptPage();
  // A phone gets nothing of this. The app test comes over the link too, and says so (nav.ts).
  if (onPhone() && localStorage.getItem("review.trial") !== "1") goto("/photos", { replaceState: true });
  // "You may have this" is found in the background, long after the zips were read, so an open page asks for it.
  whileShown(() => { review.here = true; const often = setInterval(() => { if (!document.hidden) look(); }, 10_000); return () => { clearInterval(often); review.here = false; }; });

  // raw: 40,000 things, and the list only ever changes as a whole
  let items = $state.raw<Item[]>([]);
  let root = "", copies = ""; // the waiting folder, and the one of the small copies
  let loaded = $state(false), problem = $state(""), failed = $state(false); // the list could not be read: that is not an empty review
  let filter = $state<Filter>("all");
  let view = $state<"wall" | "have">("wall");
  let mineAlready = $state.raw<Clip[]>([]), haveIn = $state(false), haveFailed = $state(false); // those of the library that were in the zips too
  let albums = $state.raw<Album[]>([]);
  let size = $state<TileSize>(tileSize(localStorage.getItem("lifeos.photos.size")));
  function setSize(s: TileSize) { size = s; localStorage.setItem("lifeos.photos.size", s); }

  // ---- The list. What was read since does not push into a wall he looks at: a button says how many there are ----
  const going = new Set<string>(); // on its way out: a list that began before it must not bring it back
  let busy = $state(0), scans = 0;
  async function load() {
    const n = ++scans;
    try {
      const l: List = await list();
      if (n !== scans) return;
      root = l.root; copies = l.small; problem = "";
      items = l.items.filter((i) => !going.has(i.rel));
      if (count) { const there = new Set(items.map((i) => i.rel)); for (const k of Object.keys(picked)) if (!there.has(k)) delete picked[k]; }
      feed();
      failed = false;
      if (review.now && l.items.length !== total) look(); // the folder says more than what was counted before
    } catch (e) { if (n === scans) { problem = String(e); failed = true; } }
    loaded = true;
  }
  const again = () => { problem = ""; look(); if (view === "have") showHave(); else load(); };
  const total = $derived((review.now?.waiting ?? 0) + (review.now?.larger ?? 0));
  const fresh = $derived(loaded && !busy ? Math.max(0, total - items.length) : 0);
  // It is still reading: he asks for the new ones. Else the number only differs when something changed elsewhere, such as in the Bin.
  // Once for each new count, so two answers that never agree do not go round for ever.
  let tried: unknown;
  $effect(() => { if (loaded && !busy && review.now && review.now !== tried && (total !== items.length || review.now.marks !== marks) && (!review.now.going || !items.length)) { tried = review.now; untrack(load); } });
  $effect(() => { if (review.turns) untrack(() => { glides = true; load(); }); }); // Undo: what comes back takes its place
  look().finally(load);
  albumsList().then((l) => (albums = l), () => {});

  // ---- The small pictures: those on the screen first ----
  const rat = ratios("lifeos.review.ratio"), made = $state<Record<string, string>>({}), visible = new Map<string, HTMLElement>();
  const seen = new IntersectionObserver((es) => { for (const e of es) { const el = e.target as HTMLElement, k = el.dataset.key!; if (e.isIntersecting) visible.set(k, el); else visible.delete(k); } }, { scrollMargin: "300px" });
  function watch(node: HTMLElement) { seen.observe(node); return { destroy: () => { seen.unobserve(node); visible.delete(node.dataset.key!); } }; }
  $effect(() => () => { seen.disconnect(); stopFeed(); });
  let stopFeed = () => {};
  function feed() {
    stopFeed();
    if (!shows(mine)) return;
    const todo = items.map((i) => ({ path: i.rel, key: i.key, thumb: i.thumb ? "there" : (made[i.key] ?? ""), cloud: false, name: "", game: "", size: i.size, mtime: i.mtime }));
    stopFeed = makePreviews(todo, visible, (key, f, w, h) => { made[key] = f; if (w && h) rat.set(key, w / h); }, 4, (c) => small(c.path, false));
  }
  leaves(() => { stopFeed(); return () => { afterSwap().then(() => { if (shows(mine)) feed(); }); }; });
  const pathOf = (rel: string) => `${root}/${rel}`;
  const picOf = (i: Item) => made[i.key] ?? (i.thumb ? `${copies}/${i.key}.jpg` : "");
  // Rust knows the shape of each picture before the first one is drawn, so the wall is laid out right at once.
  const known = $derived(new Map(items.filter((i) => i.w && i.h).map((i) => [i.key, i.w / i.h])));
  const shape = { get ver() { void known; return rat.ver; }, get: (k: string) => known.get(k) ?? rat.get(k), set: rat.set, wide: rat.wide, setWide: rat.setWide };

  // ---- What shows ----
  const HEAD = $derived(phone.current ? 96 : 52);
  const groups = $derived(groupsOf(items, filter, HEAD));
  const tiles = $derived(groups.flatMap((g) => g.items));
  const larger = $derived(items.filter(isLarger));
  const doubles = $derived.by((): { key: string; items: (Tile & { clip?: Clip })[]; head: number }[] => {
    const by = new Map<string, (Tile & { clip?: Clip })[]>();
    for (const c of mineAlready) { const t = { id: c.path, items: [], clip: c }; by.has(c.game) ? by.get(c.game)!.push(t) : by.set(c.game, [t]); }
    return [...(larger.length ? [{ key: "larger", items: larger.map((i) => ({ id: i.rel, items: [i] })), head: HEAD }] : []), ...[...by].map(([key, items]) => ({ key, items, head: HEAD }))];
  });
  /** What the large view goes through: every shot, also those under the top of a pile. */
  const shown = $derived(view === "have" ? larger : tiles.flatMap((t) => t.items));
  let barW = $state(900); // in a narrow window the filters go without their numbers
  const counts = $derived(FILTERS.map(([v, label]) => ({ v, label, n: v === "all" ? 0 : countOf(items, v) })));
  const waiting = $derived(countOf(items, "all")), marks = $derived(items.filter((i) => i.twin && !i.twin.sure).length);
  const haveN = $derived((review.now?.have ?? 0) + larger.length);
  const one = $derived(new Map(tiles.map((t, n) => [t.id, n])));
  function pick(f: Filter) { filter = f; clear(); open = ""; }
  async function showHave() {
    view = "have"; clear(); open = "";
    haveIn = await have().then((l) => ((mineAlready = l), true), (e) => { problem = String(e); return false; });
    haveFailed = !haveIn;
  }
  const goBack = () => { view = "wall"; clear(); open = ""; };
  let first = $state(0), grid = $state<{ show: (n: number) => void }>(), sheet = $state<HTMLElement>();
  const timeSays = $derived.by(() => { const t = tiles[Math.min(first, tiles.length - 1)]; return t ? monthSays(t.items[0].dated ? t.items[0].rel.split("/")[1] : "").join(" ") : ""; });

  // ---- Picking, as in Photos: the round mark, Shift, a drag over many. A pile is picked with all its shots ----
  let selecting = $state(false), pulling = $state(false), picked = $state<Record<string, true>>({}), had = false;
  const leaving = $state<Record<string, true>>({});
  const count = $derived(Object.keys(picked).length);
  let anchor = ""; // the tile of the last mark pressed
  const isOn = (t: Tile) => t.items.length > 0 && t.items.every((i) => picked[i.rel]);
  const set = (t: Tile, on: boolean) => { for (const i of t.items) if (on) picked[i.rel] = true; else delete picked[i.rel]; };
  $effect(() => { if (count) had = true; else if (had && !pulling) { had = false; untrack(clear); } });
  function clear() { for (const k of Object.keys(picked)) delete picked[k]; selecting = adding = false; anchor = ""; }
  function toggle(n: number, shift: boolean) {
    selecting = true;
    const from = shift ? one.get(anchor) : undefined;
    if (from !== undefined) for (let i = Math.min(from, n); i <= Math.max(from, n); i++) set(tiles[i], true);
    else set(tiles[n], !isOn(tiles[n]));
    anchor = tiles[n].id;
  }
  function begin(n: number) {
    const base = tiles.filter(isOn).map((t) => t.id), ids = tiles.map((t) => t.id), on = !isOn(tiles[n]);
    selecting = pulling = true; anchor = ids[n];
    let was = new Set(base);
    return (m: number) => {
      const next = new Set(stretch(base, ids, n, m, on));
      for (const id of was) if (!next.has(id)) set(tiles[one.get(id)!], false);
      for (const id of next) if (!was.has(id)) set(tiles[one.get(id)!], true);
      was = next;
    };
  }
  function selectGroup(g: Group) { const all = g.items.every(isOn); selecting = true; for (const t of g.items) set(t, !all); }
  const days = $derived(count ? wholeDays(shown, (r) => !!picked[r]) : []);
  const chosen = () => items.filter((i) => picked[i.rel]);
  /** What the two buttons of a month take: the ones he did not pick in it. With none picked, or all of them, the whole month. */
  const rest = (g: Group) => { const l = g.items.flatMap((t) => t.items), others = l.filter((i) => !picked[i.rel]); return others.length ? others : l; };
  let asks = $state.raw<{ at: HTMLElement; l: Item[]; month: string }>(); // before a whole month goes

  // ---- Keep, delete, hide. It shows at once; what could not go comes back, with the reason ----
  let open = $state(""); // the path of the one in the large view, "" for none
  let adding = $state(false);
  let glides = false; // something went or came: the others close the gap, or make room
  $effect.pre(() => { const l = shown; untrack(() => { if (view === "wall" && !open) redraws(sheet, l.map((i) => ({ path: i.rel })), (rel) => boxOf(rel), glides); glides = false; }); });
  async function go(l: Item[], job: () => Promise<unknown>, how: "keep" | "drop" | "hide" = "hide") {
    if (!l.length) return;
    const gone = new Set(l.map((i) => i.rel)), big = open, pic = big && gone.has(big) ? document.querySelector<HTMLElement>(".view [data-flies]") : null;
    if (pic && how === "drop") breakUp([{ key: big, el: pic }]);
    else if (pic && how === "keep") riseOut(pic);
    if (big) open = gone.has(big) ? nextAfter(shown, shown.findIndex((i) => i.rel === big), gone) : big;
    const held = l.filter((i) => picked[i.rel]);
    for (const i of l) { going.add(i.rel); delete picked[i.rel]; }
    if (!count) clear();
    problem = "";
    busy++;
    const done = job().then(() => "", (e) => String(e));
    if (big) await new Promise((r) => setTimeout(r)); // the next photo comes in this frame, the wall behind it in another
    else {
      for (const i of l) leaving[i.rel] = true;
      const whole = (view === "wall" ? tiles : l.map((i) => ({ id: i.rel, items: [i] }))).filter((t) => t.items.every((i) => gone.has(i.rel))).map((t) => ({ key: t.id, el: boxOf(t.id) }));
      await (how === "drop" ? breakUp(whole) : fadeOut(whole, how === "keep"));
      glides = true;
    }
    items = items.filter((i) => !gone.has(i.rel));
    for (const i of l) delete leaving[i.rel];
    const err = await done;
    for (const i of l) going.delete(i.rel);
    if (err) { await load(); problem = err; if (!count && !open) for (const i of held) if (items.some((x) => x.rel === i.rel)) { picked[i.rel] = true; selecting = true; } }
    await look();
    busy--;
  }
  const keep = (l: Item[], album = "") => go(l, () => act("keep", l.map((i) => i.rel), whatSays(l), album), "keep");
  const drop = (l: Item[]) => go(l, () => act("delete", l.map((i) => i.rel), whatSays(l)), "drop");
  const hide = (l: Item[]) => go(l, () => act("hide", l.map((i) => i.rel), whatSays(l)));
  const only = (i: Item, pile: Item[]) => go(pile, () => keepOnly(i.rel, pile.filter((x) => x !== i).map((x) => x.rel)), "keep");
  /** The better one takes the place of his. In the large view he sees both, so his word counts. */
  const instead = (i: Item) => { const seen = !!open; return go([i], () => replace(i, seen), "keep"); };
  let swaps = $state.raw<{ at: HTMLElement; b: Better }>(); // before all of them do
  async function askSwap(at: HTMLElement) { problem = ""; try { swaps = { at, b: await better() }; } catch (e) { problem = String(e); } }
  async function swapAll() {
    swaps = undefined; problem = ""; busy++;
    const err = await replaceAll(larger.filter(canReplace)).then(() => "", (e) => String(e));
    busy--;
    await load();
    if (err) problem = err;
  }
  /** The shots that are still here of the pile that one belongs to. */
  const pileOf = (i: Item) => (i.pile ? items.filter((x) => x.pile === i.pile) : [i]);

  let menu = $state.raw<Menu>();
  function actsOf(l: Item[]): Act[] {
    const i = l[0], pile = pileOf(i);
    return [
      ...(l.length === 1 && canReplace(i) ? [{ label: "Replace mine", run: () => instead(i) }] : []),
      { label: isLarger(i) ? "Keep both" : "Keep", run: () => keep(l) },
      ...(pile.length > 1 ? [{ label: "Keep this, delete the rest", run: () => only(i, pile) }] : []),
      ...(i.dated && view === "wall" ? [{ label: "Select the whole day", run: () => { shut(); selecting = true; for (const r of wholeDays(shown, (r) => r === i.rel)) picked[r] = true; } }] : []),
      { label: "Hide", run: () => hide(l) },
      { label: "Delete", run: () => drop(l) },
    ];
  }

  // ---- The large view ----
  const at = $derived(shown.findIndex((i) => i.rel === open));
  let last = 0;
  $effect(() => { if (at >= 0) last = at; });
  const tileAt = (rel: string) => tiles.findIndex((t) => t.items.some((i) => i.rel === rel));
  /** The tile on the wall that has this one, also under the top of its pile. */
  const boxOf = (rel: string) => (view === "wall" ? sheet?.querySelector<HTMLElement>(`.jw[data-n="${tileAt(rel)}"]`) : document.querySelector<HTMLElement>(`.jw[data-rel="${CSS.escape(rel)}"]`)) ?? null;
  const tileOf = (rel: string) => boxOf(rel)?.querySelector<HTMLElement>(".jt") ?? null;
  let began = ""; // the wall stands as he left it as long as he looks at no other
  const stand = (rel: string) => { const n = tileAt(rel); if (n >= 0 && view === "wall" && (rel !== began || !onScreen(tileOf(rel)))) grid?.show(n); };
  /** Its picture flies back into its tile. */
  function shut() {
    if (!open) return;
    stand(open);
    flushSync();
    home(tileOf(open));
    open = "";
  }
  // The wall goes there behind the large view, once he rests on a photo, so all is in place when he closes it.
  $effect(() => {
    const rel = open;
    if (!rel) { began = ""; return; }
    began ||= rel;
    const t = setTimeout(() => stand(rel), 200);
    return () => clearTimeout(t);
  });
  const opener = () => document.querySelector<HTMLElement>(`.jw[data-n="${Math.max(0, tileAt(shown[Math.min(last, shown.length - 1)]?.rel ?? ""))}"] .jt`);
  const viewing = $derived(at >= 0), picking = $derived(selecting || count > 0);
  closes(() => asks, () => (asks = undefined));
  closes(() => swaps, () => (swaps = undefined));
  closes(() => picking || view === "have" || filter !== "all", () => { goBack(); filter = "all"; });
  $effect(() => (view === "have" ? onBack(goBack) : undefined));
  $effect(() => (picking ? onBack(clear) : undefined));
  $effect(() => (adding ? onBack(() => (adding = false)) : undefined));
  $effect(() => (viewing ? onBack(shut) : undefined));

  function onkey(e: KeyboardEvent) {
    if (e.defaultPrevented || (e.target instanceof HTMLElement && /^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName) && (e.target as HTMLInputElement).type !== "range")) return;
    const key = e.key.toLowerCase(), ctrl = e.ctrlKey || e.metaKey;
    // The bar shows ten seconds. After that Ctrl+Z still goes back, press by press.
    if (ctrl && key === "z" && !undo.key && canGoBack()) { back().catch((x) => (problem = String(x))); e.preventDefault(); return; }
    if (ctrl || e.altKey) return;
    const i = shown[at];
    if (key === "k" || e.key === "Delete") {
      const l = i ? [i] : chosen();
      if (l.length && !e.repeat) key !== "k" ? drop(l) : i && isLarger(i) && canReplace(i) ? instead(i) : keep(l);
      if (l.length) e.preventDefault();
      return;
    }
    if (!i) { if (e.key === "Escape" && picking) { clear(); e.preventDefault(); } return; }
    const to = { ArrowRight: at + 1, ArrowLeft: at - 1, Home: 0, End: shown.length - 1 }[e.key];
    if (e.key === "Escape") shut();
    else if (to !== undefined) open = shown[Math.min(Math.max(to, 0), shown.length - 1)].rel;
    else return;
    e.preventDefault();
  }
  const sayOf = (i: Item) => `${isFilm(i.rel) ? "film" : "photo"}, ${momentSays(i)}`;
  const nothing = $derived(loaded && !items.length);
</script>

<svelte:window onkeydown={onkey} />

<header class="page-head">
  <div>
    <h1 class="page-title rise" style="--d: 40ms">{view === "have" ? haveSays(haveN) : waitSays(waiting)}</h1>
    <p class="page-sub rise" role="status" style="--d: 70ms">{(view === "wall" && mayHaveSays(marks)) || "\u00a0"}</p>
  </div>
  <div class="does rise" style="--d: 70ms">
    {#if view === "wall" && haveN}<button class="btn" data-have onclick={showHave}>{haveSays(haveN)}</button>{/if}
    {#if view === "wall" && waiting}<button class="btn" class:pri={selecting} aria-pressed={selecting} onclick={() => (selecting ? clear() : (selecting = true))}>Select</button>{/if}
    {#if waiting || view === "have"}<ViewMenu {size} onsize={setSize} />{/if}
  </div>
</header>

<ReviewLine />

{#if view === "have"}
  <div class="inside">
    <button class="btn sm" onclick={goBack}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M9.5 3.5L5 8l4.5 4.5" /></svg>Review</button>
    <p role="status">{swap.doubt && !swap.going ? doubtSays(swap.doubt) : "These are in your photos already. They were not copied."}</p>
  </div>
{:else if loaded && items.length}
  <div class="bar" bind:clientWidth={barW}>
    <div class="seg"><Segmented label="What shows" options={counts.map((c) => ({ v: c.v, label: c.n && barW > 860 ? `${c.label} ${c.n.toLocaleString("en-GB")}` : c.label }))} value={filter} onchange={pick} /></div>
    {#if fresh}<button class="btn sm more" onclick={load}>{fresh.toLocaleString("en-GB")} new {fresh === 1 ? "one is" : "ones are"} ready. Show {fresh === 1 ? "it" : "them"}</button>{/if}
  </div>
{/if}

{#if problem || review.left}<p class="problem" role="alert">{problem || review.left}{#if /PIN/.test(problem)}{" "}<a class="btn sm" href="/photos?show=private">Set one</a>{/if}</p>{/if}
{#if !loaded}<div class="hold" role="status" aria-label="Loading the new photos">{#each { length: 12 } as _, n}<span class="skel" style:--n={n}></span>{/each}</div>{/if}

{#if picking && view === "wall"}
  <div class="selbar float" class:up={!!undo.key} data-tell="What you picked, to keep or delete together." data-foot transition:lift>
    <span class="count" role="status">{count.toLocaleString("en-GB")} selected</span>
    {#if days.length > count}<button class="btn sm" onclick={() => { for (const r of days) picked[r] = true; }}>The whole day</button>{/if}
    {#if adding}<AddTo rels={Object.keys(picked)} {albums} go={(name) => keep(chosen(), name)} ondone={clear} onfail={(e) => (problem = e)} />
    {:else}<button class="btn sm" disabled={!count} onclick={() => { adding = true; albumsList().then((l) => (albums = l), () => {}); }}>Keep in album</button>{/if}
    <button class="btn sm" disabled={!count} onclick={() => hide(chosen())}>Hide</button>
    <button class="btn sm" onclick={clear}>Clear</button>
    <span class="two"><button class="btn sm" disabled={!count} onclick={() => drop(chosen())}>Delete {count ? count.toLocaleString("en-GB") : ""}</button>
      <button class="btn pri sm" disabled={!count} onclick={() => keep(chosen())}>Keep {count ? count.toLocaleString("en-GB") : ""}</button></span>
  </div>
{/if}

{#snippet jtile(t: Tile & { clip?: Clip }, n: number, x: number, w: number, h: number)}
  {@const i = t.items[0]}
  {@const on = isOn(t)}
  {#if t.clip}
    {@const c = t.clip}
    <div class="jw" data-n={n} style:left="{x}px" style:width="{w}px" style:height="{h}px"><span class="jt"><Thumb fill whole src={c.thumb} cloud={c.cloud} ratio={(r) => rat.set(c.key, r)} /></span></div>
  {:else}
    <div class="jw" class:pile={t.items.length > 1} data-n={n} data-rel={i.rel} class:on class:selecting class:leaving={t.items.every((x) => leaving[x.rel])} style:left="{x}px" style:width="{w}px" style:height="{h}px">
      {#if t.items.length > 1}<span class="under" aria-hidden="true"></span>{/if}
      <button class="jt" data-key={i.key} use:watch onclick={() => (open = i.rel)} oncontextmenu={(e) => (menu = menuAt(e, sayOf(i), [{ label: "Open", run: () => (open = i.rel) }, ...actsOf(view === "wall" ? t.items : [i])], true))} aria-label="Open {sayOf(i)}{t.items.length > 1 ? `, ${t.items.length} nearly the same` : ''}">
        <Thumb fill whole src={picOf(i)} ratio={(r) => rat.set(i.key, r)} />
        <span class="tags">
          {#if i.twin && !i.twin.sure}<span class="tag maybe">{w < 130 ? "Have it?" : "You may have this"}</span>{/if}
          {#if i.twin?.larger && w >= 130}<span class="tag">{view === "have" ? "Yours is smaller" : "Larger than yours"}</span>{/if}
          {#if isFilm(i.rel)}<span class="tag">Film</span>{:else if i.film}<span class="tag">Live</span>{/if}
          {#if filter === "alike" && n === tiles.findIndex((x) => x.items[0].pile === i.pile)}<span class="tag maybe">Sharpest</span>{/if}
        </span>
        {#if t.items.length > 1}<span class="many">{t.items.length}</span>{/if}
        <span class="ov"><span class="nm">{momentSays(i)}</span></span>
      </button>
      {#if view === "wall"}
        <button class="chk" aria-label="Select {sayOf(i)}" aria-pressed={on} onclick={(e) => { e.stopPropagation(); toggle(n, e.shiftKey); }}>
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg>
        </button>
      {/if}
    </div>
  {/if}
{/snippet}

{#snippet heading(g: { key: string; items: (Tile & { clip?: Clip })[] })}
  {#if g.key === "larger"}
    <h2 class="gh">Larger than yours <span>{g.items.length}</span>
      {#if swap.going}<span class="gacts"><span class="far" role="status">Replacing {swap.done.toLocaleString("en-GB")} of {swap.all.toLocaleString("en-GB")}</span><button class="btn sm" disabled={swap.stop} onclick={() => (swap.stop = true)}>Stop</button></span>
      {:else}<span class="gacts"><button class="btn sm" onclick={() => drop(larger)}>Delete all</button><button class="btn pri sm" aria-haspopup="dialog" onclick={(e) => askSwap(e.currentTarget)}>Replace mine</button></span>{/if}</h2>
  {:else if g.key.startsWith("pile ")}
    {@const l = g.items.map((t) => t.items[0])}
    <h2 class="gh">{momentSays(l[0])} <span>{l.length} shots</span>
      <span class="gacts"><button class="btn sm" onclick={() => selectGroup(g as Group)}>{g.items.every(isOn) ? "Select none" : "Select all"}</button><button class="btn sm" onclick={() => only(l[0], l)}>Keep only the sharpest</button></span></h2>
  {:else}
    {@const [m, y] = monthSays(g.key)}
    {@const n = g.items.reduce((n, t) => n + t.items.length, 0)}
    <h2 class="gh">{m} {#if y}<i class="serif-i">{y}</i>{/if} <span>{(n || g.items.length).toLocaleString("en-GB")}</span>
      {#if view === "wall"}
        {@const takes = rest(g as Group)}
        {@const others = takes.length < n}
        {@const [drops, keeps] = [takesSays("Delete", takes.length, others), takesSays("Keep", takes.length, others)]}
        <span class="gacts">
          <button class="btn sm" onclick={() => selectGroup(g as Group)} aria-label="Select all of {m} {y}">{g.items.every(isOn) ? "Select none" : "Select all"}</button>
          <button class="btn sm" aria-haspopup={others ? undefined : "dialog"} onclick={(e) => (others ? drop(takes) : (asks = { at: e.currentTarget, l: takes, month: [m, y].join(" ").trim() }))} aria-label="{drops}, {m} {y}">{drops}</button>
          <button class="btn sm" onclick={() => keep(takes)} aria-label="{keeps}, {m} {y}">{keeps}</button>
        </span>
      {/if}
    </h2>
  {/if}
{/snippet}

{#if view === "wall" && sheet && tiles.length}<TimeBar wall={sheet} says={timeSays} />{/if}

{#if view === "have"}
  {#if doubles.length}<Justified groups={doubles} ratios={shape} def={4 / 3} target={ROW_HEIGHTS[size] * (phone.current ? 0.5 : 1)} gap={phone.current ? 4 : 8} id={(t) => t.id} rkey={(t) => t.clip?.key ?? t.items[0].key} tile={jtile} label={heading} />
  {:else if haveFailed}<div class="empty none"><button class="btn sm" onclick={again}>Try again</button></div>
  {:else if haveIn}<div class="empty none"><Art name="empty/photos" width={150} /><p>None of them is in your photos any more.</p></div>
  {:else}<div class="hold" role="status" aria-label="Loading your photos">{#each { length: 8 } as _, n}<span class="skel" style:--n={n}></span>{/each}</div>{/if}
{:else if tiles.length}
  <div data-tell="New photos by month; press one to see it large." bind:this={sheet} class:picking={picking} use:holdSelect={{ armed: () => selecting, begin, end: () => (pulling = false), from: ".chk" }} id="wall-of-new-pictures">
    <Justified bind:this={grid} bind:first {groups} ratios={shape} def={4 / 3} target={ROW_HEIGHTS[size] * (phone.current ? 0.5 : 1)} gap={phone.current ? 4 : 8} id={(t) => t.id} rkey={(t) => t.items[0].key} tile={jtile} label={heading} />
  </div>
{:else if loaded}
  <div class="empty none" data-tell="New photos will stand here.">
    <Art name="empty/photos" width={150} />
    {#if failed}<button class="btn sm" onclick={again}>Try again</button>
    {:else if !nothing && filter !== "all"}<p class="pane bare words">No {FILTERS.find(([v]) => v === filter)?.[1].toLowerCase()} here.</p><button class="btn sm" onclick={() => pick("all")}>Show all</button>
    {:else if larger.length}<p class="pane bare words">All that is left is in your photos already, only smaller.</p><button class="btn sm" onclick={showHave}>Look at them</button>
    {:else if review.now?.going}<p class="pane bare words">The first photos come in a moment.</p>
    {:else}<p class="pane bare words">Nothing waits here. What you kept is in Photos, by its month.</p><a class="btn sm" href="/photos">Go to Photos</a>{/if}
  </div>
{/if}

{#if loaded && review.now && restSays(review.now).length}<div class="notes">{#each restSays(review.now) as line (line)}<p>{line}</p>{/each}</div>{/if}

{#if asks}
  {@const { l, month } = asks}
  <Pop at={asks.at} label="Delete {month}" question onclose={() => (asks = undefined)}>
    <p><b>Delete {whatSays(l)}?</b><br />{month === "No date" ? "Without a date." : `From ${month}.`} Undo brings {l.length === 1 ? "it" : "them"} back.</p>
    <div class="two"><button class="btn" data-first onclick={() => (asks = undefined)}>Leave {l.length === 1 ? "it" : "them"}</button><button class="btn pri" onclick={() => { drop(l); asks = undefined; }}>Delete</button></div>
  </Pop>
{/if}
{#if swaps}
  {@const { b } = swaps}
  <Pop at={swaps.at} label="Replace yours" question onclose={() => (swaps = undefined)}>
    <p><b>Replace {b.n.toLocaleString("en-GB")} of yours with the better {b.n === 1 ? "one" : "ones"}?</b><br />Each pair is compared once more. What is not surely the same stays in Review. Albums, dates and names stay.</p>
    <p>{betterSays(b)}</p>
    <div class="two"><button class="btn" data-first onclick={() => (swaps = undefined)}>Not now</button><button class="btn pri" disabled={!b.n} onclick={swapAll}>Replace</button></div>
  </Pop>
{/if}
{#if menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/if}
{#if at >= 0}
  {@const i = shown[at]}
  <ReviewBig item={i} pile={pileOf(i)} {picOf} src={url(pathOf(i.rel))} film={i.film ? url(pathOf(i.film)) : ""} near={[1, 2, -1].map((d) => shown[at + d]).filter((x) => x && /\.(jpe?g|png|webp|gif|bmp)$/i.test(x.rel)).map((x) => url(pathOf(x.rel)))}
    can={(d) => !!shown[at + d]} go={(d) => (open = shown[at + d].rel)} pick={(rel) => (open = rel)} onclose={shut} tile={() => tileOf(i.rel)} back={opener} says={sizeSays(i.w, i.h, i.size)}
    onkeep={() => keep([i])} onreplace={canReplace(i) ? () => instead(i) : undefined} ondelete={() => drop([i])} ononly={() => only(i, pileOf(i))} oncontextmenu={(e) => (menu = menuAt(e, sayOf(i), actsOf([i]), true))} />
{/if}

<style>
  .page-head > .does { flex: none; display: flex; align-items: center; gap: 8px; margin-left: auto; }
  .does > .btn { min-height: 40px; font-size: 14px; font-variant-numeric: tabular-nums; }
  /* In a narrow window the row of filters is smaller, and in a half it scrolls by itself. */
  .bar { container: bar / inline-size; display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 8px 16px; min-height: 40px; margin-bottom: 6px; }
  .seg { min-width: 0; max-width: 100%; }
  @container bar (max-width: 860px) { .seg { overflow-x: auto; scrollbar-width: none; border-radius: 999px; } .seg :global(.seg) { width: max-content; max-width: none; } .seg :global(button) { padding: 4px 8px; font-size: 13px; } }
  .seg :global(button) { white-space: nowrap; font-variant-numeric: tabular-nums; }
  .more { min-height: 36px; }
  .inside { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; margin-bottom: 6px; }
  .inside p { margin: 0 4px; font-size: 14.5px; color: var(--ink-soft); }
  .inside svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .gh { display: flex; align-items: baseline; gap: 7px; margin: 10px 0 9px; font-size: 20px; font-weight: 700; letter-spacing: -0.01em; text-transform: none; color: var(--ink); }
  .gh .serif-i { font-size: 1.08em; color: var(--accent); }
  .gh > span:not(.gacts) { font-size: 13px; font-weight: 400; letter-spacing: 0; color: var(--ink-soft); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .gacts .far { align-self: center; font-size: 14px; font-weight: 400; letter-spacing: 0; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .gacts { display: flex; align-self: center; gap: 6px; margin-left: auto; }
  .jw { --tile: 14px; position: absolute; top: 0; border-radius: var(--tile); user-select: none; -webkit-touch-callout: none; transition: transform 120ms var(--ease-out), opacity 200ms var(--ease-out); }
  :global(.jg:not([data-calm])) .jw:has(.jt:is(button)):not(.selecting):hover { transform: scale(1.015); z-index: 1; }
  .jw.leaving { pointer-events: none; }
  .jw.on { background: var(--hover); }
  .jt { position: relative; display: block; width: 100%; height: 100%; padding: 0; border-radius: var(--tile); overflow: hidden; transition: transform 140ms var(--ease-out); }
  .jw.on .jt { transform: scale(0.9); }
  .jt:focus-visible { outline-offset: -2px; }
  /* A pile: the next shots look out from under the top one. It is as large as any other tile. */
  .pile .jt { height: calc(100% - 7px); }
  .under { position: absolute; inset: 12px 9px 0; border-radius: var(--tile); background: color-mix(in oklab, var(--ink) 26%, var(--bg)); box-shadow: inset 0 -3px 0 -1px color-mix(in oklab, var(--ink) 14%, transparent); }
  .many { position: absolute; top: 8px; right: 8px; display: grid; place-items: center; min-width: 28px; height: 28px; padding: 0 8px; border-radius: 999px; font-size: 14px; font-weight: 700; color: #fff; background: rgb(18 8 10 / 0.62); font-variant-numeric: tabular-nums; }
  .tags { position: absolute; left: 6px; right: 6px; bottom: 6px; display: flex; flex-wrap: wrap; gap: 4px; transition: opacity 120ms var(--ease-out); }
  .tag { max-width: 100%; padding: 1px 8px; border-radius: 10px; font-size: 12px; line-height: 1.35; text-align: left; background: color-mix(in srgb, var(--bg) 86%, transparent); color: var(--ink); }
  .maybe { color: var(--accent-ink); background: var(--accent); }
  .chk { position: absolute; z-index: 1; top: 8px; left: 8px; display: grid; place-items: center; width: 28px; height: 28px; padding: 0; border-radius: 50%; border: 2px solid #fff; background: rgb(18 8 10 / 0.35); opacity: 0; transition: opacity 120ms var(--ease-out), background-color 120ms var(--ease-out); }
  .chk svg { width: 15px; height: 15px; fill: none; stroke: #fff; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; opacity: 0; }
  :global(.jg[data-calm]) .jw:not(.selecting) .chk { pointer-events: none; }
  :global(.jg:not([data-calm])) .jw:hover .chk, .jw.selecting .chk, .chk:focus-visible { opacity: 1; }
  .jw.on .chk { opacity: 1; background: var(--accent); border-color: var(--accent); }
  .jw.on .chk svg { opacity: 1; stroke: var(--accent-ink); }
  .ov { position: absolute; inset: auto 0 0 0; padding: 18px 10px 7px; font-size: 12px; text-align: left; color: #fff; background: linear-gradient(transparent, rgb(0 0 0 / 0.65)); opacity: 0; transition: opacity 120ms var(--ease-out); pointer-events: none; font-variant-numeric: tabular-nums; }
  :global(.jg:not([data-calm])) .jt:hover .ov, .jt:focus-visible .ov { opacity: 1; }
  :global(.jg:not([data-calm])) .jt:hover .tags:not(:empty), .jt:focus-visible .tags:not(:empty) { opacity: 0; }
  .selbar { position: fixed; z-index: 7; left: 50%; bottom: 24px; translate: -50% 0; display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 8px; width: max-content; max-width: calc(100vw - 32px); padding: 8px 10px 8px 20px; border-radius: 26px; font-size: 14.5px; transition: translate 200ms var(--ease-out); }
  .selbar.up { translate: -50% -56px; }
  .selbar .btn { min-height: 36px; padding: 4px 14px; font-size: 14px; font-variant-numeric: tabular-nums; }
  .count { font-weight: 600; font-variant-numeric: tabular-nums; min-width: 84px; }
  .two { display: flex; gap: 8px; margin-left: 12px; }
  .picking { padding-bottom: 90px; }
  .none { display: grid; justify-items: center; gap: 12px; margin: 12px 4px; padding: 40px 0; text-align: center; font-size: 16px; color: var(--ink-soft); }
  .none p { margin: 0; max-width: 440px; }
  .notes { display: grid; gap: 4px; margin: 18px 4px 0; font-size: 14.5px; color: var(--ink-soft); }
  .notes p { margin: 0; }
  .hold { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 8px; margin-top: 52px; }
  .hold .skel { aspect-ratio: 4 / 3; border-radius: 14px; }
  .hold .skel::after { animation-delay: calc(var(--n, 0) * 60ms); }
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 14px; }
  @media (hover: none) {
    .chk { opacity: 0.85; width: 24px; height: 24px; top: 6px; left: 6px; border-width: 1.5px; }
    .chk::after { content: ""; position: absolute; inset: -8px -14px -14px -8px; }
  }
  @media (max-width: 720px) {
    .page-head > .does { flex: 1 1 100%; flex-wrap: wrap; margin-left: 0; }
    .does > .btn, .more, .gacts .btn, .inside .btn { min-height: 44px; }
    .seg { width: 100%; }
    .jw { --tile: 8px; }
    .hold { grid-template-columns: repeat(3, 1fr); gap: 4px; }
    .hold .skel { border-radius: 8px; }
    .gh { flex-wrap: wrap; row-gap: 2px; margin: 4px 0; }
    .gacts { flex-basis: 100%; margin-left: 0; }
    .gacts .btn { flex: 1; padding-inline: 6px; }
    .selbar { bottom: var(--bottom, 44px); width: calc(100vw - 16px); }
    .selbar .btn { min-height: 44px; }
    .picking { padding-bottom: 190px; }
  }
</style>

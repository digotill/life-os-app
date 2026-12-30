<!-- Game clips and recordings from 03_Gaming, and what was recorded elsewhere on the PC (captures.rs). The page is one grid of folders: All clips, Desktop (made while no game ran),
     then a folder for each game, the most files first. A press on a folder lets its picture grow into the head of the opened page,
     and the clips come out of it, newest first. Back folds all into the same folder (lib/media/unfold.ts). Screenshots are a tab of
     their own, on the wall of Photos. -->
<script module lang="ts">
  import { clips as scan } from "$lib/media/library";
  import { early, earlyList, firstRead } from "$lib/media/lists";
  import type { GameArt } from "$lib/media/clips-logic";
  early("clips", () => scan("clips"));
  /** A game as a folder: `pic` is its newest picture, `key` the file that should have it, `art` the game's own pictures. */
  type Box = { game: string; n: number; pic: string; key: string; art?: GameArt };
  type Boxes = { n: number; desktop: Box; games: Box[] };
  let again = false; // the page is built once more by a press on its own tab: it starts at the folders
</script>

<script lang="ts">
  import FileBox from "$lib/media/FileBox.svelte";
  import AddFiles from "$lib/media/AddFiles.svelte";
  import { strip } from "$lib/shell/strips";
  import SearchField from "$lib/media/SearchField.svelte";
  import ViewMenu from "$lib/media/ViewMenu.svelte";
  import PicMenu, { menuAt, type Menu } from "$lib/media/PicMenu.svelte";
  import Art from "$lib/art/Art.svelte";
  import { fromPill, keep, lists, look, looked, made, moveLook, onCapture, saved } from "$lib/media/captures.svelte";
  import { albumsList, clips, mediaGame, mediaRename, mediaCopy, privateState, url, type Album, type Clip } from "$lib/media/library";
  import { breakUp, fadeOut, redraws } from "$lib/media/signs";
  import { ASKS, binThings, hides, hideThings } from "$lib/media/things";
  import { relOf } from "$lib/media/album-logic";
  import AddTo from "$lib/media/AddTo.svelte";
  import { clipName, dayShort, fileSays, gameNames, whenSays } from "$lib/media/names";
  import { bytes, clock, clipDate, sortClips, sortOf, stretch, SORTS, ROW_HEIGHTS, sameFiles, tileSize, type Sort, type TileSize } from "$lib/media/lib-logic";
  import { holdSelect } from "$lib/media/holdselect";
  import { onBack } from "$lib/ui/back";
  import { onPhone, phone } from "$lib/phone";
  import { makeThumbs, probeLengths } from "$lib/media/thumbs";
  import { DESKTOP, LOOSE, groupOf, groups, named, onAll, pictures, sameFile, shelves, type Group } from "$lib/media/clips-logic";
  import { between, corners, frames, now, part, run, scrollFor, spring, type Rect, type Spring, type Way } from "$lib/media/unfold";
  import { built, spill } from "$lib/media/spill";
  import { coversKnown, coversReady, gameArt, pickCover, wantGame } from "$lib/media/covers.svelte";
  import { schemeOf, tintOf } from "$lib/media/tints.svelte";
  import GamePic from "$lib/media/GamePic.svelte";
  import { near } from "$lib/media/near";
  import { onceDrawn } from "$lib/evenly";
  import { afterSwap } from "$lib/motion";
  import { navigating } from "$app/state";
  import { invoke } from "@tauri-apps/api/core";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onDestroy, tick, untrack } from "svelte";
  import Thumb from "$lib/media/Thumb.svelte";
  import Justified from "$lib/media/Justified.svelte";
  import TimeBar from "$lib/media/TimeBar.svelte";
  import { ratios } from "$lib/media/ratios.svelte";
  import Player from "$lib/media/Player.svelte";
  import ClipEdit from "$lib/media/ClipEdit.svelte";
  import PostBox from "$lib/media/PostBox.svelte";
  import PostLine from "$lib/media/PostLine.svelte";
  import { post } from "$lib/media/post.svelte";
  import { fade } from "svelte/transition";
  import { lift } from "$lib/ui/pop";
  import { offerBack, undo } from "$lib/undo.svelte";
  import { closes } from "$lib/shell/first.svelte";
  import { here as keptPage, leaves, shows, whileShown } from "$lib/shell/keep.svelte";
  import { steps } from "$lib/shell/split.svelte";

  /** What the history keeps for an open folder, so Back, the mouse's back button and a page visited in between find it again. */
  const trail = steps(), spot = () => (trail.state as { clips?: { game: string } }).clips;
  const ALL = ""; // the folder with every file
  let list = $state.raw<Clip[]>([]);
  let at = $state<string | undefined>(untrack(() => (again ? undefined : spot()?.game))); // the open folder, undefined for the grid
  let q = $state(""); // the search in the grid
  // The folders in the window are built first, the rest once the page stands, and more than that as he scrolls.
  let most = $state(Math.ceil(innerHeight / 230) * 4), all = $state(false);
  afterSwap().then(() => { most = Math.max(most, 60); all = true; });
  let menu = $state.raw<Menu>(); // the menu of a clip
  let sort = $state<Sort>(sortOf(localStorage.getItem("lifeos.clips.sort"), true));
  const lens = $state<Record<string, number>>(saved("lifeos.clips.len", {})); // clip key -> seconds
  let problem = $state("");
  let loaded = $state(false);
  let playing = $state<{ items: ReturnType<typeof playable>[]; start: number }>();
  let size = $state<TileSize>(tileSize(localStorage.getItem("lifeos.clips.size")));
  const rat = ratios("lifeos.clips.ratio");
  let copied = $state("");
  let editing = $state.raw<Clip>(), posting = $state.raw<Clip>(); // the clip that is made shorter or smaller, and the one for YouTube
  let selecting = $state(false);
  let picked = $state<string[]>([]); // paths chosen in Select mode
  let anchor = ""; // the file of the last plain click, where a shift-click range starts: another order moves it
  let asking = $state(false);
  const visible = new Set<string>(); // keys of the tiles on screen, so those get their preview first

  const seen = new IntersectionObserver((es) => { for (const e of es) { const k = (e.target as HTMLElement).dataset.key!; if (e.isIntersecting) visible.add(k); else visible.delete(k); } }, { scrollMargin: "300px" });
  function watch(node: HTMLElement) { seen.observe(node); return { destroy: () => { seen.unobserve(node); visible.delete(node.dataset.key!); } }; }
  $effect(() => () => seen.disconnect());
  function setSort(v: Sort) { sort = v; localStorage.setItem("lifeos.clips.sort", sort); }
  let stopLen = () => {};
  function setSize(s: TileSize) { size = s; localStorage.setItem("lifeos.clips.size", s); }

  const binning = new Set<string>(); // files on their way to the bin: a scan meanwhile must not bring them back
  let scans = 0; // only the newest scan shows: one that began before a delete still lists the file
  const mine = keptPage();
  async function load() {
    const first = !lists.clips, n = ++scans;
    if (first) lists.clips = earlyList<Clip[]>("clips");
    if (!loaded && lists.clips) { list = lists.clips; loaded = true; }
    try {
      const l = (await (first ? firstRead("clips", () => clips("clips")) : clips("clips"))).filter((c) => !binning.has(c.path));
      if (n !== scans) return;
      lists.clips = l;
      if (left) return;
      problem = "";
      if (loaded && running && sameFiles(list, l)) return void openOrSay();
      for (const c of l) if (!c.thumb) delete made[c.key]; // a delete takes the picture along: after Undo it is made again
      list = l; loaded = true;
      if (!shows(mine)) return; // left meanwhile: the look at the files on the way back begins with them
      running = true;
      stop();
      stop = makeThumbs(l, true, visible, looked, (key, p) => (made[key] = p), look);
      stopLen();
      stopLen = probeLengths(l, lens, (key, s) => { lens[key] = s; keep("lifeos.clips.len", lens); });
      openOrSay();
    } catch (e) { if (n === scans) problem = String(e); }
    loaded = true;
  }
  let running = false; // their pictures are being made
  let stop = () => {};
  let left = false; // the page is closed: its pictures and lengths wait for the next visit
  load();
  $effect(() => () => { left = true; stop(); stopLen(); });
  // Another page: no more pictures are made. The look at the files when he is back goes on with them. An open folder is told to the history again.
  leaves(() => {
    if (saving) saveBoxes();
    stop(); stopLen(); running = false;
    return () => { came = true; if (hides.size) list = list.filter((c) => !hides.has(c.path)); };
  });
  let came = false;
  $effect(() => {
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });
  $effect(() => onCapture(load));

  // ---- The folders ----
  const pic = (c: Clip) => (looked[c.key] === 1 ? "" : made[c.key] ?? c.thumb);
  const boxOf = (g: Group<Clip>): Box => ({ game: g.game, n: g.items.length, pic: g.items.map(pic).find(Boolean) ?? "", key: g.items[0]?.key ?? "" });
  const live = $derived.by((): Boxes => { const { desktop, games } = groups(list); return { n: list.length, desktop: boxOf(desktop), games: games.map(boxOf) }; });
  // The folders of the last visit stand from the first frame, with their art, also after a restart. Unknown only on the very first one.
  const old = $derived(saved<Boxes | undefined>("lifeos.clips.boxes.clips", undefined));
  const boxes = $derived(loaded ? live : old);
  const wasArt = $derived(new Map(old?.games.map((b) => [b.game, b.art])));
  const artOf = (game: string) => gameArt(gameNames(game));
  let saving: ReturnType<typeof setTimeout> | undefined;
  function saveBoxes() {
    clearTimeout(saving); saving = undefined;
    if (!loaded || problem) return;
    const short = (p: string) => (p.length < 500 ? p : ""), a = (g: string) => { const { wide, poster } = artOf(g); return coversReady() && g !== LOOSE ? { wide: short(wide), poster: short(poster) } : wasArt.get(g); };
    keep("lifeos.clips.boxes.clips", { n: live.n, desktop: { ...live.desktop, pic: "" }, games: live.games.map((b) => ({ ...b, pic: short(b.pic), art: a(b.game) })) });
  }
  $effect(() => { void live; if (loaded && !problem) untrack(() => (saving ??= setTimeout(saveBoxes, 600))); }); // pictures come one by one: at most once in this time
  // Games with no wide picture get one behind the page, the ones with the most files first.
  $effect(() => { if (loaded && coversReady() && !onPhone()) { const games = live.games.filter((b) => b.game !== LOOSE).map((b) => gameNames(b.game)); afterSwap().then(() => games.forEach(wantGame)); } });

  const side = $derived(onAll(boxes?.games ?? [], (g) => (coversKnown() ? artOf(g) : wasArt.get(g))?.poster)); // the games on All clips
  const found = $derived(boxes ? named([boxes.desktop, ...boxes.games], q) : []);
  const parts = $derived(q.trim() ? { large: found, small: [] } : shelves(boxes?.games ?? []));
  const many = (n: number) => `${n || "No"} clip${n === 1 ? "" : "s"}`;
  const nameOf = (g: string) => (g === ALL ? "All clips" : g);
  const countOf = (g: string) => (g === ALL ? boxes?.n : g === DESKTOP ? boxes?.desktop.n : boxes?.games.find((b) => b.game === g)?.n) ?? 0;
  const frameOf = (g: string) => boxes?.games.find((b) => b.game === g)?.pic ?? "";
  /** The colours of the opened page's head: those of its game. */
  const tintFor = (g: string) => { if (g === ALL || g === DESKTOP || g === LOOSE) return ""; const a = artOf(g), f = frameOf(g); return tintOf(a.home, pictures(a, f && url(f))[0]?.src ?? ""); };
  /** Right click: another picture for the game, as on every cover. The folder lies, so it asks for a wide one. */
  function other(e: MouseEvent, g: string) {
    if (onPhone() || [ALL, DESKTOP, LOOSE].includes(g)) return;
    e.preventDefault();
    pickCover(artOf(g).home, "game", true);
  }

  // ---- A folder opens and folds ----
  /** A folder that is open, or on its way back. Two can be there for a moment: one folds while the next one opens. */
  class View {
    game: string;
    ready = $state(false); // its files are built, one frame after it began to move
    items = $state.raw<Clip[]>(); // what it showed when it began to fold
    el = $state<HTMLElement>();
    way?: Way;
    out?: Way; // its clips, on their way out of the folder or back
    y = 0; // where it lies over the page when it is not in the page's flow
    constructor(game: string) { this.game = game; }
  }
  let views = $state.raw<View[]>([]);
  let still = $state(true); // nothing opens: the grid under an open folder is not drawn
  let shelf = $state<HTMLElement>();
  let grid = { scroll: 0, y: undefined as number | undefined }; // where the grid was left, and where it lies while a folder moves
  let shade: { runs: Animation[]; at: () => number } | undefined;
  let since = 0;
  if (untrack(() => at) !== undefined) { const v = new View(untrack(() => at!)); v.ready = true; views = [v]; }
  const scroller = () => document.querySelector<HTMLElement>(".main")!;

  /** The grid goes and comes. Each folder does by itself: glass in a parent that is half there sees nothing behind it, and was a flat grey until the end. */
  function dim(s: Spring, look: (k: number) => number) {
    const all = [...shelf!.querySelectorAll<HTMLElement>(".page-head h1, .page-head .find, .page-head .btn, .gb, .end, .problem, .none")];
    const seen = all.map((el) => [el, el.getBoundingClientRect()] as const).filter(([, r]) => r.bottom > -300 && r.top < innerHeight + 300).map(([el]) => el);
    shade?.runs.forEach((a) => a.cancel());
    const f = frames(s, (k) => ({ opacity: look(k) })), runs = seen.map((el) => el.animate(f, { duration: s.ms, fill: "both" }));
    shade = { runs, at: () => (runs.length ? look(now({ spring: s, runs }).x) : 1) };
  }
  const undim = () => { shade?.runs.forEach((a) => a.cancel()); shade = undefined; };

  /** Opens folder `to`, or folds back to the grid. What is asked for takes its place in the page at once, the other one lies over or
      under it at the spot where it was, and goes. So a press always counts, also in the middle of the way. */
  async function show(to: string | undefined, move = true) {
    if (to === at) return;
    const from = at, main = scroller(), had = main.scrollTop;
    const out = views.find((v) => v.game === from), came = views.find((v) => v.game === to);
    const v = to === undefined ? out : (came ?? new View(to));
    const from1 = to === undefined ? 1 : 0, { x, v: speed } = v?.way ? now(v.way) : { x: from1, v: 0 };
    const lit = views.some((w) => w.way) && shade ? shade.at() : from === undefined ? 1 : 0;
    const top = to === undefined ? (grid.y === undefined ? grid.scroll : had - grid.y) : came ? had - came.y : 0;
    if (from === undefined) grid = { scroll: had, y: 0 };
    if (out) { out.items = shown; out.y = 0; }
    endSelect(); menu = undefined; since = performance.now();
    document.documentElement.dataset.nav ??= ""; // the entrance of the page played once
    at = to; still = !move && to !== undefined;
    if (to !== undefined) { v!.items = undefined; if (!move) { views = [v!]; v!.ready = true; } else if (!came) views = [...views, v!]; }
    else if (!move) views = [];
    await tick();
    if (at !== to) return;
    main.scrollTop = Math.max(0, top);
    const card = v && shelf?.querySelector<HTMLElement>(`[data-folder="${CSS.escape(v.game)}"]`), room = main.getBoundingClientRect();
    if (to === undefined && card) main.scrollTop = scrollFor(card.getBoundingClientRect(), main.scrollTop, room.top + 70, room.bottom - 20);
    const by = main.scrollTop - had;
    const lay = (el: HTMLElement | undefined, y: number) => { if (el) el.style.top = y ? `${y}px` : ""; return y; };
    grid.y = to === undefined ? lay(shelf, 0) : grid.y === undefined ? undefined : lay(shelf, grid.y + by);
    for (const w of views) w.y = lay(w.el, w.game === to ? 0 : w.y + by);
    if (!move || !v?.el) { undim(); return; }

    const { way, body, small } = fly(v, card, x, speed);
    const waits = !v.ready || body.style.opacity === "0"; // its clips are not on the page yet
    if (!waits) {
      const o = v.out ? now(v.out) : { x: from1, v: 0 };
      for (const a of v.out?.runs ?? []) a.cancel();
      moveClips(v, body, small, spring(o.x, o.v, to === undefined ? 0 : 1));
    }
    // The grid goes and comes with the same number. After a quick second press it is not where the number says: that rest runs out on the way.
    const s = way.spring, f = (k: number) => 1 - part(k, 0, 0.45), rest = x === s.to ? 0 : (lit - f(x)) / (x - s.to);
    dim(s, (k) => Math.min(1, Math.max(0, f(k) + rest * (k - s.to))));
    // The press is answered first. Then the focus goes along, and the files are built.
    requestAnimationFrame(() => setTimeout(() => {
      if (v.way !== way) return;
      (to === undefined ? card : v.el?.querySelector<HTMLElement>(".back"))?.focus({ preventScroll: true });
      if (to !== undefined && waits) pour(v, body, small);
    }));
  }
  /** Sets the picture, the ground and the words of a folder on their way between its card and the head of the opened page: from the
      number `x` on, with the speed it has. Every part follows the same number: 0 is the folder, 1 the opened page. */
  function fly(v: View, card: HTMLElement | null | undefined, x: number, speed: number) {
    for (const a of v.way?.runs ?? []) a.cancel();
    const its = (q: string) => v.el!.querySelector<HTMLElement>(q)!, plate = its(".plate"), face = its(".hp"), body = its(".below"), pic = card?.querySelector(".pic");
    const own = plate.getBoundingClientRect(), big = face.getBoundingClientRect(), box = card?.getBoundingClientRect(), small = pic?.getBoundingClientRect();
    const lift = Math.max(0, scroller().getBoundingClientRect().top - 20 - own.bottom); // the head is far above the window: it comes from just over its edge
    const s = spring(x, speed, at === v.game ? 1 : 0), [r0, r1] = [pic, face].map((el) => (el ? parseFloat(getComputedStyle(el).borderTopLeftRadius) : 0));
    const way: Way = { spring: s, runs: run([
      [face, (k) => (small ? { transform: between(small, big, k, lift) } : { transform: `translateY(${lift * k}px)`, opacity: part(k, 0, 0.6) })],
      [plate, (k) => ({ transform: box ? between(box, own, k, lift) : `translateY(${lift * k}px)`, opacity: part(k, 0, 0.3) })],
      ...[...v.el!.querySelectorAll<HTMLElement>("[data-w]")].map((el): [HTMLElement, (k: number) => Keyframe] => [el, (k) => ({ opacity: part(k, 0.7, 1), transform: `translateY(${(1 - k) * 12}px)` })]),
      [its(".tone"), (k) => ({ opacity: k })],
      ...(small ? [[its(".face"), (k: number) => ({ clipPath: corners(small, big, r0, r1, k) })] as [HTMLElement, (k: number) => Keyframe]] : []),
    ], s) };
    way.runs[0].onfinish = () => done(v, way);
    v.way = way;
    return { way, body, small };
  }
  /** The window got another size while a folder is on its way: the rest of the way goes to where its place is now. */
  function refit() {
    for (const v of views) if (v.way && v.el) { const { x, v: speed } = now(v.way); fly(v, shelf?.querySelector<HTMLElement>(`[data-folder="${CSS.escape(v.game)}"]`), x, speed); }
  }
  /** Builds the clips of a folder, unseen, and lets them out of `box`. */
  async function pour(v: View, body: HTMLElement, box?: Rect) {
    body.style.opacity = "0";
    v.ready = true;
    await tick();
    await built(body);
    if (at !== v.game) return; // folded in between: they stay unseen
    body.style.opacity = "";
    moveClips(v, body, box, spring(0, 0, 1));
    onceDrawn(v.out!.runs);
  }
  function moveClips(v: View, body: HTMLElement, box: Rect | undefined, s: Spring) {
    const way = (v.out = spill(body, box, s));
    way.runs[0].onfinish = () => { if (v.out !== way || !s.to) return; for (const a of way.runs) a.cancel(); v.out = undefined; };
  }
  async function done(v: View, way: Way) {
    if (v.way !== way) return;
    const open = at === v.game;
    if (open) { grid = { scroll: grid.y === undefined ? grid.scroll : scroller().scrollTop - grid.y, y: undefined }; still = true; }
    else views = views.filter((w) => w !== v);
    await tick();
    if (v.way !== way) return;
    for (const a of way.runs) a.cancel(); // each part rests where its last frame is
    v.way = undefined;
    if (open || !views.length) undim();
  }

  // The history goes with it. A Back that the page asks for comes a moment later, and by then the next folder may be open.
  let going = untrack(() => again && !!spot());
  again = false;
  const note = () => { try { trail[spot() ? "replace" : "push"]({ clips: { game: at } } as App.PageState); } catch { /* the app is still starting */ } };
  function enter(g: string) { if (at !== undefined) return; show(g); if (!going) note(); } // the grid under an open folder takes no press
  function leave() {
    show(undefined);
    if (!spot() || going) return;
    going = true;
    trail.back();
  }
  $effect(() => {
    const s = spot();
    untrack(() => {
      if (came && !s && at !== undefined) { came = false; return void afterSwap().then(() => { if (at !== undefined && !spot()) note(); }); }
      came = false;
      if (going) { if (!s) { going = false; if (at !== undefined) note(); } return; }
      show(s?.game);
    });
  });
  onDestroy(() => {
    if (saving) saveBoxes();
    if (!navigating.to && spot()) { again = true; if (!going) trail.back(); } // no page change: the page is built again on a new day
  });
  // The last file of a game is gone, and its folder with it.
  $effect(() => { if (loaded && !problem && at && at !== DESKTOP && !live.games.some((b) => b.game === at)) untrack(leave); });

  const shown = $derived(sortClips(at ? list.filter((c) => groupOf(c.game) === at) : list, sort, lens));

  // ---- A press on the pill opens its file here ----
  // The pill opens this page, or says `clip-open` when it is open already; `clip_to_open` gives the file, once.
  let wanted = "";
  const openOrSay = () => { if (wanted && !openWanted()) { wanted = ""; problem = "That file is not there any more."; } };
  async function take() {
    const path = await fromPill("clips");
    if (!path) return;
    playing = undefined; wanted = path;
    if (loaded && !has(path)) load(); // a file from a second ago is not in the list yet
    openWanted();
  }
  const has = (path: string) => list.some((c) => sameFile(c.path, path));
  /** Opens the file the pill asked for, once the list has it: its folder stands at once, with no way to wait for, and the file over it. */
  function openWanted(): boolean {
    const c = wanted ? list.find((c) => sameFile(c.path, wanted)) : undefined;
    if (!c) return false;
    const path = wanted;
    wanted = "";
    show(groupOf(c.game), false);
    if (!going) note();
    tick().then(() => open(shown.findIndex((c) => sameFile(c.path, path)))); // a player that was open is gone by then
    return true;
  }
  whileShown(() => {
    if (onPhone()) return;
    untrack(() => { take(); if (noPin) privateState().then((v) => (noPin = !v.has_pin), () => {}); });
    const off = getCurrentWindow().listen("clip-open", take);
    return () => { off.then((f) => f(), () => {}); };
  });

  let quiet: ReturnType<typeof setTimeout>;
  function say(line: string, ms = 3000) { clearTimeout(quiet); copied = line; if (ms) quiet = setTimeout(() => (copied = ""), ms); }
  async function copy(path: string) {
    say("Copying…", 0);
    await mediaCopy("clips", path).then(say, (e) => say(String(e)));
  }
  async function rename(path: string, to: string) {
    const c = list.find((x) => x.path === path)!;
    const r = await mediaRename("clips", path, to);
    if (r.path === path) return;
    const ratio = rat.get(c.key);
    if (ratio) rat.set(r.key, ratio);
    if (lens[c.key]) lens[r.key] = lens[c.key];
    moveLook(c.key, r.key, r.thumb);
    post.moved(path, r.path);
    list = list.map((x) => (x.path === path ? { ...x, path: r.path, name: r.name, key: r.key, thumb: r.thumb } : x));
    lists.clips = list;
    load(); // a scan that began before this still lists the old name
    if (playing) playing.items = playing.items.map((x) => (x.path === path ? playable({ ...c, path: r.path, name: r.name }) : x));
    offerBack("Renamed to", clipName({ game: c.game, name: r.name, path: r.path }), () => mediaRename("clips", r.path, c.name));
  }
  let regame = $state.raw<Clip[]>([]); // these go to another game
  /** Each into the folder of that game. The ones that went stay there when a later one is refused. */
  async function toGame(items: Clip[], game: string) {
    const went: { from: string; to: string }[] = [];
    let bad = "";
    for (const c of items) {
      if (c.game === game) continue;
      try { const r = await mediaGame("clips", c.path, game); went.push({ from: c.game, to: r.path }); moveLook(c.key, r.key, r.thumb); post.moved(c.path, r.path); if (lens[c.key]) lens[r.key] = lens[c.key]; const s = rat.get(c.key); if (s) rat.set(r.key, s); } catch (e) { bad = String(e); }
    }
    if (went.length) {
      endSelect();
      await load();
      offerBack("Moved to", game, async () => { for (const w of went) await mediaGame("clips", w.to, w.from); await load(); });
    }
    if (bad) throw bad;
  }
  /** Takes files off the page at once, then to the bin. A failure brings them back and says why. */
  async function bin(gone: Clip[], work: () => Promise<unknown>, falls = true) {
    const paths = new Set(gone.map((c) => c.path)), folder = at, were = held;
    held = false;
    for (const p of paths) binning.add(p);
    const boxes = gone.map((c) => ({ key: c.path, el: tileWith(c.path) })), told = work();
    told.catch(() => {}); // it is asked for below
    await (falls ? breakUp(boxes) : fadeOut(boxes));
    glides = true;
    list = list.filter((x) => !paths.has(x.path));
    if (lists.clips) lists.clips = lists.clips.filter((x) => !paths.has(x.path));
    problem = "";
    const err = await told.then(() => "", (e) => String(e));
    for (const p of paths) binning.delete(p);
    const fresh = load();
    if (!err) return;
    await fresh;
    problem = err;
    if (were && at === folder && !selecting) { selecting = true; picked = list.filter((c) => paths.has(c.path)).map((c) => c.path); } // they are there again, and so is the choice
  }
  const tileWith = (path: string) => tileOf(shown.findIndex((c) => c.path === path))?.closest<HTMLElement>(".jw");
  let glides = false, sheet = $state<HTMLElement>(); // something went: the others close the gap. And the wall of clips
  $effect.pre(() => { const l = shown; untrack(() => { redraws(sheet, l, tileWith, glides); glides = false; }); });
  let binned = 0;
  /** One press, and Undo brings it back. The next clip comes to the same place: the second press of a double one is not for that. */
  function del(c: Clip) { if (performance.now() - binned < 500) return; binned = performance.now(); return bin([c], () => binThings([c])); }
  // With the last one unpicked the picking is over and the bar goes. Not while a drag runs: it may pick again.
  let pulling = $state(false), had = false;
  $effect(() => { if (picked.length) had = true; else if (had && !pulling) { had = false; untrack(endSelect); } });
  let held = false; // the next ones that go were picked
  function endSelect() { selecting = false; picked = []; anchor = ""; asking = false; adding = false; noPin = false; }
  closes(() => at !== undefined || q || selecting || adding, () => { if (selecting || adding) endSelect(); q = ""; if (at !== undefined) leave(); });
  function toggle(n: number, shift: boolean) {
    const from = shift ? shown.findIndex((c) => c.path === anchor) : -1, [a, b] = from >= 0 ? [Math.min(from, n), Math.max(from, n)] : [n, n];
    const paths = shown.slice(a, b + 1).map((c) => c.path);
    const on = !picked.includes(shown[n].path);
    picked = on ? [...picked, ...paths.filter((p) => !picked.includes(p))] : picked.filter((p) => !paths.includes(p));
    anchor = shown[n].path; asking = false;
  }
  /** A hold or a drag from tile n. From a picked tile it takes them off, else it picks them. */
  function begin(n: number) {
    const base = picked, paths = shown.map((c) => c.path), on = !base.includes(paths[n]);
    selecting = pulling = true; anchor = paths[n]; asking = false;
    return (m: number) => { picked = stretch(base, paths, n, m, on); };
  }
  function selectAll() { picked = picked.length === shown.length ? [] : shown.map((c) => c.path); asking = false; }
  const chosen = () => { const has = new Set(picked); return list.filter((c) => has.has(c.path)); };
  function recycle() { const items = chosen(); endSelect(); held = true; return bin(items, () => binThings(items)); }

  /** Only a lot at once is asked for. */
  function binMany() { if (picked.length > ASKS) asking = true; else recycle(); }

  // ---- Albums and hiding: the same as for photos and screenshots ----
  let adding = $state(false), albums = $state.raw<Album[]>([]); // the "Add to album" box
  /** What the bar of picked things says. While it goes away it stands as it was at the press. */
  let stood = { n: 0, asking: false, adding: false };
  const bar = $derived(selecting ? (stood = { n: picked.length, asking, adding }) : stood);
  let noPin = $state(false); // Hide was pressed and there is no PIN yet
  async function addTo(c?: Clip) {
    if (c) { selecting = true; picked = [c.path]; asking = false; }
    try { albums = await albumsList(); adding = true; } catch (e) { problem = String(e); }
  }
  async function hide(items: Clip[]) {
    const v = await privateState().catch(() => undefined);
    if (v && !v.has_pin) { noPin = true; return; }
    held = selecting;
    endSelect();
    return bin(items, () => hideThings(items), false);
  }
  /** The player closes, and `go` gets the clip it showed. */
  const outOf = (go: (c: Clip) => void) => (it: { path: string }) => { const c = list.find((x) => x.path === it.path); playing = undefined; if (c) go(c); };
  /** The copy stands beside its original, which stays. Undo puts the copy in the bin. */
  async function edited(path: string) {
    editing = undefined;
    await load();
    offerBack("Saved", fileSays(path), () => invoke("clips_recycle", { kind: "clips", paths: [path] }));
  }
  const when = (c: Clip) => whenSays(clipDate(c));
  /** The name for a screen reader: a hundred clips are all called by their game, so those say the date too. */
  const said = (c: Clip) => { const n = clipName(c); return n === c.game ? `${n}, ${when(c)}` : n; };
  const playable = (c: Clip) => ({ name: clipName(c), sub: when(c), path: c.path, rel: "" });
  const open = (n: number, e?: MouseEvent) => {
    if (selecting) return toggle(n, !!e?.shiftKey);
    playing = { items: shown.map(playable), start: n };
  };
  let grille = $state<{ show: (n: number) => void }>();
  const tileOf = (n: number) => (sheet ?? document).querySelector<HTMLElement>(`.jw[data-n="${n}"] .jt`); // the page beside it may have a wall too
  let wasGame = false; // a folder that folds back keeps the words it had
  const inGame = $derived(at === undefined ? wasGame : (wasGame = at !== ALL)); // its name stands in the head: a clip says only what differs
  $effect(() => (selecting ? onBack(endSelect) : undefined));
  $effect(() => (adding ? onBack(() => (adding = false)) : undefined));
  $effect(() => (phone.current && at !== undefined ? onBack(leave) : undefined));
  function onkey(e: KeyboardEvent) {
    if (e.defaultPrevented || (e.target instanceof HTMLInputElement && e.target.type !== "range")) return;
    if (e.key === "Delete" && selecting && picked.length && !playing) { if (!e.repeat) binMany(); e.preventDefault(); return; }
    if (e.key !== "Escape" || playing || editing || posting || !(selecting || at !== undefined)) return;
    if (selecting) endSelect(); else leave();
    e.preventDefault();
  }
  function openMenu(e: MouseEvent, c: Clip) {
    if (selecting) return;
    const n = () => shown.findIndex((x) => x.path === c.path);
    menu = menuAt(e, said(c), [
      { label: "Play", run: () => open(n()) },
      { label: "Select", run: () => { selecting = true; toggle(n(), false); } },
      ...(onPhone() ? [] : [{ label: "Cut", run: () => (editing = c) }, { label: "Post to YouTube", run: () => (posting = c) }]),
      { label: "Add to album", run: () => addTo(c) },
      { label: "Another game", run: () => (regame = [c]) },
      ...(onPhone() ? [] : [{ label: "Make private", run: () => hide([c]) }]),
      { label: "Delete", run: () => del(c) },
    ]);
  }
</script>

<svelte:window onkeydown={onkey} onresize={refit} onclickcapture={(e) => { if (e.detail > 1 && performance.now() - since < 500) { e.preventDefault(); e.stopPropagation(); } /* the second press of a double click is not for what came under it */ }} />

{#snippet add()}
  <AddFiles kind="clips" label="Add clips" games={[DESKTOP, ...live.games.map((b) => b.game)]} game={at ?? ""} onadded={load} />
{/snippet}

<!-- The picture of a folder, small in the grid and large in the head of the opened page. All clips has the posters of the games with the most files, as many as fit. -->
{#snippet art(g: string, now = false)}
  {#if g === ALL && side.length}
    {@const lies = !(coversKnown() ? artOf(side[0].game) : wasArt.get(side[0].game))?.poster}
    <span class="side">{#each side as b (b.game)}<span class:lies><GamePic game={b.game} frame={b.pic} was={wasArt.get(b.game)} stand={!lies} {now} /></span>{/each}</span>
  {:else}<GamePic game={g || DESKTOP} frame={frameOf(g)} was={wasArt.get(g)} {now} />{/if}
{/snippet}

<!-- data-still: the folders have a motion of their own. The page's glides (ui/glides.ts) moved them once more, and set the opened folder back for a moment after it had gone. -->
<div class="stage" class:folds={views.some((v) => v.game !== at) || (at !== undefined && !still)} data-still>
<div class="shelf" class:under={at !== undefined && !still} class:off={at !== undefined && still} bind:this={shelf}>
  <header class="page-head stays" use:strip={".find, .btn"}>
    <div>
      <h1 class="page-title rise" style="--d: 40ms">{boxes?.n ? many(boxes.n) : "Clips"}</h1>
    </div>
    <div class="does rise" style="--d: 70ms">
      <SearchField bind:q hint="Search games" label="Search games" onenter={() => found[0] && enter(found[0].game)} />
      {@render add()}
    </div>
  </header>
  {#if problem && at === undefined}<p class="problem" role="alert">{problem}</p>{/if}
  <div>
  {#snippet folder(g: string, n: number, key = "", few = false)}
    <button class="gb card" class:all={g === ALL} class:few data-folder={g} data-key={key} use:watch aria-label="Open {nameOf(g)}, {many(n)}" onclick={() => enter(g)} oncontextmenu={(e) => other(e, g)}>
      <span class="pic" class:away={views.some((v) => v.game === g)}>{@render art(g)}</span>
      <span class="nm">{nameOf(g)}</span>
      <span class="no">{many(n)}</span>
    </button>
  {/snippet}
    <div class="folders rise" style="--d: 100ms">
      {#if boxes}
        {#if !q.trim()}
          {@render folder(ALL, boxes.n)}
          {@render folder(DESKTOP, boxes.desktop.n)}
        {/if}
        {#each parts.large.slice(0, most) as b (b.game)}{@render folder(b.game, b.n, b.key)}{/each}
        {#if all && parts.large.length > most}{#key most}<div use:near={() => (most += 60)}></div>{/key}{/if}
      {:else}
        {#each { length: 11 } as _, n}<div class="gb card" class:all={!n} aria-hidden="true"><span class="pic skel" style:--n={n}></span><span class="nm">&nbsp;</span><span class="no">&nbsp;</span></div>{/each}
      {/if}
    </div>
    {#if q.trim() && !found.length}<div class="empty none"><Art name="empty/search" width={150} /><p>Nothing matches "{q.trim()}". Try fewer letters.</p></div>{/if}
    {#if all && parts.small.length}
      <h2 class="eyebrow end">Only a few clips</h2>
      <div class="folders small">
        {#each parts.small as b (b.game)}{@render folder(b.game, b.n, b.key, true)}{/each}
      </div>
    {/if}
  </div>
</div>

{#each views as v (v)}
{@const tint = tintFor(v.game)}
<section class="in" class:over={v.game !== at} bind:this={v.el} inert={v.game !== at} aria-label={nameOf(v.game)}>
  <header class="head" class:tinted={!!tint} data-scheme={schemeOf(tint)} style={tint} class:all={v.game === ALL}>
    <span class="plate card" aria-hidden="true">{#if tint}<span class="wash" transition:fade={{ duration: 240 }}></span>{/if}</span>
    <span class="hp"><span class="face"><span class="tone"></span>{@render art(v.game, true)}</span></span>
    <div class="words">
      <button class="btn back" data-w onclick={leave}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M9.5 3.5L5 8l4.5 4.5" /></svg>All folders</button>
      <div class="who" data-w><h1 class="serif-i">{nameOf(v.game)}</h1><p class="no">{many(countOf(v.game))}</p></div>
      <div class="does kinds" data-w>
        <a class="btn sm" href="/photos/screenshots{v.game === ALL ? "" : `?find=${encodeURIComponent(v.game)}`}">Screenshots</a>
        {@render add()}
      </div>
      <div class="does tools" data-w>
        <button class="btn" class:pri={selecting} aria-pressed={selecting} onclick={() => (selecting ? endSelect() : (selecting = true))}>Select</button>
        <ViewMenu sorts={SORTS} {sort} {size} onsort={setSort} onsize={setSize} />
      </div>
    </div>
  </header>
  <div class="below">{#if v.ready}{@render files(v.items ?? shown, v.game)}{/if}</div>
</section>
{/each}
</div>
{#if at !== undefined && still && sheet && shown.length}<TimeBar wall={sheet} />{/if}

{#snippet files(shown: Clip[], of: string)}
{#if selecting}
  <div class="selbar float" class:up={!!undo.key} data-foot transition:lift>
    <span class="count" role="status">{bar.n} selected</span>
    {#if bar.asking}
      <span>Move {many(bar.n)} to the bin?</span>
      <button class="btn pri sm" onclick={recycle}>Move</button>
      <button class="btn sm" onclick={() => (asking = false)}>Cancel</button>
    {:else}
      <button class="btn sm" onclick={selectAll}>{bar.n === shown.length && shown.length ? "Select none" : "Select all"}</button>
      {#if bar.adding}<AddTo rels={picked.map((p) => relOf(p, ""))} {albums} ondone={endSelect} onfail={(e) => (problem = e)} />
      {:else}<button class="btn sm" disabled={!bar.n} onclick={() => addTo()}>Add to album</button>{/if}
      <button class="btn sm" disabled={!bar.n} onclick={() => (regame = chosen())}>Another game</button>
      {#if !onPhone()}<button class="btn sm" disabled={!bar.n} onclick={() => hide(chosen())}>Make {bar.n || ""} private</button>{/if}
      <button class="btn pri sm" disabled={!bar.n} onclick={binMany}>Delete {bar.n || ""}</button>
      <button class="btn sm" onclick={endSelect}>Clear</button>
    {/if}
  </div>
{/if}

{#if problem}<p class="problem" role="alert">{problem}</p>{/if}
{#if noPin}<p class="problem" role="alert">Choose a PIN first. Then press Make private once more. <a class="btn sm" href="/photos/private">Choose a PIN</a></p>{/if}

  <div bind:this={sheet} class:picking={selecting} use:holdSelect={{ armed: () => selecting, begin, end: () => (pulling = false) }}>
    {#if shown.length}
      <Justified bind:this={grille} groups={[{ key: "all", items: shown }]} ratios={rat} def={16 / 9} target={ROW_HEIGHTS[size] * (phone.current ? 0.6 : 1)} gap={phone.current ? 4 : 8} id={(c) => c.path} rkey={(c) => c.key} tile={jtile} />
    {:else}
      {#if !loaded}<div class="grid">{#each { length: 8 } as _, n}<div class="skel sth" aria-hidden="true" style:--n={n}></div>{/each}</div>{/if}
      {#if loaded}<div class="empty none"><Art name="empty/clips" width={150} /><p>{of === DESKTOP ? "Nothing here yet. A clip or recording made while no game runs lands here." : "No clips yet. Press Add clips to copy some in."}</p></div>{/if}
    {/if}
  </div>
{/snippet}

{#snippet jtile(c: Clip, n: number, x: number, w: number, h: number)}
  <div class="jw" data-n={n} style:left="{x}px" style:width="{w}px" style:height="{h}px">
    <button class="jt" class:picked={picked.includes(c.path)} data-key={c.key} use:watch onclick={(e) => open(n, e)} oncontextmenu={(e) => openMenu(e, c)} aria-pressed={selecting ? picked.includes(c.path) : undefined} aria-label={`${selecting ? "Select" : "Play"} ${said(c)}`}>
      {#if selecting}<span class="box" aria-hidden="true">{#if picked.includes(c.path)}<svg viewBox="0 0 16 16"><path d="M3.5 8.5l3 3 6-7" /></svg>{/if}</span>{/if}
      {#if looked[c.key] === 1}<GamePic game={groupOf(c.game)} />{:else}<Thumb fill whole src={pic(c)} cloud={c.cloud} ratio={(r) => rat.set(c.key, r)} />{/if}
      <span class="ov">{#if !inGame || clipName(c) !== c.game}<span class="on">{clipName(c)}</span>{/if}<span class="wh">{phone.current ? dayShort(clipDate(c)) : whenSays(clipDate(c), size === "s" ? "short" : "long")}</span><span>{sort === "size" ? bytes(c.size) : lens[c.key] ? clock(lens[c.key]) : ""}</span></span>
    </button>
    {#if !selecting}<button data-nohold class="x btn sm" onclick={() => del(c)} aria-label={`Delete ${said(c)}`}>Delete</button>{/if}
  </div>
{/snippet}

{#if regame.length}<FileBox ask="game" value={regame.every((c) => c.game === regame[0].game) ? regame[0].game : ""} games={[DESKTOP, ...live.games.map((b) => b.game)]} onsave={(g) => toGame(regame, g)} onclose={() => (regame = [])} />{/if}
{#if playing}<Player once items={playing.items} start={playing.start} track={false} back={(it) => { const n = shown.findIndex((c) => c.path === it.path); grille?.show(n); return tileOf(n); }} onclose={() => (playing = undefined)} oncopy={(it) => copy(it.path)} said={copied} onrename={(it, to) => rename(it.path, to)} onedit={onPhone() ? undefined : outOf((c) => (editing = c))} onpost={onPhone() ? undefined : outOf((c) => (posting = c))} onadd={(it) => { const c = list.find((x) => x.path === it.path); playing = undefined; if (c) addTo(c); }} onhide={onPhone() ? undefined : (it) => { const c = list.find((x) => x.path === it.path); playing = undefined; if (c) hide([c]); }} ondelete={(it) => { const c = list.find((x) => x.path === it.path); playing = undefined; if (c) del(c); }} />{/if}

{#if editing}{@const c = editing}<ClipEdit path={c.path} name={clipName(c)} back={() => tileWith(c.path)?.querySelector<HTMLElement>(".jt")} onsaved={edited} onclose={() => (editing = undefined)} />{/if}
{#if posting}{@const c = posting}<PostBox path={c.path} name={clipName(c)} game={![DESKTOP, LOOSE].includes(groupOf(c.game))} back={() => tileWith(c.path)?.querySelector<HTMLElement>(".jt")} onclose={() => (posting = undefined)} />{/if}
{#if !onPhone()}<PostLine />{/if}

{#if menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/if}

<style>
  .jw { -webkit-touch-callout: none; -webkit-user-select: none; user-select: none; }
  .does { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 10px; }
  .does > .btn, .does :global(.add > .btn) { min-height: 40px; font-size: 14px; }
  .page-head > .does { flex: 10 1 440px; max-width: max-content; flex-wrap: nowrap; } /* the search field gives way first */
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 8px; }

  /* The page and the opened folder lie in one place. What is asked for stands in the flow, the other one lies where it was until it has gone. */
  .stage { position: relative; }
  .under, .over, .off { position: absolute; top: 0; left: 0; right: 0; }
  /* While both are there the page is as long as the one that stays. Else a scroll on the way ends below it, and the page jumps when the other one has gone. */
  :global(.page:has(> .stage.folds)) { min-height: 100%; overflow-y: clip; }
  .in { position: relative; z-index: 2; }
  .in.over { position: absolute; z-index: 1; }
  .off { content-visibility: hidden; } /* not drawn, but ready: with display: none the way back began with a layout of every folder */

  /* The folders. The wide one is as high as its neighbours: its picture is two of theirs and the gap long. */
  .folders { --gap: 16px; display: grid; grid-template-columns: repeat(auto-fill, minmax(250px, 1fr)); gap: var(--gap); margin-top: 16px; }
  .gb { position: relative; display: flex; flex-direction: column; min-width: 0; padding: 7px 7px 11px; border-radius: 19px; text-align: left; transition: transform 160ms var(--ease-out); }
  .gb.all { grid-column: span 2; container-type: inline-size; }
  .gb.all .pic { aspect-ratio: auto; height: calc((100cqw - 14px - var(--gap)) * 9 / 32); }
  .gb:active { transform: scale(0.98); }
  .gb:focus-visible { outline-offset: 3px; }
  .pic { position: relative; display: block; aspect-ratio: 16 / 9; border-radius: 13px; overflow: hidden; container-type: size; }
  .away { opacity: 0.01; } /* it is on its way to the head or back. Not 0: then the browser would have to read it again when it lands */
  /* Whole posters: the ones that have no room go to a second line, out of sight. By the size of the box, so the card and the head of the opened page show as many. */
  .side { position: absolute; inset: 0; display: flex; flex-wrap: wrap; justify-content: space-evenly; gap: 5cqh 0.7cqw; padding: 4.5cqh 0.7cqw; overflow: hidden; background: linear-gradient(160deg, var(--gold-soft), var(--accent-tint)); }
  .side > span { position: relative; flex: none; height: 100%; aspect-ratio: 2 / 3; border-radius: 4.5cqh; box-shadow: 0 3cqh 9cqh -4cqh rgb(0 0 0 / 0.5); }
  .side > .lies { aspect-ratio: 16 / 9; }
  .nm, .gb .no { display: block; margin: 0 6px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .nm { padding-bottom: 2px; margin-bottom: -2px; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; margin-top: 9px; font-size: 16px; font-weight: 700; letter-spacing: -0.01em; line-height: 1.3; white-space: normal; overflow-wrap: anywhere; } /* long names take a second line */
  /* Games with a few files: smaller and quieter, so the eye stays on the ones above. */
  .end { margin: 30px 2px -4px; }
  .small { --gap: 12px; grid-template-columns: repeat(auto-fill, minmax(158px, 1fr)); }
  .few { padding: 6px 6px 9px; border-radius: 16px; box-shadow: none; }
  .few .pic { border-radius: 11px; }
  .few .nm { margin-top: 7px; font-size: 14px; font-weight: 600; color: var(--ink-soft); }
  .few .no { font-size: 12.5px; }

  /* The head of an opened folder: its picture, its name and number, and what can be done. */
  .head { position: relative; z-index: 2; display: flex; gap: 22px; padding: 10px; margin-bottom: 16px; }
  .plate { position: absolute; inset: 0; padding: 0; isolation: isolate; transform-origin: 0 0; }
  .hp { --ar: 1.7778; position: relative; z-index: 1; flex: none; align-self: center; width: max(180px, min(46%, 100% - 540px, 198px * var(--ar))); aspect-ratio: var(--ar); border-radius: 13px; overflow: hidden; transform-origin: 0 0; }
  .head.all .hp { --ar: 3.75; } /* as its card */
  /* The ground of the picture has the colours of its game here and those of the page in its card: one goes into the other on the way. */
  .stage { --ground: linear-gradient(160deg, var(--gold-soft), var(--accent-tint)); }
  .face { position: absolute; inset: 0; background: var(--ground); container-type: size; }
  .tone { position: absolute; inset: 0; background: linear-gradient(160deg, var(--gold-soft), var(--accent-tint)); }
  .face > :global(.gp), .face > .side { background: none; }
  .words { position: relative; z-index: 1; flex: 1; min-width: 0; display: grid; grid-template: "back kinds kinds" auto "who who tools" 1fr / auto minmax(0, 1fr) auto; gap: 10px 16px; padding: 8px 10px 6px 0; }
  .back { grid-area: back; justify-self: start; align-self: start; }
  .who { grid-area: who; align-self: end; min-width: 0; }
  .who h1 { margin: 0; font-size: 46px; font-weight: 400; line-height: 1.05; letter-spacing: -0.01em; color: var(--accent); overflow-wrap: break-word; }
  .who .no { margin: 4px 0 0; font-size: 16px; }
  .kinds { grid-area: kinds; }
  .tools { grid-area: tools; align-self: end; }
  .no { font-size: 13px; line-height: 1.35; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .selbar { position: fixed; z-index: 7; left: 50%; bottom: 24px; translate: -50% 0; display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 8px; width: max-content; max-width: calc(100vw - 32px); padding: 8px 10px 8px 20px; border-radius: 26px; font-size: 14.5px; transition: translate 200ms var(--ease-out); }
  .selbar.up { translate: -50% -56px; } /* over the line that offers Undo */
  .selbar .btn { min-height: 36px; padding: 4px 14px; font-size: 14px; }
  .count { font-weight: 600; font-variant-numeric: tabular-nums; min-width: 84px; }
  .picking { padding-bottom: 90px; }
  .box { position: absolute; z-index: 1; top: 8px; left: 8px; display: grid; place-items: center; width: 28px; height: 28px; border-radius: 50%; border: 2px solid #fff; background: rgb(18 8 10 / 0.35); transition: background-color 120ms var(--ease-out), border-color 120ms var(--ease-out); }
  .box svg { width: 15px; height: 15px; fill: none; stroke: var(--accent-ink); stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }
  .picked .box { background: var(--accent); border-color: var(--accent); }
  .x { position: absolute; opacity: 0; transition: opacity 120ms var(--ease-out); }
  .sth { aspect-ratio: 16 / 9; border-radius: 12px; }
  .skel::after { animation-delay: calc(var(--n, 0) * 60ms); }
  .empty { margin: 12px 4px; color: var(--ink-soft); }
  .none { display: grid; justify-items: center; gap: 12px; padding: 40px 0; text-align: center; font-size: 16px; }
  .none p { margin: 0; }
  .jw { --tile: 14px; position: absolute; top: 0; border-radius: var(--tile); transition: transform 120ms var(--ease-out); }
  :global(.jg:not([data-calm])) .jw:hover { transform: scale(1.015); z-index: 1; }
  .stage:not(.folds) .gb:hover { transform: translateY(-2px); } /* not while its picture comes home */
  .jt { position: relative; display: block; width: 100%; height: 100%; padding: 0; border-radius: var(--tile); overflow: hidden; text-align: left; }
  .jw .x { top: 6px; right: 6px; }
  :global(.jg:not([data-calm])) .jw:hover .x, .x:focus-visible { opacity: 1; }
  .ov { position: absolute; inset: auto 0 0 0; display: grid; grid-template-columns: minmax(0, 1fr) auto; column-gap: 8px; padding: 18px 8px 6px; text-align: left; font-size: 12px; color: #fff; background: linear-gradient(transparent, rgb(0 0 0 / 0.65)); opacity: 0; transition: opacity 120ms var(--ease-out); pointer-events: none; font-variant-numeric: tabular-nums; }
  .ov .on, .ov .wh { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ov .on { grid-column: 1 / -1; font-weight: 600; }
  :global(.jg:not([data-calm])) .jt:hover .ov, .jt:focus-visible .ov, .jt:not(:has(img)) .ov { opacity: 1; } /* no preview: the name is all there is to go by */
  .jt:focus-visible { outline-offset: -2px; }
  .jw .picked { outline: 3px solid var(--accent); outline-offset: -3px; }

  .problem { margin: 0 0 12px; color: var(--accent); font-size: 12px; }
  @media (hover: none) { .jw .x { display: none; } .jt .ov { opacity: 1; } } /* on the phone: delete from the player, or hold and pick */
  @media (max-width: 720px) {
    .jw { --tile: 8px; }
    .does { justify-content: flex-start; }
    .page-head > .does { flex: 1 1 100%; max-width: none; flex-wrap: wrap; }
    .does > .btn, .does :global(.add > .btn) { min-height: 44px; }
    .folders { --gap: 10px; grid-template-columns: repeat(auto-fill, minmax(150px, 1fr)); margin-top: 12px; }
    .gb.all .pic { height: auto; aspect-ratio: 2.4; }
    .nm { font-size: 14.5px; }
    .small { grid-template-columns: repeat(auto-fill, minmax(104px, 1fr)); }
    .end { margin-top: 22px; }
    /* The picture goes from side to side, with the way back and the name over it. */
    .head { display: grid; grid-template: "pic pic" auto "kinds tools" auto / 1fr auto; gap: 10px; padding: 7px; }
    .words { display: contents; }
    .hp { grid-area: pic; width: 100%; }
    .head.all .hp { aspect-ratio: 2.4; }
    .back { grid-area: pic; z-index: 2; align-self: start; margin: 8px; }
    .who { grid-area: pic; z-index: 1; display: flex; flex-wrap: wrap; align-items: baseline; gap: 0 10px; padding: 44px 14px 10px; border-radius: 0 0 13px 13px; color: #fff; background: linear-gradient(transparent, rgb(0 0 0 / 0.72)); pointer-events: none; }
    .who h1 { font-size: 32px; color: inherit; }
    .who .no { margin: 0; color: inherit; }
    .few .nm { margin: 7px 3px 0; font-size: 13px; }
    .few .no { margin: 0 3px; }
    .kinds, .tools { position: relative; z-index: 1; }
    .kinds { justify-content: flex-start; }
    .selbar { bottom: var(--bottom, 44px); width: calc(100vw - 16px); }
    .selbar .btn { min-height: 44px; }
    .picking { padding-bottom: 150px; }
  }
</style>

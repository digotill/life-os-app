<!-- Photos, Screenshots and Albums: three tabs with one wall, by month. Photos has its search first (media/PhotoSeek.svelte) and the photos of
     this week in other years (media/Memories.svelte). Photos are the sorted library of the Google export; the flagged
     files in _review open from a line above it, the private ones from Albums. An album holds photos, screenshots and clips together,
     and so does Private. One justified grid, real ratios, a round mark that selects, one menu and one big view for
     all of them. Clips have their own page: folders with the art of the game. -->
<script lang="ts">
  import { flushSync, tick, untrack } from "svelte";
  import { page } from "$app/state";
  import { goto } from "$app/navigation";
  import { opensAt } from "$lib/shell/new.svelte";
  import { fmtDate } from "$lib/fmt";
  import { photos, photosAddHeard, photosCached, heldPhotos, clips, photosReview, photoPreview, previewShapes, privateState, privateSetPin, privateUnlock, privateLock, privateList, privateAlbumDelete, privateAlbumEdit, privateUndo, mediaRename, mediaCopy, mediaCut, url, albumsList, albumAdd, albumTake, albumCover, albumRename, albumDelete, type Album, type Clip, type Flagged, type Photos, type Private, type PrivateAlbum } from "$lib/media/library";
  import { breakUp, redraws } from "$lib/media/signs";
  import { GAP } from "$lib/media/signs-logic";
  import { rateOf } from "$lib/prefs-logic";
  import { binThings, hideAlbum, hideThings, showAlbum, unhideThings } from "$lib/media/things";
  import AddTo from "$lib/media/AddTo.svelte";
  import { clipName, photoName, photoTitle, whenSays } from "$lib/media/names";
  import { makePreviews } from "$lib/media/previews";
  import { makeShots, makeThumbs, peeks } from "$lib/media/thumbs";
  import { DESKTOP, finds, groupOf, groups as games, sameFile, wordsOf } from "$lib/media/clips-logic";
  import { fromPill, lists, look, looked, made as shotPics, moveLook, onCapture } from "$lib/media/captures.svelte";
  import SearchField from "$lib/media/SearchField.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import PhotoSeek from "$lib/media/PhotoSeek.svelte";
  import Memories from "$lib/media/Memories.svelte";
  import InPhoto from "$lib/media/InPhoto.svelte";
  import { findsAll, memories, sift, whens } from "$lib/media/find-logic";
  import ThingsLine from "$lib/media/ThingsLine.svelte";
  import { thingsFind, thingsTop, type Thing } from "$lib/media/find";
  import { facesNamed } from "$lib/people/api";
  import ViewMenu from "$lib/media/ViewMenu.svelte";
  import PicMenu, { menuAt, type Act, type Menu } from "$lib/media/PicMenu.svelte";
  import GamePic from "$lib/media/GamePic.svelte";
  import Art from "$lib/art/Art.svelte";
  import Thumb from "$lib/media/Thumb.svelte";
  import Justified from "$lib/media/Justified.svelte";
  import { fills } from "$lib/media/justify";
  import { ratios } from "$lib/media/ratios.svelte";
  import { bytes, clipDate, ROW_HEIGHTS, sameFiles, sortClips, SORTS, stretch, tileSize, type Sort, type TileSize } from "$lib/media/lib-logic";
  import { holdSelect } from "$lib/media/holdselect";
  import { swipeView } from "$lib/media/swipeview";
  import { onBack } from "$lib/ui/back";
  import { onPhone, phone } from "$lib/phone";
  import Rename from "$lib/media/Rename.svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import VideoBar from "$lib/media/VideoBar.svelte";
  import { offerBack, undo } from "$lib/undo.svelte";
  import { prefs } from "$lib/prefs.svelte";
  import { portal } from "$lib/media/portal";
  import { lift } from "$lib/ui/pop";
  import { afterSwap, swapDone } from "$lib/motion";
  import { Sure } from "$lib/sure.svelte";
  import { albumPhotos, countSays, filesOf, joinLive, kindOfFile, monthOf, pressed, relOf, relsOf, showOf, SHOWS, stills, together, type Shows } from "$lib/media/album-logic";
  import AlbumWall from "$lib/media/AlbumWall.svelte";
  import { CoverWay } from "$lib/media/cover-way";
  import PhotoFrame from "$lib/media/PhotoFrame.svelte";
  import BigPic from "$lib/media/BigPic.svelte";
  import LiveFilm from "$lib/media/LiveFilm.svelte";
  import IconBar, { type Tool } from "$lib/media/IconBar.svelte";
  import TimeBar from "$lib/media/TimeBar.svelte";
  import Editor from "$lib/media/edit/Editor.svelte";
  import { ahead } from "$lib/media/ahead";
  import { clearFlights, fly, home, onScreen } from "$lib/media/fly";
  import { dialog, stands } from "$lib/media/dialog";
  import Combo from "$lib/ui/Combo.svelte";
  import AddFiles from "$lib/media/AddFiles.svelte";
  import AddPhotos from "$lib/media/AddPhotos.svelte";
  import ReviewLine from "$lib/media/ReviewLine.svelte";
  import { laterSays, type Put } from "$lib/media/add-logic";
  import { closes } from "$lib/shell/first.svelte";
  import { here as keptPage, leaves, shows, whileShown } from "$lib/shell/keep.svelte";
  import { beforeOut } from "$lib/shell/split.svelte";
  import { atOnce } from "$lib/ui/glides";

  const isVideo = (c: Clip) => /\.(mp4|m4v|mov|webm|mkv|avi|ogv)$/i.test(c.path);
  const isHeic = (c: Clip) => /\.hei[cf]$/i.test(c.path);
  const isPicture = (c: Clip) => /\.(jpe?g|png|webp|gif|bmp|avif)$/i.test(c.path); // what the page can show without making a preview
  const month = (m: string) => fmtDate(new Date(+m.slice(0, 4), +m.slice(5, 7) - 1), { month: "long" });
  const shortDate = (ms: number) => fmtDate(new Date(ms), { day: "numeric", month: "short", year: "numeric" });
  const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms));
  // What each folder in _review means. The first match wins; an unknown folder shows its own name.
  const WHY: [RegExp, string][] = [
    [/whatsapp/i, "WhatsApp images, often forwarded memes"], [/screenshot/i, "Screenshots"], [/tiny|small/i, "Very small images"],
    [/short|video/i, "Videos under 2 seconds"], [/blur/i, "Blurry photos"],
  ];
  const why = (reason: string) => WHY.find(([re]) => re.test(reason))?.[1] ?? "Flagged by the photo sorter";

  // Photos, Screenshots and Albums are three tabs with this one page: the address says which. Review and Private have no tab: they
  // open over the one that shows, Private also from Search.
  type View = "library" | "review" | "private" | "albums" | "shots";
  const tabOf = (): View => (page.params.view === "albums" ? "albums" : page.params.view === "screenshots" ? "shots" : "library");
  let tab = $state<View>(untrack(tabOf));
  let view = $state<View>(untrack(tabOf));
  const left = new Map<View, { q: string; album: string }>(); // the search and the album that a tab was left with
  $effect(() => {
    const to = tabOf();
    untrack(() => {
      if (to === tab) return;
      if (view === tab) left.set(tab, { q, album });
      const was = left.get(to);
      q = was?.q ?? "";
      pick((tab = to));
      album = was?.album ?? "";
    });
  });
  opensAt("show", (what) => { if (what === "private" && !away) pick("private"); });
  let q = $state(""); // the search
  opensAt("find", (what) => (q = what)); // the screenshots of a game, from its clips
  // raw: 24,000 photos as deep proxies are slow, and a list only ever changes as a whole
  let library = $state.raw<Clip[]>([]); // every file, as it lies in the folder
  const things = $derived(joinLive(library)); // what the walls show: a live photo is one thing, with its film as `live`
  let review = $state.raw<Flagged[]>([]);
  let root = $state(""); // the Photos folder; album lines are relative to it
  let albums = $state.raw<Album[]>([]);
  let album = $state(""); // the album open in Albums, "" for the wall of covers
  let problem = $state("");
  let loaded = $state(false);
  let shots = $state.raw<Clip[]>(lists.shots ?? []); // the screenshots, read when their tab opens
  let shotsIn = $state(!!lists.shots);
  let films = $state.raw<Clip[]>(lists.clips ?? []); // the game clips, read when one stands in an album
  const ready = $derived(view === "shots" ? shotsIn : loaded);
  let open = $state(-1); // index in `shown` of the file in the big view, -1 for none
  let size = $state<TileSize>(tileSize(localStorage.getItem("lifeos.photos.size")));
  let sort = $state<Sort>("new");
  const rat = ratios("lifeos.photos.ratio");
  const sure = new Sure();
  const made = $state<Record<string, string>>({}); // key -> saved preview
  const visible = new Map<string, HTMLElement>(); // the tiles on screen by key, so those get their preview first

  const seen = new IntersectionObserver((es) => { for (const e of es) { const el = e.target as HTMLElement, k = el.dataset.key!; if (e.isIntersecting) visible.set(k, el); else visible.delete(k); } }, { scrollMargin: "300px" });
  function watch(node: HTMLElement) { seen.observe(node); return { destroy: () => { seen.unobserve(node); visible.delete(node.dataset.key!); } }; }
  $effect(() => () => seen.disconnect());

  // ---- Loading: the last scan shows at once, a fresh scan replaces it ----
  let stop = () => {};
  const shotMade = (key: string, f: string, w: number, h: number) => { shotPics[key] = f; if (w && h) rat.set(key, w / h); };
  /** Makes the pictures the tab on show has none of, then the sharper ones. Left meanwhile: it begins on the way back (`leaves` below). */
  function feed() {
    stop();
    if (!shows(mine)) return;
    stop = view === "shots"
      ? makeShots(shots, visible, looked, shotMade, look)
      : makePreviews([...things, ...review], visible, (key, f, w, h) => { made[key] = f; rat.set(key, w / h); });
  }
  const going = new Set<string>(); // paths being recycled or kept: a scan meanwhile must not bring them back
  function apply(p: Photos) {
    const was = view === "shots" ? undefined : shown[open];
    const lib = p.library.filter((c) => !going.has(c.path));
    const rev = p.review.filter((c) => !going.has(c.path)).sort((a, b) => a.game.localeCompare(b.game)); // a reason must be one block, so ranges in reading order work
    problem = "";
    if (loaded && root === p.root && sameFiles(library, lib) && sameFiles(review, rev)) return;
    root = p.root; library = lib; review = rev;
    if (held) { const here = new Set([...library, ...review].map((c) => c.path)); for (const k of Object.keys(picked)) if (!here.has(k)) delete picked[k]; }
    if (was) stayOn(was);
    if (view !== "shots") feed();
    loaded = true;
    if (!measured && !away) { measured = true; shapes(); }
  }
  let measured = false;
  /** The shapes of the small pictures that he never scrolled to. With them the wall is laid out right before they are drawn. */
  async function shapes() {
    const keys = things.filter((c) => c.thumb && !rat.get(c.key)).map((c) => c.key);
    for (let i = 0; i < keys.length; i += 3000) {
      const part = keys.slice(i, i + 3000), l = await previewShapes(part).catch(() => []);
      l.forEach((w, k) => rat.set(part[k], w));
    }
  }
  /** The big view stays on its file when the order moves: a rename sorts it elsewhere. */
  function stayOn(was: Clip) {
    let i = shown.findIndex((c) => c.path === was.path);
    if (i < 0) i = shown.findIndex((c) => c.size === was.size && c.mtime === was.mtime);
    open = i >= 0 ? i : Math.min(open, shown.length - 1);
  }
  let scans = 0; // only the newest scan shows: one that began before a delete still lists the file
  async function loadShots() {
    const n = ++scans;
    try {
      const l = (await clips("shots")).filter((c) => !going.has(c.path));
      if (n !== scans) return;
      const was = view === "shots" ? shown[open] : undefined, same = shotsIn && sameFiles(shots, l);
      problem = "";
      lists.shots = l;
      if (!same || !fed) {
        for (const c of l) if (!c.thumb) delete shotPics[c.key]; // a delete takes the picture along: after Undo it is made again
        shots = l;
        if (held && view === "shots") { const here = new Set(l.map((c) => c.path)); for (const k of Object.keys(picked)) if (!here.has(k)) delete picked[k]; }
        if (was) stayOn(was);
        if (view === "shots") { feed(); fed = true; }
      }
      await loadAlbums(); // the search knows them, and a renamed or hidden file changed them
    } catch (e) { if (n === scans) problem = String(e); }
    if (n === scans) { shotsIn = true; openWanted(true); }
  }
  let fed = false; // the pictures of the screenshots are being made
  const away = onPhone(); // photos come from the phone itself, the private folder stays on the laptop (lib/link)
  let scanning: Promise<void> | undefined, again = false, old = false; // old: files moved since the scan began, so it may still list them
  let tries = $state(0);
  /** One scan at a time: a change that comes while one runs scans once more after it. Ends when the last one is here. */
  function load(moved = false) {
    if (scanning) { again = true; old ||= moved; return scanning; }
    const mine = scan(tries).finally(() => { if (scanning === mine) scanning = undefined; });
    return (scanning = mine);
  }
  /** `n`: of the press of Try again that it belongs to. One from before that still brings a list while there is none. */
  async function scan(n: number) {
    do {
      again = false;
      const lists = loadAlbums();
      try {
        if (tab === "albums") await lists; // the photos wait for nobody: only the covers need both
        let c: Photos | null | undefined;
        // The first call comes while the page is set up: it waits also for a list that is here, as `apply` reads `shown`.
        if (!loaded) { c = await (heldPhotos.list ?? photosCached().catch(() => null)); if (c && !loaded) apply(c); }
        if (loaded) await swapDone(); // a list shows already: the fresh one is read once the page stands still
        old = false;
        // A phone asks for all of it, it keeps the answer for later.
        const l = await photos(away ? undefined : (heldPhotos.list ?? c));
        if (n !== tries && loaded) return;
        if (!old) apply((heldPhotos.list = l));
        loaded = true;
      } catch (e) { if (n === tries) { problem = String(e); if (!loaded) stuck = "failed"; } }
      await lists;
    } while (again && n === tries);
  }
  // No list, and none on its way that he could count on: he hears it and can ask again. A command that never ends has no other end.
  let stuck = $state<"" | "slow" | "failed">("");
  $effect(() => {
    void tries;
    stuck = "";
    if (ready) return;
    const t = setTimeout(() => (stuck ||= "slow"), 12_000);
    return () => clearTimeout(t);
  });
  function retry() { tries++; scanning = undefined; again = old = false; problem = ""; fresh(); }
  const fresh = (moved = false) => (view === "shots" ? loadShots() : load(moved));
  fresh();
  async function loadAlbums() {
    albums = await albumsList().catch((e) => { problem = String(e); return albums; });
    if (album && !albums.some((a) => a.name === album)) album = "";
    if (tab === "albums") await loadCaptured();
  }
  let stopCaptured = () => {};
  /** The clips and screenshots that stand in an album. A folder of which nothing does is not read. */
  async function loadCaptured() {
    const inAlbums = new Set(albums.flatMap((a) => a.items)), any = (kind: string) => [...inAlbums].some((r) => r.startsWith(`${kind}/`));
    const read = async (kind: "clips" | "shots", old: Clip[]) => (any(kind) ? (await clips(kind)).filter((c) => !going.has(c.path)) : old);
    try {
      const [f, s] = await Promise.all([read("clips", films), read("shots", shots)]);
      if (tab !== "albums") return;
      if (!sameFiles(films, f)) films = lists.clips = f;
      if (!sameFiles(shots, s)) { shots = lists.shots = s; shotsIn = true; }
    } catch (e) { problem = String(e); }
    stopCaptured();
    if (!shows(mine)) return; // the look at the files on the way back comes here again
    const those = (l: Clip[]) => l.filter((c) => inAlbums.has(relOf(c.path, root)));
    const stops = [makeShots(those(shots), visible, looked, shotMade, look), makeThumbs(those(films), true, visible, looked, (key, f) => (shotPics[key] = f), look)];
    stopCaptured = () => stops.forEach((f) => f());
  }
  $effect(() => () => { stop(); stopCaptured(); });
  leaves(() => { stop(); stopCaptured(); return () => { afterSwap().then(() => { if (shows(mine)) feed(); }); }; }); // no pictures are made while another page shows
  $effect(() => (view === "shots" ? onCapture(loadShots) : undefined));
  $effect(() => { const f = () => { if (stuck) retry(); else fresh(); if (view === "private") loadPrivate(); }; window.addEventListener("focus", f); return () => window.removeEventListener("focus", f); });

  // ---- The private folder: a PIN shows it; no previews are made, so no copy of a hidden photo is left in the cache ----
  // With the private part open this page is not kept for the next visit.
  const mine = keptPage();
  $effect(() => { if (mine) mine.never = view === "private"; });
  let vault = $state<Private>({ has_pin: false, open: false });
  let hidden = $state.raw<Clip[]>([]);
  let secrets = $state.raw<PrivateAlbum[]>([]); // the private albums, while it is open
  let secret = $state(""); // the one that is open, "" for all that is hidden
  let later = $state(""); // what waited for the PIN: an add that the lock ended, hidden photos that are in the open part too
  let peek = $state<Record<string, string>>({}); // key -> the picture of a hidden video, in memory only
  let stopPeeks = () => {};
  /** Takes all of it out of this window. */
  function empty() { vault.open = false; hidden = []; secrets = []; secret = later = ""; peek = {}; stopPeeks(); }
  let pin = $state(""), pin2 = $state(""), oldPin = $state(""), changing = $state(false), pinErr = $state("");
  let asked = 0, shuts = 0; // only the newest answer counts, and none that was asked for before the folder was shut
  let locking: Promise<unknown> = Promise.resolve();
  async function loadPrivate() {
    const n = ++asked;
    try {
      await locking;
      const v = await privateState(), all = v.open ? await privateList() : { items: [], albums: [], later: { cut: null, twice: 0 } };
      if (n !== asked) return;
      const list = all.items.filter((c) => !going.has(c.path)), same = sameFiles(hidden, list);
      vault = v; hidden = list; secrets = all.albums; later = laterSays(all.later);
      if (!secrets.some((a) => a.name === secret)) secret = "";
      if (!same) { stopPeeks(); peek = {}; stopPeeks = peeks(list.filter(isVideo), visible, (key, src) => (peek[key] = src)); }
    } catch (e) {
      if (n !== asked) return;
      empty();
      if (!/Locked/.test(String(e))) problem = String(e);
    }
  }
  /** Takes every private photo off the screen in this very moment, then locks. */
  let closing: ReturnType<typeof setTimeout> | undefined;
  function shut() {
    clearTimeout(closing);
    asked++; shuts++;
    if (view === "private") { open = -1; problem = ""; clear(); }
    adder?.shut();
    empty();
    pin = pin2 = oldPin = ""; // typed and not sent
    ahead([]);
    clearFlights();
    atOnce();
    flushSync();
    return (locking = privateLock().catch(() => {}));
  }
  if (!away) {
    locking = privateLock().catch(() => {}); // a page that opens never finds it open
    loadPrivate();
    // Before this page fades out in the page change, and before its photos are noted for the next visit.
    beforeOut((stays) => { if (!shows(mine)) return; shut(); if (stays) loadPrivate(); }); // Photos to Albums stays on this page: ask again whether there is a PIN
    $effect(() => {
      const leave = () => { if (vault.open || view === "private") shut(); }, off = () => { if (document.hidden) leave(); }; // it comes back locked, also when the PIN was still being checked
      document.addEventListener("visibilitychange", off);
      const told = getCurrentWindow().listen("private-lock", leave); // made small, the idle screen, Win+L, sleep: it is locked already (private.rs)
      // A change of the page with no navigation: `swap` marks the window first, and the page fades from the next frame on.
      const swaps = new MutationObserver(() => { if (vault.open) shut(); });
      swaps.observe(document.documentElement, { attributeFilter: ["data-vt"] });
      const other = () => { if (vault.open) { shut(); loadPrivate(); } }; // the documents beside it lock both
      window.addEventListener("private-lock", other);
      return () => { window.removeEventListener("private-lock", other); told.then((f) => f()); document.removeEventListener("visibilitychange", off); swaps.disconnect(); clearTimeout(closing); asked++; shuts++; stopPeeks(); ahead([]); privateLock().catch(() => {}); };
    });
  }
  async function unlock(e: SubmitEvent) {
    e.preventDefault(); pinErr = "";
    const n = shuts;
    try {
      const first = !vault.has_pin;
      if (first || changing) {
        if (pin !== pin2) { pinErr = "The two PINs are not the same."; return; }
        await privateSetPin(changing ? oldPin : null, pin);
        changing = false;
      } else await privateUnlock(pin);
      if (n !== shuts) return void shut(); // he left, or put the window away, while the PIN was looked at
      clearTimeout(closing);
      closing = setTimeout(shut, 5 * 60_000); // the app locks by then too (private.rs)
      pin = pin2 = oldPin = "";
      await loadPrivate();
      if (first && (held || goesBack)) view = waits; // back to the pictures that wait for Hide
    } catch (err) { pinErr = String(err); }
  }
  async function lock() { await shut(); await loadPrivate(); }

  // ---- What is shown ----
  type G = { key: string; items: Clip[]; head: number };
  const HEAD = 52, WHY_HEAD = $derived(phone.current ? 108 : 78); // heights of the labels above a group
  /** A clip or screenshot: it has its name and date from the game. Asked for every one of 24,000 photos, so their own wall says no at once. */
  const captured = (c: Clip) => view === "shots" || ((view === "albums" || view === "private") && kindOfFile(c.path) !== "photos");
  const dateOf = (c: Clip) => (captured(c) ? clipDate(c) : c.mtime);
  const nameOf = (c: Clip) => (captured(c) ? clipName(c) : photoName(c));
  /** The name for a screen reader: a hundred screenshots are all called by their game, so those say the date too. */
  const sayOf = (c: Clip) => (captured(c) && clipName(c) === c.game ? `${c.game}, ${whenSays(clipDate(c))}` : nameOf(c));
  const SHOT = 16 / 9; // the shape of every tile of Screenshots
  const fits = (c: Clip) => (void rat.ver, fills(rat.get(c.key), SHOT));
  const black = (c: Clip) => view !== "private" && captured(c) && looked[c.key] === 1; // it shows the game's picture
  const picOf = (c: Clip) => (view === "private" ? (isPicture(c) ? c.path : (peek[c.key] ?? "")) : captured(c) ? (black(c) ? "" : (shotPics[c.key] ?? c.thumb)) : (made[c.key] ?? c.thumb));
  const monthIn = (c: Clip) => (view === "library" ? c.game : monthOf(c));

  // The search looks at the month, the game, the name and the albums. Never at a private photo: those are not in the library.
  let kindsOn = $state.raw<Shows[]>(SHOWS.filter((k) => (localStorage.getItem("lifeos.photos.kinds") ?? k).includes(k)));
  const fewer = $derived(kindsOn.length < SHOWS.length);
  function showKinds(l: Shows[]) { kindsOn = l; localStorage.setItem("lifeos.photos.kinds", l.join()); }
  const KIND: Record<Shows, string> = { photo: "Photos", video: "Videos", live: "Live photos" };
  const files = $derived(view === "shots" ? shots : fewer ? things.filter((c) => kindsOn.includes(showOf(c))) : things);
  const tagged = $derived.by(() => { const m = new Map<string, string>(); for (const a of albums) for (const i of a.items) m.set(i, `${m.get(i) ?? ""} ${a.name}`); return m; });
  const searching = $derived(!!q.trim());
  const says = $derived.by(() => {
    if (!searching) return [];
    const names = new Map<string, string>(), named = (m: string) => names.get(m) ?? (names.set(m, wordsOf(`${month(m)} ${m.slice(0, 4)}`)), names.get(m)!);
    return files.map((c) => `${named(monthIn(c))} ${wordsOf(whoIn.get(c.key)?.join(" ") ?? "")} ${wordsOf(`${view === "shots" ? `${c.game} ${clipName(c)}` : photoTitle(c.name)} ${tagged.get(relOf(c.path, root)) ?? ""}`)}`);
  });
  // ---- People and things, in the search of Photos and under the large photo. Both are known on the laptop only ----
  let people = $state.raw<Awaited<ReturnType<typeof facesNamed>>>([]);
  let top = $state.raw<Thing[]>([]);
  if (!away) whileShown(() => { facesNamed().then((l) => (people = l), () => {}); thingsTop().then((l) => (top = l)); });
  const whoIn = $derived.by(() => { const m = new Map<string, string[]>(); if (view !== "shots") for (const p of people) for (const k of p.keys) m.set(k, [...(m.get(k) ?? []), p.name]); return m; });
  const MONTHS = Array.from({ length: 12 }, (_, i) => month(`2000-${i + 1}`));
  const typed = $derived(view === "library" ? sift(q, [...people.map((p) => p.name), ...albums.map((a) => a.name)], MONTHS) : { known: [], rest: "" });
  let seenIn = $state.raw({ words: "", keys: new Set<string>() }); // what the finder said last
  const asks = $derived(!away && typed.rest.length > 2 && typed.rest !== seenIn.words); // it is asked now: what shows stays until it answers
  const rest = $derived(typed.rest);
  $effect(() => {
    if (!asks) return;
    const words = rest, t = setTimeout(async () => { const keys = new Set(await thingsFind(words)); if (words === rest) seenIn = { words, keys }; }, 300);
    return () => clearTimeout(t);
  });
  const hits = $derived(!searching || view === "shots" ? finds(files, says, q) : findsAll(files, says, q, typed.known, typed.rest ? seenIn.keys : new Set()));
  const back = $derived(view === "library" && loaded && !searching && !fewer ? memories(things, new Date(), (c) => relsOf(c, root).some((r) => stars.has(r))) : []);
  const byKey = $derived(new Map(top.length ? things.map((c) => [c.key, c]) : []));
  const shows8 = $derived(top.slice(0, 8).flatMap((t) => { const c = byKey.get(t.key); return c ? [{ name: t.name, src: picOf(c) }] : []; }));
  const dates = $derived(whens(library.map((c) => c.game), month, new Date().getFullYear()));
  /** A word pressed under the large photo: the wall shows what has it. */
  async function look4(words: string) { shutBig(); if (view !== "library") { await goto("/photos"); await tick(); pick("library"); } q = words; }
  const knows = $derived(!away && view !== "private" && (people.length > 0 || top.length > 0));
  // The library comes newest first, by the month of its folder. The file's own date may be another one, so Oldest only turns the list round.
  const ordered = $derived(view === "shots" || sort === "size" || sort === "name" ? sortClips(hits, sort) : sort === "old" ? hits.toReversed() : hits);
  const months = (l: Clip[]) => group(l, monthIn).map(([m, items]) => ({ key: m, items, head: HEAD }));
  const FEW = 60; // a search that finds no more than this shows them side by side, else a month would hold one photo each
  const wallGroups = $derived<G[]>(sort === "size" || sort === "name" || (view === "library" && searching && ordered.length <= FEW) ? [{ key: "", items: ordered, head: 0 }] : months(ordered));
  const reasonGroups = $derived.by<G[]>(() => group(review, (c) => c.game).map(([r, items]) => ({ key: r, items, head: WHY_HEAD })));
  /** What an album shows of these files, by month. */
  const inside = (photos: Clip[], others: Clip[], items: string[]) => together(albumPhotos(photos, root, items), albumPhotos(others, root, items));
  const kinds = $derived([joinLive(hidden.filter((c) => kindOfFile(c.path) === "photos")), hidden.filter((c) => kindOfFile(c.path) !== "photos")]);
  const secretNow = $derived(secrets.find((a) => a.name === secret));
  const privGroups = $derived.by<G[]>(() => months(secretNow ? inside(kinds[0], kinds[1], secretNow.items) : together(kinds[0], kinds[1])));
  const albumGroups = $derived.by<G[]>(() => months(inside(things, [...shots, ...films], albums.find((a) => a.name === album)?.items ?? [])));
  const onWall = $derived(view === "library" || view === "shots"); // the two with a search and an order
  const groups = $derived(onWall ? wallGroups : view === "review" ? reasonGroups : view === "private" ? privGroups : albumGroups);
  const wall = $derived(view === "albums" && !album);
  const card = (a: Album, photos: Clip[], others: Clip[]) => {
    const all = inside(photos, others, a.items), pics = all.map((c) => ({ key: c.key, src: picOf(c), cloud: c.cloud })), at = all.findIndex((c) => relsOf(c, root).includes(a.cover));
    return { name: a.name, says: countSays(all), pics, cover: pics[at] ?? pics[0] };
  };
  const covers = $derived(!wall ? [] : albums.map((a) => card(a, things, [...shots, ...films])));
  const secretCovers = $derived(view !== "private" || secret ? [] : secrets.map((a) => card(a, kinds[0], kinds[1])));
  const shown = $derived<Clip[]>(groups.flatMap((g) => g.items)); // reading order: the number of a tile is its place here
  const one = $derived(view === "shots" ? "screenshot" : "photo"), many = (n: number) => `${n.toLocaleString("en-GB")} ${one}${n === 1 ? "" : "s"}`;
  const says1 = (l: Clip[]) => (onWall || view === "review" ? many(l.length) : countSays(l));
  const gameList = $derived(view === "shots" ? [DESKTOP, ...games(shots).games.map((g) => g.game)] : []);
  let first = $state(0); // the first picture on the screen
  /** What stands beside the scroll bar: the month and the year of the pictures on the screen. */
  const timeSays = $derived.by(() => { const c = shown[Math.min(first, shown.length - 1)], m = c && monthIn(c); return !c ? "" : view === "review" ? c.game : `${month(m)} ${m.slice(0, 4)}`; });
  let grid = $state<{ show: (n: number) => void }>();
  function group<T extends Clip>(list: T[], by: (c: T) => string) {
    const g: [string, T[]][] = [];
    for (const c of list) { const k = by(c); if (g.at(-1)?.[0] !== k) g.push([k, []]); g.at(-1)![1].push(c); }
    return g;
  }

  // ---- Selection: only by the round mark in the corner of a tile. Shift for a range, a drag from the mark across tiles ----
  let selecting = $state(false);
  let picked = $state<Record<string, boolean>>({}); // path -> true, only the chosen ones
  const held = $derived(Object.keys(picked).length); // a search hides some: they are picked again after it, and until then nothing is done with them
  const count = $derived(Object.keys(picked).filter((p) => placeOf.has(p)).length);
  const leaving = $state<Record<string, boolean>>({}); // paths fading out after a move
  let asking = $state(false);
  let anchor = ""; // the file of the last mark pressed; with Shift it selects from here, while the wall shows it
  let menu = $state.raw<Menu>();
  function openMenu(e: MouseEvent, c: Clip) {
    const n = () => shown.findIndex((x) => x.path === c.path);
    menu = menuAt(e, sayOf(c), [{ label: "Open", run: () => (open = n()) }, { label: "Select", run: () => { also(c); anchor = c.path; } }, ...actsOf(c)], true);
  }

  function toggle(n: number, shift: boolean) {
    const from = shift ? placeOf.get(anchor) : undefined;
    if (from !== undefined) for (let i = Math.min(from, n); i <= Math.max(from, n); i++) picked[shown[i].path] = true;
    else if (picked[shown[n].path]) delete picked[shown[n].path];
    else picked[shown[n].path] = true;
    anchor = shown[n].path; asking = false;
  }
  // With the last picture unpicked the picking is over and the bar goes. Not while a drag runs: it may pick again.
  let pulling = $state(false), had = false;
  $effect(() => { if (held) had = true; else if (had && !pulling) { had = false; untrack(clear); } });
  function clear() { for (const k of Object.keys(picked)) delete picked[k]; selecting = false; asking = false; anchor = ""; adding = false; }
  /** These are dealt with: the picking is over, or goes on with the others when it was for one of the menu. */
  function dealt(items: Clip[]) { const n = items.filter((c) => picked[c.path]).length; if (n < count) for (const c of items) delete picked[c.path]; else clear(); }
  /** A drag from the mark of tile n, or a finger that holds it. From a picked tile it takes them off, else it picks them. */
  function begin(n: number) {
    const base = Object.keys(picked), paths = shown.map((c) => c.path), on = !picked[paths[n]];
    selecting = pulling = true; anchor = paths[n]; asking = false;
    return (m: number) => {
      const next = new Set(stretch(base, paths, n, m, on));
      for (const k of Object.keys(picked)) if (!next.has(k)) delete picked[k];
      for (const k of next) if (!picked[k]) picked[k] = true;
    };
  }

  /** Keeps (review only), recycles, hides or unhides the files. A deleted picture breaks into signs, the other ones fade out at once, and
      the rest closes the gap; a failure brings them back. From the big view the next photo takes its place. */
  async function actOn(items: Clip[], keep: boolean, how: "bin" | "hide" | "unhide" = "bin") {
    if (!items.length) return;
    const both = filesOf(items); // of a live photo its film too
    for (const c of both) { leaving[c.path] = true; going.add(c.path); }
    const big = open, held = items.filter((c) => picked[c.path]);
    const fallen = how === "bin" && !keep ? breakUp(items.map((c) => ({ key: c.path, el: big < 0 ? boxOf(c.path) : document.querySelector<HTMLElement>(".view [data-flies]") }))) : sleep(GAP / rateOf(prefs.speed));
    dealt(items);
    const job: Promise<unknown> = how === "hide" ? hideThings(items) : how === "unhide" ? unhideThings(items) : view === "review" ? photosReview(items.map((c) => (c as Flagged).rel), keep) : binThings(items);
    const done = job.then(() => "", (e) => String(e));
    if (big < 0) { await fallen; glides = true; } else await new Promise((r) => setTimeout(r)); // the signs are made in one frame, the next photo and the wall come in another
    const gone = (c: Clip) => leaving[c.path];
    shots = shots.filter((c) => !gone(c)); films = films.filter((c) => !gone(c)); library = library.filter((c) => !gone(c)); review = review.filter((c) => !gone(c)); hidden = hidden.filter((c) => !gone(c));
    if (big >= 0 && open >= 0) open = Math.min(open, shown.length - 1); // -1 when it was the last one
    for (const c of both) delete leaving[c.path];
    const err = await done;
    for (const c of both) going.delete(c.path);
    if (err) { problem = err; if (open >= 0) say(err); }
    await fresh(true);
    await loadPrivate();
    if (err && held.length && !count) { selecting = true; for (const c of held) picked[c.path] = true; } // they are there again, and so is the choice
    if (err) problem = err; // the new list took it away
  }
  const boxOf = (path: string) => tileOf(placeOf.get(path) ?? -1)?.closest<HTMLElement>(".jw");
  let sheet = $state<HTMLElement>(); // the wall of pictures
  let glides = false; // something went: the others close the gap
  $effect.pre(() => { const l = shown; untrack(() => { if (open < 0) redraws(sheet, l, boxOf, glides); glides = false; }); });
  const chosen = () => shown.filter((c) => picked[c.path]);
  function selectGroup(g: G) { const all = g.items.every((c) => picked[c.path]); selecting = true; for (const c of g.items) if (all) delete picked[c.path]; else picked[c.path] = true; asking = false; }

  function pick(v: View) {
    const other = (v === "shots") !== (view === "shots");
    if (view === "private") ahead([]);
    view = v; album = ""; secret = ""; open = -1; pinErr = problem = ""; goesBack = false; menu = undefined; clear();
    if (tab !== "albums") stopCaptured();
    if (other) { stop(); fed = false; if (v !== "shots" && loaded) feed(); fresh(); }
    else if (v === "albums") loadCaptured();
    if (v === "private") loadPrivate();
  }

  // ---- Add photos: Rust finds the month of each one. In an album they go in it too, and with the private part open they stay hidden ----
  let adder = $state<ReturnType<typeof AddPhotos>>();
  const takesPhotos = $derived(!away && loaded && (view === "library" || (view === "albums" && !!album) || (view === "private" && vault.open)));
  const placeOf = $derived(new Map(shown.flatMap((c, n) => filesOf([c]).map((f) => [f.path, n]))));
  let shine = $state.raw(new Set<string>()); // the ones that Show brought: a ring says which
  let dim: ReturnType<typeof setTimeout>;
  $effect(() => () => clearTimeout(dim));
  /** The new ones come on the screen, from another tab too. */
  async function showNew(files: Put[]) {
    const at = () => Math.min(...files.map((f) => placeOf.get(f.path) ?? Infinity));
    q = "";
    if (at() === Infinity && fewer) showKinds([...SHOWS]);
    if (at() === Infinity && view !== "private") { await goto("/photos"); if (view !== "library") pick("library"); }
    await tick();
    const n = at();
    if (n === Infinity) return;
    grid?.show(n);
    clearTimeout(dim);
    shine = new Set(files.map((f) => f.path));
    dim = setTimeout(() => (shine = new Set()), 2600);
  }

  // ---- A press on the pill opens its screenshot here ----
  let wanted = "";
  async function take() {
    wanted = await fromPill("shots");
    if (!wanted) return;
    open = -1; q = ""; sort = "new"; clear();
    if (!openWanted()) loadShots(); // a file from a second ago is not in the list yet
  }
  /** Opens the file the pill asked for, once the list has it. `last`: the list was read just now, so it is gone. */
  function openWanted(last = false) {
    if (!wanted || view !== "shots") return false;
    const n = shown.findIndex((c) => sameFile(c.path, wanted));
    if (n >= 0) open = n;
    else if (last) problem = "That file is not there any more.";
    else return false;
    wanted = "";
    return true;
  }
  whileShown(() => {
    if (view !== "shots" || away) return;
    untrack(take);
    const off = getCurrentWindow().listen("clip-open", take);
    return () => { off.then((f) => f(), () => {}); };
  });

  // ---- Albums ----
  let adding = $state(false); // the "Add to album" box
  let frame = $state.raw<{ photos: Clip[]; name: string; shuffle: boolean }>();
  /** Runs a change to the albums, then reads them again. A failure shows its line and is passed on. */
  async function change(job: Promise<unknown>) {
    problem = "";
    try { await job; } catch (e) { problem = String(e); throw e; } finally { await loadAlbums(); }
  }
  /** The album of that name, whatever the case: on Windows it is the same file. */
  const named = (name: string) => albums.find((a) => a.name.toLowerCase() === name.toLowerCase())?.name ?? name;
  /** After an add: the new album is in the list, and the picking is over. */
  const added = () => { clear(); return Promise.all([loadAlbums(), view === "private" ? loadPrivate() : undefined]); };
  const way = new CoverWay();
  /** Opens an album: its first photos come out of its cover. "" goes back to the covers, and they go back into it. */
  async function openAlbum(name: string) {
    const land = !name === !album ? undefined : way.leave(name || album, !!name, sheet);
    album = name; open = -1; problem = ""; clear();
    await tick();
    if (album === name) land?.(sheet);
  }
  const LOOK = "look:"; // no album is called so: Windows has no : in a name
  /** The pictures to look at come out of their line, and go back into it. */
  async function lookAt(them: boolean) {
    const land = way.leave(LOOK, them, sheet);
    pick(them ? "review" : tab);
    await tick();
    if ((view === "review") === them) land(sheet);
  }
  const newAlbum = (name: string) => change(albumAdd(named(name), [])).then(() => openAlbum(named(name)));
  async function renameAlbum(to: string) {
    const fresh = await albumRename(album, to);
    const list = await albumsList();
    albums = list; // both at once, so the open album never shows empty in between
    album = fresh;
  }
  const takeOut = (items: Clip[]) => { const rels = items.flatMap((c) => relsOf(c, root)), from = album, inside = secret, cover = albums.find((a) => a.name === from)?.cover ?? ""; return (secret ? changeSecret(privateAlbumEdit(secret, { take: rels })) : change(albumTake(album, rels))).then(() => {
    dealt(items); open = Math.min(open, shown.length - 1);
    offerBack("Taken out", many(items.length), async () => { if (inside) await privateAlbumEdit(inside, { add: rels }); else { await albumAdd(from, rels); if (rels.includes(cover)) await albumCover(from, cover); } await Promise.all([loadAlbums(), loadPrivate()]); });
  }, () => {}); }; // the big view goes on with the next one
  const useCover = (c: Clip) => { const rel = relOf(c.path, root); return (secret ? changeSecret(privateAlbumEdit(secret, { cover: rel })) : change(albumCover(album, rel))).then(() => { dealt([c]); say("This is the cover now"); }, (e) => say(String(e))); };

  // ---- Private albums: the same, behind the PIN ----
  /** Runs a change to the private albums, then reads them again. */
  async function changeSecret(job: Promise<unknown>) {
    problem = "";
    let err = "";
    try { await job; } catch (e) { err = String(e); throw e; } finally { await loadPrivate(); if (err) problem = err; }
  }
  const newSecret = (name: string) => changeSecret(privateAlbumEdit(secrets.find((a) => a.name.toLowerCase() === name.toLowerCase())?.name ?? name, { add: [] })).then(() => (secret = secrets.find((a) => a.name.toLowerCase() === name.toLowerCase())?.name ?? ""));
  async function renameSecret(to: string) {
    const name = await privateAlbumEdit(secret, { rename: to });
    const { albums: list } = await privateList();
    secrets = list; secret = name;
  }
  const deleteSecret = () => changeSecret(privateAlbumDelete(secret).then((d) => { secret = ""; offerBack("Deleted", "the album", () => privateUndo(d.undo)); })).catch(() => {});
  /** The open album and all in it go behind the PIN, or come back from there. */
  async function albumPrivate(go: () => Promise<unknown>) {
    clear(); open = -1; problem = "";
    const err = await go().then(() => "", (e) => String(e));
    await load(true);
    await loadPrivate();
    problem = err;
  }
  /** The film of a live photo goes where its picture goes: it has a line in the album too, before the album moves. */
  async function withFilms(items: Clip[], a: Album | undefined, add: (rels: string[]) => Promise<unknown>) {
    const rels = items.flatMap((c) => (c.live ? relsOf(c, root) : [])).filter((x) => !a?.items.includes(x));
    if (rels.length) await add(rels);
  }
  function makePrivate() {
    if (!vault.has_pin) return needPin("Make private");
    const name = album, items = shown;
    return albumPrivate(async () => { await withFilms(items, albums.find((a) => a.name === name), (rels) => albumAdd(name, rels)); await hideAlbum(name, items); });
  }
  /** The open album, or from the wall every album's photos. With nothing there, the whole library. Never private: those are not in it. */
  function startFrame() {
    const items = album ? (albums.find((a) => a.name === album)?.items ?? []) : albums.flatMap((a) => a.items);
    const own = stills(albumPhotos(things, root, items)).reverse();
    const photos = own.length ? own : stills(library);
    if (!photos.length) { problem = "No photos to show."; return; }
    frame = { photos, name: own.length ? album : "", shuffle: !own.length };
  }
  /** One picture is picked too, as if by its tick: what then happens is the same as for many. */
  function also(c: Clip) { selecting = true; asking = false; picked[c.path] = true; }
  /** What can be done with one picture: the menu of a right click, on its tile and in the big view. */
  function actsOf(c: Clip): Act[] {
    const l: Act[] = [];
    const add = { label: "Add to album", run: () => { shutBig(); also(c); adding = true; } }, inOne = [{ label: "Take out of album", run: () => takeOut([c]) }, { label: "Use as cover", run: () => useCover(c) }];
    if (view === "private") return [{ label: "Unhide", run: () => actOn([c], false, "unhide") }, add, ...(secret ? inOne : [])];
    if (!away) l.push({ label: "Copy", run: () => copy(c) });
    if (view === "review") l.push({ label: "Keep", run: () => actOn([c], true) });
    else l.push(add);
    if (canEdit(c)) l.push({ label: "Edit", run: () => edit(c) });
    if (view !== "review" && !away) l.push({ label: "Hide", run: () => { if (vault.has_pin) return actOn([c], false, "hide"); also(c); hide(); } });
    if (view === "albums") l.push(...inOne);
    return [...l, { label: "Delete", sure: true, run: () => actOn([c], false) }];
  }
  // ---- The four buttons of the big view: star, share, edit, bin. The rest of the menu comes with a right click on the picture ----
  const STAR = "Favourites"; // a star is a place in this album, so it can be opened, renamed and used like the others
  const stars = $derived(new Set(albums.find((a) => a.name.toLowerCase() === STAR.toLowerCase())?.items));
  let starring = false;
  async function star(c: Clip) {
    if (starring) return;
    starring = true;
    const rels = relsOf(c, root), had = rels.some((x) => stars.has(x));
    await change(had ? albumTake(named(STAR), rels) : albumAdd(named(STAR), rels)).then(() => { say(had ? "Out of Favourites" : "In the album Favourites"); open = Math.min(open, shown.length - 1); }, (e) => say(String(e)));
    starring = false;
  }
  let liveFilm = $state<ReturnType<typeof LiveFilm>>(), livePlays = $state(false), liveCan = $state(true); // the film of the live photo in the big view
  let editing = $state(false);
  const canEdit = (c: Clip) => !away && view !== "review" && view !== "private" && !isVideo(c) && !/\.gif$/i.test(c.path);
  /** From the big view, or from the menu of a tile: then the big view opens under it. */
  async function edit(c: Clip) {
    if (open < 0) { open = shown.findIndex((x) => x.path === c.path); await tick(); }
    for (let n = 0; isHeic(c) && !fullSrc && n < 100 && shown[open]?.path === c.path; n++) await sleep(100); // its full size copy is on its way
    if (shown[open]?.path !== c.path || (isHeic(c) && !fullSrc)) return;
    liveFilm?.stop();
    editing = true;
  }
  $effect(() => { void shown[open]?.path; untrack(() => { editing = livePlays = false; liveCan = true; }); });
  function toolsOf(c: Clip): Tool[] {
    const armed = sure.key === "view";
    const bin: Tool = { icon: "bin", name: armed ? "Sure?" : "Bin", armed, run: () => sure.hit("view", () => actOn([c], false)) }, close: Tool = { icon: "close", name: "Close", run: shutBig };
    if (view === "private") return [{ icon: "show", name: "Unhide", run: () => actOn([c], false, "unhide") }, close];
    const l: Tool[] = view === "review" ? [{ icon: "keep", name: "Keep", run: () => actOn([c], true) }] : [{ icon: "star", name: "Star", on: relsOf(c, root).some((x) => stars.has(x)), run: () => star(c) }];
    if (c.live && liveCan) l.unshift({ icon: "live", name: livePlays ? "Stop" : "Play", on: livePlays, run: () => liveFilm?.play() });
    if (!away) l.push({ icon: "share", name: "Share", run: () => copy(c) });
    if (canEdit(c) && !(isHeic(c) && !fullSrc)) l.push({ icon: "edit", name: "Edit", run: () => edit(c) });
    return [...l, bin, close];
  }
  /** The edited copy stands beside its original, in an open album too, and the big view shows it. */
  async function saveCut(c: Clip, pic: Blob) {
    const kind = kindOfFile(c.path), n: Clip = { ...(await mediaCut(kind, c.path, pic)), game: c.game };
    const beside = <T extends Clip>(l: T[]) => l.flatMap((x) => (x.path === c.path ? [n as T, x] : [x]));
    if (view === "albums") await albumAdd(album, [relOf(n.path, root)]).then(loadAlbums, (e) => (problem = String(e)));
    if (kind === "shots") shots = lists.shots = beside(shots);
    else if (kind === "clips") films = lists.clips = beside(films);
    else library = beside(library);
    editing = false;
    stayOn(n);
    say("Saved beside the original");
    if (kind === "photos") feed(); else if (view === "albums") loadCaptured(); else feed();
  }
  /** Hiding needs a PIN to exist first; without one the Private view opens to set it, and the selection waits. */
  function hide() {
    if (!vault.has_pin) return needPin("Hide");
    actOn(chosen(), false, "hide");
  }
  let waits: View = "library", goesBack = false; // the wall that waits for the first PIN, also with nothing picked
  function needPin(what: string) { waits = view; goesBack = true; view = "private"; open = -1; pinErr = `Set a PIN first. Then press ${what} once more.`; }
  // ---- The big view's copy and rename ----
  let video = $state<HTMLVideoElement>();
  let said = $state("");
  let quiet: ReturnType<typeof setTimeout>;
  function say(line: string, ms = 3000) { clearTimeout(quiet); said = line; if (ms) quiet = setTimeout(() => (said = ""), ms); }
  async function copy(c: Clip) {
    say("Copying…", 0);
    await mediaCopy(kindOfFile(c.path), c.path).then(say, (e) => say(String(e)));
  }
  /** Puts the big view away: its photo flies into the tile it has now. */
  function shutBig() {
    if (open < 0) return;
    stand(open);
    flushSync();
    home(tileOf(open));
    open = -1;
  }
  const tileOf = (n: number) => (sheet ?? document).querySelector<HTMLElement>(`.jw[data-n="${n}"] .jt`) ?? (sheet?.parentElement ?? document).querySelector<HTMLElement>(`.mem [data-n="${n}"]`); // the page beside it may have a wall too
  let last = 0; // the photo the big view showed last, whose tile gets the focus back
  let began = -1; // the one it was opened with: the wall stands as he left it as long as he looks at no other
  /** The wall stands where this photo is. */
  const stand = (n: number) => { if (n !== began || !onScreen(tileOf(n))) grid?.show(n); };
  // It goes there behind the big view, once he rests on a photo, so all is in place when he closes it.
  $effect(() => {
    const n = open;
    if (n < 0) { began = -1; return; }
    last = n;
    if (began < 0) began = n;
    const t = setTimeout(() => stand(n), 200);
    return () => clearTimeout(t);
  });
  /** How wide the full picture is, told by its small copy: that is never larger than the picture, so one under its usual size is the picture's own. */
  const wideBy = (c: Clip, r: number, w: number) => { if (picOf(c) === c.path || (!captured(c) && Math.max(w, w / r) < 640)) rat.setWide(c.key, w); };
  const small = (c: Clip) => { const p = view === "private" ? "" : picOf(c); return p && url(p); };
  /** What is known of a picture before it is loaded. */
  const known = (c: Clip) => ({ small: small(c), ratio: black(c) ? 0 : rat.get(c.key), wide: rat.wide(c.key), light: c.size < 1_500_000, onsize: (w: number) => rat.setWide(c.key, w) });
  /** The pictures beside this one, to load ahead: the next two and the one before. */
  const near = $derived([1, 2, -1].map((d) => shown[open + d]).filter((c) => c && !c.cloud && isPicture(c)).map((c) => url(c.path)));
  async function rename(c: Clip, to: string) {
    const kind = kindOfFile(c.path);
    const r = await mediaRename(kind, c.path, to);
    if (r.path === c.path) return;
    const film = c.live && (await mediaRename(kind, c.live.path, r.name).catch((e) => void (problem = String(e))));
    const list = await albumsList().catch(() => albums); // its lines have the new name: both at once, so it does not leave the open album
    const ratio = rat.get(c.key);
    if (ratio) rat.set(r.key, ratio);
    if (made[c.key]) made[r.key] = r.thumb;
    albums = list;
    if (kind !== "photos") moveLook(c.key, r.key, r.thumb);
    const renamed = <T extends Clip>(x: T): T => (film && x.path === c.live!.path ? { ...x, path: film.path, name: film.name, key: film.key, thumb: film.thumb } : x.path !== c.path ? x : { ...x, path: r.path, name: r.name, key: r.key, thumb: r.thumb, ...("rel" in x ? { rel: r.rel, target: r.target } : {}) });
    if (kind === "shots") { shots = lists.shots = shots.map(renamed); if (open >= 0) stayOn(renamed(c)); } // sorted by name, the file moves: the big view stays on it
    else if (kind === "clips") films = lists.clips = films.map(renamed);
    else { library = library.map(renamed); review = review.map(renamed); }
    offerBack("Renamed to", r.name, async () => { await mediaRename(kind, r.path, c.name); if (film) await mediaRename(kind, film.path, c.live!.name); });
  }
  // Android's Back, and Escape, close the big view first, then the album name box, then end picking, then leave the album.
  const viewing = $derived(open >= 0), picking = $derived(selecting || held > 0), inAlbum = $derived(view === "albums" && !!album), aside = $derived(view === "review" || view === "private");
  const goBack = () => { if (inAlbum) openAlbum(""); else if (view === "review") lookAt(false); else if (secret) { secret = ""; clear(); } else pick(tab); };
  // The private ones lock before anything of them closes.
  closes(() => picking || adding || q || inAlbum || aside, () => { if (view === "private") shut(); adding = false; q = ""; clear(); if (aside) pick(tab); else if (inAlbum) openAlbum(""); });
  $effect(() => (inAlbum || aside ? onBack(goBack) : undefined));
  $effect(() => (picking ? onBack(clear) : undefined));
  $effect(() => (adding ? onBack(() => (adding = false)) : undefined));
  $effect(() => (viewing ? onBack(shutBig) : undefined));
  function onkey(e: KeyboardEvent) {
    if (e.defaultPrevented || (e.target instanceof HTMLInputElement && e.target.type !== "range")) return;
    if (open < 0) {
      if (e.key === "Escape" && (selecting || held)) { clear(); e.preventDefault(); }
      else if (e.key === "Delete" && count && view !== "private") { asking = true; e.preventDefault(); }
      return;
    }
    const c = shown[open];
    if (view !== "private" && e.key === "Delete") { if (!e.repeat) sure.hit("view", () => actOn([c], false)); e.preventDefault(); return; }
    if (view !== "private" && (e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "c" && !getSelection()?.toString()) { copy(c); e.preventDefault(); return; }
    if (e.key === " " && e.target instanceof HTMLButtonElement && e.target.tabIndex >= 0) return; // Space on a button you tabbed to presses it
    if (video && e.key === " ") { if (video.paused) video.play().catch(() => {}); else video.pause(); e.preventDefault(); return; }
    const to = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (e.key === "Escape") shutBig();
    else if (to) open = Math.min(Math.max(open + to, 0), shown.length - 1);
    else if (e.key === "Home" || e.key === "End") open = e.key === "Home" ? 0 : shown.length - 1;
    else return;
    e.preventDefault();
  }
  function setSize(s: TileSize) { size = s; localStorage.setItem("lifeos.photos.size", s); }

  // ---- The big view: a HEIC picture is shown as a full size JPEG that ffmpeg makes once ----
  let full = $state<{ path: string; src: string }>(); // with its photo, so the next one never starts with this picture
  const fullSrc = $derived(full && full.path === shown[open]?.path ? full.src : "");
  let converting = $state(false);
  $effect(() => {
    const c = shown[open];
    converting = false;
    if (!c || !isHeic(c) || view === "private") return;
    converting = true;
    photoPreview(c.path, c.key, true).then((p) => { if (shown[open]?.path === c.path) full = { path: c.path, src: p.path }; }).catch((e) => (problem = String(e))).finally(() => { if (shown[open]?.path === c.path) converting = false; });
  });
  /** What shows when it is not all: "Only videos and live photos: 12". */
  const onlySays = $derived(`Only ${kindsOn.map((k) => KIND[k].toLowerCase()).join(" and ")}: ${shown.length.toLocaleString("en-GB")}`);
  const some = (n: number, name: string) => `${n.toLocaleString("en-GB")} ${name}${n === 1 ? "" : "s"}`;
  // How many there are is the title; the name of the page while they are not read, or with none.
  const title = $derived(view === "review" ? `${review.length.toLocaleString("en-GB")} to look at` : view === "private" ? "Private" : tab === "albums" ? (loaded && albums.length ? some(albums.length, "album") : "Albums") : tab === "shots" ? (shotsIn && shots.length ? some(shots.length, "screenshot") : "Screenshots") : loaded && things.length ? some(things.length, "photo") : "Photos");
</script>

<svelte:window onkeydown={onkey} />

<header class="page-head">
  {#if view === "library"}
    <div class="seek rise" style="--d: 40ms">
      <h1 class="unseen">{title}</h1>
      <PhotoSeek bind:q {people} things={shows8} {dates} />
      {#if takesPhotos}<button class="btn" onclick={() => adder?.pick()}>Add photos</button>{/if}
      {#if away}<AddFiles kind="photos" label="Add photos" onadded={load} />{/if}
    </div>
  {:else}
  <div>
    <h1 class="page-title rise" class:named={inAlbum || !!secret} style="--d: 40ms">{#if inAlbum}{#key album}<Rename name={album} onrename={renameAlbum} />{/key}{:else if secret}{#key secret}<Rename name={secret} onrename={renameSecret} />{/key}{:else}{title}{/if}</h1>
    <p class="page-sub rise" class:mute={!said && !inAlbum && view !== "private" && !(searching && onWall)} role="status" style="--d: 70ms">{open < 0 && said ? said : !ready || wall ? "\u00a0" : searching && onWall ? `${many(shown.length)} with "${q.trim()}"` : inAlbum || (view === "private" && vault.open && shown.length) ? says1(shown) : "\u00a0"}</p>
  </div>
  {/if}
  <div class="does rise" class:after={view === "library"} style="--d: 70ms">
    {#if view === "shots"}
      <SearchField bind:q hint="Game or month" label="Search screenshots" combo="shot-games" />
      <Combo id="shot-games" options={gameList} />
    {/if}
    {#if wall}<button class="btn" onclick={startFrame}>Photo frame</button>
    {:else if view !== "private" || vault.open}
      <button class="btn" class:pri={selecting} aria-pressed={selecting} onclick={() => (selecting ? clear() : (selecting = true))}>Select</button>
      <ViewMenu kinds={view === "library" ? SHOWS.map((v) => ({ v, label: KIND[v], on: kindsOn.includes(v) })) : []} onkind={(v) => showKinds(pressed(kindsOn, v as Shows))} sorts={onWall ? SORTS.filter(([id]) => id !== "len") : []} {sort} {size} onsort={(v) => (sort = v)} onsize={setSize} />
    {/if}
    {#if takesPhotos && view !== "library"}<button class="btn" onclick={() => adder?.pick()}>Add photos</button>{/if}
    {#if view === "shots"}<AddFiles kind="shots" label="Add screenshots" games={gameList} onadded={loadShots} />{/if}
  </div>
</header>

{#if view === "library" && (searching || fewer || (open < 0 && said))}
  <div class="found" role="status">
    {#if searching && !said}<h2>{q.trim()}</h2><span>{asks && !shown.length ? "Looking…" : many(shown.length)}</span>{#if shown.length}<button class="btn sm" onclick={() => (q = "")}>Show all photos</button>{/if}
    {:else}<span>{said || onlySays}</span>{/if}
  </div>
{/if}

{#if inAlbum || aside}
  <div class="inside">
    <button class="btn sm" onclick={goBack}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M9.5 3.5L5 8l4.5 4.5" /></svg>{secret ? "Private" : tab === "albums" ? "Albums" : tab === "shots" ? "Screenshots" : "Photos"}</button>
    {#if inAlbum}
      <button class="btn sm right" onclick={startFrame}>Photo frame</button>
      {#if !away}<button class="btn sm" onclick={makePrivate}>Make private</button>{/if}
      <button class="btn sm" onclick={() => change(albumDelete(album)).catch(() => {})}>Delete album</button>
    {:else if view === "review"}<p>The sorter was not sure about these. Keep puts one in its month. The rest wait 7 days in PC, Bin.</p>
    {:else if secretNow}
      {@const s = secretNow}
      <button class="btn sm right" onclick={() => albumPrivate(async () => { await withFilms(shown, s, (add) => privateAlbumEdit(s.name, { add })); await showAlbum(s.name, shown); })}>Unhide album</button>
      <button class="btn sm" onclick={deleteSecret}>Delete album</button>
      {#if s.out.length}<p class="outs">{s.out.length} of this album {s.out.length === 1 ? "is" : "are"} not hidden yet. <button class="btn sm" onclick={() => albumPrivate(() => hideAlbum(s.name, [], true))}>Hide {s.out.length === 1 ? "it" : "them"}</button></p>{/if}
    {:else if vault.open}<p>Hidden with a PIN, not encrypted. Unhide puts one back where it was.</p>{/if}
  </div>
{/if}

{#if view === "library" && loaded && !searching}<ReviewLine /><ThingsLine />{/if}
{#if view === "library" && loaded && review.length && !searching}
  <button class="look" data-tell="Pictures the sorter was not sure about." onclick={() => lookAt(true)}>
    <span class="two" data-album={LOOK} aria-hidden="true">{#each review.slice(0, 2) as c (c.path)}<span data-key={c.key} use:watch><Thumb fill src={made[c.key] ?? c.thumb} /></span>{/each}</span>
    <span class="txt"><b>{many(review.length)} to look at.</b> Keep them, or take them out.</span>
    <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M6 3.5L10.5 8 6 12.5" /></svg>
  </button>
{/if}

{#if back.length}<Memories list={back} pic={picOf} numberOf={(c) => placeOf.get(c.path) ?? -1} {watch} onopen={(n) => (open = n)} />{/if}

{#if (selecting || held) && (view !== "private" || vault.open)}
  <div class="selbar float" class:up={!!undo.key} data-tell="What you picked, to add, hide or delete together." data-foot transition:lift>
    <span class="count" role="status">{count} selected</span>
    {#if asking && count}
      <span>Move {says1(chosen())} to the bin?</span>
      <button class="btn pri sm" onclick={() => actOn(chosen(), false)}>Move</button>
      <button class="btn sm" onclick={() => (asking = false)}>Cancel</button>
    {:else}
      {#if view === "review"}<button class="btn sm" disabled={!count} onclick={() => actOn(chosen(), true)}>Keep {count || ""}</button>{/if}
      {#if view !== "review"}
        {#if adding}<AddTo rels={chosen().flatMap((c) => relsOf(c, root))} albums={view === "private" ? secrets : albums} secret={view === "private"} ondone={added} onfail={(e) => (problem = e)} />
        {:else}<button class="btn sm" disabled={!count} onclick={() => (adding = true)}>Add to album</button>{/if}
        {#if !away && view !== "private"}<button class="btn sm" disabled={!count} onclick={hide}>Hide {count || ""}</button>{/if}
      {/if}
      {#if view === "albums" || secret}
        <button class="btn sm" disabled={!count} onclick={() => takeOut(chosen())}>Take out of album</button>
        <button class="btn sm" disabled={count !== 1} onclick={() => useCover(chosen()[0])}>Use as cover</button>
      {/if}
      {#if view === "private"}<button class="btn pri sm" disabled={!count} onclick={() => actOn(chosen(), false, "unhide")}>Unhide {count || ""}</button>
      {:else}<button class="btn pri sm" disabled={!count} onclick={() => (asking = true)}>Delete {count || ""}</button>{/if}
      <button class="btn sm" onclick={clear}>Clear</button>
    {/if}
  </div>
{/if}

{#if !away}
  <AddPhotos bind:this={adder} album={view === "private" ? secret : album} secret={view === "private"} can={takesPhotos && open < 0 && !frame} high={selecting || held > 0}
    pic={(p) => { const n = placeOf.get(p) ?? -1; return n < 0 ? "" : picOf(shown[n]); }} onadded={() => (view === "private" ? loadPrivate() : load(true))} onshow={showNew} />
{/if}

<Problem text={problem} />
{#if !ready && stuck}<p class="late" role="status">{stuck === "slow" ? `Reading your ${one}s takes longer than usual.` : `Your ${one}s could not be read.`} <button class="btn sm" onclick={retry}>Try again</button></p>{/if}
{#if !ready && stuck !== "failed"}<div class="hold" class:even={view === "shots"} role="status" aria-label="Loading your {one}s">{#each { length: 12 } as _, n}<span class="skel" style:--n={n}></span>{/each}</div>{/if}

{#snippet jtile(c: Clip, n: number, x: number, w: number, h: number)}
  {@const on = !!picked[c.path]}
  <div class="jw" data-n={n} data-file={c.name} class:on class:selecting class:leaving={leaving[c.path]} class:shine={shine.has(c.path)} style:left="{x}px" style:width="{w}px" style:height="{h}px">
    <button class="jt" data-key={c.key} use:watch onpointerdown={(e) => { if (e.pointerType === "mouse" && !e.button && isPicture(c) && !c.cloud) ahead([url(c.path)]); }} onclick={() => (open = n)} oncontextmenu={(e) => openMenu(e, c)} aria-label={`Open ${sayOf(c)}`}>
      {#if black(c)}<GamePic game={groupOf(c.game)} />{:else}<Thumb fill whole={view !== "shots" || !fits(c)} round={view === "shots"} src={picOf(c)} cloud={c.cloud} ratio={(r, w) => { rat.set(c.key, r); wideBy(c, r, w); }} />{/if}
      {#if c.live}<span class="tag">Live</span>{:else if isVideo(c)}<span class="tag">Video</span>{:else if view === "private" && !isPicture(c)}<span class="tag">No preview</span>{/if}
      <span class="ov"><span class="nm">{captured(c) ? clipName(c) : photoTitle(c.name)}</span><span>{sort === "size" && onWall ? bytes(c.size) : shortDate(dateOf(c))}</span></span>
    </button>
    <button class="chk" aria-label={`Select ${sayOf(c)}`} aria-pressed={on} onclick={(e) => { e.stopPropagation(); selecting = true; toggle(n, e.shiftKey); }}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg>
    </button>
  </div>
{/snippet}

{#snippet heading(g: { key: string; items: Clip[] })}
  {#if view !== "review"}
    <h3>{month(g.key)} <i class="serif-i">{g.key.slice(0, 4)}</i> <span>{g.items.length}</span></h3>
  {:else}
    <h3>{g.key} <span>{g.items.length}</span>
      <span class="gacts">
        <button class="btn sm" onclick={() => selectGroup(g as G)} aria-label={`Select all ${g.key}`}>{g.items.every((c) => picked[c.path]) ? "Select none" : "Select all"}</button>
        <button class="btn sm" onclick={() => actOn(g.items, true)} aria-label={`Keep all ${g.key}`}>Keep all</button>
        <button class="btn sm" onclick={() => sure.hit(`all:${g.key}`, () => actOn(g.items, false))} aria-label={`Move all ${g.key} to the bin`}>{sure.key === `all:${g.key}` ? "Sure?" : "Move all to bin"}</button>
      </span>
    </h3>
    {@const say = why(g.key)}{#if !say.toLowerCase().startsWith(g.key.toLowerCase())}<p class="why">{say}</p>{/if}
  {/if}
{/snippet}

{#snippet film(c: Clip)}{#if c.live}<LiveFilm bind:this={liveFilm} bind:playing={livePlays} bind:can={liveCan} src={url(c.live.path)} auto={!c.live.cloud} />{/if}{/snippet}

{#if sheet && shown.length}<TimeBar wall={sheet} says={timeSays} />{/if}

{#if wall}
  {#if loaded}<AlbumWall albums={covers} {watch} onopen={openAlbum} onnew={newAlbum} onprivate={away ? undefined : () => pick("private")} />{/if}
{:else if view === "private" && !vault.open}
  <form class="card vault rise" data-tell="Private pictures open only with your PIN; the tutorial stays out." onsubmit={unlock} aria-label="Private">
    <h2 class="th">{vault.has_pin ? (changing ? "Change the PIN" : "Private things are locked") : "Set one PIN for all that is private"}</h2>
    <p class="note">Hidden with a PIN, not encrypted. Photos, screenshots, clips and albums that you hide show only here, after the PIN. The files are in Photos\_private: File Explorer and OneDrive still open them. For real privacy use OneDrive Personal Vault.</p>
    <div class="pins">
      {#if changing}<input class="field" type="password" bind:value={oldPin} placeholder="Old PIN" aria-label="Old PIN" autocomplete="off" />{/if}
      <input class="field" type="password" bind:value={pin} placeholder={vault.has_pin && !changing ? "PIN" : "New PIN"} aria-label={vault.has_pin && !changing ? "PIN" : "New PIN"} autocomplete="off" />
      {#if !vault.has_pin || changing}<input class="field" type="password" bind:value={pin2} placeholder="New PIN again" aria-label="New PIN again" autocomplete="off" />{/if}
      <button class="btn pri sm" disabled={pin.length < 4}>{vault.has_pin && !changing ? "Unlock" : "Save PIN"}</button>
      {#if vault.has_pin}<button type="button" class="btn sm" onclick={() => { changing = !changing; pinErr = ""; }}>{changing ? "Cancel" : "Change PIN"}</button>{/if}
    </div>
    {#if pinErr}<p class="problem" role="alert">{pinErr}</p>{/if}
  </form>
{:else}
{#if view === "private"}
  <p class="locknote">It locks again after 5 minutes, or when you leave this page or put the window away. <button class="btn sm" onclick={lock}>Lock</button></p>
  {#if later}<p class="locknote" role="status">{later} <button class="btn sm" onclick={() => photosAddHeard().then(() => (later = ""), () => {})}>OK</button></p>{/if}
  {#if !secret && (hidden.length || secrets.length)}<AlbumWall secret albums={secretCovers} {watch} onopen={(name) => { secret = name; clear(); }} onnew={newSecret} />{/if}
{/if}
{#if shown.length}
  <div data-tell={view === "private" ? undefined : "Your pictures, newest first; press one to see it large."} bind:this={sheet} class:picking={selecting || held > 0} use:holdSelect={{ armed: () => selecting, begin, end: () => (pulling = false), from: ".chk" }} id="wall-of-pictures">
    <Justified bind:this={grid} bind:first {groups} ratios={rat} def={4 / 3} target={ROW_HEIGHTS[size] * (phone.current ? 0.5 : 1)} gap={phone.current ? 4 : 8} even={view === "shots" ? SHOT : 0} id={(c) => c.path} rkey={(c) => c.key} tile={jtile} label={heading} />
  </div>
{:else if ready}
  <div class="empty none" data-tell="Your pictures will stand here.">
    {#if asks}<p>Looking at your photos for "{typed.rest}".</p>
    {:else if onWall && searching}<Art name="empty/search" width={150} /><p>Nothing matches "{q.trim()}". {view === "library" ? "Try a thing, a person or a month." : "Try fewer letters."}</p><button class="btn sm" onclick={() => (q = "")}>Show all</button>
    {:else if view === "library" && fewer && things.length}<Art name="empty/photos" width={150} /><p>No {kindsOn.map((k) => KIND[k].toLowerCase()).join(" or ")} here.</p><button class="btn sm" onclick={() => showKinds([...SHOWS])}>Show all</button>
    {:else}<Art name="empty/photos" width={150} />
      <p>{secret ? "Nothing in this album. Press Add photos, or go back, select some and press Add to album." : view === "private" ? "Nothing hidden yet. In Photos, Screenshots or Clips, select some and press Hide." : view === "albums" ? away ? "No photos in this album. In Photos, Screenshots or Clips, select some and press Add to album." : "No photos in this album. Press Add photos, or select some in Photos, Screenshots or Clips and press Add to album." : view === "shots" ? "No screenshots yet. Press Add screenshots to copy some in." : view === "review" ? "Nothing to look at." : away ? "No photos yet. Press Add photos to bring some in." : "No photos yet. Press Add photos, or drop some here. Each one finds its day by itself."}</p>{/if}
  </div>
{/if}
{/if}

{#if menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/if}

{#if open >= 0 && shown[open]}
  {@const c = shown[open]}
  <div class="view" class:told={knows} use:portal use:stands={false} use:dialog={() => tileOf(last)} use:swipeView={{ key: c.path, can: (d) => !!shown[open + d], go: (d) => (open += d), close: shutBig, zoom: true, flies: true }} use:fly={{ key: c.path, tile: () => tileOf(open), close: shutBig }} role="dialog" aria-modal="true" aria-label={sayOf(c)} data-scheme="dark">
    <button class="shut" aria-label="Close" tabindex="-1" onclick={shutBig}></button>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="frame" data-swipe oncontextmenu={(e) => (menu = menuAt(e, sayOf(c), actsOf(c), true))}>
      {#if isVideo(c)}
        {#key c.path}<div class="vid"><BigPic film bind:video src={url(c.path)} {...known(c)} /><VideoBar {video} /></div>{/key}
      {:else if view === "private" && !isPicture(c)}<div class="wait"><span>No preview for this kind of file here.</span></div>
      {:else if isHeic(c)}
        {#key c.path}<BigPic src={fullSrc && url(fullSrc)} {...known(c)} alt={sayOf(c)} {near}>{@render film(c)}</BigPic>{/key}
        {#if converting}<span class="making" role="status">Making a full size copy</span>{/if}
      {:else}{#key c.path}<BigPic src={url(c.path)} {...known(c)} alt={sayOf(c)} {near}>{@render film(c)}</BigPic>{/key}{/if}
    </div>
    {#each [[-1, "The one before", "M10 3.5L5.5 8 10 12.5"], [1, "The next one", "M6 3.5L10.5 8 6 12.5"]] as const as [d, text, line]}
      {#if shown[open + d]}<button class="step" class:next={d > 0} aria-label={text} tabindex="-1" onclick={() => (open += d)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={line} /></svg></button>{/if}
    {/each}
    <div class="cap">
      <span class="ttl">
        {#if view === "private"}{nameOf(c)}{:else}{#key c.path}<Rename name={nameOf(c)} from={captured(c) ? undefined : photoTitle(c.name)} onrename={(to) => rename(c, to)} />{/key}{/if}
        {#if captured(c) || photoTitle(c.name)}<span class="day">· {whenSays(dateOf(c))}</span>{/if}{view === "review" ? ` · ${c.game}` : ""}
      </span>
      <span class="said" role="status">{said}</span>
      <div class="acts"><IconBar tools={toolsOf(c)} /></div>
    </div>
    {#if knows}<InPhoto photo={c.key} {people} things={top.length > 0} onthing={look4} onperson={(name) => { open = -1; goto(`/people?person=${encodeURIComponent(name)}`); }} />{/if}
    {#if editing}<Editor src={url(isHeic(c) ? fullSrc : c.path)} lossless={!/\.(jpe?g|hei[cf]|avif)$/i.test(c.path)} onsave={(pic) => saveCut(c, pic)} onclose={() => (editing = false)} />{/if}
  </div>
{/if}

{#if frame}<PhotoFrame {...frame} onclose={() => (frame = undefined)} />{/if}

<style>
  .jw { -webkit-touch-callout: none; -webkit-user-select: none; user-select: none; }
  .page-sub.mute { min-width: 0; } /* it says nothing: the buttons have its room */
  .does { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 8px; }
  .does > .btn, .does :global(.add > .btn) { min-height: 40px; font-size: 14px; }
  .page-head > .does { flex: 10 1 440px; max-width: max-content; flex-wrap: nowrap; } /* the search field gives way first */
  .page-head > .seek { flex: 1 1 380px; position: relative; display: flex; align-items: center; gap: 8px; min-width: 0; }
  .seek > .btn, .seek :global(.add > .btn) { flex: none; min-height: 40px; font-size: 14px; }
  .unseen { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  .found { display: flex; align-items: center; gap: 10px; min-height: 40px; margin: 0 2px 8px; font-size: 15px; font-variant-numeric: tabular-nums; }
  .found h2 { min-width: 0; margin: 0; font-size: 24px; font-weight: 700; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .found .btn { margin-left: auto; }
  .named { flex: 0 1 auto; min-width: 0; white-space: normal; } /* the name of an album may be long */
  .named :global(.nm) { margin: -2px -6px; }
  .named :global(.rn) { width: min(620px, 50vw); }
  /* A look inside: an album, the pictures to look at, the private ones. */
  .inside { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; margin-bottom: 14px; }
  .inside p { flex-basis: 100%; margin: 4px 4px 0; font-size: 14.5px; color: var(--ink-soft); }
  .inside .right { margin-left: auto; }
  /* One calm line for what waits. */
  .look { display: flex; align-items: center; gap: 14px; width: 100%; min-height: 66px; padding: 10px 16px 10px 12px; margin-bottom: 14px; border-radius: 18px; text-align: left; color: var(--ink-soft); background: var(--glass-gold); transition: transform 130ms var(--ease-out); }
  .look:active { transform: scale(0.99); }
  .look b { color: var(--ink); }
  .look .txt { flex: 1; min-width: 0; font-size: 15.5px; }
  .look > svg { flex: none; width: 16px; fill: none; stroke: var(--ink); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .two { display: flex; }
  .two > span { width: 46px; height: 46px; border-radius: 12px; overflow: hidden; border: 2px solid var(--card); background: var(--card); }
  .two > span + span { margin-left: -14px; }
  .selbar { position: fixed; z-index: 7; left: 50%; bottom: 24px; translate: -50% 0; display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 8px; width: max-content; max-width: calc(100vw - 32px); padding: 8px 10px 8px 20px; border-radius: 26px; font-size: 14.5px; transition: translate 200ms var(--ease-out); }
  .selbar.up { translate: -50% -56px; } /* over the line that offers Undo */
  .selbar .btn { min-height: 36px; padding: 4px 14px; font-size: 14px; }
  .count { font-weight: 600; font-variant-numeric: tabular-nums; min-width: 84px; }
  .picking { padding-bottom: 90px; }
  h3 { display: flex; align-items: baseline; gap: 7px; margin: 10px 0 9px; font-size: 20px; letter-spacing: -0.01em; text-transform: capitalize; }
  h3 .serif-i { font-size: 1.08em; color: var(--accent); }
  h3 span { font-size: 13px; font-weight: 400; letter-spacing: 0; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  h3 .gacts { display: flex; align-self: center; gap: 6px; margin-left: auto; text-transform: none; }
  .vault { padding: 18px 20px; margin-bottom: 16px; max-width: 640px; }
  .vault .note { margin: 0 0 12px; font-size: 13px; color: var(--ink-soft); }
  .pins { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
  .pins input { flex: 1 1 150px; }
  .locknote { display: flex; align-items: center; gap: 10px; margin: 0 4px 10px; font-size: 13px; color: var(--ink-soft); }
  .why { margin: -6px 2px 9px; font-size: 13.5px; color: var(--ink-soft); }
  .th { margin: 0 0 12px; font-size: 17px; font-weight: 600; letter-spacing: normal; text-transform: none; color: var(--ink); }
  .jw { --tile: 14px; position: absolute; top: 0; border-radius: var(--tile); user-select: none; transition: transform 120ms var(--ease-out), opacity 200ms var(--ease-out); }
  :global(.jg:not([data-calm])) .jw:not(.selecting):hover { transform: scale(1.015); z-index: 1; }
  .jw.leaving { opacity: 0; transform: scale(0.85); pointer-events: none; }
  .jw::after { content: ""; position: absolute; inset: 0; border: 3px solid var(--accent); border-radius: var(--tile); opacity: 0; transition: opacity 500ms var(--ease-out); pointer-events: none; }
  .jw.shine::after { opacity: 1; }
  .jt { position: relative; display: block; width: 100%; height: 100%; padding: 0; border-radius: var(--tile); overflow: hidden; transition: transform 140ms var(--ease-out), border-radius 140ms var(--ease-out); }
  .jw.on { background: var(--hover); }
  .jw.on .jt { transform: scale(0.9); }
  .jt:focus-visible { outline-offset: -2px; }
  .tag { position: absolute; left: 6px; bottom: 6px; padding: 1px 7px; border-radius: 999px; font-size: 11px; background: color-mix(in srgb, var(--bg) 80%, transparent); color: var(--ink-soft); }
  .chk { position: absolute; z-index: 1; top: 8px; left: 8px; display: grid; place-items: center; width: 28px; height: 28px; padding: 0; border-radius: 50%; border: 2px solid #fff; background: rgb(18 8 10 / 0.35); opacity: 0; transition: opacity 120ms var(--ease-out), background-color 120ms var(--ease-out); }
  .chk svg { width: 15px; height: 15px; fill: none; stroke: #fff; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; opacity: 0; }
  :global(.jg[data-calm]) .jw:not(.selecting) .chk { pointer-events: none; }
  :global(.jg:not([data-calm])) .jw:hover .chk, .jw.selecting .chk, .chk:focus-visible { opacity: 1; }
  .jw.on .chk { opacity: 1; background: var(--accent); border-color: var(--accent); }
  .jw.on .chk svg { opacity: 1; stroke: var(--accent-ink); }
  .ov { position: absolute; inset: auto 0 0 0; display: flex; justify-content: space-between; gap: 8px; padding: 18px 8px 6px; font-size: 12px; color: #fff; background: linear-gradient(transparent, rgb(0 0 0 / 0.65)); opacity: 0; transition: opacity 120ms var(--ease-out); pointer-events: none; font-variant-numeric: tabular-nums; }
  .ov .nm { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .ov span:last-child { flex: none; }
  :global(.jg:not([data-calm])) .jt:hover .ov, .jt:focus-visible .ov { opacity: 1; }
  .empty { margin: 12px 4px; color: var(--ink-soft); }
  .none { display: grid; justify-items: center; gap: 12px; padding: 40px 0; text-align: center; font-size: 16px; }
  .none p { margin: 0; max-width: 440px; }
  .late { display: flex; align-items: center; gap: 12px; margin: 0 4px; font-size: 15.5px; color: var(--ink-soft); }
  .late + .hold { margin-top: 14px; }
  .hold { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 8px; margin-top: 52px; }
  .hold .skel { aspect-ratio: 4 / 3; border-radius: 14px; }
  .hold.even { grid-template-columns: repeat(auto-fill, minmax(min(300px, 45%), 1fr)); }
  .hold.even .skel { aspect-ratio: 16 / 9; }
  .hold .skel::after { animation-delay: calc(var(--n, 0) * 60ms); }
  .problem { margin: 0 0 12px; color: var(--bad); font-size: 14px; }
  .said { margin-left: auto; font-size: 13.5px; color: var(--ink-soft); white-space: nowrap; }
  .ttl { min-width: 0; }
  /* Dark in both looks: the picture is the only light in the room. */
  .view { position: fixed; inset: 0; z-index: 50; display: grid; place-items: center; padding: 64px 84px 24px; color: var(--ink); background: rgb(12 6 8 / 0.94); }
  .frame { position: relative; z-index: 1; display: grid; max-width: 100%; max-height: 100%; min-height: 0; --bp-w: calc(100vw - 168px); --bp-h: calc(100vh - 88px); }
  .frame :global(.bp) { border-radius: 14px; }
  /* Who and what is in the photo has a row of its own under it. */
  .view.told { padding-bottom: 78px; }
  .told .frame { --bp-h: calc(100vh - 142px); }
  .told .vid { --bp-h: calc(100vh - 196px); }
  .step { position: absolute; z-index: 2; top: 50%; left: 18px; margin-top: -24px; display: grid; place-items: center; width: 48px; height: 48px; padding: 0; border-radius: 50%; color: #fff; background: rgb(255 255 255 / 0.12); transition: background-color 130ms var(--ease-out), transform 130ms var(--ease-out); }
  .step.next { left: auto; right: 18px; }
  .step:hover { background: rgb(255 255 255 / 0.22); }
  .step:active { transform: scale(0.94); }
  .step svg { width: 18px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .vid { display: grid; gap: 8px; min-width: min(560px, 80vw); min-height: 0; justify-items: stretch; --bp-h: calc(100vh - 142px); }
  .vid :global(.bp) { justify-self: center; }
  .wait { position: relative; display: grid; place-items: center; min-width: 320px; min-height: 240px; }
  .making { place-self: center; grid-area: 1 / 1; z-index: 1; }
  .wait span, .making { font-size: 13px; color: var(--ink); background: color-mix(in srgb, var(--bg) 80%, transparent); padding: 2px 10px; border-radius: 999px; }
  .wait span { position: absolute; }
  .shut { position: absolute; inset: 0; cursor: default; }
  .day { white-space: nowrap; }
  .cap { position: absolute; z-index: 2; top: 12px; left: 16px; right: 16px; display: flex; align-items: center; justify-content: space-between; gap: 12px; font-size: 14px; font-variant-numeric: tabular-nums; }

  /* Phone: the picture from edge to edge, its name on top and what can be done with it at the bottom. */
  @media (max-width: 720px) {
    .view { padding: 0; background: rgb(12 6 8); }
    .step { display: none; } /* a finger swipes */
    .frame { --bp-w: 100vw; --bp-h: calc(100dvh - 170px); }
    .frame :global(.bp) { border-radius: 0; }
    .vid { --bp-h: calc(100dvh - 224px); }
    .view.told { padding: 0; }
    .told .frame { --bp-h: calc(100dvh - 250px); }
    .told .vid { --bp-h: calc(100dvh - 304px); }
    .page-head > .seek { display: contents; } /* the field has its row, all buttons share the next one */

    .seek > .btn, .seek :global(.add > .btn) { min-height: 44px; }
    .hold { grid-template-columns: repeat(3, 1fr); gap: 4px; margin-top: 52px; }
    .hold .skel { border-radius: 8px; }
    .jw { --tile: 8px; }
    .cap { top: calc(10px + env(safe-area-inset-top)); left: 12px; right: 12px; }
    .acts { position: fixed; left: 8px; right: 8px; bottom: calc(12px + env(safe-area-inset-bottom)); display: grid; justify-items: center; }
  }
  /* No hover under a finger: the mark is always there, smaller to look at than to press. */
  @media (hover: none) {
    .chk { opacity: 0.85; width: 24px; height: 24px; top: 6px; left: 6px; border-width: 1.5px; }
    .chk::after { content: ""; position: absolute; inset: -8px -14px -14px -8px; }
  }
  @media (max-width: 720px) {
    .page-head > .does { flex: 1 1 100%; max-width: none; flex-wrap: wrap; justify-content: flex-start; }
    .page-head > .does.after { flex: 0 1 auto; }
    .does > .btn, .does :global(.add > .btn) { min-height: 44px; }
    .look { margin-bottom: 8px; }
    .look .txt { font-size: 14.5px; }
    h3 { flex-wrap: wrap; row-gap: 4px; }
    h3 .gacts { flex-basis: 100%; margin-left: 0; }
    .pins input { flex-basis: 100%; }
    .selbar { bottom: var(--bottom, 44px); width: calc(100vw - 16px); }
    .selbar .btn { min-height: 44px; }
    .picking { padding-bottom: 150px; }
  }
</style>

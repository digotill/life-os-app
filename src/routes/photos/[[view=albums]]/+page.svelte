<!-- Photos, Screenshots, Albums and Review: four tabs with one wall, by month. Photos has its search first (media/PhotoSeek.svelte).
     Photos are the sorted library of the Google export; the flagged
     files in _review open from a line above it, the private ones from Albums. An album holds photos, screenshots and clips together,
     and so does Private. One justified grid, real ratios, a round mark that selects, one menu and one big view for
     all of them. Clips have their own page: folders with the art of the game. -->
<script lang="ts">
  import { flushSync, tick, untrack } from "svelte";
  import { page } from "$app/state";
  import { goto } from "$app/navigation";
  import { opensAt } from "$lib/shell/new.svelte";
  import { fmtDate } from "$lib/fmt";
  import { mediaGame, photosDay, photos, photosAddHeard, photosCached, heldPhotos, clips, photosLong, photosReview, photoPreview, previewShapes, privateState, privateSetPin, privateUnlock, privateLock, privateList, privateAlbumDelete, privateAlbumEdit, privateUndo, mediaRename, mediaCopy, mediaCopyMany, mediaCut, mediaUncut, written, url, albumsList, albumAdd, albumTake, albumCover, albumRename, albumDelete, type Album, type Clip, type Flagged, type Photos, type Private, type PrivateAlbum } from "$lib/media/library";
  import { breakUp, redraws } from "$lib/media/signs";
  import { GAP } from "$lib/media/signs-logic";
  import { rateOf } from "$lib/prefs-logic";
  import { ASKS, binThings, hideAlbum, hides, hideThings, showAlbum, undoAdd, unhideThings } from "$lib/media/things";
  import { isoDay, pastDay, prettyDay } from "$lib/ui/date";
  import FileBox from "$lib/media/FileBox.svelte";
  import AddTo from "$lib/media/AddTo.svelte";
  import { clipName, photoName, photoTitle, whenSays } from "$lib/media/names";
  import { makePreviews } from "$lib/media/previews";
  import { makeShots, makeThumbs, peeks } from "$lib/media/thumbs";
  import { DESKTOP, finds, groupOf, groups as games, sameFile, wordsOf } from "$lib/media/clips-logic";
  import { fromPill, lists, look, looked, made as shotPics, moveLook, onCapture } from "$lib/media/captures.svelte";
  import { strip } from "$lib/shell/strips";
  import SearchField from "$lib/media/SearchField.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import PhotoSeek from "$lib/media/PhotoSeek.svelte";
  import InPhoto from "$lib/media/InPhoto.svelte";
  import { findsAll, sift, whens, type Seen } from "$lib/media/find-logic";
  import { scan as scanned } from "$lib/media/scan.svelte";
  import { count as twice, countAgain, here as findsDoubles, moments } from "$lib/media/doubles.svelte";
  import GroupRow from "$lib/media/GroupRow.svelte";
  import { fold, type Burst } from "$lib/media/burst-logic";
  import { thingsFind, thingsGroups, thingsTop, type Thing } from "$lib/media/find";
  import { facePhotos, faceState, facesNamed } from "$lib/people/api";
  import FaceAsk from "$lib/people/FaceAsk.svelte";
  import Namer from "$lib/people/Namer.svelte";
  import ViewMenu from "$lib/media/ViewMenu.svelte";
  import ScanMenu from "$lib/media/ScanMenu.svelte";
  import PicMenu, { menuAt, type Act, type Menu } from "$lib/media/PicMenu.svelte";
  import GamePic from "$lib/media/GamePic.svelte";
  import Art from "$lib/art/Art.svelte";
  import Thumb from "$lib/media/Thumb.svelte";
  import Justified from "$lib/media/Justified.svelte";
  import { fills } from "$lib/media/justify";
  import { ratios } from "$lib/media/ratios.svelte";
  import Forgot from "$lib/documents/Forgot.svelte";
  import Rescue from "$lib/documents/Rescue.svelte";
  import { bytes, clipDate, clock, ROW_HEIGHTS, sameFiles, sortClips, SORTS, stretch, tileSize, type Sort, type TileSize } from "$lib/media/lib-logic";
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
  import { afterSwap } from "$lib/motion";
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
  import { clearFlights, fly, home, landed, onScreen } from "$lib/media/fly";
  import { dialog, stands } from "$lib/media/dialog";
  import Combo from "$lib/ui/Combo.svelte";
  import AddFiles from "$lib/media/AddFiles.svelte";
  import AddMenu from "$lib/media/AddMenu.svelte";
  import AddPhotos from "$lib/media/AddPhotos.svelte";
  import ReviewLine from "$lib/media/ReviewLine.svelte";
  import { strangersSay, type Strangers } from "$lib/media/review-logic";
  import { back as takeBack, came, here as asksReview, review as coming, strangers } from "$lib/media/review.svelte";
  import TrimWall from "$lib/media/TrimWall.svelte";
  import TrimBar from "$lib/media/TrimBar.svelte";
  import { tossed } from "$lib/media/toss";
  import { biggest, from, inOrder, longest, noted, sizeOf, type Part } from "$lib/media/trim-logic";
  import { laterSays } from "$lib/media/add-logic";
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

  // Photos, Screenshots, Albums and Review are four tabs with this one page: the address says which. Review is called `trim` here. `review`,
  // what the sorter was not sure of, and Private have no tab: they open over the one that shows, Private also from Search.
  type View = "library" | "review" | "private" | "albums" | "shots" | "trim";
  const tabOf = (): View => (page.params.view === "albums" ? "albums" : page.params.view === "screenshots" ? "shots" : page.params.view === "review" ? "trim" : "library");
  let tab = $state<View>(untrack(tabOf));
  let view = $state<View>(untrack(tabOf));
  const left = new Map<View, { q: string; album: string; part: string }>(); // the search, the album and the part that a tab was left with
  $effect(() => {
    const to = tabOf();
    untrack(() => {
      if (to === tab) return;
      if (view === tab) left.set(tab, { q, album, part });
      const was = left.get(to);
      q = was?.q ?? "";
      pick((tab = to));
      album = was?.album ?? "";
      if (was?.part) openPart(was.part, false);
    });
  });
  opensAt("show", (what) => { if (what === "private" && !away) pick("private"); });
  let q = $state(""); // the search
  opensAt("find", (what) => (q = what)); // the screenshots of a game, from its clips
  // raw: 30,000 photos as deep proxies are slow, and a list only ever changes as a whole
  let library = $state.raw<Clip[]>([]); // every file, as it lies in the folder
  const things = $derived(joinLive(library)); // what the walls show: a live photo is one thing, with its film as `live`
  let review = $state.raw<Flagged[]>([]);
  let root = $state(""); // the Photos folder; album lines are relative to it
  let albums = $state.raw<Album[]>([]);
  let album = $state(""); // the album open in Albums, "" for the wall of covers
  let part = $state(""); // the part open in Review, "" for its cards
  let problem = $state("");
  let loaded = $state(false);
  let shots = $state.raw<Clip[]>(lists.shots ?? []); // the screenshots, read when their tab opens
  let shotsIn = $state(!!lists.shots);
  let films = $state.raw<Clip[]>(lists.clips ?? []); // the game clips, read when one stands in an album
  const ready = $derived(view === "shots" ? shotsIn : loaded);
  let open = $state(-1); // index in `line` of the file in the big view, -1 for none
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
    const was = view === "shots" ? undefined : line[open];
    const lib = going.size ? p.library.filter((c) => !going.has(c.path)) : p.library;
    const rev = p.review.filter((c) => !going.has(c.path)).sort((a, b) => (a.game < b.game ? -1 : a.game > b.game ? 1 : 0)); // a reason must be one block, so ranges in reading order work. Never localeCompare for thousands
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
    let i = line.findIndex((c) => c.path === was.path);
    if (i < 0) i = line.findIndex((c) => c.size === was.size && c.mtime === was.mtime);
    open = i >= 0 ? i : Math.min(open, line.length - 1);
  }
  let scans = 0; // only the newest scan shows: one that began before a delete still lists the file
  async function loadShots() {
    const n = ++scans;
    try {
      const read = await clips("shots");
      if (!shotsIn) await afterSwap(); // as in `scan`
      const l = read.filter((c) => !going.has(c.path));
      if (n !== scans) return;
      const was = view === "shots" ? line[open] : undefined, same = shotsIn && sameFiles(shots, l);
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
        const seen = moments.read(); // read long before the photos: a tile never becomes a burst before his eyes
        if (!loaded) { c = await (heldPhotos.list ?? photosCached().catch(() => null)); await seen; await afterSwap(); if (c && !loaded) { joinLive(c.library); await afterSwap(); } if (c && !loaded) apply(c); } // the page moves in first: tens of thousands of files held it up for 0.3 s
        await afterSwap(); // the fresh list is read once the page stands still
        old = false;
        // A phone asks for all of it, it keeps the answer for later.
        const l = await photos(away ? undefined : (heldPhotos.list ?? c));
        if (n !== tries && loaded) return;
        if (l !== c) { joinLive(l.library); await afterSwap(); if (n !== tries && loaded) return; } // a piece of the work ahead, with a pause for the screen after it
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
  /** A file has another name now. A scan that began before that still lists the old one, so it counts no more. */
  const renamedNow = () => { if (view === "shots") loadShots(); else if (scanning) load(true); };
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
  leaves(() => { stop(); stopCaptured(); return () => { if (hides.size) { const out = (c: Clip) => !hides.has(c.path); films = films.filter(out); shots = shots.filter(out); library = library.filter(out); } afterSwap().then(() => { if (shows(mine)) feed(); }); }; }); // no pictures are made while another page shows
  $effect(() => (view === "shots" ? onCapture(loadShots) : undefined));
  $effect(() => { const f = () => { if (stuck) retry(); else fresh(); if (view === "private") loadPrivate(); }; window.addEventListener("focus", f); return () => window.removeEventListener("focus", f); });

  // ---- The private folder: a PIN shows it; no previews are made, so no copy of a hidden photo is left in the cache ----
  // With the private part open this page is not kept for the next visit.
  const mine = keptPage();
  $effect(() => { if (mine) mine.never = view === "private"; });
  let vault = $state<Private>({ has_pin: false, open: false, lock: "off", left: 0, why: "" });
  let forgot = $state(false), rescue = $state<{ save: () => void }>();
  let pinRead = $state(false); // whether there is a PIN is known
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
      pinRead = true; vault = v; hidden = list; secrets = all.albums; later = laterSays(all.later);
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
    pin = pin2 = oldPin = ""; forgot = false; // typed and not sent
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
      const swaps = new MutationObserver(() => { if (document.documentElement.dataset.vt !== undefined && vault.open) shut(); });
      swaps.observe(document.documentElement, { attributeFilter: ["data-vt"] });
      const other = () => { if (vault.open) { shut(); loadPrivate(); } }; // the documents beside it lock both
      window.addEventListener("private-lock", other);
      return () => { window.removeEventListener("private-lock", other); told.then((f) => f()); document.removeEventListener("visibilitychange", off); swaps.disconnect(); clearTimeout(closing); asked++; shuts++; stopPeeks(); ahead([]); privateLock().catch(() => {}); };
    });
  }
  /** The rescue file opened it, with a new PIN. */
  async function rescued() { forgot = false; clearTimeout(closing); closing = setTimeout(shut, 5 * 60_000); await loadPrivate(); }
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
      if (n !== shuts) { shut(); return void loadPrivate(); } // he left, or put the window away, while the PIN was looked at. There is one now, so nothing asks for a first one again
      clearTimeout(closing);
      closing = setTimeout(shut, 5 * 60_000); // the app locks by then too (private.rs)
      pin = pin2 = oldPin = "";
      await loadPrivate();
      if (first && (held || goesBack)) view = waits; // back to the pictures that wait for Hide
    } catch (err) { pinErr = String(err); }
  }
  async function lock() { await shut(); await loadPrivate(); }

  // ---- What is shown ----
  type G = { key: string; items: Clip[]; head: number; /** with the shots that lie under others */ n?: number };
  const HEAD = 52, WHY_HEAD = $derived(phone.current ? 108 : 78); // heights of the labels above a group
  /** A clip or screenshot: it has its name and date from the game. Asked for every one of 30,000 photos, so their own wall says no at once. */
  const captured = (c: Clip) => view === "shots" || ((view === "albums" || view === "private") && kindOfFile(c.path) !== "photos");
  const dateOf = (c: Clip) => (captured(c) ? clipDate(c) : c.mtime);
  const nameOf = (c: Clip) => (captured(c) ? clipName(c) : photoName(c));
  /** The name for a screen reader: a hundred screenshots are all called by their game, so those say the date too. */
  const sayOf = (c: Clip) => (captured(c) && clipName(c) === c.game ? `${c.game}, ${whenSays(clipDate(c))}` : nameOf(c));
  const SHOT = 16 / 9; // the shape of every tile of Screenshots
  const fits = (c: Clip) => (void rat.ver, fills(rat.get(c.key), SHOT));
  const black = (c: Clip) => view !== "private" && captured(c) && looked[c.key] === 1; // it shows the game's picture
  const picOf = (c: Clip) => (view === "private" ? (isPicture(c) ? c.path : (peek[c.key] ?? "")) : captured(c) ? (black(c) ? "" : (shotPics[c.key] ?? c.thumb)) : (made[c.key] ?? c.thumb));
  const monthIn = (c: Clip) => (view === "library" || view === "trim" ? c.game : monthOf(c));

  // The search looks at the month, the game, the name and the albums. Never at a private photo: those are not in the library.
  let kindsOn = $state.raw<Shows[]>(SHOWS.filter((k) => (localStorage.getItem("lifeos.photos.kinds") ?? k).includes(k)));
  const fewer = $derived(kindsOn.length < SHOWS.length);
  function showKinds(l: Shows[]) { kindsOn = l; localStorage.setItem("lifeos.photos.kinds", l.join()); }
  const KIND: Record<Shows, string> = { photo: "Photos", video: "Videos", live: "Live photos" };
  let moved = false;
  $effect(() => { const now = !!coming.now?.moving || !!coming.now?.going; untrack(() => { if (moved && !now) { load(true); if (view === "trim") readParts(); } moved = now; }); });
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
  let faced = $state(false); // faces were found
  const readPeople = () => facesNamed().then((l) => (people = l), () => {});
  if (!away) whileShown(() => { readPeople(); faceState().then((s) => (faced = !!s?.done), () => {}); thingsTop().then((l) => (top = l)); });
  const whoIn = $derived.by(() => { const m = new Map<string, string[]>(); if (view !== "shots") for (const p of people) for (const k of p.keys) m.set(k, [...(m.get(k) ?? []), p.name]); return m; });
  const MONTHS = Array.from({ length: 12 }, (_, i) => month(`2000-${i + 1}`));
  const typed = $derived(view === "library" ? sift(q, people.map((p) => p.name), MONTHS) : { known: [], rest: "" });
  const NONE: Seen = { keys: [], sure: 0 };
  let seenIn = $state.raw<Seen & { words: string }>({ words: "", keys: [], sure: 0 }); // what the finder said last
  const asks = $derived(!away && typed.rest.length > 2 && typed.rest !== seenIn.words); // it is asked now: what shows stays until it answers
  const rest = $derived(typed.rest);
  $effect(() => {
    if (!asks) return;
    const words = rest, t = setTimeout(async () => { const seen = await thingsFind(words); if (words === rest) seenIn = { words, ...seen }; }, 300);
    return () => clearTimeout(t);
  });
  const looks = $derived(view === "library" && searching && !!typed.rest); // for a thing, not only for a month or a person
  const found = $derived(!looks ? { hits: view === "shots" || !searching ? finds(files, says, q) : findsAll(files, says, typed.known, "", NONE).hits, near: [] } : findsAll(files, says, typed.known, typed.rest, typed.rest.length > 2 ? seenIn : NONE));
  const hits = $derived(found.hits);
  let byDate = $state(false); // a search for a thing starts with the best photo, until he asks for another order
  const byKey = $derived(new Map(top.length || view === "trim" ? things.map((c) => [c.key, c]) : []));
  const shows8 = $derived(top.slice(0, 8).flatMap((t) => { const c = byKey.get(t.key); return c ? [{ name: t.name, src: picOf(c) }] : []; }));
  const dates = $derived(whens(library.map((c) => c.game), month, new Date().getFullYear()));
  /** A word pressed under the large photo: the wall shows what has it. */
  async function look4(words: string) { shutBig(); if (view !== "library") { await goto("/photos"); await tick(); pick("library"); } q = words; }
  const knows = $derived(!away && view !== "private" && (faced || top.length > 0));
  // The library comes newest first, by the month of its folder. The file's own date may be another one, so Oldest only turns the list round.
  const best = $derived(looks && !byDate);
  const dated = $derived.by(() => { const s = new Set(hits), l = files.filter((c) => s.has(c)); return sort === "old" ? l.reverse() : l; });
  const ordered = $derived(best ? hits : looks && (sort === "new" || sort === "old") ? dated : view === "shots" || sort === "size" || sort === "name" ? sortClips(hits, sort) : sort === "old" ? hits.toReversed() : hits);
  const months = (l: Clip[]) => group(l, monthIn).map(([m, items]) => ({ key: m, items, head: HEAD }));
  const NEAR = "near";
  const FEW = 60; // a search that finds no more than this shows them side by side, else a month would hold one photo each
  const nearBy = $derived<G[]>(found.near.length ? [{ key: NEAR, items: found.near, head: HEAD }] : []); // skiing, for "snowy mountain"
  const exact = $derived<G[]>(best || sort === "size" || sort === "name" || (view === "library" && searching && ordered.length <= FEW) ? [{ key: "", items: ordered, head: 0 }] : months(ordered));
  // ---- Shots of one moment are one tile with their number. A press opens the first one large, with the others in a row under it; the number shows them all on the wall. Only on the plain wall by date: a search, an album and Review show each photo ----
  let spread = $state.raw(new Set<string>()); // the moments that show all their shots
  let groupsOn = $state(localStorage.getItem("lifeos.photos.groups") !== "off");
  function setGroups(on: boolean) { groupsOn = on; localStorage.setItem("lifeos.photos.groups", on ? "on" : "off"); }
  const canGroup = $derived(view === "library" && moments.of.size > 0);
  const folds = $derived(canGroup && groupsOn && !searching && (sort === "new" || sort === "old"));
  const folded = $derived(folds ? exact.map((g) => ({ g, ...fold(g.items, moments.of, spread) })) : []);
  const bursts = $derived(new Map<string, Burst>(folded.flatMap((f) => [...f.tiles])));
  function unfold(b: Burst | undefined) { if (b && !b.open) { glides = true; spread = new Set(spread).add(b.id); } }
  /** One tile again. What it hides is not picked any more: nothing is done with a photo that he does not see. */
  function foldUp(b: Burst) { for (const p of b.rest) delete picked[p]; glides = true; spread = new Set([...spread].filter((id) => id !== b.id)); }
  const wallGroups = $derived<G[]>([...(folds ? folded.map(({ g, items }) => ({ ...g, items, n: g.items.length })) : exact), ...nearBy].filter((g) => g.items.length));
  const reasonGroups = $derived.by<G[]>(() => group(review, (c) => c.game).map(([r, items]) => ({ key: r, items, head: WHY_HEAD })));
  /** What an album shows of these files, by month. */
  const inside = (photos: Clip[], others: Clip[], items: string[]) => together(albumPhotos(photos, root, items), albumPhotos(others, root, items));
  const kinds = $derived([joinLive(hidden.filter((c) => kindOfFile(c.path) === "photos")), hidden.filter((c) => kindOfFile(c.path) !== "photos")]);
  const secretNow = $derived(secrets.find((a) => a.name === secret));
  const privGroups = $derived.by<G[]>(() => months(secretNow ? inside(kinds[0], kinds[1], secretNow.items) : together(kinds[0], kinds[1])));
  const albumGroups = $derived.by<G[]>(() => months(inside(things, [...shots, ...films], albums.find((a) => a.name === album)?.items ?? [])));
  const onWall = $derived(view === "library" || view === "shots"); // the two with a search and an order
  // ---- Review: his whole library in parts, to go through and thin out. A part opens as a wall, and goes one by one from there ----
  let cameIn = $state.raw(new Set<string>()); // what came from Google or the Camera Roll (review/all.rs), by its path in the library
  let nobody = $state.raw<Strangers>(); // photos with faces, and nobody he named
  let secs = $state.raw(new Map<string, number>());
  let sorts = $state.raw<Thing[]>([]);
  let keysIn = $state.raw<{ of: string; keys: string[] }>({ of: "", keys: [] }); // what the finder said of the group that is open
  async function readParts() {
    if (!asksReview) return;
    countAgain();
    came().then((l) => (cameIn = new Set(l)), () => {});
    strangers().then((s) => (nobody = s), () => {});
    if (!away) photosLong().then((l) => (secs = new Map(l)), () => {});
    const l = await thingsGroups();
    sorts = l.length ? l : await thingsTop();
  }
  $effect(() => { if (view === "trim" && loaded) untrack(readParts); });
  const thing = $derived(part.startsWith("thing:") ? part.slice(6) : ""), who = $derived(part.startsWith("who:") ? part.slice(4) : "");
  const face = $derived(part.startsWith("face:") ? +part.slice(5) : 0); // somebody without a name
  $effect(() => { const f = face; if (f && loaded) untrack(() => facePhotos(f).then((l) => { if (f === face) keysIn = { of: `face:${f}`, keys: l.map((c) => c.key) }; }, (e) => (problem = String(e)))); });
  const waitsFor = $derived(!!thing && keysIn.of !== thing);
  $effect(() => { const t = thing; if (t && loaded) untrack(async () => { const s = await thingsFind(t); if (t === thing) keysIn = { of: t, keys: s.keys.slice(0, s.sure) }; }); });
  const long = $derived(view === "trim" ? longest(things, secs) : []);
  const newOnes = $derived(view === "trim" && cameIn.size ? things.filter((c) => cameIn.has(relOf(c.path, root))) : []);
  const unknown = $derived(view === "trim" && nobody ? inOrder(byKey, nobody.keys) : []);
  const partFiles = $derived.by<Clip[]>(() => {
    if (view !== "trim" || !part) return [];
    if (thing) return waitsFor ? [] : inOrder(byKey, keysIn.keys);
    if (who) { const keys = new Set(people.find((p) => p.name === who)?.keys); return things.filter((c) => keys.has(c.key)); }
    if (face) return keysIn.of === part ? inOrder(byKey, keysIn.keys) : [];
    if (part === "nobody") { const keys = new Set(unknown.map((c) => c.key)); return things.filter((c) => keys.has(c.key)); }
    return part === "size" ? biggest(things) : part === "long" ? long : part === "came" ? newOnes : things;
  });
  const partGroups = $derived.by<G[]>(() => (!partFiles.length ? [] : thing || part === "size" || part === "long" ? [{ key: "", items: partFiles, head: 0 }] : months(partFiles)));
  const PARTS: Record<string, string> = { all: "All photos", size: "Biggest files", long: "Long videos", came: "From Google and phone", nobody: "Nobody you know", unsure: "Maybe to throw away" };
  const partName = $derived(face ? "Who is this?" : PARTS[part] ?? (thing || who));
  const heavy = $derived(bytes(partFiles.reduce((n, c) => n + sizeOf(c), 0)));
  const partRows = $derived.by(() => {
    if (view !== "trim" || part) return [];
    const card = (id: string, l: Clip[], says = many(l.length)): (Part & { src: string })[] => (l.length ? [{ id, name: PARTS[id] ?? id.replace(/^\w+:/, ""), says, key: l[0].key, src: picOf(l[0]) }] : []);
    const big = biggest(things), of = (keys: string[]) => { const c = keys.map((k) => byKey.get(k)).find((c) => c); return c ? [c] : []; };
    return [
      { title: "Start here", parts: [...card("all", things), ...card("size", big, `${many(big.length)}, ${bytes(big.reduce((n, c) => n + sizeOf(c), 0))}`), ...card("long", long, `${long.length.toLocaleString("en-GB")}, the longest ${clock(secs.get(long[0]?.key ?? "") ?? 0)}`), ...card("came", newOnes), ...card("unsure", review),
        ...(findsDoubles && (twice.n || twice.groups) ? [{ id: "twice", name: "Double photos", says: twice.n ? `${many(twice.n)}, ${bytes(twice.size)}` : `${twice.groups.toLocaleString("en-GB")} to look at`, key: big[0]?.key, src: big[0] ? picOf(big[0]) : "", href: "/photos/doubles" }] : []),
      ] },
      { title: "People", parts: [...card("nobody", unknown), ...people.flatMap((p) => card(`who:${p.name}`, of(p.keys), many(p.keys.length)))] },
      { title: "What is in them", parts: sorts.flatMap((t) => card(`thing:${t.name}`, of([t.key]), many(t.n))), none: away ? undefined : "Nothing yet. A scan finds what is in your photos, then they stand here in groups.", act: asksScan },
    ];
  });
  const groups = $derived(onWall ? wallGroups : view === "trim" ? partGroups : view === "review" ? reasonGroups : view === "private" ? privGroups : albumGroups);
  const wall = $derived(view === "albums" && !album);

  const card = (a: Album, photos: Clip[], others: Clip[]) => {
    const all = inside(photos, others, a.items), pics = all.map((c) => ({ key: c.key, src: picOf(c), cloud: c.cloud })), at = all.findIndex((c) => relsOf(c, root).includes(a.cover));
    return { name: a.name, says: countSays(all), cover: pics[at] ?? pics[0] };
  };
  const covers = $derived(!wall ? [] : albums.map((a) => card(a, things, [...shots, ...films])));
  const secretCovers = $derived(view !== "private" || secret ? [] : secrets.map((a) => card(a, kinds[0], kinds[1])));
  const shown = $derived<Clip[]>(groups.flatMap((g) => g.items)); // reading order: the number of a tile is its place here
  const line = $derived<Clip[]>(folds ? folded.flatMap((f) => f.all) : shown); // what the large view goes through: also the shots that lie under a tile
  /** The tile of each shot that lies under another one. */
  const under = $derived(new Map([...bursts].flatMap(([top, b]) => (b.open ? [] : b.rest.map((p) => [p, top] as const)))));
  /** The place on the wall of a photo of the large view. */
  const spot = (n: number) => { const p = line[n]?.path ?? ""; return line === shown ? n : placeOf.get(under.get(p) ?? p) ?? -1; };
  /** The shots of the moment that the photo in the large view belongs to. */
  const lot = $derived.by(() => {
    const id = folds && open >= 0 ? moments.of.get(line[open]?.key) : undefined;
    if (!id) return;
    const mine = (n: number) => moments.of.get(line[n]?.key) === id;
    let a = open, z = open;
    while (mine(a - 1)) a--;
    while (mine(z + 1)) z++;
    return z > a ? { a, shots: line.slice(a, z + 1) } : undefined;
  });
  const total = $derived(groups.reduce((n, g) => n + (g.n ?? g.items.length), 0));
  const one = $derived(view === "shots" ? "screenshot" : "photo"), many = (n: number) => `${n.toLocaleString("en-GB")} ${one}${n === 1 ? "" : "s"}`;
  const says1 = (l: Clip[]) => (onWall || view === "review" || view === "trim" ? many(l.length) : countSays(l));
  const gameList = $derived(view === "shots" ? [DESKTOP, ...games(shots).games.map((g) => g.game)] : []);
  /** Opens a part out of its card, "" goes back to the cards. */
  async function openPart(id: string, flies = true) {
    const land = flies && !id !== !part ? way.leave(`part:${id || part}`, !!id, sheet) : undefined;
    part = id; open = -1; problem = ""; clear();
    await tick();
    if (part === id) land?.(sheet);
  }
  // One by one: Keep goes on, Delete takes it away. Where he stopped is kept for each part.
  let oneByOne = $state(false);
  const STOPS = "lifeos.photos.review";
  let stops = $state.raw(noted(localStorage.getItem(STOPS)));
  const goesOn = $derived(from(shown, stops[part]) > 0);
  function goThrough() { oneByOne = true; open = from(line, stops[part]); }
  $effect(() => {
    const c = line[open];
    if (!oneByOne) return;
    if (!c) { oneByOne = false; return; }
    untrack(() => { stops = { ...stops, [part]: c.key }; });
    const t = setTimeout(() => localStorage.setItem(STOPS, JSON.stringify(stops)), 400);
    return () => { clearTimeout(t); localStorage.setItem(STOPS, JSON.stringify(stops)); };
  });
  /** He came to the end: next time it begins at the start. */
  function keep(thrown = false) {
    if (open < line.length - 1) { if (!thrown) toss(1); open++; return; }
    shutBig();
    endOfPart();
  }
  function toBin(thrown = false) {
    const c = line[open];
    if (!c || going.has(c.path)) return;
    if (!thrown) toss(-1);
    const last = open === line.length - 1; // the one before it was kept already: it does not come once more
    actOn([c], false, "bin", true);
    thrownOut.add(c.path);
    if (last) { open = -1; endOfPart(); }
  }
  /** Undo lays the photo back on top: the one that came back is the one to look at. */
  const thrownOut = new Set<string>();
  $effect(() => {
    if (!oneByOne) return; // first: the place of each of tens of thousands of photos takes a while to write down
    const at = placeOf;
    for (const p of thrownOut) if (at.has(p) && !going.has(p)) { thrownOut.delete(p); open = at.get(p)!; }
  });
  const toss = (way: -1 | 1) => tossed(bigView?.querySelector<HTMLElement>("[data-flies]"), way);
  function endOfPart() {
    stops = Object.fromEntries(Object.entries(stops).filter(([k]) => k !== part));
    localStorage.setItem(STOPS, JSON.stringify(stops));
    say("That was the last one");
  }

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
    const n = () => line.findIndex((x) => x.path === c.path);
    menu = menuAt(e, sayOf(c), [{ label: "Open", run: () => (open = n()) }, { label: "Select", run: () => { also(c); anchor = c.path; } }, ...(filling ? [] : actsOf(c))], true);
  }

  function toggle(n: number, shift: boolean) {
    const b = bursts.get(shown[n].path);
    const from = shift ? placeOf.get(anchor) : undefined;
    if (from !== undefined) for (let i = Math.min(from, n); i <= Math.max(from, n); i++) picked[shown[i].path] = true;
    else if (picked[shown[n].path]) delete picked[shown[n].path];
    else picked[shown[n].path] = true;
    anchor = shown[n].path; asking = false;
    unfold(b); // the mark is for this one shot: he sees the others beside it
  }
  // With the last picture unpicked the picking is over and the bar goes. Not while a drag runs: it may pick again.
  let pulling = $state(false), had = false;
  $effect(() => { if (held) had = true; else if (had && !pulling) { had = false; if (!filling) untrack(clear); } });
  /** What the bar of picked things says. While it goes away it stands as it was at the press. */
  let stood = { n: 0, into: "", ask: "", adding: false };
  const bar = $derived.by(() => (selecting || held ? (stood = { n: filling ? held : count, into: filling, ask: asking && count ? says1(chosen()) : "", adding }) : stood));
  // ---- An album that is filled from the photos that are here: Photos with Select on, and then back in the album ----
  let filling = $state(""); // its name
  let into = ""; // the one that is being written
  async function fillFrom(name: string) {
    await goto("/photos"); await tick();
    if (view !== "library") pick("library");
    q = ""; clear();
    filling = name; selecting = true;
  }
  /** Back in the album, also with nothing added. */
  async function endFill() {
    const name = filling;
    filling = ""; clear();
    await goto("/photos/albums"); await tick();
    if (view === "albums" && album !== name) album = name;
  }
  /** All that he picked, also what a later search hides: the bar counts those too. */
  async function fill() {
    const name = filling, had = albums.find((a) => a.name === name), has = new Set(had?.items);
    const rels = Object.keys(picked).flatMap((p) => { const c = shown[placeOf.get(p) ?? -1]; return c ? relsOf(c, root) : [relOf(p, root)]; }), fresh = rels.filter((r) => !has.has(r));
    if (!rels.length || name === into) return; // a second press is for nothing
    into = name;
    problem = "";
    try { await albumAdd(name, rels); } catch (e) { problem = String(e); return; } finally { into = ""; }
    if (fresh.length) offerBack("Added to", name, () => undoAdd(name, !had, fresh));
    if (filling === name) endFill(); // he may have left for another page meanwhile
    await loadAlbums();
  }
  const endPick = () => (filling ? endFill() : clear());
  function clear() { for (const k of Object.keys(picked)) delete picked[k]; selecting = !!filling; asking = false; anchor = ""; adding = false; }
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
  async function actOn(items: Clip[], keep: boolean, how: "bin" | "hide" | "unhide" = "bin", /** its picture has left the screen: the next one comes at once */ gone1 = false) {
    if (!items.length) return;
    const both = filesOf(items); // of a live photo its film too
    for (const c of both) { leaving[c.path] = true; going.add(c.path); }
    const big = open, wall = view, held = items.filter((c) => picked[c.path]);
    const fallen = gone1 ? Promise.resolve() : how === "bin" && !keep ? breakUp(items.map((c) => ({ key: c.path, el: big < 0 ? boxOf(c.path) : document.querySelector<HTMLElement>(".view [data-flies]") }))) : sleep(GAP / rateOf(prefs.speed));
    dealt(items);
    const job: Promise<unknown> = how === "hide" ? hideThings(items) : how === "unhide" ? unhideThings(items) : view === "review" ? photosReview(items.map((c) => (c as Flagged).rel), keep) : binThings(items);
    const done = job.then(() => "", (e) => String(e));
    if (big < 0) { await fallen; glides = true; } else if (!gone1) await new Promise((r) => setTimeout(r)); // the signs are made in one frame, the next photo and the wall come in another
    const gone = (c: Clip) => leaving[c.path];
    shots = shots.filter((c) => !gone(c)); films = films.filter((c) => !gone(c)); library = library.filter((c) => !gone(c)); review = review.filter((c) => !gone(c)); hidden = hidden.filter((c) => !gone(c));
    if (big >= 0 && open >= 0) open = Math.min(open, line.length - 1); // -1 when it was the last one
    for (const c of both) delete leaving[c.path];
    const err = await done;
    for (const c of both) going.delete(c.path);
    if (err) { problem = err; if (open >= 0) say(err); }
    await fresh(true);
    await loadPrivate();
    if (err && held.length && !count && view === wall) { selecting = true; for (const c of held) picked[c.path] = true; } // they are there again, and so is the choice
    if (err) problem = err; // the new list took it away
  }
  // One press deletes, and Undo brings it back. Only a lot at once is asked for.
  let binned = 0;
  /** The next photo comes to the same place: the second press of a double one is not for that. */
  function binOne(c: Clip) { if (performance.now() - binned < 500) return; binned = performance.now(); return actOn([c], false); }
  function binMany() { if (count > ASKS) asking = true; else actOn(chosen(), false); }
  const boxOf = (path: string) => tileOf(placeOf.get(path) ?? -1)?.closest<HTMLElement>(".jw");
  let sheet = $state<HTMLElement>(); // the wall of pictures
  let glides = false; // something went: the others close the gap
  $effect.pre(() => { const l = shown; untrack(() => { if (open < 0) redraws(sheet, l, boxOf, glides); glides = false; }); });
  const chosen = () => shown.filter((c) => picked[c.path]);
  /** All of a month or a reason, also the shots that lie under others: those then stand beside them, as nothing is picked that he does not see. */
  const allOf = (g: { key: string; items: Clip[] }) => (folds && folded.find((f) => f.g.key === g.key)?.all) || g.items;
  const whole = (g: { key: string; items: Clip[] }) => allOf(g).every((c) => picked[c.path]);
  function selectGroup(g: { key: string; items: Clip[] }) {
    const l = allOf(g), all = whole(g);
    selecting = true; asking = false;
    for (const c of l) if (all) delete picked[c.path]; else picked[c.path] = true;
    if (!all && l.length > g.items.length) spread = new Set([...spread, ...g.items.flatMap((c) => bursts.get(c.path)?.id ?? [])]);
  }

  function pick(v: View) {
    const other = (v === "shots") !== (view === "shots");
    if (view === "private") ahead([]);
    view = v; album = part = ""; secret = ""; open = -1; pinErr = problem = ""; goesBack = false; menu = undefined; filling = ""; clear();
    if (tab !== "albums") stopCaptured();
    if (other) { stop(); fed = false; if (v !== "shots" && loaded) feed(); fresh(); }
    else if (v === "albums") loadCaptured();
    if (v === "private") loadPrivate();
  }

  // ---- Add photos: Rust finds the month of each one. In an album they go in it too, and with the private part open they stay hidden ----
  let adder = $state<ReturnType<typeof AddPhotos>>();
  const takesPhotos = $derived(!away && loaded && (view === "library" || (view === "albums" && !!album) || (view === "private" && vault.open)));
  const placeOf = $derived.by(() => { const m = new Map<string, number>(); for (const [n, c] of shown.entries()) { m.set(c.path, n); if (c.live) m.set(c.live.path, n); } return m; });
  let shine = $state.raw(new Set<string>()); // the ones that Show brought: a ring says which
  let dim: ReturnType<typeof setTimeout>;
  $effect(() => () => clearTimeout(dim));
  /** The new ones come on the screen, from another tab too. */
  async function showNew(files: { path: string }[]) {
    const at = () => Math.min(...files.map((f) => placeOf.get(f.path) ?? Infinity));
    q = "";
    if (at() === Infinity && fewer) showKinds([...SHOWS]);
    if (at() === Infinity && view !== "private") { await goto("/photos"); if (view !== "library") pick("library"); }
    await tick();
    const under = new Set(files.map((f) => f.path));
    for (const b of bursts.values()) if (b.rest.some((p) => under.has(p))) unfold(b);
    const n = at();
    if (n === Infinity) return;
    grid?.show(n);
    clearTimeout(dim);
    shine = new Set(files.map((f) => f.path));
    dim = setTimeout(() => (shine = new Set()), 2600);
  }

  /** Out of a search, an album or a part of Review to its place on the wall by date, among the photos of that day. */
  async function inPhotos(c: Clip) {
    shutBig();
    if (view !== "library") { await goto("/photos"); await tick(); pick("library"); }
    q = ""; if (sort === "size" || sort === "name") sort = "new";
    await tick();
    await showNew([c]);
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
    const n = line.findIndex((c) => sameFile(c.path, wanted));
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
  const LOOK = "part:unsure"; // its card in Review. No album is called so: Windows has no : in a name
  /** What the sorter was not sure of comes out of its card, and goes back into it. */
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
  const takeOut = (items: Clip[]) => { const rels = items.flatMap((c) => relsOf(c, root)), from = album, inside = secret, cover = albums.find((a) => a.name === from)?.cover ?? ""; glides = true; const done = () => dealt(items); return (secret ? changeSecret(privateAlbumEdit(secret, { take: rels }).then(done)) : change(albumTake(album, rels).then(done))).then(() => {
    open = Math.min(open, line.length - 1);
    offerBack("Taken out", many(items.length), async () => { glides = true; if (inside) await privateAlbumEdit(inside, { add: rels }); else { await albumAdd(from, rels); if (rels.includes(cover)) await albumCover(from, cover); } await Promise.all([loadAlbums(), loadPrivate()]); });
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
  /** The open album, or from the wall every album's photos, and with nothing in those the whole library. Never private: those are not in it. */
  function startFrame() {
    const own = stills(album ? shown : albumPhotos(things, root, albums.flatMap((a) => a.items))).reverse();
    const photos = own.length || album ? own : stills(library);
    if (!photos.length) { problem = album ? "These photos are online only. Open one to download it, then it plays here." : "No photos to show."; return; }
    frame = { photos, name: album, shuffle: !own.length };
  }
  /** One picture is picked too, as if by its tick: what then happens is the same as for many. */
  function also(c: Clip) { const top = under.get(c.path); if (top) unfold(bursts.get(top)); selecting = true; asking = false; picked[c.path] = true; }
  /** What can be done with one picture: the menu of a right click, on its tile and in the big view. */
  function actsOf(c: Clip): Act[] {
    const l: Act[] = [];
    const add = { label: "Add to album", run: () => { shutBig(); also(c); adding = true; } }, inOne = [{ label: "Take out of album", run: () => takeOut([c]) }, { label: "Use as cover", run: () => useCover(c) }];
    if (view === "private") return [{ label: "Unhide", run: () => actOn([c], false, "unhide") }, add, ...(secret ? inOne : [])];
    if (!away) l.push({ label: "Copy", run: () => copy(c) });
    if (view === "review") l.push({ label: "Keep", run: () => actOn([c], true) });
    else l.push(add);
    if (!captured(c) && ((view === "library" && (searching || sort === "size" || sort === "name")) || inAlbum || inPart)) l.push({ label: "Show in Photos", run: () => inPhotos(c) });
    if (canEdit(c)) l.push({ label: "Edit", run: () => edit(c) });
    if ((view === "library" || view === "albums") && !captured(c)) l.push({ label: "Another day", run: () => mendIt("day", [c]) });
    if (view === "shots") l.push({ label: "Another game", run: () => mendIt("game", [c]) });
    if (view !== "review" && !away) l.push({ label: "Make private", run: () => { if (vault.has_pin) return actOn([c], false, "hide"); also(c); hide(); } });
    if (view === "albums") l.push(...inOne);
    return [...l, { label: "Delete", run: () => binOne(c) }];
  }
  // ---- The four buttons of the big view: star, share, edit, bin. The rest of the menu comes with a right click on the picture ----
  const STAR = "Favourites"; // a star is a place in this album, so it can be opened, renamed and used like the others
  const stars = $derived(new Set(albums.find((a) => a.name.toLowerCase() === STAR.toLowerCase())?.items));
  const starring = new Set<string>(); // a second press on the same photo is for nothing, one on the next photo waits for its turn
  let starred: Promise<unknown> = Promise.resolve();
  function star(c: Clip) {
    if (starring.has(c.path)) return;
    starring.add(c.path);
    starred = starred.then(() => starOne(c)).finally(() => starring.delete(c.path));
  }
  async function starOne(c: Clip) {
    const rels = relsOf(c, root), had = rels.some((x) => stars.has(x));
    await change(had ? albumTake(named(STAR), rels) : albumAdd(named(STAR), rels)).then(() => { say(had ? "Out of Favourites" : "In the album Favourites"); open = Math.min(open, line.length - 1); }, (e) => say(String(e)));
  }
  let liveFilm = $state<ReturnType<typeof LiveFilm>>(), livePlays = $state(false), liveCan = $state(true); // the film of the live photo in the big view
  let editing = $state(false);
  const canEdit = (c: Clip) => !away && view !== "review" && view !== "private" && !isVideo(c) && !/\.gif$/i.test(c.path);
  /** From the big view, or from the menu of a tile: then the big view opens under it. */
  async function edit(c: Clip) {
    if (open < 0) { open = line.findIndex((x) => x.path === c.path); await tick(); }
    for (let n = 0; isHeic(c) && !fullSrc && n < 100 && line[open]?.path === c.path; n++) await sleep(100); // its full size copy is on its way
    if (line[open]?.path !== c.path || (isHeic(c) && !fullSrc)) return;
    liveFilm?.stop();
    editing = true;
  }
  $effect(() => { void line[open]?.path; untrack(() => { editing = livePlays = false; liveCan = true; }); });
  function toolsOf(c: Clip): Tool[] {
    const bin: Tool = { icon: "bin", name: "Bin", run: () => binOne(c) }, close: Tool = { icon: "close", name: "Close", run: shutBig };
    if (view === "private") return [{ icon: "show", name: "Unhide", run: () => actOn([c], false, "unhide") }, close];
    const l: Tool[] = view === "review" ? [{ icon: "keep", name: "Keep", run: () => actOn([c], true) }] : [{ icon: "star", name: "Star", on: relsOf(c, root).some((x) => stars.has(x)), run: () => star(c) }];
    if (c.live && liveCan) l.unshift({ icon: "live", name: livePlays ? "Stop" : "Play", on: livePlays, run: () => liveFilm?.play() });
    if (!away) l.push({ icon: "share", name: "Share", run: () => copy(c) });
    if (canEdit(c) && !(isHeic(c) && !fullSrc)) l.push({ icon: "edit", name: "Edit", run: () => edit(c) });
    return [...l, bin, close];
  }
  /** The edited picture takes the place of the photo, or stands beside it, in an open album too. The big view shows it. */
  async function saveCut(c: Clip, pic: Blob, over: boolean, same: boolean) {
    const kind = kindOfFile(c.path), { kept, ...made } = await mediaCut(kind, c.path, pic, over, same), n: Clip = { ...made, game: c.game };
    if (over) { await inPlace(kind, c, n); offerBack("Saved", n.name, async () => inPlace(kind, n, { ...(await mediaUncut(kind, n.path, kept, same)), game: c.game })); }
    else {
      if (view === "albums") await albumAdd(album, [relOf(n.path, root)]).then(loadAlbums, (e) => (problem = String(e)));
      alsoKey(c.key, n.key);
      listed(kind, (x) => (x.path === c.path ? [n, x] : [x]));
      say("Saved beside the original");
    }
    editing = false;
    stayOn(n);
    if (kind === "photos") feed(); else if (view === "albums") loadCaptured(); else feed();
  }
  function listed(kind: ReturnType<typeof kindOfFile>, f: (x: Clip) => Clip[]) {
    if (kind === "shots") scans++; else if (kind === "photos" && scanning) load(true); // a look at the files that began before still tells of the old picture
    if (kind === "shots") shots = lists.shots = shots.flatMap(f);
    else if (kind === "clips") films = lists.clips = films.flatMap(f);
    else library = library.flatMap(f);
  }
  /** A photo has another key now: a search for a thing or a person that found it still holds it, so it does not leave the wall, nor the big view. */
  function alsoKey(was: string, now: string) {
    if (seenIn.keys.includes(was)) seenIn = { ...seenIn, keys: seenIn.keys.map((k) => (k === was ? now : k)) };
    if (people.some((p) => p.keys.includes(was))) people = people.map((p) => (p.keys.includes(was) ? { ...p, keys: [...p.keys, now] } : p));
  }
  /** Another picture is where this one was, mostly under the same name. The big view stays on it. */
  async function inPlace(kind: ReturnType<typeof kindOfFile>, was: Clip, now: Clip) {
    const seen = line[open]?.path === was.path;
    written(now);
    alsoKey(was.key, now.key);
    if (now.path !== was.path) { const list = await albumsList().catch(() => albums); listed(kind, (x) => [x.path === was.path ? now : x]); albums = list; }
    else listed(kind, (x) => [x.path === was.path ? now : x]);
    renamedNow();
    if (seen) stayOn(now);
  }
  /** Hiding needs a PIN to exist first; without one the Private view opens to set it, and the selection waits. */
  function hide() {
    if (!vault.has_pin) return needPin("Make private");
    actOn(chosen(), false, "hide");
  }
  let waits: View = "library", goesBack = false; // the wall that waits for the first PIN, also with nothing picked
  function needPin(what: string) { waits = view; goesBack = true; view = "private"; open = -1; pinErr = `Choose a PIN first. Then press ${what} once more.`; }
  // ---- The big view's copy and rename ----
  let video = $state<HTMLVideoElement>();
  let said = $state("");
  let quiet: ReturnType<typeof setTimeout>;
  function say(line: string, ms = 3000) { clearTimeout(quiet); said = line; if (ms) quiet = setTimeout(() => (said = ""), ms); }
  async function copy(c: Clip) {
    say("Copying…", 0);
    await mediaCopy(kindOfFile(c.path), c.path).then(say, (e) => say(String(e)));
  }
  let copied = $state(false);
  /** All that is picked, to paste together into a chat or a folder. It stays picked. */
  async function copyMany() {
    const by: Record<string, string[]> = {};
    for (const c of chosen()) (by[kindOfFile(c.path)] ??= []).push(c.path);
    problem = "";
    try { await mediaCopyMany(by); copied = true; setTimeout(() => (copied = false), 2000); } catch (e) { problem = String(e); }
  }
  /** Puts the big view away: its photo flies into the tile it has now. */
  function shutBig() {
    if (open < 0) return;
    stand(spot(open), open === began);
    flushSync();
    home(tileOf(spot(open)));
    open = -1;
  }
  const tileOf = (n: number) => (sheet ?? document).querySelector<HTMLElement>(`.jw[data-n="${n}"] .jt`) ?? (sheet?.parentElement ?? document).querySelector<HTMLElement>(`.mem [data-n="${n}"]`); // the page beside it may have a wall too
  let last = 0; // the photo the big view showed last, whose tile gets the focus back
  let began = -1; // the one it was opened with: the wall stands as he left it as long as he looks at no other
  /** The wall stands where this photo is. */
  const stand = (n: number, still: boolean) => { if (!still || !onScreen(tileOf(n))) grid?.show(n); };
  // It goes there behind the big view, once he rests on a photo, so all is in place when he closes it.
  $effect(() => {
    const n = open;
    if (n < 0) { began = -1; return; }
    last = n;
    if (began < 0) began = n;
    const t = setTimeout(() => stand(spot(n), n === began), 200);
    return () => clearTimeout(t);
  });
  /** How wide the full picture is, told by its small copy: that is never larger than the picture, so one under its usual size is the picture's own. */
  const wideBy = (c: Clip, r: number, w: number) => { if (picOf(c) === c.path || (!captured(c) && Math.max(w, w / r) < 640)) rat.setWide(c.key, w); };
  const small = (c: Clip) => { const p = view === "private" ? "" : picOf(c); return p && url(p); };
  /** What is known of a picture before it is loaded. */
  const known = (c: Clip) => ({ small: small(c), ratio: black(c) ? 0 : rat.get(c.key), wide: rat.wide(c.key), light: c.size < 1_500_000, cloud: c.cloud, onsize: (w: number) => rat.setWide(c.key, w) });
  /** The pictures beside this one, to load ahead: the next two and the one before. */
  const near = $derived([1, 2, -1].map((d) => line[open + d]).filter((c) => c && !c.cloud && isPicture(c)).map((c) => url(c.path)));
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
    alsoKey(c.key, r.key);
    if (kind !== "photos") moveLook(c.key, r.key, r.thumb);
    const renamed = <T extends Clip>(x: T): T => (film && x.path === c.live!.path ? { ...x, path: film.path, name: film.name, key: film.key, thumb: film.thumb } : x.path !== c.path ? x : { ...x, path: r.path, name: r.name, key: r.key, thumb: r.thumb, ...("rel" in x ? { rel: r.rel, target: r.target } : {}) });
    if (kind === "shots") { shots = lists.shots = shots.map(renamed); if (open >= 0) stayOn(renamed(c)); } // sorted by name, the file moves: the big view stays on it
    else if (kind === "clips") films = lists.clips = films.map(renamed);
    else { library = library.map(renamed); review = review.map(renamed); }
    renamedNow();
    offerBack("Renamed to", r.name, async () => { await mediaRename(kind, r.path, c.name); if (film) await mediaRename(kind, film.path, c.live!.name); });
  }
  // ---- A wrong day, or a wrong game ----

  let mend = $state.raw<{ ask: "game" | "day"; items: Clip[]; value: string }>();
  const dayOf = (c: Clip) => isoDay(new Date(c.mtime));
  function mendIt(ask: "game" | "day", items: Clip[]) {
    // A photo that stands in another month than its date has no day to begin with.
    const is = ask === "game" ? (c: Clip) => c.game : (c: Clip) => (c.path.includes(`/${dayOf(c).slice(0, 7)}/`) ? dayOf(c) : ""), first = is(items[0]);
    mend = { ask, items, value: items.every((c) => is(c) === first) ? first : "" };
  }
  /** A live photo is two files: both go. The new places come back, so Undo knows them. */
  async function toDay(items: Clip[], typed: string) {
    const day = pastDay(typed), all = items.flatMap((c) => (c.live ? [c, c.live] : [c])), d = await photosDay(all.map((c) => c.path), day);
    const went = d.files.flatMap((x, i) => (x ? [{ path: x.path, was: all[i] }] : []));
    if (went.length) {
      shutBig(); clear();
      await Promise.all([load(true), loadAlbums()]);
      offerBack("Moved to", prettyDay(day), async () => { for (const w of went) { const b = await photosDay([w.path], dayOf(w.was), w.was.path); if (b.why) throw b.why; } await Promise.all([load(true), loadAlbums()]); });
    }
    if (d.why) throw d.why;
  }
  async function toGame(items: Clip[], game: string) {
    const went: { from: string; to: string }[] = [];
    let bad = "";
    for (const c of items) if (c.game !== game) try { const r = await mediaGame("shots", c.path, game); went.push({ from: c.game, to: r.path }); moveLook(c.key, r.key, r.thumb); } catch (e) { bad = String(e); }
    if (went.length) {
      shutBig(); clear();
      await loadShots();
      offerBack("Moved to", game, async () => { for (const w of went) await mediaGame("shots", w.to, w.from); await loadShots(); });
    }
    if (bad) throw bad;
  }
  // Android's Back, and Escape, close the big view first, then the album name box, then end picking, then leave the album.
  const viewing = $derived(open >= 0), picking = $derived(selecting || held > 0), inAlbum = $derived(view === "albums" && !!album), inPart = $derived(view === "trim" && !!part), aside = $derived(view === "review" || view === "private");
  const hollow = $derived(ready && (inAlbum || !!secret) && !shown.length); // an album with nothing in it: nothing to select, to play or to hide
  const goBack = () => { if (inAlbum) openAlbum(""); else if (inPart) openPart(""); else if (view === "review") lookAt(false); else if (secret) { secret = ""; clear(); } else pick(tab); };
  // The private ones lock before anything of them closes.
  closes(() => picking || adding || q || inAlbum || inPart || aside, () => { if (view === "private") shut(); adding = false; q = ""; filling = ""; clear(); if (aside) pick(tab); else if (inAlbum) openAlbum(""); else if (inPart) openPart(""); });
  $effect(() => (inAlbum || inPart || aside ? onBack(goBack) : undefined));
  $effect(() => (picking ? onBack(endPick) : undefined));
  $effect(() => (adding ? onBack(() => (adding = false)) : undefined));
  $effect(() => (viewing ? onBack(shutBig) : undefined));
  function onkey(e: KeyboardEvent) {
    if (e.defaultPrevented || (e.target instanceof HTMLInputElement && e.target.type !== "range")) return;
    if (open < 0) {
      if (e.key === "Escape" && (selecting || held)) { endPick(); e.preventDefault(); }
      else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "c" && count && !away && view !== "private" && !getSelection()?.toString()) { if (!e.repeat) copyMany(); e.preventDefault(); }
      else if (e.key === "Delete" && count && !filling && view !== "private") { if (!e.repeat) binMany(); e.preventDefault(); }
      return;
    }
    const c = line[open];
    if (oneByOne && (e.key === "Delete" || e.key === "ArrowLeft")) { if (!e.repeat) toBin(); e.preventDefault(); return; }
    if (oneByOne && e.key === "ArrowRight") { if (!e.repeat) keep(); e.preventDefault(); return; }
    if (oneByOne && e.key === "ArrowUp") { open = Math.max(open - 1, 0); e.preventDefault(); return; }
    if (view !== "private" && e.key === "Delete") { if (!e.repeat) binOne(c); e.preventDefault(); return; }
    if (view !== "private" && (e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "c" && !getSelection()?.toString()) { copy(c); e.preventDefault(); return; }
    if (e.key === " " && e.target instanceof HTMLButtonElement && e.target.tabIndex >= 0) return; // Space on a button you tabbed to presses it
    if (video && e.key === " ") { if (video.paused) video.play().catch(() => {}); else video.pause(); e.preventDefault(); return; }
    const to = e.key === "ArrowRight" ? 1 : e.key === "ArrowLeft" ? -1 : 0;
    if (e.key === "Escape") shutBig();
    else if (to) open = Math.min(Math.max(open + to, 0), line.length - 1);
    else if (e.key === "Home" || e.key === "End") open = e.key === "Home" ? 0 : line.length - 1;
    else return;
    e.preventDefault();
  }
  function setSize(s: TileSize) { size = s; localStorage.setItem("lifeos.photos.size", s); }

  // ---- The big view: a HEIC picture is shown as a full size JPEG that ffmpeg makes once ----
  let full = $state<{ path: string; src: string }>(); // with its photo, so the next one never starts with this picture
  const fullSrc = $derived(full && full.path === line[open]?.path ? full.src : "");
  let converting = $state(false);
  // What a photo needs beside its picture waits until it stands: the motion has the computer for itself.
  let bigView = $state<HTMLElement>(), rested = $state(false);
  $effect(() => {
    const el = bigView;
    if (!el) { rested = false; return; }
    let live = true;
    tick().then(() => landed(el)).then(() => { if (live) rested = true; });
    return () => { live = false; };
  });
  const making = new Map<string, ReturnType<typeof photoPreview>>(); // he can be there before the next one is ready: it is not made twice
  const fullOf = (c: Clip) => making.get(c.path) ?? (making.set(c.path, photoPreview(c.path, c.key, true).finally(() => making.delete(c.path))), making.get(c.path)!);
  let stoodAt = 0; // where the big view stood before
  $effect(() => {
    const c = line[open], next = line[open + (open < stoodAt ? -1 : 1)];
    converting = false;
    if (!c || view === "private" || !rested) return;
    stoodAt = open;
    // The next one the same way is made while he looks at this one: it takes ffmpeg a second.
    const ahead = () => { if (next && line[open]?.path === c.path && isHeic(next) && !next.cloud) fullOf(next).catch(() => {}); };
    if (!isHeic(c)) { const t = setTimeout(ahead, 400); return () => clearTimeout(t); }
    converting = true;
    fullOf(c).then((p) => { if (line[open]?.path === c.path) { full = { path: c.path, src: p.path }; ahead(); } }).catch((e) => (problem = String(e))).finally(() => { if (line[open]?.path === c.path) converting = false; });
  });
  /** What shows when it is not all: "Only videos and live photos: 12". */
  const onlySays = $derived(`Only ${kindsOn.map((k) => KIND[k].toLowerCase()).join(" and ")}: ${total.toLocaleString("en-GB")}`);
  const some = (n: number, name: string) => `${n.toLocaleString("en-GB")} ${name}${n === 1 ? "" : "s"}`;
  // How many there are is the title; the name of the page while they are not read, or with none.
  const title = $derived(view === "review" ? `${review.length.toLocaleString("en-GB")} to look at` : view === "private" ? "Private" : tab === "trim" ? (part ? partName : "Review") : tab === "albums" ? (loaded && albums.length ? some(albums.length, "album") : "Albums") : tab === "shots" ? (shotsIn && shots.length ? some(shots.length, "screenshot") : "Screenshots") : loaded && things.length ? some(things.length, "photo") : "Photos");
</script>

<svelte:window onkeydown={onkey} />

<header class="page-head stays" use:strip={".find, .btn"}>
  {#if view === "library"}
    <div class="seek rise" style="--d: 40ms">
      <h1 class="unseen">{title}</h1>
      <PhotoSeek bind:q {people} things={shows8} {dates} />
      {#if takesPhotos}<AddMenu onpick={(folders) => adder?.pick(folders)} /><ScanMenu />{/if}
      {#if away}<AddFiles kind="photos" label="Add photos" onadded={load} />{/if}
      {#if loaded && things.length}<span class="all" aria-hidden="true">{title}</span>{/if}
    </div>
  {:else}
  <div>
    <h1 class="page-title rise" class:named={inAlbum || !!secret} style="--d: 40ms">{#if inAlbum}{#key album}<Rename name={album} of={album} onrename={renameAlbum} />{/key}{:else if secret}{#key secret}<Rename name={secret} of={secret} onrename={renameSecret} />{/key}{:else}{title}{/if}</h1>
    <p class="page-sub rise" class:mute={!said && !inAlbum && !inPart && view !== "private" && !(searching && onWall)} role="status" style="--d: 70ms">{open < 0 && said ? said : !ready || wall ? "\u00a0" : inPart ? (partFiles.length ? `${many(partFiles.length)}, ${heavy}` : "\u00a0") : searching && onWall ? `${many(shown.length)} with "${q.trim()}"` : inAlbum || (view === "private" && vault.open && shown.length) ? says1(shown) : "\u00a0"}</p>
  </div>
  {/if}
  <div class="does rise" class:after={view === "library"} style="--d: 70ms">
    {#if view === "shots"}
      <SearchField bind:q hint="Game or month" label="Search screenshots" combo="shot-games" />
      <Combo id="shot-games" options={gameList} />
    {/if}
    {#if wall}<button class="btn" onclick={startFrame}>Slideshow</button>
    {:else if !hollow && (view !== "private" || vault.open) && (view !== "trim" || part)}
      <button class="btn" class:pri={selecting} aria-pressed={selecting} onclick={() => (selecting ? endPick() : (selecting = true))}>Select</button>
      <ViewMenu grouped={canGroup ? groupsOn : undefined} ongroup={setGroups} bin={!away && !secret && view !== "private"} kinds={view === "library" ? SHOWS.map((v) => ({ v, label: KIND[v], on: kindsOn.includes(v) })) : []} onkind={(v) => showKinds(pressed(kindsOn, v as Shows))} sorts={onWall ? [...(looks ? [["best", "Best match"] as ["best", string]] : []), ...SORTS.filter(([id]) => id !== "len")] : []} sort={best ? "best" : sort} {size} onsort={(v) => { byDate = v !== "best"; if (v !== "best") sort = v as Sort; }} onsize={setSize} />
    {/if}
    {#if takesPhotos && view !== "library"}<AddMenu into={album} secret={view === "private"} onpick={(folders) => adder?.pick(folders)} onchoose={inAlbum ? () => fillFrom(album) : undefined} />{/if}
    {#if view === "shots"}<AddFiles kind="shots" label="Add screenshots" games={gameList} onadded={loadShots} />{/if}
  </div>
</header>

{#if view === "library" && (searching || fewer || (open < 0 && said))}
  <div class="found" role="status">
    {#if searching && !said}<h2>{q.trim()}</h2><span>{asks && !shown.length ? "Looking…" : looks && !hits.length && shown.length ? "Nothing sure" : many(looks ? hits.length : total)}{looks && !asks && scanned.now?.todo ? ` so far, ${scanned.now.todo.toLocaleString("en-GB")} are not scanned yet` : ""}</span>{#if shown.length}<button class="btn sm" onclick={() => (q = "")}>Show all photos</button>{/if}
    {:else}<span>{said || onlySays}</span>{/if}
  </div>
{/if}

{#if inAlbum || inPart || aside}
  <div class="inside">
    <button class="btn sm" onclick={goBack}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M9.5 3.5L5 8l4.5 4.5" /></svg>{secret ? "Private" : tab === "trim" ? "Review" : tab === "albums" ? "Albums" : tab === "shots" ? "Screenshots" : "Photos"}</button>
    {#if inAlbum}
      {#if !ready || shown.some((c) => !isVideo(c))}<button class="btn sm" onclick={startFrame}>Slideshow</button>{/if}
      {#if !away && !hollow}<button class="btn sm" onclick={makePrivate}>Make private</button>{/if}
      <button class="btn sm" onclick={() => change(albumDelete(album)).catch(() => {})}>Delete album</button>
    {:else if inPart}
      {#if shown.length}
        {#if part === "came" && !coming.now?.moving}<button class="btn sm right" onclick={() => sure.hit("back", () => { openPart(""); takeBack(); })}>{sure.key === "back" ? "Sure? They leave Photos" : "Take them all out again"}</button>{/if}
        <button class="btn sm" class:right={part !== "came" || coming.now?.moving} onclick={() => selectGroup({ key: "", items: shown })}>{held && count === shown.length ? "Select none" : "Select all"}</button>
        <button class="btn pri sm" onclick={goThrough}>{goesOn ? "Go on one by one" : "One by one"}</button>
      {/if}
      {#if face}{#key face}<div class="name"><Namer id={face} first onnamed={async (n) => { await readPeople(); openPart(people.some((p) => p.name.toLowerCase() === n.toLowerCase()) ? `who:${people.find((p) => p.name.toLowerCase() === n.toLowerCase())!.name}` : "", false); }} onagain={readPeople} onproblem={(m) => (problem = m)} /></div>{/key}{/if}
      {#if part === "nobody" && nobody}<p>Photos with faces, and none of them has a name in People. {strangersSay(nobody, things.filter((c) => !isVideo(c)).length)}</p>{/if}
    {:else if view === "review"}<p>The sorter was not sure about these. Keep puts one in its month. The rest wait 7 days in PC, Bin.</p>
    {:else if secretNow}
      {@const s = secretNow}
      <button class="btn sm right" onclick={() => albumPrivate(async () => { await withFilms(shown, s, (add) => privateAlbumEdit(s.name, { add })); await showAlbum(s.name, shown); })}>Unhide album</button>
      <button class="btn sm" onclick={deleteSecret}>Delete album</button>
      {#if s.out.length}<p class="outs">{s.out.length} of this album {s.out.length === 1 ? "is" : "are"} not hidden yet. <button class="btn sm" onclick={() => albumPrivate(() => hideAlbum(s.name, [], true))}>Hide {s.out.length === 1 ? "it" : "them"}</button></p>{/if}
    {:else if vault.open}<p>{vault.lock !== "on" ? "Hidden with a PIN, not encrypted yet." : vault.left ? "Not all of it is encrypted yet." : "Encrypted."} Unhide puts one back where it was.</p>{/if}
  </div>
{/if}

{#if view === "library" && loaded && !searching}<ReviewLine />{/if}


{#if (selecting || held) && (view !== "private" || vault.open)}
  <div class="selbar float" class:up={!!undo.key} data-foot transition:lift>
    <span class="count" role="status">{bar.n} selected</span>
    {#if bar.into}
      <button class="btn pri sm into" disabled={!bar.n} onclick={fill}>Add to {bar.into}</button>
      <button class="btn sm" onclick={endFill}>Cancel</button>
    {:else if bar.ask}
      <span>Move {bar.ask} to the bin?</span>
      <button class="btn pri sm" onclick={() => actOn(chosen(), false)}>Move</button>
      <button class="btn sm" onclick={() => (asking = false)}>Cancel</button>
    {:else}
      {#if view === "review"}<button class="btn sm" disabled={!bar.n} onclick={() => actOn(chosen(), true)}>Keep {bar.n || ""}</button>{/if}
      {#if !away && view !== "private"}<button class="btn sm copy" disabled={!bar.n} onclick={copyMany}><span role="status">{copied ? "Copied" : "Copy"}</span></button>{/if}
      {#if view !== "review"}
        {#if bar.adding}<AddTo rels={chosen().flatMap((c) => relsOf(c, root))} albums={view === "private" ? secrets : albums} secret={view === "private"} ondone={added} onfail={(e) => (problem = e)} />
        {:else}<button class="btn sm" disabled={!bar.n} onclick={() => (adding = true)}>Add to album</button>{/if}
        {#if view === "library"}<button class="btn sm" disabled={!bar.n} onclick={() => mendIt("day", chosen())}>Another day</button>{/if}
        {#if view === "shots"}<button class="btn sm" disabled={!bar.n} onclick={() => mendIt("game", chosen())}>Another game</button>{/if}
        {#if !away && view !== "private"}<button class="btn sm" disabled={!bar.n} onclick={hide}>Make {bar.n || ""} private</button>{/if}
      {/if}
      {#if view === "albums" || secret}
        <button class="btn sm" disabled={!bar.n} onclick={() => takeOut(chosen())}>Take out of album</button>
        <button class="btn sm" disabled={bar.n !== 1} onclick={() => useCover(chosen()[0])}>Use as cover</button>
      {/if}
      {#if view === "private"}<button class="btn pri sm" disabled={!bar.n} onclick={() => actOn(chosen(), false, "unhide")}>Unhide {bar.n || ""}</button>
      {:else}<button class="btn pri sm" disabled={!bar.n} onclick={binMany}>Delete {bar.n || ""}</button>{/if}
      <button class="btn sm" onclick={clear}>Clear</button>
    {/if}
  </div>
{/if}

{#if !away}
  <AddPhotos bind:this={adder} album={view === "private" ? secret : album} secret={view === "private"} can={takesPhotos && open < 0 && !frame} high={selecting || held > 0}
    pic={(p) => { const n = placeOf.get(p) ?? -1; return n < 0 ? "" : picOf(shown[n]); }} onadded={() => (view === "private" ? loadPrivate() : load(true))} onshow={showNew} />
{/if}

{#if mend}<FileBox ask={mend.ask} value={mend.value} games={gameList} onsave={(v) => (mend!.ask === "day" ? toDay(mend!.items, v) : toGame(mend!.items, v))} onclose={() => (mend = undefined)} />{/if}

<Problem text={problem} />
{#if !ready && stuck}<p class="late" role="status">{stuck === "slow" ? `Reading your ${one}s takes longer than usual.` : `Your ${one}s could not be read.`} <button class="btn sm" onclick={retry}>Try again</button></p>{/if}
{#if !ready && stuck !== "failed"}<div class="hold" class:even={view === "shots"} role="status" aria-label="Loading your {one}s">{#each { length: 12 } as _, n}<span class="skel" style:--n={n}></span>{/each}</div>{/if}

{#snippet jtile(c: Clip, n: number, x: number, w: number, h: number)}
  {@const on = !!picked[c.path]}{@const burst = bursts.get(c.path)}
  <div class="jw" class:burst={!!burst} class:under={burst && !burst.open} class:slim={w < 96} data-n={n} data-file={c.name} class:on class:selecting class:leaving={leaving[c.path]} class:shine={shine.has(c.path)} style:left="{x}px" style:width="{w}px" style:height="{h}px">
    <button class="jt" data-key={c.key} use:watch onpointerdown={(e) => { if (e.pointerType === "mouse" && !e.button && isPicture(c) && !c.cloud && c.size < 1_500_000) ahead([url(c.path)]); /* a large one waits until the photo stands (BigPic) */ }} onclick={() => (open = line === shown ? n : line.indexOf(c))} oncontextmenu={(e) => openMenu(e, c)} aria-label={burst && !burst.open ? `Open ${sayOf(c)}, one of ${burst.n} of this moment` : `Open ${sayOf(c)}`}>
      {#if black(c)}<GamePic game={groupOf(c.game)} />{:else}<Thumb fill whole={view !== "shots" || !fits(c)} round={view === "shots"} src={picOf(c)} cloud={c.cloud} ratio={(r, w) => { rat.set(c.key, r); wideBy(c, r, w); }} />{/if}
      {#if c.live && part !== "size"}<span class="tag">Live</span>{:else if part === "long"}<span class="tag">{clock(secs.get(c.key) ?? 0)}</span>{:else if part === "size"}<span class="tag">{bytes(sizeOf(c))}</span>{:else if isVideo(c)}<span class="tag">Video</span>{:else if view === "private" && !isPicture(c)}<span class="tag">No preview</span>{/if}
      <span class="ov"><span class="nm">{captured(c) ? clipName(c) : photoTitle(c.name)}</span><span>{sort === "size" && onWall ? bytes(c.size) : shortDate(dateOf(c))}</span></span>
    </button>
    <button class="chk" aria-label={`Select ${sayOf(c)}`} aria-pressed={on} onclick={(e) => { e.stopPropagation(); selecting = true; toggle(n, e.shiftKey); }}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg>
    </button>
    {#if burst}<button class="many" class:open={burst.open} aria-expanded={burst.open} aria-label={burst.open ? `Put these ${burst.n} photos in one tile` : `Show all ${burst.n} photos of this moment`} onclick={() => (burst.open ? foldUp(burst) : unfold(burst))}>
      <svg viewBox="0 0 16 16" aria-hidden="true"><rect x="2" y="5" width="9" height="9" rx="2.2" /><path d="M5.5 2H11a3 3 0 0 1 3 3v5.5" /></svg>{burst.n}
    </button>{/if}
  </div>
{/snippet}

{#snippet asksScan()}<ScanMenu />{/snippet}

{#snippet heading(g: { key: string; items: Clip[]; n?: number })}
  {#if g.key === NEAR}
    <h3>{hits.length ? "Also like this" : "These come closest"} <span>{g.items.length}</span></h3>
  {:else if view !== "review"}
    <h3>{month(g.key)} <i class="serif-i">{g.key.slice(0, 4)}</i> <span>{g.n ?? g.items.length}</span>
      {#if selecting || held}<button class="btn sm allof" onclick={() => selectGroup(g)} aria-label="{whole(g) ? "Select none" : "Select all"} of {month(g.key)} {g.key.slice(0, 4)}">{whole(g) ? "Select none" : "Select all"}</button>{/if}</h3>
  {:else}
    <h3>{g.key} <span>{g.items.length}</span>
      <span class="gacts">
        <button class="btn sm" onclick={() => selectGroup(g)} aria-label={`Select all ${g.key}`}>{g.items.every((c) => picked[c.path]) ? "Select none" : "Select all"}</button>
        <button class="btn sm" onclick={() => actOn(g.items, true)} aria-label={`Keep all ${g.key}`}>Keep all</button>
        <button class="btn sm" onclick={() => (g.items.length > ASKS ? sure.hit(`all:${g.key}`, () => actOn(g.items, false)) : actOn(g.items, false))} aria-label={`Move all ${g.key} to the bin`}>{sure.key === `all:${g.key}` ? "Sure?" : "Move all to bin"}</button>
      </span>
    </h3>
    {@const say = why(g.key)}{#if !say.toLowerCase().startsWith(g.key.toLowerCase())}<p class="why">{say}</p>{/if}
  {/if}
{/snippet}

{#snippet film(c: Clip)}{#if c.live}<LiveFilm bind:this={liveFilm} bind:playing={livePlays} bind:can={liveCan} src={url(c.live.path)} auto={!c.live.cloud} />{/if}{/snippet}

{#if sheet && shown.length}<TimeBar wall={sheet} says={timeSays} />{/if}

{#if view === "trim" && !part}
  {#if loaded}<TrimWall rows={partRows} {watch} onopen={(id) => (id === "unsure" ? lookAt(true) : openPart(id))}>
    {#if !away}<FaceAsk onopen={(id) => openPart(`face:${id}`, false)} onchange={() => { readPeople(); strangers().then((s) => (nobody = s), () => {}); }} />{/if}
  </TrimWall>{/if}
{:else if wall}
  {#if loaded}<AlbumWall albums={covers} {watch} onopen={openAlbum} onnew={newAlbum} pin={vault.has_pin || !pinRead} onprivate={away ? undefined : () => pick("private")} />{/if}
{:else if view === "private" && !vault.open && (forgot || vault.lock === "lost")}
  <Forgot lost={vault.lock === "lost"} onopen={rescued} onback={() => (forgot = false)} />
{:else if view === "private" && !vault.open}
  <form class="card vault rise" onsubmit={unlock} aria-label="Private">
    <h2 class="th">{vault.has_pin ? (changing ? "Change the PIN" : "Private things are locked") : "Set one PIN for all that is private"}</h2>
    <p class="note">{vault.lock === "on" && vault.left ? `${vault.left.toLocaleString("en-GB")} private ${vault.left === 1 ? "file is" : "files are"} not encrypted yet. Life OS goes on with ${vault.left === 1 ? "it" : "them"} by itself.` : vault.lock === "on" ? "What you make private shows only here, and is encrypted. In OneDrive only its month, file name and size can be read." : "What you make private shows only here. It is hidden with a PIN, not encrypted yet: File Explorer and OneDrive still open it."}</p>
    <div class="pins">
      {#if changing}<input class="field" type="password" bind:value={oldPin} placeholder="Old PIN" aria-label="Old PIN" autocomplete="off" />{/if}
      <input class="field" type="password" bind:value={pin} placeholder={vault.has_pin && !changing ? "PIN" : "New PIN"} aria-label={vault.has_pin && !changing ? "PIN" : "New PIN"} autocomplete="off" />
      {#if !vault.has_pin || changing}<input class="field" type="password" bind:value={pin2} placeholder="New PIN again" aria-label="New PIN again" autocomplete="off" />{/if}
      <button class="btn pri sm" disabled={pin.length < 4}>{vault.has_pin && !changing ? "Unlock" : "Save PIN"}</button>
      {#if vault.has_pin}<button type="button" class="btn sm" onclick={() => { changing = !changing; pinErr = ""; }}>{changing ? "Cancel" : "Change PIN"}</button>{/if}
      {#if vault.lock === "on" && !changing}<button type="button" class="btn sm" onclick={() => (forgot = true)}>Forgot the PIN?</button>{/if}
    </div>
    {#if pinErr}<p class="problem" role="alert">{pinErr}</p>{/if}
  </form>
{:else}
{#if view === "private"}
  <p class="locknote">It locks again after 5 minutes, or when you leave this page or put the window away. <button class="btn sm" onclick={lock}>Lock</button>{#if vault.lock === "on"} <button class="btn sm" onclick={() => rescue?.save()}>Save the rescue file again</button>{/if}</p>
  <Rescue bind:this={rescue} state={vault} onchange={loadPrivate} onleft={(n) => (vault.left = n)} />
  {#if later}<p class="locknote" role="status">{later} <button class="btn sm" onclick={() => photosAddHeard().then(() => (later = ""), () => {})}>OK</button></p>{/if}
  {#if !secret && (hidden.length || secrets.length)}<AlbumWall secret albums={secretCovers} {watch} onopen={(name) => { secret = name; clear(); }} onnew={newSecret} />{/if}
{/if}
{#if shown.length}
  <div bind:this={sheet} class:picking={selecting || held > 0} use:holdSelect={{ armed: () => selecting, begin, end: () => (pulling = false), from: ".chk" }} id="wall-of-pictures">
    <Justified bind:this={grid} bind:first {groups} ratios={rat} def={4 / 3} target={ROW_HEIGHTS[size] * (phone.current ? 0.5 : 1)} gap={phone.current ? 4 : 8} even={view === "shots" ? SHOT : 0} id={(c) => c.path} rkey={(c) => c.key} tile={jtile} label={heading} />
  </div>
{:else if ready}
  <div class="empty none">
    {#if asks}<p>Looking at your photos for "{typed.rest}".</p>
    {:else if onWall && searching}<Art name="empty/search" width={150} /><p>Nothing matches "{q.trim()}". {view === "library" ? "Try a thing, a person or a month." : "Try fewer letters."}</p><button class="btn sm" onclick={() => (q = "")}>Show all</button>
    {:else if inPart}{#if waitsFor}<p>Looking for them.</p>{:else}<Art name="empty/photos" width={150} /><p>Nothing is left here.</p>{/if}
    {:else if view === "library" && fewer && things.length}<Art name="empty/photos" width={150} /><p>No {kindsOn.map((k) => KIND[k].toLowerCase()).join(" or ")} here.</p><button class="btn sm" onclick={() => showKinds([...SHOWS])}>Show all</button>
    {:else}<Art name="empty/photos" width={150} />
      <p>{secret ? "Nothing in this album. Press Add photos, or go back, select some and press Add to album." : view === "private" ? "Nothing hidden yet. In Photos, Screenshots or Clips, select some and press Make private." : view === "albums" ? away ? "No photos in this album. Screenshots and clips go in with Add to album, on their own pages." : "No photos in this album. Take some from Photos, or press Add photos for new ones. Screenshots and clips go in with Add to album, on their own pages." : view === "shots" ? "No screenshots yet. Press Add screenshots to copy some in." : view === "review" ? "Nothing to look at." : away ? "No photos yet. Press Add photos to bring some in." : "No photos yet. Press Add photos, or drop some here. Each one finds its day by itself."}</p>{#if inAlbum}<button class="btn pri" onclick={() => fillFrom(album)}>Choose from Photos</button>{/if}{/if}
  </div>
{/if}
{/if}

{#if menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/if}

{#if open >= 0 && line[open]}
  {@const c = line[open]}
  <div class="view" bind:this={bigView} class:told={knows || oneByOne} class:lot={!!lot} use:portal use:stands={false} use:dialog={() => tileOf(spot(last))} use:swipeView={{ key: c.path, can: (d) => oneByOne || !!line[open + d], go: (d) => { if (!oneByOne) open += d; else if (d > 0) toBin(true); else keep(true); }, close: shutBig, zoom: true, flies: true }} use:fly={{ key: c.path, tile: () => tileOf(spot(open)), close: shutBig }} role="dialog" aria-modal="true" aria-label={sayOf(c)} data-scheme="dark">
    <button class="shut" aria-label="Close" tabindex="-1" onclick={shutBig}></button>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="frame" data-swipe oncontextmenu={(e) => (menu = menuAt(e, sayOf(c), actsOf(c), true))}>
      {#if isVideo(c)}
        {#key c.path}<div class="vid"><BigPic film bind:video src={url(c.path)} {...known(c)} /><VideoBar {video} /></div>{/key}
      {:else if view === "private" && !isPicture(c)}<div class="wait"><span>No preview for this kind of file here.</span></div>
      {:else if isHeic(c)}
        {#key c.key}<BigPic src={fullSrc && url(fullSrc)} {...known(c)} alt={sayOf(c)} {near}>{@render film(c)}</BigPic>{/key}
        {#if converting}<span class="making" role="status">Making a full size copy</span>{/if}
      {:else}{#key c.key}<BigPic src={url(c.path)} {...known(c)} alt={sayOf(c)} {near}>{@render film(c)}</BigPic>{/key}{/if}
    </div>
    {#each [[-1, "The one before", "M10 3.5L5.5 8 10 12.5"], [1, "The next one", "M6 3.5L10.5 8 6 12.5"]] as const as [d, text, line]}
      {#if line[open + d] && !oneByOne}<button class="step" class:next={d > 0} aria-label={text} tabindex="-1" onclick={() => (open += d)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={line} /></svg></button>{/if}
    {/each}
    <div class="cap">
      <span class="ttl">
        {#if view === "private"}{nameOf(c)}{:else}{#key c.path}<Rename name={nameOf(c)} of={c.path} from={captured(c) ? undefined : photoTitle(c.name)} onrename={(to) => rename(c, to)} />{/key}{/if}
        {#if captured(c) || photoTitle(c.name)}<span class="day">· {whenSays(dateOf(c))}</span>{/if}{view === "review" ? ` · ${c.game}` : ""}
      </span>
      <span class="said" role="status">{said}</span>
      <div class="acts"><IconBar tools={toolsOf(c)} /></div>
    </div>
    {#if oneByOne}<TrimBar at={open + 1} of={line.length} onkeep={() => keep()} ondelete={() => toBin()} onback={open ? () => open-- : undefined} />
    {:else if knows && rested}<InPhoto photo={c.key} faces={faced} onchange={readPeople} things={top.length > 0} onthing={look4} onperson={(p) => { open = -1; if (p.name) goto(`/people?person=${encodeURIComponent(p.name)}`); else (view === "trim" ? tick() : goto("/photos/review").then(tick)).then(() => openPart(`face:${p.id}`, false)); }} />{/if}
    {#if lot && !oneByOne}<GroupRow shots={lot.shots.map((x) => ({ path: x.path, src: small(x), name: shortDate(dateOf(x)) }))} at={open - lot.a} ready={rested} onpick={(n) => (open = lot!.a + n)} />{/if}
    {#if editing}<Editor src={url(isHeic(c) ? fullSrc : c.path)} lossless={!/\.(jpe?g|hei[cf]|avif)$/i.test(c.path)} onsave={(...how) => saveCut(c, ...how)} onclose={() => (editing = false)} />{/if}
  </div>
{/if}

<Combo id="known-people" options={people.map((p) => p.name)} />
{#if frame}<PhotoFrame {...frame} onclose={() => (frame = undefined)} />{/if}

<style>
  .jw { -webkit-touch-callout: none; -webkit-user-select: none; user-select: none; }
  .page-sub.mute { min-width: 0; } /* it says nothing: the buttons have its room */
  .does { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 8px; }
  .does > .btn, .does :global(:is(.add, .adds) > .btn) { min-height: 40px; font-size: 14px; }
  .page-head > .does { flex: 10 1 440px; max-width: max-content; flex-wrap: nowrap; } /* the search field gives way first */
  .page-head > .seek { flex: 1 1 380px; position: relative; display: flex; align-items: center; gap: 8px; min-width: 0; }
  .seek > :global(.add > .btn), .seek :global(.adds > .btn) { flex: none; min-height: 40px; font-size: 14px; }
  .unseen { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  .found { display: flex; align-items: center; gap: 10px; min-height: 40px; margin: 0 2px 8px; font-size: 15px; font-variant-numeric: tabular-nums; flex-wrap: wrap; }
  .found h2 { min-width: 0; margin: 0; font-size: 24px; font-weight: 700; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .found .btn { margin-left: auto; }
  .all { flex: none; margin-left: 4px; font-size: 15px; font-weight: 700; color: var(--ink-soft); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .named { flex: 0 1 auto; min-width: 0; white-space: normal; } /* the name of an album may be long */
  .named :global(.nm) { margin: -2px -6px; }
  .named :global(.rn) { width: min(620px, 50vw); }
  /* A look inside: an album, the pictures to look at, the private ones. */
  .inside { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; margin-bottom: 14px; }
  .inside p { flex-basis: 100%; margin: 4px 4px 0; font-size: 14.5px; color: var(--ink-soft); }
  .inside > .btn:nth-child(2), .inside .right { margin-left: auto; }
  .name { flex-basis: 100%; max-width: 340px; }
  .selbar { position: fixed; z-index: 7; left: 50%; bottom: 24px; translate: -50% 0; display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 8px; width: max-content; max-width: calc(100vw - 32px); padding: 8px 10px 8px 20px; border-radius: 26px; font-size: 14.5px; transition: translate 200ms var(--ease-out); }
  .selbar.up { translate: -50% -56px; } /* over the line that offers Undo */
  .selbar .btn { min-height: 36px; padding: 4px 14px; font-size: 14px; }
  .into { display: block; max-width: 320px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .copy { min-width: 82px; justify-content: center; } /* its word changes, its place does not */
  .count { font-weight: 600; font-variant-numeric: tabular-nums; min-width: 84px; }
  .picking { padding-bottom: 90px; }
  h3 { display: flex; align-items: baseline; gap: 7px; margin: 10px 0 9px; font-size: 20px; letter-spacing: -0.01em; text-transform: capitalize; }
  h3 .serif-i { font-size: 1.08em; color: var(--accent); }
  h3 span { font-size: 13px; font-weight: 400; letter-spacing: 0; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .allof { align-self: center; margin: -8px 0 -8px auto; text-transform: none; }
  h3 .gacts { display: flex; align-self: center; gap: 6px; margin-left: auto; text-transform: none; }
  .vault { padding: 18px 20px; margin-bottom: 16px; max-width: 640px; }
  .vault .note { margin: 0 0 12px; font-size: 13px; color: var(--ink-soft); }
  .vault > .problem { margin: 10px 4px 0; }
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
  .many { position: absolute; z-index: 1; bottom: 6px; right: 6px; display: flex; align-items: center; justify-content: center; gap: 5px; min-width: 26px; height: 26px; padding: 0 9px; border-radius: 999px; font-size: 13px; font-variant-numeric: tabular-nums; color: #fff; background: rgb(18 8 10 / 0.6); }
  .many::before { content: ""; position: absolute; inset: -8px -8px -10px -4px; } /* a finger needs more than it sees */
  .many.open { color: var(--accent-ink); background: var(--accent); }
  .many svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.6; stroke-linecap: round; }
  /* The mark has the top left corner and the number the bottom right one: they never meet, however narrow the photo is. */
  .jw.burst .ov { padding-right: 64px; }
  .jw.slim .many { padding: 0 7px; }
  .jw.slim .many svg, .jw.slim.burst :is(.tag, .ov) { display: none; }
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
  /* The row with the other shots of the moment. */
  .view.lot { padding-bottom: 106px; }
  .lot .frame { --bp-h: calc(100vh - 170px); }
  .lot .vid { --bp-h: calc(100vh - 224px); }
  .view.told.lot { --group-at: 70px; padding-bottom: 160px; }
  .told.lot .frame { --bp-h: calc(100vh - 224px); }
  .told.lot .vid { --bp-h: calc(100vh - 278px); }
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
    .view.lot { --group-at: calc(78px + env(safe-area-inset-bottom)); padding: 0; }
    .view.told.lot { --group-at: calc(130px + env(safe-area-inset-bottom)); padding: 0; }
    .lot .frame { --bp-h: calc(100dvh - 330px); }
    .told.lot .frame { --bp-h: calc(100dvh - 430px); }
    .lot .vid, .told.lot .vid { --bp-h: calc(100dvh - 484px); }
    .page-head > .seek { display: contents; } /* the field has its row, all buttons share the next one */

    .seek > :global(.add > .btn), .seek :global(.adds > .btn) { min-height: 44px; }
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
    .does > .btn, .does :global(:is(.add, .adds) > .btn) { min-height: 44px; }
    h3 { flex-wrap: wrap; row-gap: 4px; }
    h3 .gacts { flex-basis: 100%; margin-left: 0; }
    .pins input { flex-basis: 100%; }
    .selbar { bottom: var(--bottom, 44px); width: calc(100vw - 16px); }
    .selbar .btn { min-height: 44px; }
    .picking { padding-bottom: 150px; }
  }
</style>

<script module lang="ts">
  import { gate } from "$lib/shell/keep.svelte";
  import { twoPages } from "$lib/shell/split.svelte";
  gate(); // before the first page is built
  twoPages();
</script>

<script lang="ts">
  import Idle from "$lib/idle/Idle.svelte"; // first: its listeners come before all others on the window
  import { close as wake, open as slow } from "$lib/idle/away.svelte";
  import { dragScroll } from "$lib/ui/dragscroll";
  import { glides } from "$lib/ui/glides";
  import { cutNames } from "$lib/viz/tip";
  import { frames } from "$lib/ui/frame";
  import DatePop from "$lib/ui/DatePop.svelte";
  import AtNames from "$lib/life/AtNames.svelte";
  import "../app.css";
  import "$lib/look/look.css";
  import { page, navigating } from "$app/state";
  import { goto, afterNavigate, onNavigate, preloadCode } from "$app/navigation";
  import { tick, untrack } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import { pop } from "$lib/ui/pop";
  import { centre, ink, measure, type Pill } from "$lib/shell/ink";
  import { makesRoom } from "$lib/shell/room";
  import PageTabs from "$lib/ui/PageTabs.svelte";
  import { onPhone, phone } from "$lib/phone";
  import More from "$lib/shell/More.svelte";
  import { icon } from "$lib/shell/icons";
  import { passes } from "$lib/shell/strips";
  import { BAR, barAway, keyboardCame } from "$lib/shell/bar-logic";
  import { onBack } from "$lib/ui/back";
  import { covered, flipScheme, readyLook, reveal, schemeIsDark, theme } from "$lib/theme.svelte";
  import { facesOf } from "$lib/look/font-logic";
  import { dress, idNow, kindNow, prepare, wall } from "$lib/look/wall.svelte";
  import { isFlat } from "$lib/look/wall-logic";
  import { lenses } from "$lib/look/lens";
  import Backdrop from "$lib/look/Backdrop.svelte";
  import { swap, type Fx } from "$lib/motion";
  import { notePage, readyPage } from "$lib/shell/ready";
  import { readAhead, watchNames } from "$lib/ahead";
  import { loadCovers } from "$lib/media/covers.svelte";
  import { readyPhotos } from "$lib/media/library";
  import { countUp } from "$lib/count";
  import { AREAS, PAGES, areaOf, leadsTo, startOf, subIndex, titleOf } from "$lib/nav";
  import { nowAt, tabsNow } from "$lib/moved";
  import { prefs } from "$lib/prefs.svelte";
  import { isOff } from "$lib/prefs-logic";
  import { addItem } from "$lib/plan";
  import { firstLaunch } from "$lib/overview/setup";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import { areaOfIcon } from "$lib/icons/logic";
  import Search from "$lib/shell/Search.svelte";
  import { warmUp } from "$lib/warm";
  import { clearFind } from "$lib/shell/find";
  import { newDay, stay, typed, words } from "$lib/shell/typed";
  import { Kept as Page, living } from "$lib/shell/keep.svelte";
  import { mayClose } from "$lib/shell/closing";
  import { turnTo } from "$lib/shell/keep-logic";
  import { openEdit } from "$lib/mind/autosave";
  import Kept from "$lib/shell/Kept.svelte";
  import TwoPages from "$lib/shell/TwoPages.svelte";
  import SplitTabs from "$lib/shell/SplitTabs.svelte";
  import { ownOf } from "$lib/shell/routes";
  import { routed, split } from "$lib/shell/split.svelte";
  import { elementAt, spotOf } from "$lib/shell/half-place";
  import WayBack from "$lib/shell/WayBack.svelte";
  import { fill, whole } from "$lib/shell/whole.svelte";
  import { toFirst } from "$lib/shell/first.svelte";
  import { watchTyping } from "$lib/typing/watch";
  import WordMenu from "$lib/typing/WordMenu.svelte";
  import { jarvis } from "$lib/mind/jarvis.svelte";
  import { everywhere } from "$lib/mind/find.svelte";
  import FocusPill from "$lib/shell/FocusPill.svelte";
  import NowSmall from "$lib/media/NowSmall.svelte";
  import CoverPicker from "$lib/media/CoverPicker.svelte";
  import UndoBar from "$lib/shell/UndoBar.svelte";
  import Bell from "$lib/shell/Bell.svelte";
  import { initDelight } from "$lib/delight";
  import { watchGrow } from "$lib/shell/grow";
  import { areasNow, followReview, offNow } from "$lib/media/review.svelte";
  import { tutorial } from "$lib/tutorial/tutorial.svelte";
  import { focus, music } from "$lib/focus.svelte";
  import { countVisit, readVisits } from "$lib/overview/visits";
  import TypedLine from "$lib/ui/TypedLine.svelte";
  import { Draft } from "$lib/lists.svelte";
  import { ymd } from "$lib/plan-logic";
  import Morning from "$lib/overview/Morning.svelte";
  import { morning } from "$lib/overview/morning-state.svelte";
  import { mayOpen } from "$lib/overview/morning-logic";
  import Opening from "$lib/shell/Opening.svelte";
  import { beginSetup, setup } from "$lib/setup/state.svelte";
  import { knows } from "$lib/setup/setup-logic";
  import { mayGreet } from "$lib/shell/opening-logic";
  import { endOpening, opened, opening, startOpening } from "$lib/shell/opens.svelte";

  let { children } = $props();
  const win = getCurrentWindow();
  // The desktop app has a window of its own: buttons and a drag area. A browser, or the phone's web app, has neither.
  const desk = isTauri();
  const path = $derived(page.url.pathname);
  const area = $derived(areaOf(path));
  const shownAreas = $derived(areasNow());
  const tabsOf = $derived(shownAreas.find((a) => a.id === area?.id)?.subs ?? area?.subs ?? []);
  const tabbed = $derived(tabsOf.length > 1); // a name with one page has no row of tabs
  const isOn = (href: string) => path === href || path.startsWith(href + "/");

  // The tab each name was left on, so it opens there again, also after a restart.
  const last: Record<string, string> = $state((() => {
    try { return JSON.parse(localStorage.getItem("nav.tabs") ?? "null") ?? tabsNow(JSON.parse(localStorage.getItem("nav.last") ?? "{}"), (p) => areaOf(p)?.id); } catch { return {}; }
  })());
  /** The page of each name that was left in this visit: one with no tab too, such as the vision board. */
  const spots: Record<string, string> = $state({});
  $effect(() => {
    if (!area || tutorial.on) return; // the tutorial goes past every page
    spots[area.id] = path;
    const href = area.subs[subIndex(area, path)]?.href;
    if (!href || last[area.id] === href) return;
    last[area.id] = href;
    localStorage.setItem("nav.tabs", JSON.stringify(last));
  });
  /** Where a name leads: the page it was left on, and from the open name back to its first tab. */
  const opens = (a: (typeof AREAS)[number]) => (area?.id === a.id ? startOf(a) : leadsTo(a, spots[a.id], last[a.id], (p) => isOff(AREAS, offNow(), p)));

  // The phone's bottom bar. A hidden name goes.
  const barTabs = $derived(BAR.flatMap((id) => shownAreas.filter((a) => a.id === id)));

  // Menus: search, + New, the sub-page popover under an area, and the phone's More sheet.
  let searchAt = $state<HTMLElement>(); // where the Search button stands
  let menu = $state<"" | "search" | "new" | "bell" | "more">("");
  let kept = $state(""); // the page the search bar came along to with a hit: there it stays open
  $effect(() => { if (menu !== "search") kept = ""; });
  const lit = $derived((menu !== "more" && barTabs.find((a) => a.id === area?.id)?.id) || "more");
  $effect(() => (menu ? onBack(() => (menu = "")) : undefined)); // Android's Back closes it first
  let peek = $state(""); // the area whose sub-pages show under it
  let peekTimer: ReturnType<typeof setTimeout>;
  function hover(id: string, buttons = 0) {
    clearTimeout(peekTimer);
    if (buttons) return; // a selection dragged over the bar opens nothing
    peekTimer = setTimeout(() => (peek = id), peek ? 0 : 160); // a short wait, so passing over the bar opens nothing
  }
  function leave() {
    clearTimeout(peekTimer);
    peekTimer = setTimeout(() => (peek = ""), 140);
  }

  // Page swap: only the page pane moves (app.css). Within an area it uses the area's own move, from the
  // tab you go to; between areas the accent spills from the area tab. SvelteKit renders once the old page has started to fade.
  // Settings > Appearance > Menu. A phone always has the bottom bar.
  const side = $derived(prefs.menu === "side" && !phone.current);
  let swapping = 0; // swaps whose page has not rendered yet
  let bar = $state<HTMLElement>();
  onNavigate((nav) => {
    if (split.quiet) { if (main && nav.from) scrolledTo.set(nav.from.url.pathname, main.scrollTop); return; } // it takes over the page of a half
    endOpening();
    document.documentElement.dataset.nav = ""; // the .rise entrance played when the window opened; not again
    const underSheet = menu === "more"; // the sheet slides away and uncovers the new page: no other move
    if (menu !== "search" || kept !== (nav.to?.url.pathname.replace(/\/$/, "") || "/")) menu = "";
    clearTimeout(peekTimer); // a quick press comes before the list under the tab: it would open over the new page
    peek = "";
    // The same page needs no swap, unless one is pending: that older page would render after this one.
    if (nav.willUnload || !nav.to || ((underSheet || nav.from?.url.pathname === nav.to.url.pathname) && !swapping)) return;
    const fromPath = nav.from?.url.pathname ?? "/", toPath = nav.to.url.pathname;
    const a = areaOf(fromPath), b = areaOf(toPath);
    if (a?.one && a === b && !swapping) { if (main) scrolledTo.set(fromPath, main.scrollTop); return; } // one page: it moves its own views
    let fx: Fx = "fade", back = false, tab: Element | null | undefined;
    // The one that shows: the top bar and the phone's bar name their areas, the sidebar only its pages.
    const shown = (q: string) => [...(bar?.querySelectorAll<HTMLElement>(q) ?? [])].find((e) => e.offsetWidth);
    if (b && a === b && subIndex(b, toPath) === subIndex(a, fromPath)) {
      fx = "fade"; // a tab inside the page, like Notes and Lists: the top bar stays put
    } else if (b && a === b) {
      fx = b.fx;
      back = subIndex(b, toPath) < subIndex(a, fromPath);
      tab = shown(`[data-sub="${b.subs[subIndex(b, toPath)]?.href}"]`);
    } else if (b) {
      fx = "area";
      tab = shown(`[data-area="${b.id}"]`) ?? shown(`[data-sub="${b.subs[Math.max(0, subIndex(b, toPath))].href}"]`) ?? shown(".morebtn");
    }
    if (split.on && fx === "area") fx = "fade"; // the accent would run over the other half too
    const rect = tab?.getBoundingClientRect();
    if (main) { notePage(fromPath, main); scrolledTo.set(fromPath, main.scrollTop); }
    const ready = Promise.race([readyPage(toPath), new Promise((r) => setTimeout(r, 80))]); // counted from the press: a picture not ready by then follows in the move
    const fold = nav.type === "popstate"; // Back goes into the card that opened the page; a tab does not
    const from = rect ? { back, fold, ready, rect, x: rect.left + rect.width / 2, y: rect.top + rect.height / 2 } : { back, fold, ready };
    swapping++;
    return new Promise<void>((resolve) => swap(() => { swapping--; resolve(); return nav.complete.catch(() => {}); }, fx, from));
  });
  // .main is the scroller and SvelteKit only resets the window's scroll. Each page stands where it was left, also from tab to tab of one
  // page, such as Photos and Albums. With a place in the address it starts at the top.
  let main = $state<HTMLElement>();
  const scrolledTo = split.scrolls; // a page's address > how far it was scrolled when it was left
  afterNavigate((n) => {
    if (split.quiet) return;
    const to = n.to?.url.pathname ?? "", again = n.type === "popstate" || (n.from?.url?.pathname !== to && !n.to?.url.search && !n.to?.url.hash);
    const down = again ? (scrolledTo.get(to) ?? 0) : 0;
    main?.scrollTo(0, down);
    if (down && areaOf(to)?.one) { // its view is built only now, over some pictures
      let n = 40;
      const again = () => { if (!main || nowAt !== to || Math.abs(main.scrollTop - down) < 2 || !n--) return; main.scrollTo(0, down); requestAnimationFrame(again); };
      const nowAt = location.pathname; requestAnimationFrame(again);
    }
    away = false;
    clearFind();
    if (n.type !== "enter" && !tutorial.on) countVisit(to); // the page opened at launch is not a visit, nor is a page of the tutorial
    if (byKey && document.activeElement === document.body) main?.focus({ preventScroll: true }); // opened with a key: Tab goes on in the page, not from the top of the bar
  });

  // The phone's bar hides while a page scrolls down, and while a text field outside it has the keyboard.
  let away = $state(false);
  let typing = $state(false);
  const scrolls = new WeakMap<Element, number>(); // where each scroller was at the last move that counted
  function scrolled(e: Event) {
    const el = e.target as Element;
    const to = Math.min(el.scrollTop, el.scrollHeight - el.clientHeight); // the bounce at the end is not a move up
    const hide = barAway(scrolls.get(el) ?? 0, to);
    if (hide === undefined) return;
    scrolls.set(el, to);
    away = hide;
  }
  $effect(() => {
    const el = main;
    el?.addEventListener("scroll", scrolled, { capture: true, passive: true });
    return () => el?.removeEventListener("scroll", scrolled, { capture: true });
  });
  const TEXT = "textarea, [contenteditable='true'], input:not([type=checkbox], [type=radio], [type=range], [type=button], [type=submit], [type=file], [type=color], [readonly])";
  const isField = (e: Element | null) => !!e?.matches?.(TEXT) && !bar?.contains(e);
  // Android's Back puts the keyboard away and leaves the field focused, so the window's height tells too.
  let tall = window.innerHeight;
  function resized() {
    place();
    const came = keyboardCame(tall, window.innerHeight);
    tall = window.innerHeight;
    if (came !== undefined) typing = came && isField(document.activeElement);
  }

  // Each menu has one pill that runs to the current tab (lib/shell/ink.ts).
  let areas = $state<HTMLElement>();
  let tabs = $state<HTMLElement>();
  let areaPill = $state.raw<Pill>();
  let tabPill = $state.raw<Pill>();
  let rail = $state<HTMLElement>(); // the sidebar's list
  let railPill = $state.raw<Pill>();
  function place() {
    centre(areas); // a row that does not fit shows the open page's tab
    areaPill = measure(areas);
    tabPill = measure(tabs);
    inRail();
    railPill = measure(rail, true);
  }
  /** The open page's line in the middle of the sidebar, when it is not in view. A line you see and press stays under the hand. */
  function inRail() {
    const el = rail?.querySelector<HTMLElement>(".tab.on");
    if (!rail || !el) return;
    const b = rail.getBoundingClientRect(), e = el.getBoundingClientRect();
    if (e.top < b.top || e.bottom > b.bottom) rail.scrollTop += e.top - b.top - (b.height - e.height) / 2;
  }
  $effect(() => { path; rail; lit; phone.current; requestAnimationFrame(place); });
  $effect(() => { document.fonts.ready.then(place); }); // the web font moves the tabs a few pixels
  // The tab rows change width when the focus pill takes the place of "Life OS", or the window resizes:
  // the pills are measured again then, without a run.
  $effect(() => {
    const ro = new ResizeObserver(() => place());
    if (areas) ro.observe(areas);
    if (tabs) ro.observe(tabs);
    if (rail) ro.observe(rail);
    return () => ro.disconnect();
  });
  let song = $state(false); // the small cover of what plays stands beside Search
  // Focus starts or stops, its sound does, which the small clock shows, a song begins, or a name is hidden or shown: the names of the top bar glide to their new places (lib/shell/room.ts).
  const clock = $derived((focus.running ? (music.playing ? 2 : 1) : 0) + (song ? 4 : 0) + shownAreas.map((a) => a.id).join());
  let makeRoom: ReturnType<typeof makesRoom> | undefined;
  $effect.pre(() => { clock; makeRoom = untrack(() => (bar ? makesRoom(bar) : undefined)); });
  $effect(() => { clock; untrack(() => makeRoom?.(place)); });
  $effect(() => (main ? countUp(main) : undefined)); // big numbers count up
  /** The page a click on a notice asked for, "" when the window was simply opened. Asked once, before the window shows. */
  let asked: Promise<string> | undefined;
  const askedPage = () => (asked ??= invoke<string>("pill_page").catch(() => ""));
  // The window starts hidden; show it once the themed page has painted in its own letters: a late font moved every tab.
  let up: (v?: unknown) => void;
  const shown = new Promise((r) => (up = r)); // the opening counts from here
  $effect(() => {
    const fonts = Promise.all([...facesOf(prefs.font), "400 16px 'Instrument Serif'", "italic 400 16px 'Instrument Serif'"].map((f) => document.fonts.load(f, "a0"))); // "0": the figures are in a file of their own
    const other = opening.at ? askedPage() : undefined; // a page a notice asked for comes without the greeting
    Promise.race([Promise.all([fonts, other, prepare(schemeIsDark())]), new Promise((r) => setTimeout(r, isFlat(idNow()) ? 250 : 900))]).catch(() => {}).then(() => requestAnimationFrame(() => (desk ? invoke("window_show") : Promise.resolve()).catch(() => {}).then(up)));
  });
  // Glass is always on. "mica": Windows 11 also shows the desktop behind it. Only for who had Glass on before there were wallpapers, and only
  // behind a flat ground: a wallpaper covers the whole window.
  // Mica stays behind the window (glass.rs), so a switch is one crossfade of the page.
  let glassStands = false; // the first look comes without a fade
  $effect(() => {
    const on = prefs.glass && isFlat(idNow()), dark = schemeIsDark(), el = document.documentElement;
    covered().then(() => on === (prefs.glass && isFlat(idNow())) && dark === schemeIsDark() ? invoke<boolean>("window_glass", { on, dark }) : undefined).then(async (mica) => {
      if (mica === undefined || (prefs.glass && isFlat(idNow())) !== on) return;
      const look = mica ? "mica" : "on", first = !glassStands;
      glassStands = true;
      if (on) try { localStorage.setItem("glass.mica", mica ? "1" : "0"); } catch {} // app.html starts with it
      if (look === el.dataset.glass) return;
      const set = () => { el.dataset.glass = look; };
      if (first || !isFlat(idNow())) set(); else await reveal(set); // behind a wallpaper nobody sees it
      ownColour();
    }).catch(() => {});
  });
  /** Any CSS colour, `var(--x)` too, as sRGB bytes: a canvas turns oklch and color-mix into plain numbers. */
  function rgbOf(css: string): [number, number, number] | undefined {
    const probe = document.createElement("i");
    probe.style.color = css;
    document.body.append(probe);
    const c = document.createElement("canvas").getContext("2d");
    if (c) { c.fillStyle = getComputedStyle(probe).color; c.fillRect(0, 0, 1, 1); }
    probe.remove();
    const d = c?.getImageData(0, 0, 1, 1).data;
    return d ? [d[0], d[1], d[2]] : undefined;
  }
  const hex = (c: [number, number, number] | undefined) => (c ? "#" + c.map((n) => n.toString(16).padStart(2, "0")).join("") : undefined);
  $effect(() => { if (path !== "/") wall.back = false; }); // the way back to Wallpapers stands on the page it opened only
  $effect.pre(dress); // the wallpaper and the glass on it (look/wall.svelte.ts)
  $effect(() => { document.documentElement.dataset.area = areaOfIcon(path); }); // for the soft colour of each area, by the address: Shopping keeps its own under Money (app.css)
  $effect(() => lenses(kindNow() === "liquid" && !isFlat(idNow())));
  $effect(() => watchTyping()); // autocorrect and the spell checker's words
  $effect(followReview); // what waits in Photos, Review: its tab is there only then
  initDelight();
  watchGrow();
  // Settings > Text size: the web view's zoom, so text, buttons and gaps grow together.
  // The smallest window grows with it, as far as the screen goes, so no text is cut (src-tauri/src/place.rs).
  $effect(() => {
    const z = prefs.size;
    getCurrentWebview().setZoom(z).catch(() => {});
    if (desk) invoke("window_text", { size: z }).catch(() => {});
  });
  // The web view's own colour, under the page: any pixel the page does not cover (an edge when maximised) matches it.
  // Never the window's: Windows would lay it over the Mica of a later Glass. A see-through page keeps no colour at all.
  function ownColour() {
    const c = document.documentElement.dataset.glass === "mica" ? undefined : rgbOf(getComputedStyle(document.body).backgroundColor);
    if (c) getCurrentWebview().setBackgroundColor([...c, 255]).catch(() => {});
  }
  $effect(() => {
    theme.palette; schemeIsDark(); // follow palette, and light or dark
    requestAnimationFrame(() => {
      document.querySelector("meta[name=theme-color]")?.setAttribute("content", hex(rgbOf("var(--bg)")) ?? ""); // the phone's status bar
      ownColour();
    });
  });
  // The pill (volume, devices, dictation) is drawn by the background process: it reads these colours from settings each time it shows.
  $effect(() => {
    theme.palette; const dark = schemeIsDark();
    requestAnimationFrame(() => {
      const pill = {
        top: hex(rgbOf(dark ? "var(--accent)" : "color-mix(in srgb, var(--accent) 72%, #000)")),
        bottom: hex(rgbOf(dark ? "color-mix(in srgb, var(--accent) 82%, #000)" : "color-mix(in srgb, var(--accent) 48%, #000)")),
        ink: hex(rgbOf("var(--accent-ink)")), halo: hex(rgbOf("var(--accent)")),
      };
      const text = JSON.stringify(pill);
      if (!pill.top || localStorage.getItem("lifeos.pill") === text) return; // unchanged: no write
      invoke("settings_set", { key: "pill", value: pill }).then(() => localStorage.setItem("lifeos.pill", text), () => {});
    });
  });
  /** Work that can wait starts after the opening, so the greeting glides without a stop. */
  const later = (run: () => () => void) => { let stop: (() => void) | undefined, gone = false; opened().then(() => { if (!gone) stop = run(); }); return () => { gone = true; stop?.(); }; };
  $effect(() => later(warmUp)); // first-run animation costs, paid while idle (Settings > Appearance)

  // Once the window is up and idle, load the code of every page that is on, one by one, so a first visit does not wait for it.
  // The pages opened most go first. A page that is switched on later comes then.
  const pageOn = (href: string) => !isOff(AREAS, offNow(), href);
  const made = new Set<string>();
  let idle = $state(false), making = false;
  function makeNext() {
    const v = readVisits();
    const href = PAGES.filter((p) => !p.part && !made.has(p.href) && pageOn(p.href)).map((p) => p.href).sort((a, b) => (v[b] ?? 0) - (v[a] ?? 0))[0];
    making = idle && !!href;
    if (!making) return;
    made.add(href);
    preloadCode(href).then(() => readyPage(href, 8)).catch(() => {}).finally(() => requestIdleCallback(makeNext, { timeout: 400 }));
  }
  $effect(() => later(() => {
    const t = setTimeout(() => {
      if (["/media/watch", "/media/read", "/media/games", "/wellbeing/meals"].some(pageOn)) loadCovers();
      requestIdleCallback(() => { if (pageOn("/photos")) readyPhotos(); }, { timeout: 2000 });
      idle = true;
    }, 1200);
    return () => { idle = false; clearTimeout(t); };
  }));
  $effect(() => { prefs.hidden; if (!idle || making) return; const t = setTimeout(makeNext, 900); return () => clearTimeout(t); }); // a page shown again: after its name has come

  // First launch (nothing saved, Start here never shown): open the setup steps. The Start page sets the flag.
  const first = firstLaunch(localStorage.getItem("start.seen") !== null, localStorage.getItem("palette") !== null || knows(Object.fromEntries(prefs.saved.map((k) => [k, 1]))));
  // On the laptop the questions come first (lib/setup), and the greeting after them.
  const asks = beginSetup(first, desk && !phone.current);
  $effect(() => { if (first && !asks) goto("/settings/start", { replaceState: true }); });

  // A click on the pill asks for a page or the bell: when the window opens for it, and when it is open already.
  // It comes before the morning page. When the window opens for it, the morning page waits for the next time.
  $effect(() => {
    if (!desk) return;
    const go = async (start = false) => {
      const to = await (start ? askedPage() : invoke<string>("pill_page").catch(() => ""));
      if (to) { endOpening(); wake(); } // the page he asked for comes through
      if (to && morning.open) { morning.open = false; if (start) localStorage.removeItem("morning.seen"); }
      if (to === "bell") menu = "bell"; else if (PAGES.some((p) => p.href === nowAt(to).replace(/\?[^#]*/, ""))) goto(nowAt(to));
    };
    go(true);
    const off = win.listen("go", () => go());
    return () => { off.then((f) => f()); };
  });

  // The window closes, by whatever way: Rust waits until every typed word is in its file (closing.rs). A browser hears it only from e2e.mjs.
  $effect(() => {
    const off = win.listen<number>("closing", async ({ payload: turn }) => invoke("window_closing", { turn, go: await mayClose() }));
    return () => { off.then((f) => f()); };
  });

  // The morning page: decided once, when the window opens, so it is there with the first frame.
  if (mayOpen({ now: new Date(), seen: localStorage.getItem("morning.seen"), path: location.pathname, search: location.search, on: prefs.morning, first: first || asks })) {
    localStorage.setItem("morning.seen", ymd(new Date()));
    morning.open = true;
  }
  // One opening: the greeting glides to Overview, or to the morning page on the days that one opens by itself.
  if (mayGreet({ desk, phone: phone.current, path: location.pathname, search: location.search, first: first || asks })) startOpening();

  // A new day: every page looks at its files again, as when the window is back in front. One that waits does it when it is opened.
  $effect(() => newDay(() => window.dispatchEvent(new Event("focus"))));

  // The pages that were left wait behind the one that shows, as they are (lib/shell/keep.svelte.ts): on the laptop all of them, 32 took
  // 21 MB. A phone holds the last eight.
  const MOST = onPhone() ? 8 : 99;
  const shut = (id: string) => !id || AREAS.some((a) => a.subs.some((s) => s.shut && s.href === id)); // behind the PIN, or no page at all
  const id = $derived(routed());
  const half = (p: Page) => p.holds(words) || openEdit((on) => on === p); // typed words that nobody saved yet
  let held: Page[] = living.pages, gone: Page[] = [];
  const pages = $derived.by(() => {
    const at = id, two = split.at?.route.id, soon = split.soon?.route.id, both = split.on;
    return untrack(() => {
      const turn = (list: Page[], to: string) => turnTo(list, to, () => Object.assign(new Page(to, shut(to)), { own: ownOf(to) }), { most: MOST, shut: (p) => p.never && !(both && (p.id === two || p.id === at)), words: half });
      const next = turn([soon, two].reduce((list, p) => (p && p !== at ? turn(list, p) : list), held), at); // the second page (split.svelte.ts), then the one of the router
      gone = held.filter((p) => !next.includes(p));
      for (const p of gone) p.gone = true;
      return (held = living.pages = next);
    });
  });
  // Before a part of the new page is built or measured, the old one is out of the document.
  $effect.pre(() => {
    const now = pages.find((p) => p.id === id), two = split.on ? pages.find((p) => p.id === split.at?.route.id) : undefined, soon = split.soon && pages.find((p) => p.id === split.soon?.route.id);
    untrack(() => {
      for (const p of [...gone.splice(0), ...pages]) if (p !== now && p !== two && p !== soon) p.hide();
      split.shown(now, two, soon);
      if (!now || !main) return;
      now.show(main);
    });
  });

  $effect(() => { if (whole.on && (tutorial.on || phone.current)) fill(false); }); // both need the menu

  let maxed = $state(false);
  $effect(() => {
    const sync = () => win.isMaximized().then((m) => (maxed = m)).catch(() => {});
    sync();
    const off = win.onResized(sync);
    return () => { off.then((f) => f()); };
  });

  // + New: pages with a create form open it (`?new`, see $lib/shell/new.svelte.ts). To-do is a one-line form in the menu.
  const NEWS = [
    { label: "New goal", href: "/plan#goals" },
    { label: "New to-do", href: "/plan", todo: true },
    { label: "New habit", href: "/overview/habits" },
    { label: "New project", href: "/plan#projects" },
    { label: "New trip", href: "/plan/travel" },
    { label: "New note", href: "/notes" },
    { label: "New journal entry", href: "/journal" },
    { label: "Start a workout", href: "/fitness" },
  ];
  const news = $derived(NEWS.filter((n) => !isOff(AREAS, prefs.hidden, n.href)));
  // A fresh ?new value each time, so asking twice on the same page still opens the form.
  const make = (href: string) => { menu = ""; const [page, place] = href.split("#"); goto(`${page}?new=${Date.now()}${place ? `#${place}` : ""}`); };

  let newBtn = $state<HTMLElement>();
  let newMenu = $state<HTMLElement>();
  let quick = $state(false); // the to-do line shows
  const todo = new Draft();
  let todoErr = $state("");
  const closeNew = () => { menu = ""; quick = false; newBtn?.focus(); };
  // Opening the menu puts focus on its first item, or on a to-do that was not added yet; closing it any other way leaves focus where it is.
  $effect(() => {
    if (menu !== "new") { quick = false; todoErr = ""; }
    else if (untrack(() => todo.text.trim())) quick = true;
    else tick().then(() => newMenu?.querySelector<HTMLElement>("[role=menuitem]")?.focus());
  });
  function menuKeys(e: KeyboardEvent) {
    if (e.key !== "Escape" && (e.target as HTMLElement).closest(".quick")) return; // these keys are the field's and its buttons'
    const items = [...(newMenu?.querySelectorAll<HTMLElement>("[role=menuitem]") ?? [])];
    const i = items.indexOf(document.activeElement as HTMLElement);
    const to = e.key === "ArrowDown" ? (i + 1) % items.length : e.key === "ArrowUp" ? (i <= 0 ? items.length - 1 : i - 1) : e.key === "Home" ? 0 : e.key === "End" ? items.length - 1 : -1;
    if (to >= 0) { e.preventDefault(); items[to]?.focus(); }
    else if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); quick ? ((quick = false), tick().then(() => newMenu?.querySelector<HTMLElement>("[role=menuitem]")?.focus())) : closeNew(); }
    else if (e.key === "Tab") menu = "";
  }
  async function addTodo(e: SubmitEvent) {
    e.preventDefault();
    const { text: was, off } = todo;
    if (!was.trim()) return;
    const { text, date } = todo.send(); // empty at once, so a second Enter cannot add it twice
    try {
      await addItem("todo.md", text, date);
      todoErr = "";
      menu = "";
      window.dispatchEvent(new Event("focus")); // open pages read their file again
    } catch (err) { todo.text = was; todo.off = off; todoErr = String(err); }
  }

  // Browser keys the app does not use: find, print, source, save, reload, zoom, find next. Devtools stay in a dev build.
  const BROWSER = /^(ctrl\+[pusrg]|ctrl\+shift\+[rpgi+]|ctrl\+[=+\-0]|f3|f5|f7|shift\+f3|shift\+f5|f12)$/;
  $effect(() => { if (everywhere.asked) menu = "search"; }); // "Look everywhere" on a page of Notes
  function keys(e: KeyboardEvent) {
    if (morning.open) return; // the morning page has its own keys
    byKey = true;
    const k = e.key.toLowerCase(), combo = `${e.ctrlKey ? "ctrl+" : ""}${e.shiftKey ? "shift+" : ""}${k}`;
    if (combo === "f11") { e.preventDefault(); if (desk && !e.repeat && !tutorial.on && !phone.current) fill(); }
    else if (e.ctrlKey && !e.shiftKey && k === "f") { e.preventDefault(); menu = "search"; } // the app's own find
    else if (e.ctrlKey && k === ",") { e.preventDefault(); goto("/settings"); }
    else if (e.ctrlKey && !e.shiftKey && k === "j") { e.preventDefault(); menu = ""; jarvis.ask++; goto("/jarvis"); } // Jarvis from anywhere
    else if (e.ctrlKey && k === "k") { e.preventDefault(); menu = menu === "search" ? "" : "search"; }
    else if (e.key === "Escape" && !e.defaultPrevented && !document.activeElement?.closest("[aria-modal=true]")) { if (menu) e.preventDefault(); menu = ""; clearFind(); } // prevented: one Escape closes one thing (ui/back.ts)
    else if (BROWSER.test(combo) && !(import.meta.env.DEV && /i|f12/.test(k))) e.preventDefault();
    // With nothing focused the browser has no box to scroll: these keys go to the page.
    else if (document.activeElement === document.body && /^(page(up|down)|home|end| |arrow(up|down))$/.test(combo) && !e.altKey && !e.metaKey) main?.focus({ preventScroll: true });
  }
  let byKey = false; // the last thing pressed was a key
  // Ctrl + wheel zooms the page in a browser. A listener on the window, because Svelte's wheel handlers are passive.
  $effect(() => {
    const stop = (e: WheelEvent) => e.ctrlKey && e.preventDefault();
    window.addEventListener("wheel", stop, { passive: false });
    return () => window.removeEventListener("wheel", stop);
  });
  // A desktop app has no tabs or new windows: a Ctrl, Shift or middle click on an in-app link opens it here, like a plain click.
  $effect(() => {
    const open = (e: MouseEvent) => {
      const a = (e.target as Element | null)?.closest?.("a[href]") as HTMLAnchorElement | null;
      if (!a || a.target === "_blank" || a.origin !== location.origin) return;
      if (e.type === "click" && !(e.ctrlKey || e.shiftKey || e.metaKey)) return;
      if (e.type === "auxclick" && e.button !== 1) return;
      e.preventDefault();
      goto(a.pathname + a.search + a.hash);
    };
    window.addEventListener("click", open, true);
    window.addEventListener("auxclick", open, true);
    return () => { window.removeEventListener("click", open, true); window.removeEventListener("auxclick", open, true); };
  });
  function outside(e: PointerEvent) {
    if (menu && !kept && !(e.target as Element).closest(".menu-at, .palette, .morebtn, .more")) menu = "";
  }
  // A name opens when the mouse lets it go. The press only makes its page ready, as resting on it does: when it is held, or pulled away, it
  // goes to a half (shell/TwoPages.svelte) and opens nothing.
  const TABS = "a[data-area], a[data-sub]";
  const open = () => (split.on ? path : location.pathname); // with two pages, the one of the active half
  // While a page is built a click on it lands on its room, not on what is under it. The menu is live and takes its own.
  const bare = (t: EventTarget | null) => t === document.documentElement || !!(t as Element | null)?.matches?.(".shell, .room");
  let downOn: HTMLAnchorElement | undefined; // the name that was pressed
  // A drag from a text box onto the bar is also a click on the shell: only a press that was bare too is replayed.
  let downBare = false;
  // That press came before the new page stood: a button there now is not the one it was meant for, except in the bars.
  let downEarly = false;
  const tabAt = (x: number, y: number) => [...document.querySelectorAll<HTMLAnchorElement>(TABS)].find((a) => { const r = a.getBoundingClientRect(); return x >= r.left && x < r.right && y >= r.top && y < r.bottom; });
  /** A page that waits in memory has everything. */
  function makeReady(to: string) {
    if (to === path || pages.some((p) => p.id === to)) return;
    preloadCode(to).catch(() => {});
    readyPage(to);
    readAhead(to);
  }
  $effect(() => watchNames(TABS, makeReady)); // the pointer or the focus rests on a name
  function press(e: PointerEvent) {
    byKey = false;
    downOn = undefined;
    downBare = !!bare(e.target);
    downEarly = !!navigating.to;
    if (e.button !== 0 || e.pointerType !== "mouse" || e.ctrlKey || e.shiftKey || e.altKey || e.metaKey) return;
    // During a change of the colours the window takes no hits, so a name is found by its box. A press anywhere else ends the animation.
    const { x, y } = spotOf(e), now = document.activeViewTransition;
    downOn = (e.target as Element).closest?.<HTMLAnchorElement>(TABS) ?? (downBare ? tabAt(x, y) : undefined);
    if (!downOn) { if (downBare && now && bare(elementAt(x, y))) now.skipTransition(); return; }
    makeReady(downOn.pathname);
    if (holds(downOn)) e.preventDefault(); // or the press moves the focus to the tab
  }
  // Lists, Work and Sunday reset: their lit tab leads to a sister page. Typed text holds that too.
  const spot = (p: string) => { const a = areaOf(p); return a && `${a.id} ${subIndex(a, p)}`; };
  const holds = (a: HTMLAnchorElement) => !!a.closest(".chrome") && a.pathname !== open() && !!spot(a.pathname) && spot(a.pathname) === spot(open()) && stay();
  let fresh: HTMLAnchorElement | undefined; // the name that the last click opened: the second half of a double click does nothing more
  /** A name was clicked. On the page that is open already it closes what is open there. */
  function goes(a: HTMLAnchorElement) {
    const going = navigating.to?.url.pathname; // a click back to the page that is being left must still go
    if (a.pathname === (going ?? open())) { if (!going) toFirst(); }
    else if (!holds(a)) { fresh = a; goto(a.href); } // not the plain link: SvelteKit draws a frame first, and ignores a click on the address the window is still on
  }
  function pressed(e: MouseEvent) {
    const took = split.took && !!e.detail; // the end of a hold or a pull, not a key
    split.took = false;
    const a = (e.target as Element).closest<HTMLAnchorElement>("a[href]");
    if (!took && (e.button !== 0 || e.ctrlKey || e.shiftKey || e.altKey || e.metaKey || !a?.closest(".chrome") || a.search)) return;
    e.preventDefault();
    e.stopPropagation();
    const twice = e.detail > 1 && a === fresh;
    fresh = undefined;
    if (!took && !twice) goes(a!);
  }
  // While a change of the colours takes its pictures (about 20 ms) Chromium sends clicks to <html>, not the link.
  // Replay such a click on the link, unless a newer click came first.
  let clicks = 0;
  function lost(e: MouseEvent) {
    const n = ++clicks, { x, y } = spotOf(e);
    if (!bare(e.target)) return;
    if (downOn) return void (tabAt(x, y) === downOn && goes(downOn));
    if (!downBare) return;
    // A swap can run longer than two frames: look again until the link is there. In time, not frames: 60 frames are half a second at 120 Hz.
    const till = performance.now() + 1500;
    const replay = () => {
      if (n !== clicks) return;
      const at = elementAt(x, y);
      if (bare(at) && performance.now() < till) return void requestAnimationFrame(replay);
      const hit = at?.closest<HTMLElement>("a[href], button, label, input, textarea, select, summary, [role=button]");
      if (hit instanceof HTMLAnchorElement) goto(hit.href);
      else if (hit && (!downEarly || hit.closest(".chrome, .guide"))) { hit.focus({ preventScroll: true }); hit.click(); }
    };
    requestAnimationFrame(() => requestAnimationFrame(replay));
  }

  $effect(cutNames);
  $effect(frames);
  $effect(glides);
  $effect(() => dragScroll(() => (phone.current || side ? 0 : (bar?.getBoundingClientRect().bottom ?? 0))));
  const flipTo = $derived(schemeIsDark() ? "light" : "dark");
</script>

<svelte:head><title>{titleOf(path)}</title></svelte:head>
<!-- No dragging of images and links out. The right-click menu is WordMenu. -->
<svelte:window onkeydown={keys} ondragstart={(e) => e.preventDefault()} oninput={(e) => e.target && typed.add(e.target)} onresize={resized} onclick={lost} onclickcapture={pressed} onpointerdown={(e) => { outside(e); press(e); }} onfocusin={(e) => (typing = isField(e.target as Element))} onfocusout={() => (typing = false)} />

{#if morning.open}<Morning />{/if}
<Opening {shown} />
{#if setup.on}{#await import("$lib/setup/Setup.svelte") then { default: Setup }}<Setup {shown} buttons={desk ? windowButtons : undefined} />{/await}{/if}
<Idle />
<WordMenu />
<UndoBar /><!-- outside the shell: the morning page has it too -->

{#snippet windowButtons()}
  <div class="controls">
    <button aria-label="Full screen" onclick={() => fill(true)}>
      <svg viewBox="0 0 12 12"><path d="M7.2 2H10v2.8M10 2L7 5M4.8 10H2V7.2M2 10l3-3" /></svg>
    </button>
    <button aria-label="Minimise" onclick={() => win.minimize()}>
      <svg viewBox="0 0 12 12"><path d="M2 6.5h8" /></svg>
    </button>
    <button aria-label={maxed ? "Restore" : "Maximise"} onclick={() => win.toggleMaximize()}>
      {#if maxed}
        <svg viewBox="0 0 12 12"><rect x="2" y="3.5" width="6.5" height="6.5" rx="1.2" /><path d="M4 3.5V3a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-.5" /></svg>
      {:else}
        <svg viewBox="0 0 12 12"><rect x="2.5" y="2.5" width="7" height="7" rx="1.5" /></svg>
      {/if}
    </button>
    <button class="close" aria-label="Close" onclick={() => win.close()}>
      <svg viewBox="0 0 12 12"><path d="M3 3l6 6M9 3l-6 6" /></svg>
    </button>
  </div>
{/snippet}

<div class="shell" inert={morning.open || setup.on} class:timing={focus.running} class:song class:desk class:side class:whole={whole.on} class:guided={tutorial.on} style:--guide="{tutorial.h}px" style:--top={phone.current ? (desk ? "48px" : "calc(env(safe-area-inset-top, 0px) + 12px + var(--away, 0px))") : whole.on ? "28px" : side ? (tabbed || desk ? "66px" : "16px") : tabbed ? "126px" : "88px"} style:--foot={phone.current || whole.on ? undefined : side ? (tabbed || desk ? "50px" : undefined) : tabbed ? "114px" : "66px"}>
  <Backdrop />
  <button class="skip float" onclick={() => main?.focus({ preventScroll: true })}>Skip the menu</button>
  {#if desk && (phone.current || side)}<div class="winbar" inert={whole.on} class:short={path === "/settings/wallpapers"} class:mid={path.startsWith("/media")} data-tauri-drag-region="deep">{@render windowButtons()}</div>{/if}
  <div class="chrome" inert={whole.on} class:away={(away || typing || (tutorial.on && !tutorial.bars)) && !menu} class:typing bind:this={bar}>
    <!-- The bar moves the window from any spot that is not a control ("deep"); a double click maximises or restores.
         Menus that open inside it opt out, so a press in a menu never starts a move.
         At phone size only its tools stay, at the bottom beside the page row (the styles below). -->
    <header class="top" data-tauri-drag-region={desk && !phone.current ? "deep" : undefined}>
      <!-- While a session runs its clock stands in the place of the two words. The slot is always there: the clock flies into it. -->
      <div class="home"><button class="brand" aria-label="Life OS, slow scenes" onclick={() => slow()}>
        <span class="logo" aria-hidden="true"><svg viewBox="0 0 36 36">
          <g class="c3"><rect x="8.5" y="5.5" width="19" height="14" rx="4.5" /><path d="M13 9.6h6" /></g>
          <g class="c2"><rect x="6.5" y="10.5" width="23" height="14" rx="4.5" /><path d="M11 14.6h9" /></g>
          <g class="c1"><rect x="4" y="16" width="28" height="15" rx="5" /><path d="M14.5 22.6h7" /></g>
        </svg></span>
        {#if !focus.running}<span class="name">Life <span class="serif-i">OS</span></span>{/if}
      </button>
      <span class="clock-at">{#if focus.running}<FocusPill />{/if}</span></div>

      {#if !side}<nav class="areas" onwheel={(e) => { if (!e.deltaX && !e.ctrlKey) e.currentTarget.scrollLeft += e.deltaY; }} data-tell="All your pages, with their tabs in a list under the mouse." bind:this={areas} aria-label="Areas">
        {#if areaPill}
          <span class="pill" class:gone={!areaPill.size} aria-hidden="true" use:ink={areaPill}></span>
        {/if}
        {#each shownAreas as a (a.id)}
          <div class="tab-at" role="presentation" onpointerenter={(e) => hover(a.id, e.buttons)} onpointerleave={leave}>
            <a href={opens(a)} class="tab" class:on={area?.id === a.id} data-area={a.id} aria-current={area?.id === a.id ? "page" : undefined}><TabIcon of={a.id} on={area?.id === a.id} />{a.label}</a>
            {#if peek === a.id && a.subs.length > 1 && area?.id !== a.id}<!-- the open area's pages stand in the row under the bar -->
              <div class="peek float" data-tauri-drag-region="false" transition:pop>
                {#each a.subs as s (s.href)}
                  <a href={s.href} class:on={isOn(s.href)}><TabIcon of={s.href} />{s.label}</a>
                {/each}
              </div>
            {/if}
          </div>
        {/each}
      </nav>{/if}

      <div class="tools">
        {#if idle && !phone.current && pageOn("/media/music")}<NowSmall bind:on={song} />{/if}
        <div class="menu-at" data-tauri-drag-region="false" bind:this={searchAt}>
          <button class="search-btn" data-tell="Search finds any page, note or person." aria-label="Search" aria-expanded={menu === "search"} onclick={() => (menu = menu === "search" ? "" : "search")}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d={icon.search} /></svg>
            <span>Search</span><kbd>Ctrl K</kbd>
          </button>
        </div>
        <div class="menu-at" data-tauri-drag-region="false">
          <button class="new" data-tell="The plus adds a to-do, note or goal from any page." bind:this={newBtn} aria-label="New" aria-haspopup="menu" aria-expanded={menu === "new"} onclick={() => (menu = menu === "new" ? "" : "new")}>
            <svg viewBox="0 0 24 24" aria-hidden="true"><path d={icon.plus} /></svg><span>New</span>
          </button>
          {#if menu === "new"}
            <div class="newmenu float" role="menu" aria-label="New" bind:this={newMenu} tabindex="-1" onkeydown={menuKeys} transition:pop>
              {#each news as n (n.label)}
                {#if n.todo && quick}
                  <form class="quick" onsubmit={addTodo}>
                    <TypedLine draft={todo} label="New to-do" placeholder="What needs doing?" grab />
                    <button class="go" aria-label="Add to-do" disabled={!todo.text.trim()}>Add</button>
                    {#if todoErr}<p role="alert">{todoErr}</p>{/if}
                  </form>
                {:else}
                  <button role="menuitem" tabindex="-1" onclick={() => (n.todo ? (quick = true) : make(n.href))}>
                    <TabIcon of={n.href} />{n.label}
                  </button>
                {/if}
              {/each}
            </div>
          {/if}
        </div>
        <button class="icon" aria-label="Use {flipTo} mode" onpointerenter={readyLook} onclick={flipScheme}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d={flipTo === "dark" ? icon.moon : icon.sun} /></svg>
        </button>
        <div class="menu-at" data-tell="The bell keeps what waits for you." data-tauri-drag-region="false"><Bell open={menu === "bell"} toggle={(v) => (menu = v ? "bell" : "")} /></div>
        {#if desk && !phone.current && !side}{@render windowButtons()}{/if}
      </div>
    </header>

    {#if side}
      <nav class="rail nobar" data-tell="All your pages, one press away." bind:this={rail} aria-label="Pages" style="--n: {shownAreas.length}; --g: {shownAreas.filter((a, i) => a.gap && i).length}">
        {#if railPill}
          <span class="pill" class:gone={!railPill.size} aria-hidden="true" use:ink={railPill}></span>
        {/if}
        {#each shownAreas as a, i (a.id)}
          <a href={opens(a)} class="tab" class:on={area?.id === a.id} class:gap={a.gap && i} data-area={a.id} aria-current={area?.id === a.id ? "page" : undefined}><TabIcon of={a.id} on={area?.id === a.id} />{a.label}</a>
        {/each}
      </nav>
    {/if}
    {#if split.on}<SplitTabs />{:else if area && tabbed}{#key area.id}<PageTabs label="{area.label} pages" tabs={tabsOf} stands={split.closed} />{/key}{/if}

    {#if phone.current}
      <nav class="tabbar" data-tell="The main pages, and More for all the others." bind:this={tabs} aria-label="Main">
        {#if tabPill}
          <span class="pill" class:gone={!tabPill.size} aria-hidden="true" use:ink={tabPill}></span>
        {/if}
        {#each barTabs as a (a.id)}
          <a href={opens(a)} class="tab" class:on={lit === a.id} data-area={a.id} aria-current={lit === a.id ? "page" : undefined}>
            <TabIcon of={a.id} on={lit === a.id} />{a.label}
          </a>
        {/each}
        <button class="tab morebtn" class:on={lit === "more"} aria-haspopup="dialog" aria-expanded={menu === "more"} onclick={() => (menu = menu === "more" ? "" : "more")}>
          <TabIcon of="more" on={lit === "more"} />More
        </button>
      </nav>
    {/if}
  </div>
  <!-- In the middle of the window. It comes out of the Search button. -->
  {#if menu === "search"}<Search bind:kept button={() => searchAt} onclose={() => (menu = "")} />{/if}
  {#if phone.current}<More open={menu === "more"} areas={shownAreas} here={area?.id} {opens} {path} onclose={() => (menu = "")} onsearch={() => (menu = "search")} />{/if}

  <CoverPicker />
  <DatePop />
  <AtNames />
  <!-- A page change happens in here (lib/motion.ts): the menu above stays live, and nothing of a page gets over it. -->
  <div class="room">
    <div class="card growplate" aria-hidden="true"></div>
    <div class="stage" onscrollcapture={(e) => { if (e.target !== main) for (const p of held) if (p.on) p.scrolled(e.target as Element); }}>
      <main class="main nobar" tabindex="-1" bind:this={main} use:passes>
        {#each pages as p (p)}<Kept page={p} on={p.id === id || p.id === split.soon?.route.id || (split.on && p.id === split.at?.route.id)} {children} />{/each}
      </main>
    </div>
    <Backdrop over />
    <TwoPages {side} corner={desk && side && !whole.on ? 176 : 0} />
  </div>
  {#if wall.back && path === "/"}<a class="btn pri tryback" href="/settings/wallpapers">Back to wallpapers</a>{/if}
  {#if whole.on}<WayBack />{/if}
  <div class="spill" aria-hidden="true"></div>
  {#if tutorial.on}{#await import("$lib/tutorial/Guide.svelte") then { default: Guide }}<Guide />{/await}{/if}
</div>

<style>
  .shell { position: relative; height: 100vh; height: 100dvh; --bottom: 44px; --row: 40px; } /* --row: the height of the sub-tabs, and of the window buttons beside them. --top and --bottom: the room the shell takes, for a page that fills the window */
  .guided { --bottom: calc(var(--guide) + 36px); --rail: 0px; } /* the tutorial stands under the page */
  .guided > :global(.undo) { bottom: calc(var(--bottom) - 4px); }

  /* The first Tab: past the menu and its 20 to 45 stops. Seen only while a key is on it. */
  .skip { position: absolute; z-index: 40; top: 16px; left: 50%; translate: -50% 0; min-height: 44px; padding: 0 22px; border-radius: 999px; font-weight: 700; opacity: 0; transform: translateY(-80px); transition: transform 180ms var(--ease-out), opacity 120ms var(--ease-out); } /* opacity: or its shadow hangs into the window */
  .skip:focus-visible { opacity: 1; transform: none; }
  .skip:not(:focus-visible) { backdrop-filter: none; } /* or it is a blurred layer of its own that nobody sees */
  .main:focus-visible { outline: none; }

  /* The floating bar. The page scrolls under it, so its glass is not see-through: a live blur there cost work in each frame of a scroll. */
  .chrome { position: absolute; z-index: 10; top: 10px; left: 12px; right: 12px; display: grid; grid-template-columns: minmax(0, 1fr); justify-items: center; gap: 8px; pointer-events: none; } /* minmax(0): a full bar never grows past the window */
  .chrome > :global(*) { pointer-events: auto; } /* the row of tabs is a part of its own, so a rule for this file alone misses it */
  .top {
    position: relative; z-index: 2; /* its menus open over the page row */
    width: 100%; height: 56px;
    display: flex; align-items: center; gap: 10px;
    padding: 0 6px 0 8px;
    border-radius: 20px;
    border: 1px solid var(--glass-bar-edge);
    background: var(--glass-solid);
    box-shadow: var(--shadow), inset 0 1px 0 rgb(255 255 255 / 0.45);
    transition: background-color 400ms var(--ease), border-color 400ms var(--ease);
  }
  /* A page on its way out, or one that does not show yet, takes no press: a clear sheet lies over it. Not pointer-events on the page:
     each part of a page has that from its parent, so all of the page was worked out anew, three times in each change. */
  :global(html[data-vt]:not([data-stands])) .room::after { content: ""; position: absolute; inset: 0; z-index: 1; }
  :global([data-scheme="dark"]) .top { box-shadow: var(--shadow), inset 0 1px 0 rgb(255 255 255 / 0.06); }

  .home, .clock-at { display: flex; align-items: center; }
  .brand { display: flex; align-items: center; gap: 9px; padding: 6px 10px 6px 4px; border-radius: 14px; color: inherit; text-decoration: none; transition: transform 120ms var(--ease-out); }
  .brand:active { transform: scale(0.96); }
  /* The app icon, three cards in a tray, in the palette's own colours. The mouse opens it: the cards fan up, the front tips down. */
  .logo { width: 38px; height: 38px; flex: none; display: grid; place-items: center; }
  .logo svg { width: 38px; height: 38px; overflow: visible; }
  .logo g { transform-box: fill-box; transform-origin: 50% 100%; transition: transform 420ms var(--spring); }
  .logo path { fill: none; stroke-width: 1.8; stroke-linecap: round; stroke: rgb(255 255 255 / 0.5); transition: opacity 200ms var(--ease-out); }
  .logo .c3 { fill: var(--gold); transition-delay: 60ms; }
  .logo .c2 { fill: color-mix(in oklab, var(--accent) 58%, var(--gold)); transition-delay: 30ms; }
  .logo .c1 { fill: var(--accent); }
  .logo .c1 path { stroke: var(--accent-ink); stroke-width: 2.2; opacity: 0.85; }
  .logo rect { stroke: var(--card); stroke-width: 1.2; }
  .logo :is(.c2, .c3) path { opacity: 0; }
  @media (hover: hover) and (pointer: fine) {
    .brand:hover .c3 { transform: translate(-1.5px, -4px) rotate(-11deg); }
    .brand:hover .c2 { transform: translate(1px, -2.5px) rotate(7deg); }
    .brand:hover .c1 { transform: translateY(1.5px) scale(1.05, 0.92); }
    .brand:hover .logo path { opacity: 0.85; }
  }
  .name { font-size: 20px; font-weight: 700; white-space: nowrap; }
  .name .serif-i { color: var(--accent); font-size: 21px; }

  /* The names in the bar. The tabs of a page are in ui/PageTabs.svelte. */
  .areas { position: relative; isolation: isolate; display: flex; align-items: center; }
  .areas { flex: 1; justify-content: center; gap: 2px; min-width: 0; }
  .tab-at { position: relative; }
  .tab {
    display: block; position: relative;
    padding: 6px 14px; border-radius: 999px;
    color: var(--ink-soft); text-decoration: none; font-size: 16.5px; font-weight: 700; white-space: nowrap;
    transition: color 200ms var(--ease-out), transform 120ms var(--ease-out);
  }
  .tab.on { color: var(--accent-ink); --ic-lit: var(--fill-label); }
  .tab:active { transform: scale(0.95); }
  .tab:not(.on):active { color: var(--accent); background: color-mix(in oklab, var(--accent) 12%, transparent); } /* felt at once: it opens when it is let go */
  @media (hover: hover) and (pointer: fine) {
    .tab:not(.on):hover { color: var(--ink); }
  }
  .pill {
    position: absolute; z-index: -1; top: 50%; height: 36px; translate: 0 -50%;
    border-radius: 999px;
    background: linear-gradient(150deg, var(--accent), var(--accent-deep));
    box-shadow: 0 4px 14px -4px color-mix(in oklab, var(--accent) 60%, transparent);
    transition: opacity 200ms var(--ease-out), scale 200ms var(--ease-out);
  }
  .pill.gone { opacity: 0; scale: 0.6; }

  .peek {
    position: absolute; top: calc(100% + 18px); left: 50%; translate: -50% 0; z-index: 20; /* 18: as far under the bar as the page row, all menus on one line */
    display: grid; min-width: 150px; padding: 6px;
    border-radius: 18px; transform-origin: 50% -18px;
  }
  .peek::before { content: ""; position: absolute; inset: -20px 0 auto; height: 20px; } /* bridges the gap, so the mouse can reach it */
  .peek a { padding: 7px 12px; border-radius: 12px; color: var(--ink); text-decoration: none; font-weight: 700; white-space: nowrap; transition: background-color 120ms var(--ease-out); }
  .peek a.on { color: var(--accent); }
  @media (hover: hover) and (pointer: fine) {
    .peek a:hover { background: var(--hover); }
  }

  /* Where the sidebar's list goes on, it fades out: no name ends in the middle of a letter.
     The fade follows the scroll by itself. A list that fits has no scroll, so no fade. */
  .rail::before, .rail::after { position: sticky; z-index: 1; flex: none; pointer-events: none; opacity: 0; animation: more 1ms linear both; animation-range: 0 28px; }
  .rail::after { animation-range: calc(100% - 28px) 100%; animation-direction: reverse; }
  @keyframes more { to { opacity: 1; } }

  .tools { display: flex; align-items: center; gap: 4px; }
  .menu-at { position: relative; }
  .search-btn {
    display: flex; align-items: center; gap: 8px;
    height: 36px; padding: 0 8px 0 12px; border-radius: 999px;
    background: var(--hover); color: var(--ink-soft);
    transition: background-color 150ms var(--ease-out), transform 120ms var(--ease-out);
  }
  .search-btn svg, .new svg, .icon svg { width: 18px; flex: none; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; }
  .search-btn kbd { font: inherit; font-size: 12px; padding: 1px 7px; border-radius: 7px; background: var(--card); }
  .new {
    display: flex; align-items: center; gap: 6px;
    height: 36px; padding: 0 14px 0 10px; border-radius: 999px;
    background: var(--accent); color: var(--accent-ink); font-weight: 700;
    box-shadow: 0 3px 10px -2px color-mix(in oklab, var(--accent) 45%, transparent);
    transition: transform 120ms var(--ease-out), filter 150ms var(--ease-out);
  }
  .new svg { transition: transform 260ms var(--spring); }
  .new[aria-expanded="true"] svg { transform: rotate(45deg); }
  .search-btn:active, .new:active, .icon:active { transform: scale(0.95); }
  .newmenu {
    position: absolute; top: calc(100% + 18px); right: 0; z-index: 20;
    display: grid; min-width: 232px; padding: 6px;
    border-radius: 18px; transform-origin: calc(100% - 18px) -18px;
  }
  .quick { display: flex; flex-wrap: wrap; gap: 6px; width: min(330px, 76vw); padding: 4px; }
  .quick :global(.typed) { flex: 1 1 190px; min-width: 150px; min-height: 36px; padding: 0 8px; border-radius: 12px; background: var(--hover); }
  .quick .go { height: 36px; padding: 0 14px; border-radius: 12px; background: var(--accent); color: var(--accent-ink); font-weight: 700; }
  .quick .go:disabled { opacity: 0.5; }
  .quick p { flex-basis: 100%; margin: 0; font-size: 12.5px; color: var(--bad); }
  .newmenu button {
    display: flex; align-items: center; gap: 10px;
    min-height: 36px; padding: 6px 12px; border-radius: 12px; text-align: left; font-weight: 700; white-space: nowrap;
    transition: background-color 120ms var(--ease-out);
  }
  .newmenu { --ic: 20px; --ic-m: 0; }
  .newmenu button:focus-visible { background: var(--soft); }
  .icon {
    width: 36px; height: 36px; display: grid; place-items: center; border-radius: 999px;
    color: var(--ink-soft);
    transition: background-color 150ms var(--ease-out), color 150ms var(--ease-out), transform 120ms var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    .search-btn:hover, .icon:hover, .newmenu button:hover { background: var(--soft); color: var(--ink); }
    .new:hover { filter: brightness(1.08); }
  }

  /* A press just over or under a word or an icon of the bar counts too: the whole height of the bar, with no gap between two icons. */
  @media (min-width: 721px) {
    .tools :is(.search-btn, .new, .icon), .controls button { position: relative; }
    .areas .tab::after, .tools :is(.search-btn, .new, .icon)::after, .tools :global(.bell)::after, .controls button::after { content: ""; position: absolute; inset: -9px -2px; }
    .areas .tab::after { inset: -12px -1px; }
    .side .tools :is(.search-btn, .new, .icon)::after, .side .tools :global(.bell)::after, .side .controls button::after { inset: -4px -2px; }
  }

  .controls { display: flex; margin-left: 4px; padding-left: 6px; border-left: 1px solid var(--card-line); }
  .controls button {
    width: 34px; height: 34px; border-radius: 10px;
    display: grid; place-items: center;
    color: var(--ink-soft);
    transition: background-color 120ms var(--ease-out), color 120ms var(--ease-out);
  }
  @media (hover: hover) and (pointer: fine) {
    .controls button:hover { background: var(--soft); color: var(--ink); }
    .controls .close:hover { background: var(--bad); color: #fff; }
  }
  .controls svg { width: 12px; height: 12px; fill: none; stroke: currentColor; stroke-width: 1.1; }

  /* The bar holds 12 names beside the window's buttons. What gives way, in this order: the words on Search and New, "Life OS", the
     room between the names, the icons, the size of the letters, and last the logo and the light switch (Overview and Settings do the
     same). --f and --p fill the room there is: the window less what stands beside the names, over what 12 names take at that size: 48.9 em of letters,
     47.4 when they stand closer, 24 or 20 px for each icon, 2 px between two names, and --p on the 24 sides. */
  .shell { --song: 34px; }
  .shell.song { --song: 74px; } /* 34: the button for full screen. 40 more: the small cover of what plays */
  .areas { --t: var(--song); } /* so much more the clock of a running session takes than what it stands for */
  .timing .areas { --t: calc(24px + var(--song)); }
  @media (max-width: 1848px) { .timing .areas { --t: calc(52px + var(--song)); } }
  @media (max-width: 1240px) { .timing .areas { --t: calc(64px + var(--song)); } }
  .areas { --f: 16.5px; --p: clamp(9px, (100vw - var(--t) - 1824px) / 24, 14px); }
  .areas .tab { padding: 6px var(--p); font-size: var(--f); }
  @media (max-width: 2120px) {
    .search-btn, .new { width: 36px; padding: 0; justify-content: center; }
    .search-btn :is(span, kbd), .new span { display: none; }
    .areas { --p: calc((100vw - var(--t) - 1642px) / 24); }
  }
  @media (max-width: 1536px) { .areas .pill { height: 30px; } } /* little room beside a short name: a lower pill stays a pill */
  @media (max-width: 1848px) {
    .name { display: none; }
    .brand { padding: 6px 4px; }
    .areas { --p: max(0.3em, (100vw - var(--t) - 1548px) / 24); }
    .timing:not(.side) .brand { display: none; }
  }
  @media (min-width: 1677px) and (max-width: 1848px) { :is(.timing, .song) .areas { --f: min(16.5px, (100vw - var(--t) - 689px) / 56.1); --p: max(0.3em, (100vw - var(--t) - 1498px) / 24); --ic: 16px; --ic-m: -4px 4px 0 0; } }
  @media (max-width: 1676px) { .areas { --f: min(16.5px, (100vw - var(--t) - 689px) / 56.1); --p: max(0.3em, (100vw - var(--t) - 1498px) / 24); --ic: 16px; --ic-m: -4px 4px 0 0; } }
  @media (max-width: 1536px) { .areas :global(.ti) { display: none; } .areas { --f: min(16.5px, (100vw - var(--t) - 449px) / 56.1); --p: max(0.3em, (100vw - var(--t) - 1258px) / 24); } }
  /* The hand font is wide: a little less between the letters is a clear gap between the names. */
  @media (max-width: 1443px) {
    .areas .tab { letter-spacing: -0.02em; }
    .areas { --f: min(16.5px, (100vw - var(--t) - 449px) / 58.5); --p: max(0.46em, (100vw - var(--t) - 1234px) / 24); }
  }
  @media (max-width: 1308px) {
    .top { gap: 6px; }
    .tools, .areas { gap: 2px; }
    .icon { width: 32px; }
    .controls { margin-left: 2px; padding-left: 4px; }
    .areas { gap: 0; --f: calc((100vw - var(--t) - 403px) / 58.5); --p: 0.46em; }
  }
  @media (max-width: 1240px) {
    .shell:not(.side) :is(.brand, button.icon), .shell:not(.side, .timing) .home { display: none; }
    .areas { --f: clamp(13px, (100vw - var(--t) - 319px) / 58.5, 15px); --p: min(0.46em, (100vw - var(--t) - 936px) / 24); }
  }
  @media (max-width: 1130px) { .timing .areas { --f: 11.5px; --p: min(0.46em, (100vw - var(--t) - 870px) / 24); } }

  /* Narrower still, down to the phone layout: the names slide sideways, and their popovers, which would be cut, stay away. */
  @media (min-width: 721px) and (max-width: 1040px) {
    .areas, .timing .areas { --f: 14px; --p: 7px; }
    .areas { justify-content: safe center; overflow-x: auto; scrollbar-width: none; padding-inline: 14px; mask-image: linear-gradient(90deg, transparent, #000 14px calc(100% - 14px), transparent); }
    .areas::-webkit-scrollbar { display: none; }
    .areas .pill { height: 30px; box-shadow: none; } /* the scroller would cut it square */
    .tab-at { flex: none; }
    .areas .tab::after { content: none; } /* or the row could be scrolled up and down */
    .peek { display: none; }
  }

  .room, .stage { position: absolute; inset: 0; }
  /* What is fixed in a page that moves lies in the page's room, not in the window. So the room is its frame for the whole move, and the
     colours of a cover (media/Tinted.svelte) reach under the sidebar from there. */
  :global(html[data-stands]) .stage { will-change: transform; }
  :global(html[data-stands]) .side .stage :global(.wash[style*="fixed"]) { left: calc(-1 * var(--side)); }
  .main { position: absolute; inset: 0; overflow-y: auto; overflow-x: hidden; overscroll-behavior: contain; will-change: scroll-position; } /* its own layer: without it each scroll step paints the whole page again (25 ms a frame, not 8) */
  /* The accent blob of a change between areas (spill() in lib/motion.ts). It passes over the page and under the menu. */
  .spill { position: fixed; left: 0; top: 0; width: 400px; height: 400px; border-radius: 50%; background: radial-gradient(closest-side, var(--accent) 60%, transparent); pointer-events: none; visibility: hidden; }
  :global(html[data-warm]:not([data-vt])) .spill { visibility: visible; left: -392px; top: -392px; } /* the warm-up (lib/warm.ts): only an empty corner is in view */
  /* The empty card that grows or folds in a swap (lib/shell/grow.ts). It lies under the page, so the page's text fades over it. */
  .growplate { display: none; position: fixed; pointer-events: none; transform-origin: 0 0; }
  :global(html:is([data-grow="open"], [data-grow="fold"])) .growplate { display: block; }
  .tabbar { display: none; }
  /* The window's buttons in a strip of their own, where the top bar does not hold them. The strip moves the window. */
  .winbar { display: flex; justify-content: flex-end; align-items: center; position: absolute; z-index: 11; inset: 0 0 auto; height: 40px; padding: 0 6px; }
  .shell:not(.side) .winbar { --row: 34px; }
  .winbar .controls { align-items: center; gap: 2px; height: var(--row); margin: 0; padding: 0 4px; border: 1px solid var(--glass-bar-edge); border-radius: 999px; background: var(--glass-solid); box-shadow: var(--shadow); }
  .winbar .controls button { height: calc(var(--row) - 10px); border-radius: 999px; }
  /* On the line of the sub-tabs and as tall as they are, on every page, with a page row or not. */
  .side .winbar { z-index: 9; align-items: flex-start; height: calc(var(--row) + 10px); padding: 10px 12px 0; }
  /* beside the sidebar the page scrolls to the window's edge: only the buttons have a ground, so they can be read over any picture */

  /* Settings > Appearance > Menu: Sidebar. The bar's tools on top, each section with its pages under them, the page beside it. */
  .side { --side: 224px; }
  .guided.side { --rail: var(--side); }
  .side .stage, .side .winbar { left: var(--side); }
  .side .winbar.short { left: calc(var(--side) + min(62%, 760px)); } /* the name and the first choice of that page stand on this line */
  .side .winbar.mid { left: calc(var(--side) + 340px); } /* there: the field that finds, and Add (media/Line.svelte) */
  @media (min-width: 1404px) { .side .winbar.mid { left: calc(var(--side) + 480px); } }
  .tryback { position: fixed; z-index: 20; right: 20px; bottom: 20px; }
  .side .chrome { bottom: 10px; right: auto; width: calc(var(--side) - 12px); display: flex; flex-direction: column; gap: 0; pointer-events: auto; }
  /* One panel from top to bottom, a little see-through. Only the page's own ground stands behind it, so it needs no blur. */
  .side .chrome::before { content: ""; position: absolute; z-index: -1; inset: 0; border-radius: 20px; border: 1px solid var(--glass-bar-edge); background: var(--glass-side); box-shadow: var(--shadow); transition: background-color 400ms var(--ease), border-color 400ms var(--ease); }
  .side .top { flex: none; height: auto; flex-direction: column; align-items: stretch; gap: 8px; padding: 11px 9px 8px; border: 0; background: none; box-shadow: none; }
  .side .brand { padding: 0 4px; }
  .side .home { gap: 0; }
  .side .name { display: inline; }
  .side .tools { flex-wrap: wrap; justify-content: space-between; gap: 4px; }
  .side :is(.search-btn, .new) { width: 36px; padding: 0; justify-content: center; }
  .side :is(.search-btn span, .search-btn kbd, .new span) { display: none; }
  .side .tools :global(.now-small) { position: absolute; top: 12px; right: 13px; } /* the free place beside "Life OS": under it there is none */
  .side.song .clock-at :global(:is(svg, .eq)) { display: none; } /* only the time beside it */
  .side button.icon { display: grid; }
  .side .icon { width: 34px; }
  /* The popups of the tools open into the page, not off the window's left edge. */
  .side .newmenu, .side .top :global(:is(.bellbox, .belltoast)) { left: 0; right: auto; transform-origin: 18px -18px; }
  /* The names share the height of the panel. --n names and --g gaps between the groups: a gap is 0.3 of a step, and what is left when the
     step is at its largest goes to the gaps, up to half a step. Below the smallest step the list scrolls. */
  .rail {
    position: relative; isolation: isolate; width: 100%; flex: 1 1 0; min-height: 0; overflow-y: auto; container-type: size;
    display: flex; flex-direction: column; padding: 8px 9px 12px;
    border-radius: 20px;
  }
  .rail .tab {
    --step: clamp(33px, (100cqh - 1px) / (var(--n) + var(--g) * 0.3), 70px); --ic-m: 0 6px 0 0; --tall: min(var(--step) - 1px, 44px);
    flex: none; display: flex; align-items: center; height: var(--tall); margin: calc((var(--step) - var(--tall)) / 2) 0; padding: 0 12px;
    font-size: clamp(16px, var(--step) * 0.34, 18px);
  }
  .rail .tab::after { content: ""; position: absolute; inset: calc((var(--tall) - var(--step)) / 2) 0; } /* no dead line between two names */
  .rail .gap { margin-top: calc((var(--step) - var(--tall)) / 2 + clamp(var(--step) * 0.3, (100cqh - 1px - var(--n) * var(--step)) / var(--g), var(--step) * 0.5)); }
  .rail .tab:active { transform: scale(0.97); }
  .rail .pill { left: 9px; right: 9px; translate: none; }
  .rail::before, .rail::after { content: ""; height: 26px; animation-timeline: scroll(); }
  .rail::before { top: -8px; margin: -8px -8px -18px; background: linear-gradient(var(--card), transparent); }
  .rail::after { bottom: -8px; margin: -14px -8px -12px; background: linear-gradient(transparent, var(--card)); }

  /* Full screen (shell/whole.svelte.ts): the frame slides off its edges, and the page has the whole window. */
  .chrome, .winbar { transition: transform 260ms var(--ease-out), opacity 200ms var(--ease-out), visibility 0s; }
  .whole > .chrome, .whole > .winbar { opacity: 0; visibility: hidden; transform: translateY(-64px); transition-delay: 0s, 0s, 260ms; }
  .whole.side { --side: 0px; }
  .whole.side > .chrome { --side: 224px; transform: translateX(-236px); }
  .whole.side > .winbar { --side: 224px; }
  .whole :global(.page) { max-width: 1720px; }

  /* Phone size: the top bar is gone. From the bottom up: the bar with five pages and More, then the open section's pages
     with Search, the bell and New beside them. All of it floats over the page, and leaves downwards on a scroll. */
  @media (max-width: 720px) {
    .shell { --floor: max(8px, calc(env(safe-area-inset-bottom, 0px) - 10px)); --bottom: calc(var(--floor) + 132px); }
    .guided { --bottom: calc(var(--floor) + var(--guide) + 14px); }
    .guided .main :global(.dock) { translate: none; }
    /* Where the phone draws its clock over the page, it gets a ground of its own. No height where it does not. */
    .shell:not(.desk)::before { content: ""; position: fixed; z-index: 9; inset: 0 0 auto; height: env(safe-area-inset-top, 0px); background: color-mix(in oklab, var(--bg) 88%, transparent); }

    .chrome {
      top: auto; bottom: 0; left: 0; right: 0; padding: 0 10px var(--floor);
      grid-template-columns: minmax(0, 1fr) auto; grid-template-areas: "subs tools" "tabs tabs"; gap: 8px; align-items: end; justify-items: stretch;
      transform: none;
      transition: transform 320ms cubic-bezier(0.32, 0.72, 0, 1);
    }
    .chrome.away { transform: translateY(100%); }

    .brand, .areas, .tools > .icon { display: none; }
    .top { grid-area: tools; justify-self: end; width: auto; height: 48px; padding: 1px; gap: 0; border-radius: 999px; }
    .tools { gap: 0; }
    .top .menu-at { position: static; }
    .timing .tools > .menu-at:first-child { display: none; } /* here the clock takes the place of Search, which is in More too */
    .search-btn, .new, .timing .new { width: 44px; height: 44px; padding: 0; justify-content: center; }
    .search-btn { background: none; }
    .search-btn span, .search-btn kbd, .new span { display: none; }
    .new { width: 40px; height: 40px; margin: 0 2px; }
    .timing .new { width: 40px; }
    .newmenu { top: auto; bottom: calc(100% + 10px); transform-origin: calc(100% - 24px) calc(100% + 10px); max-height: calc(100dvh - 180px); overflow-y: auto; }
    .newmenu button { min-height: 44px; }
    .quick .go { height: 44px; }

    .tabbar {
      grid-area: tabs; position: relative; isolation: isolate; display: flex; padding: 3px; border-radius: 999px;
      border: 1px solid var(--glass-bar-edge); background: var(--glass-solid);
      box-shadow: var(--shadow), inset 0 1px 0 rgb(255 255 255 / 0.45);
    }
    .tabbar .tab {
      flex: 1; min-width: 0; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 1px;
      height: 52px; padding: 0; font-size: 10px; line-height: 1.1;
    }
    .tabbar { --ic: 22px; --ic-m: 0; }
    .tabbar .pill { height: 52px; border-radius: 22px; } /* less round, or the longest name runs over its corners */
    .tabbar .tab { letter-spacing: -0.02em; }
    @media (max-width: 420px) { .tabbar .tab { font-size: 9.5px; letter-spacing: -0.04em; } } /* or Overview and Calendar touch, and Wellbeing runs over its pill */
    :global([data-scheme="dark"]) .tabbar { box-shadow: var(--shadow), inset 0 1px 0 rgb(255 255 255 / 0.06); }
  }
</style>

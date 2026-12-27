<!-- Settings > General: parts that open with a press, their names on the left, and a search that leaves only the rows you look for,
     those of the tab PC too. Every change applies at once. A link such as #s-data opens its part. -->
<script lang="ts">
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { fmtDate, fmtTime } from "$lib/fmt";
  import { invoke } from "@tauri-apps/api/core";
  import { tick, untrack } from "svelte";
  import { afterNavigate, goto } from "$app/navigation";
  import { page } from "$app/state";
  import { here as keptPage, inBox, shows } from "$lib/shell/keep.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import { ROTATE, rotation, setRotate, launch, setLaunch, togglePool, schemeIsDark } from "$lib/theme.svelte";
  import { nowAt } from "$lib/moved";
  import PcParts from "$lib/settings/PcParts.svelte";
  import { PALETTES } from "$lib/palettes";
  import { remember } from "$lib/remember";
  import Part from "$lib/settings/Part.svelte";
  import Seek from "$lib/settings/Seek.svelte";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import Glide from "$lib/ui/Glide.svelte";
  import { atOnce, foldTo } from "$lib/ui/glides";
  import { startOf } from "$lib/ui/glide-logic";
  import { closes } from "$lib/shell/first.svelte";
  import { sifter } from "$lib/settings/find";
  import Row from "$lib/settings/Row.svelte";
  import Fold from "$lib/settings/Fold.svelte";
  import { startTutorial } from "$lib/tutorial/tutorial.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import { morning } from "$lib/overview/morning-state.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";

  import { prefs, setPref } from "$lib/prefs.svelte";
  import YourWords from "$lib/settings/YourWords.svelte";
  import Backup from "$lib/settings/Backup.svelte";
  import HomeFolder from "$lib/settings/HomeFolder.svelte";
  import Health from "$lib/settings/Health.svelte";
  import MusicFolders from "$lib/media/MusicFolders.svelte";
  import Services from "$lib/settings/Services.svelte";
  import { PHONE } from "$lib/link/on";
  import PhonePart from "$lib/link/PhonePart.svelte";
  import { TEXT_SIZES, SPEEDS, MENUS } from "$lib/prefs-logic";
  import { phone as small } from "$lib/phone";

  type Info = {
    settings: Record<string, unknown>;
    model: string;
    model_found: boolean;
    dictation: boolean;
    version: string;
    built: string | null;
    debug: boolean;
    memory: number;
  };

  let info = $state<Info | null>(null);
  let problem = $state("");
  let home = $state(""); // the folder of all files
  const fail = (e: unknown) => (problem = String(e));

  async function loadInfo() {
    try {
      info = await invoke<Info>("settings_info");
    } catch (e) {
      fail(e);
    }
  }

  // On a paired phone only what a phone can do shows: the rest works the laptop itself, and its door says no (link/table.rs).
  const onPhone = "web" in document.documentElement.dataset;

  // ---- You: saved in settings.json ----

  const save = (k: Parameters<typeof setPref>[0], v: never) => setPref(k, v).then(() => (problem = ""), fail);
  let named = $state<string>(); // a name that did not save stays in its field
  async function keepName(v: string) {
    named = v;
    try { await setPref("name", v.trim()); if (named === v) named = undefined; problem = ""; } catch (e) { fail(e); }
  }
  // ---- Which parts are open, and the search ----
  const kept: { open?: Record<string, boolean> } = remember("settings", () => ({ open: before ?? { ...opened } }));
  const FIRST = "app"; // the part that is open at first
  let opened = $state<Record<string, boolean>>(kept.open ?? { [FIRST]: true });
  let before: Record<string, boolean> | null = null; // as it was before the search
  let q = $state("");
  let found = $state<number | null>(null);
  let look = () => {};
  $effect(() => {
    q;
    untrack(() => { before = q.trim() ? (before ?? { ...opened }) : null; look(); });
  });
  // A link such as #s-data opens its part and keeps it at the top while what is above it still loads and grows.
  // The first wheel, press or key ends that.
  let body: HTMLElement;
  let pin = "";
  function toPin() {
    const el = document.getElementById(pin);
    if (!el) return;
    for (let d = el.closest("details"); d; d = d.parentElement!.closest("details")) d.open = true;
    here = el.closest(".part")?.id.slice(2) ?? here;
    el.scrollIntoView({ behavior: "instant", block: "start" });
  }
  // ---- The names on the left ----
  const PARTS = {
    app: "The app", pages: "You", watch: "Watch, read, music",
    ...(!onPhone && { dict: "Typing and your words", ...(PHONE && { phone: "Phone" }), data: "Files and backup" }),
    about: "Show me around",
  } as Record<string, string>;
  const iconOf = (id: string) => `/settings#${id}`;
  const part = (id: string) => ({ title: PARTS[id], icon: iconOf(id) });
  let here = $state(FIRST);
  let held = false; // a press keeps its name lit until he scrolls by hand
  const boxOf = (id: string) => document.getElementById(`s-${id}`) as HTMLDetailsElement;
  async function goTo(id: string) {
    here = id; held = true; pin = "";
    if (q) { q = ""; await tick(); }
    // One that opens above the window pushes the page along, and the browser scrolls back for it: nothing may glide on top of that.
    if (boxOf(id).getBoundingClientRect().top < 0) { atOnce(); boxOf(id).open = true; } else foldTo(boxOf(id), true);
    const main = body.closest("main")!, box = boxOf(id), goal = () => main.scrollTop + box.getBoundingClientRect().top - main.getBoundingClientRect().top - parseFloat(getComputedStyle(box).scrollMarginTop);
    const goes = () => held && here === id && !pin;
    // Once there it stays there, also when a part above it still loads and grows.
    const there = () => { if (goes()) { pin = `s-${id}`; toPin(); } };
    const to = Math.max(0, Math.min(goal(), main.scrollHeight - main.clientHeight)), from = startOf(main.scrollTop, to, main.clientHeight);
    if (from === main.scrollTop) { main.addEventListener("scrollend", there, { once: true }); box.scrollIntoView({ behavior: "smooth", block: "start" }); return; }
    // Far away: only the last bit of the way is seen.
    const by = from - to, t0 = performance.now();
    (function step() {
      if (!goes()) return;
      const t = Math.min(1, (performance.now() - t0) / 220);
      main.scrollTop = goal() + by * (1 - t) ** 4;
      if (t < 1) requestAnimationFrame(step); else there();
    })();
  }
  /** The part at the top of the window: the last one that has reached it. */
  function follow() {
    if (held || pin) return;
    const line = parseFloat(getComputedStyle(boxOf(FIRST)).scrollMarginTop) + 60, all = Object.keys(PARTS).map((id) => [id, boxOf(id)?.getBoundingClientRect()] as const).filter(([, b]) => b?.height);
    here = (all.findLast(([, b]) => b.top <= line) ?? all[0])?.[0] ?? here;
  }
  closes(() => q || Object.keys(PARTS).some((id) => !!opened[id] !== (id === FIRST)), () => {
    q = ""; here = FIRST; held = true;
    return tick().then(() => { for (const id in PARTS) foldTo(boxOf(id), id === FIRST); });
  });

  const mine = keptPage();
  const toHash = () => { if (!shows(mine)) return; const at = "/settings" + page.url.hash, to = nowAt(at); if (to !== at) return void goto(to, { replaceState: true }); pin = page.url.hash.slice(1); if (pin) { q = ""; atOnce(); } toPin(); }; // what still loads above it may not glide: the place would be measured on the way
  afterNavigate(toHash);
  $effect(() => {
    const sift = sifter(body, () => q, (n) => (found = n));
    look = sift.look;
    const ro = new ResizeObserver(() => pin && toPin());
    ro.observe(body);
    // A press on a name holds until he scrolls by hand. The next press on a name does not let go: the page still runs to the last one.
    const free = (e: Event) => { if (e.type === "pointerdown" && (e.target as Element).closest?.(".index")) return; pin = ""; held = false; };
    const by = ["wheel", "pointerdown", "keydown"];
    by.forEach((e) => window.addEventListener(e, free, { passive: true, capture: true }));
    return () => { sift.stop(); ro.disconnect(); by.forEach((e) => window.removeEventListener(e, free, { capture: true })); };
  });
  inBox(() => body, (main) => {
    main?.addEventListener("scroll", follow, { passive: true });
    return () => main?.removeEventListener("scroll", follow);
  });

  const rotates = [...ROTATE.map((r) => ({ v: String(r.min), label: r.label })), { v: "start", label: "Each start" }];
  function rotate(v: string) { setRotate(v === "start" ? 0 : Number(v)); setLaunch(v === "start"); }

  async function open(what: string) {
    try {
      await invoke("settings_open", { what });
      problem = "";
    } catch (e) {
      fail(e);
    }
  }

  $effect(() => {
    untrack(() => {
      loadInfo();
    });
    // Back from Explorer, an editor or the browser: read again.
    const focus = () => {
      loadInfo();
    };
    window.addEventListener("focus", focus);
    return () => window.removeEventListener("focus", focus);
  });

  const mb = (b: number) => `${Math.round(b / 1048576)} MB`;
</script>

<svelte:window onhashchange={toHash} />

<div class="set">
<header class="page-head">
  <div>
    <h1 class="page-title rise" style="--d: 40ms">General</h1>
  </div>
  <Seek bind:q hint="Find a setting" label="Search settings" marks />
  <HeadArt name="empty/settings" />
</header>

<nav class="index pane bare rise" style="--d: 80ms" aria-label="Parts of Settings" data-tell="Every part of Settings, and a press opens it.">
  <Glide />
  {#each Object.entries(PARTS) as [id, name] (id)}
    <button aria-current={here === id ? "true" : undefined} onclick={() => goTo(id)}><TabIcon of={iconOf(id)} on={here === id} />{name}</button>
  {/each}
</nav>

<div class="all">
<Problem text={problem} />
<p class="sr" role="status">{found === null ? "" : found === 1 ? "1 setting" : `${found} settings`}</p>

<div class="body rise" style="--d: 90ms" bind:this={body} onanimationend={() => pin && toPin()}>
<Part id="app" {...part("app")} line="The menu, text size, motion and sound" tell="The menu, text size, motion, sound, and colours that change." bind:open={opened.app}>
  {#if !small.current && !onPhone}
    <Row label="Menu" help="In a bar at the top, or down the left side.">
      <Segmented label="Menu" options={MENUS.map(([v, l]) => ({ v, label: l }))} value={prefs.menu} onchange={(v) => save("menu", v as never)} />
    </Row>
  {/if}
  {#if !onPhone}
    <Row label="Text size" help="Text and buttons together.">
      <Segmented label="Text size" options={TEXT_SIZES.map(([v, l]) => ({ v, label: l }))} value={String(prefs.size)} onchange={(v) => save("size", Number(v) as never)} />
    </Row>
  {/if}
  <Row label="Animation speed" help="Pages, tabs and menus.">
    <Segmented label="Animation speed" options={SPEEDS.map(([v, l]) => ({ v, label: l }))} value={prefs.speed} onchange={(v) => save("speed", v as never)} />
  </Row>
  <Row label="Sounds" help="Light and dark, ticks and the focus timer.">
    <Switch label="Sounds" on={prefs.sounds} onchange={(on) => save("sounds", on as never)} />
  </Row>
  <Row label="Change palette by itself" help={rotation.min || launch.on ? "Goes through the palettes you ticked." : undefined}>
    {#snippet detail()}
      {#if rotation.min || launch.on}
        <div class="pool" role="group" aria-label="Palettes in the timer">
          {#each PALETTES as t (t.id)}
            {@const on = rotation.pool.includes(t.id)}{@const alone = on && rotation.pool.length === 1}
            <label class="rot"><input type="checkbox" checked={on} disabled={alone} onchange={() => togglePool(t.id)} /><i data-palette={t.id} data-scheme={schemeIsDark() ? "dark" : "light"} aria-hidden="true"></i>{t.label}{alone ? ". One has to stay" : ""}</label>
          {/each}
        </div>
      {/if}
    {/snippet}
    <Segmented label="Change palette by itself" options={rotates} value={rotation.min ? String(rotation.min) : launch.on ? "start" : "0"} onchange={rotate} />
  </Row>
</Part>

<Part id="pages" {...part("pages")} line="Your name and the morning page" tell="Your name, and the morning page." bind:open={opened.pages}>
  <Row label="Your name" help="For the greeting. Empty says friend.">
    <input class="field name" aria-label="Your name" maxlength="60" placeholder="Your name" value={named ?? prefs.name} onchange={(e) => keepName(e.currentTarget.value)} />
  </Row>
  <Row label="Morning page" help="Your day on one page, at the first open before noon.">
    <button class="link" onclick={() => (morning.open = true)}>Show it now</button>
    <Switch label="Morning page" on={prefs.morning} onchange={(on) => save("morning", on as never)} />
  </Row>
</Part>

<Part id="watch" {...part("watch")} line="Your songs, and the services you have" tell="Your folders with songs, and the services titles open in." bind:open={opened.watch}>
  {#if !onPhone}<MusicFolders onerror={fail} />{/if}
  <Services onerror={fail} />
</Part>

{#if !onPhone}
  <Part id="dict" {...part("dict")} line="Words that correct themselves" flag={info && !info.model_found ? "Needs a look" : ""} tell="Words that correct themselves, and words of your own." bind:open={opened.dict}>
    <Row label="Autocorrect" help="i becomes I, dont becomes don't. Ctrl + Z right after takes it back.">
      <Switch label="Autocorrect" on={prefs.autocorrect} onchange={(on) => save("autocorrect", on as never)} />
    </Row>
    <YourWords speech={info?.dictation} onerror={fail} />
    <Fold label="Speech model" flag={info && !info.model_found ? "Not found" : ""}>
      <Row label="Speech model" help={info && !info.model_found ? "It is not on this PC, so dictation and the microphone of Jarvis do not work. It has to be in this folder:" : "Turns what you say into text, without the internet."}>
        {#snippet detail()}
          <p class="path">{info?.model ?? "…"}</p>
        {/snippet}
        <button class="btn sm" onclick={() => open("model")} disabled={!info?.model_found}>Open folder</button>
      </Row>
    </Fold>
  </Part>

  {#if PHONE}<PhonePart bind:open={opened.phone} onerror={fail} />{/if}

  <Part id="data" {...part("data")} line="Where they are, a copy, and a check" tell="Where your files are, their backup, and a check of them." bind:open={opened.data}>
    <HomeFolder bind:path={home} onerror={fail} />
    <Backup {home} onerror={fail} />
    <Health onerror={fail} />
  </Part>

{/if}

<Part id="about" {...part("about")} line="The tour, the first steps, this version" tell="The tour, the first steps, and which version this is." bind:open={opened.about}>
  <Row label="Tutorial" help="Shows every page and what each card does. Stop at any time, it keeps your place.">
    <button class="btn sm" onclick={startTutorial}>Start tutorial</button>
  </Row>
  <Row label="First steps" help="The steps that set up Life OS, each with a tick once it is done.">
    <a class="btn sm" href="/settings/start" aria-label="Open the first steps">Open</a>
  </Row>
  <Row label="Version"><span class="val">{info?.version ?? "…"}</span></Row>
  {#if !onPhone}<Fold label="Date and memory">
    <Row label="Made on" help="When this version was made.">
      <span class="val">{info ? `${info.built ?? "unknown"}${info.debug ? " · for testing" : ""}` : "…"}</span>
    </Row>
    <Row label="Memory" help="What Life OS uses right now.">
      <span class="val">{info ? mb(info.memory) : "…"}</span>
    </Row>
  </Fold>{/if}
</Part>

{#if q.trim()}
  <Part id="walls" title="Wallpapers" icon="/settings/wallpapers" line="The picture, the colours and the glass" tell="The picture, the colours and the glass.">
    <Row label="Wallpaper and look" help="Dark mode or light mode, the colour palette, the glass and how see-through it is, the picture behind every page with its brightness and contrast, and the slow scenes, the screen saver.">
      <a class="btn sm" href="/settings/wallpapers" aria-label="Open Wallpapers">Open</a>
    </Row>
  </Part>
  {#if !onPhone}<PcParts />{/if}
{/if}
</div>
{#if found === 0}<p class="none">Nothing in Settings has these words.</p>{/if}
</div>
</div>

<style>
  /* The names on the left, the parts on the right. */
  .set { max-width: 1100px; margin: 0 auto; display: grid; grid-template-columns: max-content minmax(0, 1fr); column-gap: 24px; align-items: start; }
  .page-head { grid-column: 1 / -1; }
  .index { position: sticky; top: calc(var(--top) + 4px); margin-left: 0 !important; display: grid; gap: 2px; --ic: 18px; --glide: var(--accent-tint); --glide-shadow: none; }
  .index button { display: flex; align-items: center; gap: 9px; min-height: 36px; white-space: nowrap; padding: 4px 13px; border-radius: 999px; text-align: left; font-size: 15px; font-weight: 600; color: var(--ink-soft); transition: color 150ms var(--ease-out); }
  .index button[aria-current] { color: var(--accent); }
  @media (hover: hover) and (pointer: fine) { .index button:not([aria-current]):hover { color: var(--ink); } }
  .all { min-width: 0; padding-bottom: 60vh; } /* room under the last part, so every part can glide up to the top */
  .body { display: grid; gap: 12px; }
  @media (max-width: 900px) { .index { display: none; } .set { grid-template-columns: minmax(0, 1fr); } .all { padding-bottom: 0; } }
  @media (max-width: 1080px) { :global(.side) .index { display: none; } :global(.side) .set { grid-template-columns: minmax(0, 1fr); } :global(.side) .all { padding-bottom: 0; } }
  .body :global([data-out]) { display: none !important; } /* what the search leaves out, see lib/settings/find.ts */
  .sr { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .none { margin: 0; padding: 14px 0; color: var(--ink-soft); }
  .link { min-height: 40px; padding-inline: 6px; font-size: 13px; font-weight: 600; color: var(--accent); }
  .pool { display: flex; flex-wrap: wrap; gap: 4px 18px; padding-top: 8px; }
  .rot { display: flex; align-items: center; gap: 8px; min-height: 30px; font-size: 13.5px; color: var(--ink-soft); cursor: pointer; }
  .rot i { width: 18px; height: 18px; border-radius: 50%; background: linear-gradient(135deg, var(--accent) 50%, var(--fill) 50%); }
  @media (max-width: 720px) { .link { min-height: 44px; font-size: 14px; } .rot { min-height: 44px; } }

  .path { margin: 6px 0 0; font-size: 12.5px; color: var(--ink-soft); overflow-wrap: anywhere; user-select: text; }

  .val { font-size: 14px; font-weight: 500; color: var(--ink-soft); font-variant-numeric: tabular-nums; user-select: text; }

  .name { width: 240px; }
</style>

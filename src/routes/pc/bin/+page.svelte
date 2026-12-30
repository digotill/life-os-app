<!-- PC > Bin: all that was deleted and can still come back, from the Recycle Bin of Windows and from the bin of Life OS, on one long
     page in sections (src-tauri/src/pc/bin.rs, lib/pc/bin-logic.ts). A press opens a thing large, "Put back" takes it to its old place.
     "Empty bin" deletes all of both bins for good, after one question. Nothing is started here. What was behind the PIN is one line with a number: its names come only after the
     PIN, and go off the screen in the same moment it locks, as in Photos and Documents. Nothing of it is remembered or written down.
     A paired phone has what it always had, the bin of Life OS without pictures.
     Goals, projects, trips, lists and notes that were put away stand behind one line on top, only when there are some. -->
<script lang="ts">
  import { strip } from "$lib/shell/strips";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { flushSync, tick } from "svelte";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { blackOut } from "$lib/documents/api";
  import { ahead } from "$lib/media/ahead";
  import { clearFlights, home } from "$lib/media/fly";
  import { clearSigns, comes, loosen, riseAway } from "$lib/media/signs";
  import { holdSelect } from "$lib/media/holdselect";
  import { room } from "$lib/pc/activity-logic";
  import { privateLock } from "$lib/media/library";
  import { portal } from "$lib/media/portal";
  import Pop from "$lib/pc/Pop.svelte";
  import Away from "$lib/mind/Away.svelte";
  import BinIcon from "$lib/pc/BinIcon.svelte";
  import BinLook from "$lib/pc/BinLook.svelte";
  import BinPic from "$lib/pc/BinPic.svelte";
  import BinSecret from "$lib/pc/BinSecret.svelte";
  import BinWall from "$lib/pc/BinWall.svelte";
  import { ofApp, ofWindows, emptyBins, putBack, restore, secrets } from "$lib/pc/bin";
  import { AT_ONCE, backLine, chunks, emptyAsk, emptyLine, find, formatOf, halves, kindOf, leftOf, many, nearOf, ofLife, sections, titleOf, whenOf, wordsOf, type Back, type Sec, type Thing } from "$lib/pc/bin-logic";
  import { onPhone, phone } from "$lib/phone";
  import { remember, sameOr } from "$lib/remember";
  import Seek from "$lib/settings/Seek.svelte";
  import { closes } from "$lib/shell/first.svelte";
  import { beforeOut } from "$lib/shell/split.svelte";
  import { here, shows } from "$lib/shell/keep.svelte";
  import { onBack } from "$lib/ui/back";
  import { atOnce } from "$lib/ui/glides";
  import { lift } from "$lib/ui/pop";
  import Problem from "$lib/ui/Problem.svelte";
  import { dismiss, undo } from "$lib/undo.svelte";

  const web = onPhone(), mine = here();
  // ---- What is in the two bins, without the private things ----
  type Kept = { windows: Thing[]; life: Thing[]; stamp: string; count: number };
  const kept: Partial<Kept> = remember("pc.bin", (): Kept => ({ windows, life, stamp, count }));
  let windows = $state.raw<Thing[]>(kept.windows ?? []), life = $state.raw<Thing[]>(kept.life ?? []), stamp = kept.stamp ?? "";
  let ready = $state(!!kept.life), problem = $state(""), odd = $state(0), failed = $state.raw<string[]>([]), now = $state(Date.now());
  let count = $state(kept.count ?? 0); // the private things: only so many
  let unread = $state(false); // a bin that did not let us in: emptying takes that one too
  let q = $state("");
  let wall = $state<ReturnType<typeof BinWall>>();

  let asked = 0; // only the newest answer counts
  let paths = new Map<string, string>(); // a phone asks for a thing by its place in the bin of Life OS
  async function load() {
    const n = ++asked;
    const [l, w] = await Promise.allSettled([ofApp(), web ? null : ofWindows(stamp)]);
    if (n !== asked) return;
    const stays = wall?.hold(), bad: string[] = [];
    now = Date.now();
    if (l.status === "fulfilled") { life = sameOr(life, l.value.map(ofLife)); paths = new Map(l.value.map((b) => [b.id, b.kept])); } else bad.push(`The bin of Life OS cannot be read now. ${l.reason}`);
    if (w.status === "fulfilled") { if (w.value) { if (w.value.things) windows = w.value.things; ({ stamp, odd, failed } = w.value); count = w.value.shut; } }
    else bad.push(`The Windows bin cannot be read now. ${w.reason}`);
    problem = bad.join(" ");
    unread = !!bad.length || !!failed.length;
    ready = true;
    await tick();
    stays?.();
  }
  $effect(() => {
    void undo.n; // something was deleted in the app just now
    load();
    window.addEventListener("focus", load); // Windows may have changed it, and Undo takes things out
    return () => window.removeEventListener("focus", load);
  });
  const again = () => { problem = ""; load(); if (open) loadSecret(); };

  // ---- The private things ----
  let open = $state(false), secret = $state.raw<Thing[]>([]), door = $state<{ clear: () => void }>();
  let shuts = 0, closing: ReturnType<typeof setTimeout> | undefined, hush = false; // hush: what goes now goes at once, it does not fade
  let locking: Promise<unknown> = web ? Promise.resolve() : privateLock().catch(() => {}); // a page that opens never finds it open
  /** Takes every private thing off the screen in this very moment, then locks. */
  function shut() {
    clearTimeout(closing);
    shuts++;
    const held = open;
    door?.clear();
    if (held) { open = false; secret = []; look = said = problem = ""; clear(); ahead([]); clearFlights(); clearSigns(); }
    atOnce();
    hush = true; flushSync(); hush = false;
    if (held) requestAnimationFrame(() => requestAnimationFrame(() => { if (!open) blackOut(false); })); // a screenshot is black until it is gone
    return (locking = privateLock().catch(() => {}));
  }
  async function loadSecret() {
    const n = shuts;
    try { await locking; const l = await secrets(); if (n === shuts) { secret = sameOr(secret, l); count = l.length; } }
    catch (e) { if (n !== shuts) return; shut(); if (!/^Locked/.test(String(e))) problem = String(e); }
  }
  async function opened() {
    const n = shuts;
    await blackOut(true); // first the black screen, then the names
    if (n !== shuts) return void shut(); // you left while the PIN was looked at
    clearTimeout(closing);
    closing = setTimeout(shut, 5 * 60_000); // the app locks by then too (private.rs)
    open = true;
    await loadSecret();
  }
  if (!web) {
    beforeOut(() => { if (shows(mine)) shut(); }); // before this page fades out in the page change
    $effect(() => {
      const leave = () => void shut(), off = () => { if (document.hidden) leave(); };
      document.addEventListener("visibilitychange", off);
      const told = getCurrentWindow().listen("private-lock", leave); // made small, the idle screen, Win+L, sleep: it is locked already
      // A change of the page with no navigation: the window is marked first, and the page fades from the next frame on.
      const swaps = new MutationObserver(() => { if (document.documentElement.dataset.vt !== undefined && open) shut(); });
      swaps.observe(document.documentElement, { attributeFilter: ["data-vt"] });
      const other = () => { if (open) shut(); }; // Photos or Documents in the other half lock all three
      window.addEventListener("private-lock", other);
      return () => { window.removeEventListener("private-lock", other); told.then((f) => f()); document.removeEventListener("visibilitychange", off); swaps.disconnect(); clearTimeout(closing); shuts++; ahead([]); blackOut(false); privateLock().catch(() => {}); };
    });
  }

  // ---- What shows ----
  let going = $state.raw(new Set<string>()); // on their way back: off the page at once
  const all = $derived([...life, ...windows]);
  const words = $derived(wordsOf(all)), hidden = $derived(wordsOf(secret));
  const stay = (l: Thing[]) => (going.size ? l.filter((t) => !going.has(t.key)) : l);
  const secs = $derived(sections(stay(find(all, words, q)), !web, stay(find(secret, hidden, q))));
  const flat = $derived(secs.flatMap((s) => s.items));
  const total = $derived(stay(all)), size = $derived(total.reduce((n, t) => n + t.size, 0));
  const byKey = $derived(new Map([...all, ...secret].map((t) => [t.key, t])));
  const shutKeys = $derived(new Set(secret.map((t) => t.key)));
  let reading = $state(""), bar = $state<HTMLElement>(), row = $state<HTMLElement>(); // the section that is being read, their names, and the row that stands

  // A row of names that is longer than the screen keeps the one being read in sight.
  $effect(() => {
    if (!bar || !reading || bar.scrollWidth <= bar.clientWidth) return;
    const on = bar.children[secs.findIndex((s) => s.id === reading)] as HTMLElement | undefined;
    if (on) bar.scrollTo({ left: on.offsetLeft - (bar.clientWidth - on.offsetWidth) / 2, behavior: "smooth" });
  });

  // ---- Looking at one ----
  let look = $state(""), last = ""; // the key of what is open, and of the one that was open last
  const at = $derived(look ? flat.findIndex((t) => t.key === look) : -1);
  $effect(() => { if (look) last = look; });
  const tileOf = (key: string) => document.querySelector<HTMLElement>(`[data-key="${CSS.escape(key)}"] .open`);
  async function closeLook() { await wall?.show(look); if (look) home(tileOf(look)?.querySelector<HTMLElement>(".shot")); look = ""; } // its tile is built first: its picture flies into it, and it has the focus then
  /** From a name on top to its section. The keys go on from its heading. */
  function goTo(id: string) { wall?.jump(id); document.getElementById(`bin-${id}`)?.focus({ preventScroll: true }); }

  // ---- Picking several ----
  let picking = $state(false), picked = $state.raw(new Set<string>()), from = 0;
  function clear() { picking = false; picked = new Set(); }
  /** The bar goes, and the keys go on where the last tick was. */
  function clearBar() { const key = flat[from]?.key; clear(); focusOn(key); }
  /** `row`: with Shift, all between this one and the one before. */
  function pick(n: number, row: boolean) {
    const next = new Set(picked), key = flat[n].key;
    if (row && picking) for (const t of flat.slice(Math.min(from, n), Math.max(from, n) + 1)) next.add(t.key);
    else if (!next.delete(key)) next.add(key);
    from = n; picking = true; picked = next;
  }
  /** The start of a pull over several: what it passes becomes as the first one becomes. */
  function begin(n: number) {
    const was = picked, on = !was.has(flat[n].key);
    from = n; picking = true;
    return (m: number) => { const next = new Set(was); for (const t of flat.slice(Math.min(n, m), Math.max(n, m) + 1)) if (on) next.add(t.key); else next.delete(t.key); picked = next; };
  }
  const whole = (s: Sec) => s.items.every((t) => picked.has(t.key));
  function pickAll(s: Sec) { const next = new Set(picked), off = whole(s); for (const t of s.items) if (off) next.delete(t.key); else next.add(t.key); picking = true; picked = next; }
  const chosen = $derived(flat.filter((t) => picked.has(t.key)));

  // ---- Putting back ----
  const rising = new Set<string>(); // their pictures lock together before they go
  let said = $state(""), way = $state<{ n: number; of: number }>(), stop = false, glide = $state(false);
  let quiet: ReturnType<typeof setTimeout> | undefined, calm: ReturnType<typeof setTimeout> | undefined;
  let sore = $state(""); // the key of the first thing that did not go back: its line stays until it is closed
  function say(line: string, bad = "") { clearTimeout(quiet); said = line; sore = bad; if (!bad) quiet = setTimeout(() => (said = ""), Math.max(7000, line.length * 90)); }
  const leave = (node: Element) => (hush ? { duration: 0 } : lift(node)({ direction: "out" }));
  /** What stays glides to its new place. */
  function move() { glide = true; clearTimeout(calm); calm = setTimeout(() => (glide = false), 320); }
  /** The picture stands whole for a moment, so he sees it. Then its tile goes up and away, and the others close the gap. */
  async function goes(keys: string[]) {
    const tiles = keys.map((key) => ({ key, el: tileOf(key)?.closest<HTMLElement>(".tile") })).filter((t) => t.el);
    if (!tiles.length) return;
    await new Promise((r) => setTimeout(r, 120));
    await riseAway(tiles);
  }
  /** Off the page. What did not work comes back with the reason. */
  async function back(l: Thing[]) {
    l = l.filter((t) => !going.has(t.key) && !rising.has(t.key));
    if (!l.length || way) return;
    const n = shuts, keys = l.map((t) => t.key), names = new Map(l.map((t) => [t.key, t]));
    const own = new Set(keys.filter((k) => shutKeys.has(k))), secretly = !!own.size; // asked now: the lock forgets which ones were private
    if (!look) { for (const k of keys) rising.add(k); await loosen(keys.map((key) => ({ key, el: tileOf(key)?.querySelector<HTMLElement>(".shot") }))); await goes(keys); for (const k of keys) rising.delete(k); }
    const place = flat.findIndex((t) => t.key === keys[0]), gone = new Set(keys);
    const next = flat.slice(place).find((t) => !gone.has(t.key)) ?? flat.slice(0, place).findLast((t) => !gone.has(t.key));
    asked++; // an answer on its way has them still
    said = ""; stop = false;
    if (look) look = next && kindOf(next) === kindOf(l[0]) ? next.key : "";
    move();
    going = new Set([...going, ...keys]);
    picked = new Set([...picked].filter((k) => !gone.has(k)));
    if (!picked.size) clear();
    if (!look) focusOn(next?.key);
    const done: Back[] = [];
    if (l.length > AT_ONCE) way = { n: 0, of: l.length };
    for (const part of chunks(l)) {
      if (stop) break;
      if (web) for (const t of part) done.push(await restore(paths.get(t.key) ?? "").then((to) => ({ key: t.key, name: to?.split(/[\\/]/).at(-1) || t.name, folder: t.from, error: "" }), (e) => ({ key: t.key, name: "", folder: "", error: String(e) })));
      else done.push(...await putBack(part.map((t) => t.key)).catch((e) => part.map((t) => ({ key: t.key, name: "", folder: "", error: String(e) }))));
      if (way) way = { ...way, n: done.length };
    }
    way = undefined;
    for (const d of done) if (!d.error && !own.has(d.key)) comes(`${d.folder}/${d.name}`);
    const ok = new Set(done.filter((d) => !d.error).map((d) => d.key));
    windows = windows.filter((t) => !ok.has(t.key)); life = life.filter((t) => !ok.has(t.key)); secret = secret.filter((t) => !ok.has(t.key));
    if (ok.size < l.length) move();
    going = new Set([...going].filter((k) => !gone.has(k)));
    if (!secretly || n === shuts) say(backLine(done, names) + (done.length < l.length ? ` ${many(l.length - done.length)} stay in the bin.` : ""), done.find((d) => d.error)?.key);
    stamp = ""; // the next answer brings the whole list
    load();
    if (open) loadSecret();
  }
  /** The keyboard goes on with this one. */
  async function focusOn(key?: string) {
    await tick();
    const has = document.activeElement;
    if (has && has !== document.body && !has.closest(".selbar, .says")) return;
    (key ? tileOf(key) : null)?.focus({ preventScroll: true });
  }

  // ---- Emptying ----
  let asks = $state(false), emptying = $state(false), broom = $state<HTMLElement>(), title = $state<HTMLElement>();
  const ask = $derived(emptyAsk(all.length + odd, all.reduce((n, t) => n + t.size, 0), count, unread));
  /** All of both bins, whatever section or word is on the screen. */
  async function empty() {
    asks = false;
    if (emptying || way) return;
    emptying = true;
    dismiss(); // what its Undo would bring back goes too
    look = said = problem = ""; clear();
    try {
      const { left, failed } = await emptyBins();
      asked++; // an answer on its way has them still
      windows = life = secret = []; count = 0; stamp = ""; q = "";
      await load();
      if (open) await loadSecret();
      if (!failed.length) say(emptyLine(left), left ? "left" : "");
    } catch (e) { problem = `The bin was not emptied. ${e}`; }
    emptying = false;
    await tick();
    if (document.activeElement === document.body) (broom ?? title)?.focus({ preventScroll: true }); // the button is gone with the things
  }
  const word = $derived(q.trim());
  const notAll = $derived(!!failed.length || !!odd || !!problem); // not all of it could be read: then it is not called empty
  function clearWord() { q = ""; document.querySelector<HTMLInputElement>(".does input")?.focus(); }
  closes(() => picking || q || look, () => { q = ""; look = ""; clear(); });
  $effect(() => (picking ? onBack(clear) : undefined));
  function keys(e: KeyboardEvent) {
    if (e.defaultPrevented || look || e.key !== "Escape" || !picking || e.target instanceof HTMLInputElement) return;
    clearBar(); e.preventDefault();
  }
</script>

<svelte:window onkeydown={keys} />

<header class="page-head">
  <div>
    <h1 class="page-title rise" tabindex="-1" bind:this={title} style="--d: 40ms">{ready && total.length ? many(total.length) : "Bin"}</h1>
    <p class="page-sub rise" style="--d: 70ms">
      {#if ready}{total.length ? `${room(size)}.` : notAll ? "Nothing that can be read now." : count ? "Only private things are in it." : ""}{:else}Reading the bin{/if}
    </p>
  </div>
  {#if total.length || q || open}<div class="does">
    <Seek bind:q hint="Find in the bin" label="Search the bin" marks={!!secs.length} />
  </div>{/if}
  {#if !ready || total.length || count}<HeadArt name="empty/bin" />{/if}
</header>

<Problem text={[problem, ...failed].filter(Boolean).join(" ")} />
{#if (problem || failed.length) && ready}<p class="again"><button class="btn sm" onclick={again}>Try again</button></p>{/if}

{#if count || open}<BinSecret bind:this={door} {count} {open} onopen={opened} onlock={shut} />{/if}
<div class="put"><Away words={[]} onback={(s) => say(`${s.title} is back with your ${s.kind === "Goal" ? "project" : s.kind.toLowerCase()}s.`)} onerror={(e) => (problem = String(e))} /></div>

{#snippet head(s: Sec)}
  <h2 class="media-h" class:picking id="bin-{s.id}" tabindex="-1"><span class="t">{s.title}</span><span class="n">{many(s.items.length)}{s.size ? `, ${room(s.size)}` : ""}</span>
    {#if picking}<button class="btn sm allof" onclick={() => pickAll(s)} aria-label="{whole(s) ? "Select none" : "Select all"} of {s.title}">{whole(s) ? "Select none" : "Select all"}</button>{/if}</h2>
  {#if s.line}<p class="line">{s.line}</p>{/if}
{/snippet}

{#snippet mark(t: Thing)}
  <span class="mark" class:life={t.left !== null} id="m-{t.key}">
    {#if t.left === null}<svg viewBox="0 0 24 24" role="img" aria-label="In the Windows bin"><path d="M4 5.8l7-1v6.7H4zM12.6 4.6L20 3.5v8h-7.4zM4 13h7v6.7l-7-1zM12.6 13H20v8l-7.4-1.1z" /></svg>
    {:else}<svg class="own" viewBox="0 0 24 24" role="img" aria-label="In the bin of Life OS"><path d="M7.200 3.500h9.600M4.900 7.300h14.200M5 11h14c1.200 0 2 .8 2 2v5.500c0 1.200-.8 2-2 2H5c-1.200 0-2-.8-2-2V13c0-1.200.8-2 2-2zM9.800 15.700h4.400" /></svg>{leftOf(t.left)}{/if}
  </span>
{/snippet}

{#snippet named(text: string)}{@const [a, b] = halves(text)}<b class="name" data-full={text}><span>{a}</span>{#if b}<i>{b}</i>{/if}</b>{/snippet}

{#snippet cell(t: Thing, n: number, s: Sec)}
  {@const on = picked.has(t.key)}
  {@const title = titleOf(t)}
  {@const place = nearOf(t, phone.current ? 20 : s.wall ? 24 : 34) || "A disk"}
  <div class="cell" class:tile={s.wall} class:row={!s.wall} class:on class:picking data-n={n} data-key={t.key}>
    <button class="open" aria-label="Open {title}" aria-describedby={s.wall ? `f-${t.key} e-${t.key} m-${t.key}` : `f-${t.key}`} onclick={() => (look = t.key)}>
      {#if s.wall}<span class="shot"><BinPic thing={t} secret={shutKeys.has(t.key)} /><span class="fmt" id="e-{t.key}">{formatOf(t)}</span>{@render mark(t)}</span>{:else}<BinIcon kind={kindOf(t)} />{/if}
      <span class="tx" id="f-{t.key}">
        <span class="top">{@render named(title)}{#if !s.wall}<span class="fmt">{formatOf(t)}</span>{/if}</span>
        <span class="facts">{t.size ? `${room(t.size)}, ` : ""}{whenOf(t.at, now, s.wall)}</span>
        <span class="facts"><span class="where">{place}</span>{#if !s.wall}{@render mark(t)}{/if}</span>
      </span>
    </button>
    <button class="chk" aria-label="Select {title}" aria-pressed={on} onclick={(e) => { e.stopPropagation(); pick(n, e.shiftKey); }}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg></button>
    <button class="back" aria-label="Put back {title}" onclick={(e) => { if (e.detail < 2) back([t]); }}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8.6 4.8Q6.3 6.9 4.2 9.3Q6.4 11.6 8.8 13.8M4.6 9.3Q9.6 9.1 14.2 9.3C17.6 9.4 19.8 11.4 19.8 14.4C19.8 17.4 17.6 19.3 14.2 19.4Q11.6 19.5 9 19.4" /></svg></button>
  </div>
{/snippet}

{#if ready}
  {@const any = !web && !!(total.length || count || odd)}
  {#if secs.length > 1 || any}<div class="kinds" bind:this={row} use:strip={".jump, .empty"}>
    {#if secs.length > 1}<nav class="jump nobar pane selfglass" aria-label="Sections" bind:this={bar}>
      {#each secs as s (s.id)}<button aria-current={reading === s.id ? "true" : undefined} onclick={() => goTo(s.id)}>{s.id === "apps" ? "Apps" : s.title}<span>{s.items.length.toLocaleString("en-GB")}</span></button>{/each}
    </nav>{/if}
    {#if any}<button class="btn pri empty" bind:this={broom} aria-haspopup="dialog" aria-expanded={asks} disabled={emptying || !!way} onclick={() => (asks = !asks)}>
      <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4.500 7.200Q12 6.500 19.500 7.200M9.300 6.800Q9.200 3.900 12 3.900Q14.800 3.900 14.700 6.800M6.200 7.300L7.200 18.200C7.300 19.700 8.200 20.500 9.700 20.500L14.300 20.500C15.800 20.500 16.700 19.700 16.800 18.200L17.800 7.300M10.200 11L10.500 16.500M13.800 11L13.500 16.500" /></svg>{emptying ? "Emptying…" : "Empty bin"}</button>{/if}
  </div>{/if}
  {#if secs.length}
    <div class="things rise" class:foot={picking} style="--d: 100ms" use:holdSelect={{ armed: () => picking, begin, from: ".chk" }}>
      <BinWall bind:this={wall} bind:at={reading} bar={row} {secs} {glide} {head} {cell} />
    </div>
  {:else if word}
    <div class="none"><Art name="empty/search" width={150} /><p>Nothing in the bin matches “{word}”.</p><button class="btn sm" onclick={clearWord}>Clear search</button></div>
  {:else if !notAll && !count}
    <div class="none"><Art name="empty/bin" width={190} /><p>The bin is empty. What you delete stands here, and one press puts it back.</p></div>
  {/if}
  {#if odd}<p class="rest">{many(odd, "more thing")} in the Windows bin cannot be read here. Windows may still show {odd === 1 ? "it" : "them"}.</p>{/if}
{:else}
  <div class="hold" role="status" aria-label="Reading the bin">{#each { length: 12 } as _, n (n)}<span class="skel" style:--n={n}></span>{/each}</div>
{/if}

{#if picking || way}
  <div class="selbar float" class:up={!!undo.key} data-foot transition:lift>
    {#if way}<span class="count" role="status">{way.n.toLocaleString("en-GB")} of {way.of.toLocaleString("en-GB")} are back</span><button class="btn sm" onclick={() => (stop = true)}>Stop</button>
    {:else}
      <span class="count" role="status">{chosen.length.toLocaleString("en-GB")} selected</span>
      <button class="btn pri sm" disabled={!chosen.length} onclick={() => back(chosen)}>Put back {chosen.length ? chosen.length.toLocaleString("en-GB") : ""}</button>
      <button class="btn sm" onclick={clearBar}>Clear</button>
    {/if}
  </div>
{/if}
<div class="says" class:high={picking || !!way || !!undo.key} role="status" use:portal>{#if said}<p class="float" class:sore in:lift out:leave>{said}{#if sore}<button class="btn sm" onclick={() => { said = ""; focusOn(sore); }}>Close</button>{/if}</p>{/if}</div>

{#if asks && broom}
  <Pop at={broom} label={ask[0]} question onclose={() => (asks = false)}>
    <p><b>{ask[0]}</b><br />{ask[1]}</p>
    <div class="two"><button class="btn" data-first onclick={() => { asks = false; broom?.focus({ preventScroll: true }); }}>Keep them</button><button class="btn pri" onclick={empty}>Empty bin</button></div>
  </Pop>
{/if}

{#if at >= 0}<BinLook list={flat} {at} {web} onstep={(n) => (look = flat[n].key)} onback={(t) => back([t])} onclose={closeLook} back={() => tileOf(look || last)} />{/if}

<style>
  .does { display: flex; align-items: center; justify-content: flex-end; gap: 10px 16px; }
  .open { text-shadow: inherit; } /* a button drops the patch of page colour that bare words have on a wallpaper */
  .put { margin: -8px 0 14px; }
  .again { margin: -4px 0 12px; }

  /* The names of the sections stay in reach while the page goes by under them. */
  .kinds { position: sticky; top: calc(var(--top) + 4px); z-index: 4; display: flex; align-items: center; gap: 12px; width: fit-content; max-width: 100%; margin: 0 0 18px -6px; }
  :global(html[data-bg="pic"]) .kinds { margin-left: 0; } /* what is under it has edges there */
  .empty { flex: none; min-width: 214px; /* room for "Emptying…" */ min-height: 54px; padding: 8px 26px; gap: 10px; font-size: 18px; font-weight: 700; }
  .empty svg { width: 24px; height: 24px; }
  .jump { display: flex; gap: 2px; min-width: 0; padding: 4px; overflow: auto hidden; border-radius: 999px; background: var(--glass-solid); border: 1px solid var(--glass-edge); box-shadow: var(--shadow), var(--glass-shine); }
  .jump button { flex: none; min-height: 34px; padding: 0 13px; border-radius: 999px; font-size: 14px; font-weight: 600; color: var(--ink-soft); white-space: nowrap; transition: color 150ms var(--ease-out), background-color 150ms var(--ease-out); }
  .jump button[aria-current] { color: var(--ink); background: var(--hover); }
  .jump span { margin-left: 6px; font-weight: 400; color: var(--ink-soft); font-variant-numeric: tabular-nums; }

  .foot { padding-bottom: 90px; }
  h2 { display: flex; align-items: baseline; min-width: 0; height: 32px; white-space: nowrap; }
  .t { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  .n { flex: none; margin-left: 10px; font-size: 15px; font-weight: 400; letter-spacing: 0; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .allof { align-self: center; margin-left: auto; }
  .line { margin: 0; font-size: 14px; color: var(--ink-soft); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  .cell { position: relative; width: 100%; height: 100%; -webkit-touch-callout: none; user-select: none; }
  .open { display: block; width: 100%; height: 100%; padding: 0; text-align: left; border-radius: 16px; transition: transform 140ms var(--ease-out), background-color 140ms var(--ease-out); }
  .open:active { transform: scale(0.985); }
  .tx { display: block; min-width: 0; }
  .top { display: flex; align-items: center; gap: 8px; min-width: 0; }
  .name { flex: 0 1 auto; display: flex; min-width: 0; font-size: 14.5px; font-weight: 650; line-height: 1.35; white-space: pre; }
  .name span { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  .name i { flex: none; font-style: normal; }
  .facts { display: flex; align-items: center; gap: 10px; font-size: 13px; line-height: 1.35; color: var(--ink-soft); font-variant-numeric: tabular-nums; white-space: nowrap; }
  .where { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  .fmt { flex: none; padding: 1px 7px; border-radius: 999px; font-size: 12px; font-weight: 600; letter-spacing: 0.01em; color: var(--ink-soft); background: var(--hover); }
  .mark { flex: none; display: inline-flex; align-items: center; font-size: 12.5px; }
  .mark svg { width: 13px; fill: color-mix(in srgb, var(--ink) 50%, transparent); }
  .mark.life { gap: 5px; font-weight: 600; color: var(--ink); }
  .mark .own { fill: none; stroke: currentColor; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; }

  /* A picture with its words under it. */
  .shot { text-shadow: none; position: relative; display: block; width: 100%; aspect-ratio: 4 / 3; border-radius: 14px; overflow: hidden; background: var(--hover); transition: transform 140ms var(--ease-out); }
  .shot .fmt, .shot .mark { position: absolute; bottom: 7px; padding: 1px 8px; border-radius: 999px; background: var(--glass-solid); color: var(--ink); }
  .shot .fmt { left: 7px; }
  .shot .mark { right: 7px; min-height: 20px; font-size: 12px; }
  .shot .mark:not(.life) svg { fill: var(--ink); }
  .tile .tx { padding: 7px 40px 0 3px; }
  :global(html[data-bg="pic"]) .tile .tx { margin-top: 5px; padding: 4px 40px 5px 10px; border-radius: 12px; background: color-mix(in oklab, var(--card) 80%, transparent); } /* no blur: a wall of these scrolls */
  .tile.on .shot { transform: scale(0.93); }
  .tile .back { right: -4px; bottom: 12px; }
  .tile .chk { top: 8px; left: 8px; }

  .row .open { display: flex; align-items: center; gap: 14px; padding: 6px 90px 6px 8px; }
  .row .tx { flex: 1; }
  :global(html[data-bg="pic"]) .row { border-radius: 16px; background: color-mix(in oklab, var(--card) 80%, transparent); } /* the same patch as under a picture */
  .row.on .open { background: var(--accent-tint); }
  .row .back { right: 8px; top: calc(50% - 20px); }
  .row .chk { top: calc(50% - 14px); right: 52px; border-color: color-mix(in srgb, var(--ink) 45%, transparent); background: none; }

  .back { position: absolute; z-index: 1; display: grid; place-items: center; width: 40px; height: 40px; padding: 0; border-radius: 50%; color: var(--ink-soft); transition: color 130ms var(--ease-out), background-color 130ms var(--ease-out), transform 130ms var(--ease-out); }
  .back:active { transform: scale(0.92); }
  .back svg { width: 21px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .chk { position: absolute; z-index: 1; display: grid; place-items: center; width: 28px; height: 28px; padding: 0; border-radius: 50%; border: 2px solid #fff; background: rgb(18 8 10 / 0.4); opacity: 0; transition: opacity 120ms var(--ease-out), background-color 120ms var(--ease-out); }
  .chk svg { width: 15px; height: 15px; fill: none; stroke: #fff; stroke-width: 2.2; stroke-linecap: round; stroke-linejoin: round; opacity: 0; }
  .picking .chk, .chk:focus-visible { opacity: 1; }
  .cell.on .chk { opacity: 1; background: var(--accent); border-color: var(--accent); }
  .on .chk svg { opacity: 1; stroke: var(--accent-ink); }
  @media (hover: hover) and (pointer: fine) {
    .cell:hover .chk { opacity: 1; }
    .row .open:hover { background: var(--hover); }
    .back:hover { color: var(--ink); background: var(--hover); }
    .jump button:hover { color: var(--ink); }
  }

  .selbar { position: fixed; z-index: 7; left: 50%; bottom: 24px; translate: -50% 0; display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 8px; width: max-content; max-width: calc(100vw - 32px); padding: 8px 10px 8px 20px; border-radius: 26px; font-size: 14.5px; }
  .selbar.up { bottom: 80px; } /* over the line that offers Undo */
  .selbar .btn { min-height: 36px; padding: 4px 14px; font-size: 14px; }
  .count { min-width: 84px; font-weight: 600; font-variant-numeric: tabular-nums; }
  .says { position: fixed; z-index: 60; left: 0; right: 0; bottom: 24px; display: grid; justify-items: center; padding: 0 16px; pointer-events: none; }
  .says.high { bottom: 84px; }
  .says p { margin: 0; max-width: min(620px, 100%); padding: 10px 20px; border-radius: 22px; font-size: 14.5px; overflow-wrap: anywhere; pointer-events: auto; }
  .says .sore { display: flex; align-items: center; gap: 14px; padding-right: 10px; }
  .sore .btn { flex: none; }

  .none { display: grid; justify-items: center; gap: 12px; padding: 40px 0; text-align: center; font-size: 16px; color: var(--ink-soft); }
  .none p { margin: 0; max-width: 440px; overflow-wrap: anywhere; text-wrap: balance; }
  .rest { margin: 26px 2px 6px; font-size: 14px; color: var(--ink-soft); }
  .hold { display: grid; grid-template-columns: repeat(auto-fill, minmax(200px, 1fr)); gap: 14px; margin-top: 64px; }
  .hold .skel { aspect-ratio: 1; border-radius: 14px; }
  .hold .skel::after { animation-delay: calc(var(--n, 0) * 60ms); }

  /* No hover under a finger: the mark is always there, smaller to look at than to press. */
  @media (hover: none) {
    .chk { opacity: 0.85; width: 24px; height: 24px; border-width: 1.5px; }
    .chk::after { content: ""; position: absolute; inset: -10px; }
  }
  @media (max-width: 720px) {
    .does { flex: 1 1 100%; flex-wrap: wrap; min-width: 0; }
    /* Two narrow pictures beside each other: the words need their whole width, so the way back stands on the picture. */
    .tile .tx { padding-right: 0; }
    .tile .back { top: 0; right: 0; bottom: auto; color: #fff; }
    .tile .back::before { content: ""; position: absolute; z-index: -1; inset: 5px; border-radius: 50%; background: rgb(18 8 10 / 0.55); }
    .kinds { margin: 0 0 14px; }
    .empty { min-width: 178px; padding: 8px 18px; font-size: 16px; }
    .jump button { min-height: 44px; }
    h2.picking .n { display: none; } /* "Select all" needs the room */
    .back { width: 44px; height: 44px; }
    .row .back { right: 0; top: calc(50% - 22px); }
    .row .open { padding: 6px 86px 6px 4px; }
    .foot { padding-bottom: 150px; }
    .selbar { bottom: var(--bottom, 44px); width: calc(100vw - 16px); }
    .selbar.up { bottom: calc(var(--bottom, 44px) + 56px); }
    .selbar .btn { min-height: 44px; }
    .says { bottom: calc(var(--bottom, 44px) + 4px); }
    .says.high { bottom: calc(var(--bottom, 44px) + 66px); }
    .hold { grid-template-columns: repeat(2, 1fr); margin-top: 58px; }
  }
</style>

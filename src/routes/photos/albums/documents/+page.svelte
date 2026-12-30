<!-- Documents: an album of photos and PDFs of important papers, behind the PIN of the private photos. The PIN keeps this page shut, and
     once the rescue file is saved the files are encrypted (vault.rs). The page holds nothing longer than it must: it empties itself when it is left, when the app says
     that you go away (private.rs, `shut`) and after five minutes, and it writes no name into an address, a title, a log or the storage of the window. -->
<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { flushSync } from "svelte";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { addDocs, blackOut, deleteDoc, keepSmall, listDocs, smallOf, setDoc, undeleteDoc, type Gone } from "$lib/documents/api";
  import Door from "$lib/documents/Door.svelte";
  import { endsSays, inOrder, KINDS, near, type Doc } from "$lib/documents/logic";
  import Rescue from "$lib/documents/Rescue.svelte";
  import Old from "$lib/documents/Old.svelte";
  import Sheet from "$lib/documents/Sheet.svelte";
  import { privateLock, privateState, type Private } from "$lib/media/library";
  import type { Near } from "$lib/near-logic";
  import { onPhone } from "$lib/phone";
  import { ymd } from "$lib/plan-logic";
  import Problem from "$lib/ui/Problem.svelte";
  import { atOnce } from "$lib/ui/glides";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { beforeOut } from "$lib/shell/split.svelte";
  import { offerBack } from "$lib/undo.svelte";

  const away = onPhone(); // the laptop answers a phone nothing about the papers (link/table.rs)
  let lock = $state.raw<Private>(), list = $state.raw<Doc[]>([]), gone = $state.raw<Gone[]>([]), closed = $state(0), lost = $state(0);
  let today = $state(ymd(new Date())), open = $state(""), problem = $state(""), note = $state("");
  let sheet = $state<{ last: () => Promise<boolean> }>(), door = $state<{ clear: () => void }>();
  const inside = $derived(!!lock?.open);
  const docs = $derived(inOrder(list, today)), doc = $derived(list.find((d) => d.id === open));

  let asked = 0, shuts = 0; // only the newest answer counts, and none that was asked for before all was locked
  let locking: Promise<unknown> = away ? Promise.resolve() : privateLock().catch(() => {}); // a page that opens never finds it open
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function load() {
    const n = ++asked;
    try {
      await locking;
      const s = await privateState(), all = s.open ? await listDocs() : { list: [], shut: 0, lost: 0, gone: [] };
      if (n !== asked) return;
      today = ymd(new Date());
      lock = s; list = all.list; gone = all.gone; closed = all.shut; lost = all.lost; problem = "";
    } catch (e) {
      if (n !== asked) return;
      if (/^Locked/.test(String(e))) shut().then(load); else problem = String(e);
    }
  }

  /** Takes every paper off the screen in this very moment, saves a word that was being typed, and locks. */
  function shut() {
    clearTimeout(timer);
    asked++; shuts++;
    atOnce();
    const last = sheet?.last();
    if (inside) note = "";
    door?.clear();
    if (lock) lock = { ...lock, open: false };
    list = []; gone = []; open = problem = ""; closed = lost = 0;
    flushSync();
    requestAnimationFrame(() => requestAnimationFrame(() => { if (!lock?.open) blackOut(false); })); // not `inside`: the page can be gone by then
    return (locking = Promise.resolve(last).then((ok) => { if (ok === false) note = "The last change was not saved."; return privateLock(); }).catch(() => {}));
  }

  if (!away) load();
  // Before this page fades out in the page change, or the other half of the window changes. In its half it asks for the PIN again.
  beforeOut((stays) => { shut(); if (stays) load(); });
  $effect(() => {
    if (away) return;
    const leave = () => shut().then(load), hide = () => { if (document.hidden) leave(); };
    const told = getCurrentWindow().listen("private-lock", leave); // made small, the idle screen, Win+L, sleep: it is locked already
    const back = () => { if (inside) load(); };
    document.addEventListener("visibilitychange", hide);
    window.addEventListener("focus", back);
    const other = () => { if (inside) leave(); }; // the private photos beside it lock both
    window.addEventListener("private-lock", other);
    // A change of the page with no navigation: the window is marked first, and the page fades from the next frame on. The mark that goes at its end locks nothing: what was opened meanwhile stays.
    const swaps = new MutationObserver(() => { if (document.documentElement.dataset.vt !== undefined && inside) shut().then(load); });
    swaps.observe(document.documentElement, { attributeFilter: ["data-vt"] });
    return () => { told.then((off) => off()); document.removeEventListener("visibilitychange", hide); window.removeEventListener("focus", back); window.removeEventListener("private-lock", other); swaps.disconnect(); clearTimeout(timer); asked++; shuts++; blackOut(false); privateLock().catch(() => {}); };
  });

  async function opened() {
    const n = shuts;
    await blackOut(true); // first the black screen, then the papers
    if (n !== shuts) return void shut();
    clearTimeout(timer);
    timer = setTimeout(() => shut().then(load), 5 * 60_000); // the app locks by then too (private.rs)
    await load();
    if (!lock?.open) return void shut(); // you left while the PIN was looked at
    smalls();
  }

  // ---- The small pictures: made here once, then kept in the card ----
  const tried = new Set<string>();
  async function smalls() {
    for (const d of list.filter((d) => !d.small && !tried.has(d.id))) {
      const n = shuts;
      tried.add(d.id);
      try {
        const small = await smallOf(d);
        if (n !== shuts) return void tried.delete(d.id); // locked halfway: made at the next opening
        await keepSmall(d.id, small);
        if (n === shuts) list = list.map((x) => (x.id === d.id ? { ...x, small } : x));
      } catch { /* a card with no picture shows its kind of file */ }
      if (n !== shuts) return void tried.delete(d.id);
    }
  }

  let adding = $state(false);
  /** `old`: a day of papers.md. The new paper takes its name and its day. Gives true when it is in. */
  async function add(old?: Near) {
    let done = false;
    adding = true;
    const n = shuts;
    try {
      const ids = await addDocs();
      if (old && ids.length) { await setDoc(ids[0], old.name, /passport/i.test(old.name) ? KINDS[0] : null, old.date); done = true; } // a passport is said 9 months before
      if (n === shuts && ids.length) {
        await load();
        const one = ids.length === 1;
        note = `${one ? "It is" : `${ids.length} are`} in here now. ${one ? "The file" : "The files"} that you picked ${one ? "is" : "are"} still in the old place. When you delete ${one ? "it" : "them"} there, ${one ? "it stays" : "they stay"} in the bin until you empty the bin.`;
        if (one) open = ids[0];
        smalls();
      }
    } catch (e) { if (n === shuts) problem = String(e); }
    adding = false;
    return done;
  }

  async function remove(d: Doc) {
    open = "";
    list = list.filter((x) => x.id !== d.id);
    try { await deleteDoc(d.id); offerBack("Deleted", "a document", () => undeleteDoc(d.id)); } catch (e) { problem = String(e); }
    const was = problem;
    await load();
    if (was) problem = was;
  }
  async function bringBack(g: Gone) {
    gone = gone.filter((x) => x.id !== g.id);
    let bad = "";
    try { await undeleteDoc(g.id); } catch (e) { bad = String(e); }
    await load();
    if (bad) problem = bad;
  }

  const stop = (e: Event) => e.preventDefault();
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="page" oncopy={stop} oncut={stop} ondragstart={stop}>
  <header class="page-head">
    <div>
      <a class="btn sm back" href="/photos/albums"><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M9.5 3.5L5 8l4.5 4.5" /></svg>Albums</a>
      <h1 class="page-title rise">Documents</h1>
      <p class="page-sub rise" style="--d: 30ms">{inside ? "Open for 5 minutes. A screenshot of it is black." : "Photos and PDFs of important papers, behind your PIN."}</p>
    </div>
    {#if inside}
      <div class="acts rise" style="--d: 60ms">
        <button class="btn" onclick={() => shut().then(load)}>Lock</button>
        <button class="btn pri" disabled={adding} onclick={() => add()}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3.5v9M3.5 8h9" /></svg>Add</button>
      </div>
    {/if}
    {#if !inside || docs.length}<HeadArt name="empty/documents" />{/if}
  </header>

  <Problem text={problem} />
  {#if note}<p class="note rise" role="status">{note} <button class="btn sm" onclick={() => (note = "")}>OK</button></p>{/if}
  {#if closed}
    <p class="note" role="alert">{closed === 1 ? "1 locked document of an older Life OS is here. It is left as it is." : `${closed} locked documents of an older Life OS are here. They are left as they are.`}</p>
  {/if}
  {#if lost}<p class="note" role="alert">{lost === 1 ? "1 paper cannot be read: a piece of it is missing." : `${lost} papers cannot be read: a piece of each is missing.`} OneDrive may still bring it. Its web page can bring back a deleted file.</p>{/if}

  {#if away}
    <p class="empty">Your documents open only on the laptop.</p>
  {:else if !lock}
    <Skeleton lines={3} h={240} />
  {:else if !inside}
    <Door {lock} onopen={opened} bind:this={door} />
  {:else}
    <Rescue state={lock} onchange={load} />
    {#if docs.length}
      <div class="grid rise" style="--d: 90ms">
        {#each docs as d (d.id)}
          <button class="card doc" onclick={() => (open = d.id)}>
            <span class="pic">{#if d.small}<img src={d.small} alt="" draggable="false" />{:else}<i>{d.what === "pdf" ? "PDF" : "Photo"}</i>{/if}</span>
            <b>{d.name}</b>
            <span class="sub">{d.copy ? "Second copy" : d.kind || "No kind"}</span>
            {#if d.ends}<span class="sub" class:near={near(d, today)}>{endsSays(d.ends, today)}</span>{/if}
          </button>
        {/each}
      </div>
    {:else}
      <section class="empty rise" style="--d: 90ms"><Art name="empty/travel" width={200} /><p>Nothing here yet. Start with a photo of your passport.</p></section>
    {/if}
    {#if gone.length}
      <section class="card bin rise" style="--d: 110ms" aria-label="Deleted papers">
        <h2>Deleted papers</h2>
        <p>Each one can come back for 7 days. Then it goes to the bin of Windows.</p>
        <ul>{#each gone as g (g.id)}<li><b>{g.name}</b><span>{g.left <= 1 ? "Last day" : `${g.left} days left`}</span><button class="btn sm" aria-label={`Bring back ${g.name}`} onclick={() => bringBack(g)}>Bring back</button></li>{/each}</ul>
      </section>
    {/if}
  {/if}
  {#if away || lock}<Old {today} ontake={inside ? add : undefined} />{/if}
</div>

{#if inside && doc}
  {#key doc.id}<Sheet bind:this={sheet} {doc} {today} onclose={() => (open = "")} ondelete={remove} onsaved={load} />{/key}
{/if}

<style>
  .page { -webkit-user-select: none; user-select: none; }
  .back { margin-bottom: 10px; }
  .back svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .acts svg { margin-left: -2px; }
  .note { display: flex; align-items: center; gap: 6px 14px; margin: 0 0 16px; padding: 10px 12px 10px 18px; border-radius: 16px; font-size: 14.5px; background: var(--glass-gold); }
  .note .btn { flex: none; margin-left: auto; }
  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(230px, 1fr)); gap: 16px; }
  .doc { display: grid; align-content: start; gap: 1px; min-width: 0; padding: 10px 10px 14px; text-align: left; transition: transform 140ms var(--ease-out); }
  .doc:active { transform: scale(0.985); }
  .pic { display: grid; place-items: center; aspect-ratio: 3 / 2; margin-bottom: 10px; overflow: hidden; border-radius: 13px; background: var(--card-2); }
  .pic img { width: 100%; height: 100%; object-fit: cover; object-position: top; }
  .pic i { font-style: normal; font-size: 15px; font-weight: 600; color: var(--ink-faint); }
  .doc b, .sub { padding: 0 6px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .doc b { font-size: 16.5px; }
  .sub { font-size: 14px; color: var(--ink-soft); }
  .sub.near { font-weight: 600; color: var(--accent); }
  .empty { display: grid; justify-items: center; gap: 14px; padding: 34px 20px 40px; text-align: center; }
  .empty p { margin: 0; font-size: 16px; font-weight: 600; text-wrap: balance; }
  .bin { margin-top: 18px; padding: 18px 20px 10px; }
  .bin ul { margin: 8px 0 0; padding: 0; list-style: none; }
  .bin li { display: flex; align-items: center; gap: 14px; min-height: 46px; border-top: 1px solid var(--card-line); font-size: 15px; }
  .bin li b { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 600; }
  .bin li span { flex: none; font-size: 14px; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .doc:hover { transform: translateY(-2px); } .doc:hover:active { transform: scale(0.985); } }
  @media (max-width: 720px) {
    .acts { flex: 1 1 100%; }
    .acts .btn { flex: 1; min-height: 44px; }
    .back { min-height: 44px; }
    .grid { grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 10px; }
    .page section .btn { min-height: 44px; }
  }
</style>

<!-- PC > Apps: which apps do I have, and which start by themselves? Apps, games and command line tools stand in three sections, one under the
     other. A row has the icon, the name, the size and a small switch for the start with Windows. A press or a right click on it shows what the app
     can do: open, update, uninstall. A new version stands on the row as a green button. What starts with Windows and belongs to no app of the
     list has a section of its own at the end. -->
<script module lang="ts">
  // Kept outside the page: an uninstall goes on when the user looks at another page.
  let going = $state.raw<string[]>([]); // the Store apps Windows takes away now
  let told = $state.raw<{ id: string; text: string; bad?: boolean; /** Windows can uninstall it, Life OS cannot */ there?: boolean } | null>(null);
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { page } from "$app/state";
  import { goto } from "$app/navigation";
  import { invoke } from "@tauri-apps/api/core";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import AppIcon from "$lib/pc/AppIcon.svelte";
  import AppMenu from "$lib/pc/AppMenu.svelte";
  import Seek from "$lib/settings/Seek.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import GameFolders from "$lib/pc/GameFolders.svelte";
  import StartLine from "$lib/pc/StartLine.svelte";
  import Group from "$lib/pc/Group.svelte";
  import { room } from "$lib/pc/activity-logic";
  import { FIRST, STEP, grow } from "$lib/pc/grow";
  import { marked, parts, SAID, type Folder, type Mark, type Row } from "$lib/pc/app-rows";
  import { fresh as newer, middle, pick, sortOf, upTo, why, type By } from "$lib/pc/apps-logic";
  import { advice, byApp, find, starting, windowless, type Row as Entry } from "$lib/pc/startup-logic";
  import { Starts } from "$lib/pc/starts.svelte";
  import { sayWhat } from "$lib/pc/what";
  import { opensAt } from "$lib/shell/new.svelte";
  import { updates } from "$lib/pc/updates.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { remember } from "$lib/remember";
  import { offerBack } from "$lib/undo.svelte";
  import { closes } from "$lib/shell/first.svelte";

  const web = "web" in document.documentElement.dataset; // on the paired phone: look only
  type Kept = { list: Row[] | null; folders: Folder[]; q: string; by: By; entries: Entry[] | null };
  const kept: Partial<Kept> = remember("pc.apps", (): Kept => ({ list, folders, q, by, entries: starts.list }));
  let list = $state.raw<Row[] | null>(kept.list ?? null);
  let folders = $state.raw<Folder[]>(kept.folders ?? []);
  let q = $state(kept.q ?? "");
  let by = $state<By>(sortOf(kept.by));
  let only = $state.raw<Set<string> | null>(null); // the entries that started with Windows when these alone were asked for
  let measuring = $state(false);
  let menu = $state.raw<{ id: string; at: HTMLElement; point?: { x: number; y: number }; offer?: boolean } | null>(null); // the app whose choices show, and its row
  closes(() => menu || q || only, () => { menu = null; q = ""; only = null; });
  const starts = new Starts(kept.entries);
  opensAt("app", (name) => (q = name));
  // "/pc/apps#start-up", as the old page of this name leads here.
  $effect(() => {
    if (page.url.hash !== "#start-up" || !starts.list) return;
    untrack(() => { if (!q) starters(); goto(page.url.pathname, { replaceState: true, keepFocus: true, noScroll: true }); });
  });
  let problem = $state("");
  let built = $state(FIRST * 2); // a long list builds more as you come near its end
  $effect.pre(() => { q; only; by; built = FIRST * 2; }); // another list starts at its top again

  const tried = new Set<string>(); // asked for its size once: an app without a folder never gets one
  async function load() {
    if (!web) {
      invoke<Folder[]>("apps_folders").then((f) => (folders = f), () => {});
      starts.load();
    }
    try {
      list = await invoke<Row[]>("apps_list");
      problem = "";
      const fresh = list.filter((a) => a.size === null && !a.gone && !tried.has(a.id));
      if (web || measuring || !fresh.length) return;
      for (const a of fresh) tried.add(a.id);
      measuring = true;
      const found = await invoke<Record<string, number>>("apps_measure");
      list = list.map((a) => (a.size === null && found[a.id] ? { ...a, size: found[a.id] } : a));
    } catch (e) { problem = String(e); }
    measuring = false;
  }
  $effect(() => {
    going; // one is gone, or it stays
    load();
    window.addEventListener("focus", load); // back from an uninstaller
    return () => window.removeEventListener("focus", load);
  });
  $effect(() => {
    const look = () => updates.open(!web);
    look();
    window.addEventListener("focus", look); // an app may have closed in the meantime
    return () => window.removeEventListener("focus", look);
  });
  const save = (on: boolean) => setPref("updatesAuto", on).then(() => (problem = ""), (e) => (problem = String(e)));

  let busy = ""; // a double click must not start it twice
  async function act(a: Row, command: "app_open" | "app_uninstall", text: string) {
    if (busy === a.id || going.includes(a.id)) return;
    busy = a.id;
    setTimeout(() => { if (busy === a.id) busy = ""; }, 2000);
    told = null;
    const here = command === "app_uninstall" && a.kind === "store"; // no window opens, and the answer comes when it is gone
    if (here) going = [...going, a.id];
    try {
      await invoke(command, { id: a.id });
      if (here) { list = (list ?? []).filter((x) => x.id !== a.id); return; }
      const now = (told = { id: a.id, text });
      setTimeout(() => { if (told === now) { told = null; if (menu?.id === a.id) menu = null; } }, 2500); // by then it is open
    } catch (e) { told = { id: a.id, text: String(e), bad: true, there: command === "app_uninstall" }; }
    finally { if (here) going = going.filter((id) => id !== a.id); }
  }
  const windowsList = () => invoke("apps_settings").catch((e) => (problem = String(e)));

  /** A choice about one app. It shows at once, and the bar at the bottom takes it back. */
  async function mark(a: Row, what: Mark) {
    menu = told = null;
    list = marked(list ?? [], a.name, what);
    try {
      await invoke("apps_mark", { id: a.id, what });
      const said = SAID[what];
      if (said) offerBack(said.verb, a.name, () => invoke("apps_mark", { id: a.id, what: said.back }));
    } catch (e) { await load(); problem = String(e); } // the file says what holds
  }

  /** The rows with a new version. One that the list does not know has a row with only that. */
  const news = $derived(newer(updates.state ?? { at: 0, auto_at: 0, missing: false, items: [] }));
  const rows = $derived([...(list ?? []), ...(list ? news.other : []).map((i): Row => ({ id: `w:${i.id}`, name: i.name, version: i.version, publisher: "", size: null, game: false, kind: "other", open: false, uninstall: false, from: "", tool: false, gone: false, hidden: false, icon: null }))].sort((a, b) => a.name.localeCompare(b.name)));
  const of = (id: string) => news.by.get(id) ?? (id.startsWith("w:") ? news.other.find((i) => `w:${i.id}` === id) : undefined);
  const waits = $derived([...news.by.values(), ...news.other].filter((i) => !i.held).length);
  const all = $derived(parts(rows));
  // What starts with Windows stands on the row of its app. A hidden app has no row, so its entry stands with the rest.
  const entries = $derived(byApp(starts.list ?? [], new Set(rows.filter((a) => !a.hidden).map((a) => a.id))));
  const seen = (l: Row[]) => pick(only ? l.filter((a) => entries.by.get(a.id)?.some((e) => only!.has(e.key))) : l, q, by);
  const sections = $derived([
    { title: "Apps", rows: seen(all.apps) },
    { title: "Games", rows: seen(all.games) },
    { title: "Command line", rows: seen(all.tools), line: "They run in a terminal and have no window that Windows could open." },
  ].filter((s) => s.rows.length));
  const hidden = $derived(only ? [] : pick(all.hidden, q, by));
  const rest = $derived(find(only ? entries.rest.filter((e) => only!.has(e.key)) : entries.rest, q));
  const upto = $derived(upTo([...sections.map((s) => s.rows.length), rest.length], built));
  const whole = $derived(built >= sections.reduce((n, s) => n + s.rows.length, 0)); // each row of the three sections stands
  const more = $derived(built < sections.reduce((n, s) => n + s.rows.length, rest.length));
  const weigh = (l: Row[]) => l.reduce((n, a) => n + (a.size ?? 0), 0);
  const shown = $derived(sections.flatMap((s) => s.rows));
  const total = $derived(weigh(shown));
  const there = $derived(list ? all.apps.length + all.games.length + all.tools.length : 0);
  const begins = $derived(starting(starts.list ?? [])), count = $derived(begins.filter((e) => !e.gone).length);
  /** Only what starts with Windows. A row stays after its switch, until all show again. */
  const starters = () => (only = begins.length ? new Set(begins.map((e) => e.key)) : null);
  const safe = $derived(begins.filter((e) => advice(e)?.safe).length);
  const open = $derived(menu && rows.find((a) => a.id === menu!.id));
  function show(a: Row, at: HTMLElement, more: { point?: { x: number; y: number }; offer?: boolean } = {}) {
    if (told?.id !== a.id || menu) told = null;
    menu = { id: a.id, at, ...more };
  }
</script>

<header class="page-head">
  <div>
    <h1 class="page-title rise" style="--d: 40ms">{there ? `${there} ${there === 1 ? "app" : "apps"}` : "Apps"}</h1>
    <p class="page-sub rise" style="--d: 70ms">
      {#if only}{count} {count === 1 ? "starts" : "start"} with Windows. Fewer is faster{safe ? `, and ${safe} ${safe === 1 ? "is" : "are"} safe to turn off` : ""}. <button class="link" onclick={() => (only = null)}>Show all apps</button>
      {:else if list}{total ? `${room(total)} in all.` : shown.length ? "" : "No apps."}{waits ? ` ${waits} ${waits === 1 ? "has" : "have"} a new version.` : ""}
        {#if begins.length}<span class="keep"><button class="link" onclick={starters}>{count} {count === 1 ? "starts" : "start"} with Windows</button>.</span>{:else if starts.list}None starts with Windows.{/if}
      {:else}Reading what is installed{/if}
    </p>
  </div>
  <Seek bind:q hint="Find an app" label="Search apps" marks />
  <HeadArt name="empty/apps" />
</header>

<Problem text={problem || starts.problem || updates.problem} />

<div class="bar rise" style="--d: 80ms">
  {#if !web}<span class="auto" data-tell="Apps get their new version when nobody uses the PC." data-real="An update is real."><span aria-hidden="true">Update by itself</span><Switch label="Update by itself" on={prefs.updatesAuto} onchange={save} /></span>{/if}
  <Segmented label="Sort" options={[{ v: "size", label: "Size" }, { v: "name", label: "Name" }]} value={by} onchange={(v) => (by = v)} />
</div>

{#if list}
  {#each sections as s, i (s.title)}
    {#if upto[i] > 0}
      <section class="apps pane bare rise" data-tell={web ? "What is on the laptop, in three sections." : "Press an app to open, update or uninstall it."} data-real={web ? undefined : "Uninstall and the switches are real."} style="--d: 100ms" aria-label={s.title}>
        <h2 class="media-h">{s.title}<span class="n">{s.rows.length}{weigh(s.rows) ? ` · ${room(weigh(s.rows))}` : ""}</span></h2>
        {#if s.line}<p class="what">{s.line}</p>{/if}
        <ul>{#each s.rows.slice(0, upto[i]) as a (a.id)}<li>{@render row(a)}</li>{/each}</ul>
      </section>
    {/if}
  {/each}
  {#if !shown.length && !rest.length && !hidden.length}<p class="none">{list.length ? "No app matches." : "No app found."}</p>{/if}
{:else if !problem}
  <section class="apps" aria-hidden="true">
    <h2 class="media-h">Apps</h2>
    <ul>{#each { length: 12 } as _}<li><span class="row bare"><i class="pic"></i><i class="bone"></i></span></li>{/each}</ul>
  </section>
{/if}

{#if list && whole}
  {#if hidden.length || (!web && !only)}
    <section class="groups pane bare rise" data-tell="Hidden apps, and the folders your games are in." style="--d: 110ms" aria-label="More">
      {#if hidden.length}<Group title="Hidden" count={hidden.length} line="Still installed. They are left out of the apps above and of Games." open={!!q}>{#snippet children(n)}<ul>{#each hidden.slice(0, n) as a (a.id)}<li>{@render row(a)}</li>{/each}</ul>{/snippet}</Group>{/if}
      {#if !web && !only}
        <Group title="Folders with games" count={folders.length} line="Life OS takes each folder inside these for a game. Add one when a game is missing."><GameFolders {folders} onchange={(f) => ((folders = f), (problem = ""), load())} onproblem={(t) => (problem = t)} /></Group>
        <p class="end">{#if updates.state?.missing}Windows' install tool is missing. Get "App Installer" from the Microsoft Store, and new versions show here.{" "}{/if}Parts of Windows and drivers are left out. <button class="link" onclick={windowsList}>Open Windows' own list</button></p>
      {/if}
    </section>
  {/if}
  {#if upto[sections.length] > 0}
    <section class="also pane bare rise" data-tell="What starts by itself and is no app of the list." data-real="A switch is real." style="--d: 120ms" aria-label="Also starts with Windows">
      <h2 class="media-h">Also starts with Windows<span class="n">{rest.length}</span></h2>
      <p class="what">Helpers and parts that belong to no app above. Only an admin can change one without a switch.</p>
      <ul>{#each rest.slice(0, upto[sections.length]) as e (e.key)}<li>{@render lone(e)}</li>{/each}</ul>
    </section>
  {/if}
{/if}
{#if list && more}<span class="next" use:grow={{ more: () => (built += STEP * 2), ahead: 3000 }}></span>{/if}

{#snippet lone(e: Entry)}
  <div class="row">
    <AppIcon id="start:{e.id}" name={e.name} windows={e.windows} px={44} />
    <b class="name">{e.name}</b>
    <div class="under"><span class="says">{sayWhat(e.name, e.maker)}</span><StartLine name={e.name} entries={[e]} {starts} /></div>
  </div>
{/snippet}

{#snippet row(a: Row)}
  {@const up = of(a.id)}
  {@const now = up && updates.now === up.id ? "Updating…" : up && updates.queue.includes(up.id) ? "Waits" : ""}
  {@const mine = a.hidden ? undefined : entries.by.get(a.id)}
  {@const said = why(a, q)}
  <!-- svelte-ignore a11y_no_static_element_interactions (the right click: the button does the same with a key) -->
  <div class="row" class:gone={a.gone} class:on={menu?.id === a.id} oncontextmenu={(e) => { e.preventDefault(); show(a, e.currentTarget.querySelector("button")!, { point: e.clientX || e.clientY ? { x: e.clientX, y: e.clientY } : undefined }); }}>
    <AppIcon id={a.id} name={a.name} icon={a.icon} tool={a.tool} px={44} />
    <button class="app" aria-haspopup="dialog" aria-expanded={menu?.id === a.id} onclick={(e) => { if (menu?.id === a.id) menu = told = null; else show(a, e.currentTarget); }}><b class="name">{a.name}</b></button>
    {#if going.includes(a.id)}<span class="side" role="status">Uninstalling…</span>
    {:else if told?.bad && told.there && told.id === a.id}<span class="side bad">Not uninstalled</span>
    {:else if now}<span class="side" role="status">{now}</span>
    {:else if a.gone}<span class="side">Already gone</span>
    {:else}<span class="side">{a.size ? room(a.size) : measuring && a.kind !== "other" ? "…" : ""}</span>{/if}
    {#if up && !up.held && !now}
      {#if web}<span class="new" role="img" aria-label="New version {up.available}">{middle(up.available) || "New"}</span>
      {:else}<button class="new" aria-label="New version of {a.name}: {up.available}" onclick={(e) => show(a, e.currentTarget.parentElement!.querySelector("button")!, { offer: true })}>{middle(up.available) || "New"}</button>{/if}
    {/if}
    {#if said || mine?.some((e) => !windowless(e)) || (!web && !starts.list && !starts.problem && !a.tool && !a.hidden)}
      <div class="under">{#if said}<span class="says">{said}</span>{/if}{#if mine}<StartLine name={a.name} entries={mine} {starts} />{:else if !starts.list}<span class="hold"></span>{/if}</div>
    {/if}
  </div>
{/snippet}

{#if open && menu}
  {#key open.id}
    <AppMenu a={open} at={menu.at} point={menu.point} offer={menu.offer} {web} fresh={of(open.id)} full={updates.checking || !!updates.holding} wait={updates.checking || !!updates.now || !!updates.holding} windowless={!open.tool && !!entries.by.get(open.id)?.every(windowless)} going={going.includes(open.id)} told={told?.id === open.id ? told : null}
      onact={(command, text) => act(open, command, text)} onmark={(m) => mark(open, m)} onupdate={() => { const i = of(open.id); menu = null; if (i) updates.add([i.id]); }} onhold={(on) => { const i = of(open.id); menu = null; if (i) updates.hold(i.id, on); }} onwindows={windowsList} onclose={() => (menu = told = null)} />
  {/key}
{/if}

<style>
  .bar { position: relative; z-index: 1; float: right; display: flex; flex-wrap: wrap; align-items: center; gap: 8px 22px; margin: calc(var(--pane-y, 0px) - 3px) var(--pane-x, 0px) 0 0; } /* beside the first heading */
  .auto { display: flex; align-items: center; gap: 10px; font-size: 14px; font-weight: 600; color: var(--ink-soft); }
  .apps, .also { margin: 0 0 34px; }
  .n { margin-left: 8px; font-size: 15px; font-weight: 400; letter-spacing: 0; color: var(--ink-faint); font-variant-numeric: tabular-nums; }
  .what { margin: 2px 0 0; font-size: 14px; color: var(--ink-soft); }
  ul { list-style: none; margin: 10px -10px 0; padding: 0; clear: both; display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 320px), 1fr)); gap: 2px 14px; }
  li { min-width: 0; }
  /* The icon, the name, the size and the new version on one line, the switch under the name. The button is the name, and it covers the row. */
  .row { position: relative; display: grid; grid-template-columns: auto minmax(0, 1fr) auto auto; align-items: center; align-content: start; column-gap: 14px; height: 100%; min-height: 60px; padding: 8px 10px; border-radius: 16px; transition: transform 140ms var(--ease-out), background-color 150ms var(--ease-out); }
  .row:has(> .under) > :global(.ic) { grid-row: 1 / span 2; align-self: start; }
  .row:has(> .app:active) { transform: scale(0.985); }
  .row.on { background: var(--hover); }
  @media (hover: hover) and (pointer: fine) { .row:has(> .app):hover { background: var(--hover); } }
  .app { min-width: 0; padding: 0; text-align: left; }
  .app::after { content: ""; position: absolute; inset: 0; border-radius: 16px; }
  .name { min-width: 0; font-size: 15px; font-weight: 650; line-height: 1.3; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .row:has(> .new) .name { -webkit-line-clamp: 3; line-clamp: 3; } /* the version takes room beside it */
  .side { grid-column: 3; font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .side.bad { color: var(--bad); }
  .under { grid-column: 2 / -1; pointer-events: none; } /* a press beside the switch opens the row */
  .under :global(:is(label, button)) { position: relative; z-index: 1; pointer-events: auto; }
  .says { display: block; font-size: 13px; line-height: 1.35; text-wrap: pretty; color: var(--ink-soft); }
  .hold { display: block; height: 22px; } /* the switch comes here, and the name stays where it is */
  .new { grid-column: 4; position: relative; z-index: 1; display: inline-flex; align-items: center; min-height: 32px; padding: 0 12px; border-radius: 999px; background: var(--good); color: var(--card); font-size: 14px; font-weight: 700; font-variant-numeric: tabular-nums; white-space: nowrap; transition: transform 140ms var(--ease-out); }
  button.new:active { transform: scale(0.95); }
  @media (hover: hover) and (pointer: fine) { button.new:hover { transform: scale(1.05); } }
  .gone > :global(.ic) { opacity: 0.45; }
  .gone .name { color: var(--ink-soft); }
  .bare i { display: block; border-radius: 999px; background: var(--hover); }
  .bare .pic { width: 44px; height: 44px; }
  .bare .bone { width: 130px; height: 13px; }
  .next { display: block; height: 1px; }
  .none { margin: 0; padding: 14px 0 18px; color: var(--ink-soft); }
  .groups { --in: 0px; margin: 0 0 34px; border-block: 1px solid var(--card-line); }
  .groups ul { margin-top: 0; padding: 8px 0 12px; }
  .end { margin: 0; padding: 14px 0; border-top: 1px solid var(--card-line); font-size: 13.5px; color: var(--ink-soft); }
  .link { min-height: 32px; padding: 0 4px; font-weight: 650; text-shadow: inherit; color: var(--accent); }
  .page-head { --under: 6px; } /* a row of buttons starts there, not a card */
  .keep { white-space: nowrap; }
  .page-sub .link { position: relative; min-height: 0; padding: 0; }
  .page-sub .link::before { content: ""; position: absolute; inset: -12px -4px; }
  @media (max-width: 720px) {
    .link { min-height: 44px; }
    .bar, :global([data-bg="pic"]) .bar { float: none; justify-content: space-between; margin: 0 0 12px; }
    button.new { min-height: 44px; }
  }
</style>

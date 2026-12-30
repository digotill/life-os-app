<!-- PC > Apps, in two lists. "All apps": apps, games and command line tools, one section under the other. A row has the icon, the name and its
     size (or how long it was used). A press or a right click on it shows what the app can do: open, update, start with Windows, uninstall.
     A new version stands on the row as a green button, or "Close it first" while the app runs. "Starts with Windows": each app once, with a switch and a delete button for each
     thing of it that starts. What nobody can change is not there. -->
<script module lang="ts">
  // Kept outside the page: an uninstall goes on when the user looks at another page.
  let going = $state.raw<string[]>([]); // the Store apps Windows takes away now
  let told = $state.raw<{ id: string; text: string; bad?: boolean; /** Windows can uninstall it, Life OS cannot */ there?: boolean } | null>(null);
</script>

<script lang="ts">
  import { untrack } from "svelte";
  import { page } from "$app/state";
  import { invoke } from "@tauri-apps/api/core";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import AppIcon from "$lib/pc/AppIcon.svelte";
  import AppMenu from "$lib/pc/AppMenu.svelte";
  import { strip } from "$lib/shell/strips";
  import Seek from "$lib/settings/Seek.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import GameFolders from "$lib/pc/GameFolders.svelte";
  import StartLine from "$lib/pc/StartLine.svelte";
  import Group from "$lib/pc/Group.svelte";
  import { room } from "$lib/pc/activity-logic";
  import { FIRST, STEP, grow } from "$lib/pc/grow";
  import { marked, parts, SAID, type Folder, type Mark, type Row } from "$lib/pc/app-rows";
  import { fresh as newer, lastly, middle, pick, sinceWhen, sortOf, spent, upTo, waiting, why, type By, type Times } from "$lib/pc/apps-logic";
  import { byApp, find, starters, windowless, type Row as Entry, type Starter } from "$lib/pc/startup-logic";
  import { Starts } from "$lib/pc/starts.svelte";
  import { opensAt, tidy } from "$lib/shell/new.svelte";
  import { updates } from "$lib/pc/updates.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { iso } from "$lib/today";
  import { remember } from "$lib/remember";
  import { offerBack } from "$lib/undo.svelte";
  import { closes } from "$lib/shell/first.svelte";

  const web = "web" in document.documentElement.dataset; // on the paired phone: look only
  type View = "all" | "starts";
  type Kept = { list: Row[] | null; folders: Folder[]; q: string; by: By; view: View; entries: Entry[] | null; times: Times };
  const kept: Partial<Kept> = remember("pc.apps", (): Kept => ({ list, folders, q, by, view, entries: starts.list, times }));
  let list = $state.raw<Row[] | null>(kept.list ?? null);
  let times = $state.raw<Times>(kept.times ?? { since: "", apps: {} });
  const used = $derived(times.apps); // the time of each app, by its row
  let folders = $state.raw<Folder[]>(kept.folders ?? []);
  let q = $state(kept.q ?? "");
  let by = $state<By>(sortOf(kept.by));
  let view = $state<View>(kept.view ?? "all");
  let stay = $state.raw(new Set<string>()); // switched off while the list shows: the row keeps its place
  let measuring = $state(false);
  let menu = $state.raw<{ id: string; at: HTMLElement; point?: { x: number; y: number }; offer?: boolean } | null>(null); // the app whose choices show, and its row
  closes(() => menu || q, () => { menu = null; q = ""; });
  const starts = new Starts(kept.entries);
  opensAt("app", (name) => ((view = "all"), (q = name)));
  // "/pc/apps#start-up", as the old page of this name leads here.
  $effect(() => {
    if (page.url.hash !== "#start-up") return;
    untrack(() => { if (!q) view = "starts"; tidy(); });
  });
  let problem = $state("");
  let built = $state(FIRST * 2); // a long list builds more as you come near its end
  $effect.pre(() => { q; view; by; built = FIRST * 2; }); // another list starts at its top again

  let counted = $state(!!kept.times); // the times are here
  const tried = new Set<string>(); // asked for its size once: an app without a folder never gets one
  async function load() {
    invoke<Times>("apps_used").then((t) => ((times = t), (counted = true)), () => {}); // without it the rows show no time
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
    const each = setInterval(() => { if (!document.hidden) updates.again(); }, 10_000);
    return () => { window.removeEventListener("focus", look); clearInterval(each); };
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
  const open = $derived([...news.by.values(), ...news.other]);
  const doing = $derived(updates.now || updates.state?.doing || "");
  const now = (i?: { id: string }) => (!i ? "" : i.id === doing ? "Updating…" : updates.queue.includes(i.id) ? "Waits" : "");
  /** What one press can update now. */
  const ready = $derived(open.filter((i) => !i.held && !i.running && !now(i)).map((i) => i.id));
  const all = $derived(parts(rows));
  // What starts with Windows stands on the row of its app. A hidden app has no row, so its entry stands with the rest.
  const entries = $derived(byApp(starts.list ?? [], new Set(rows.filter((a) => !a.hidden).map((a) => a.id))));
  const seen = (l: Row[], order = by) => pick(l, q, order, used);
  const sections = $derived([
    { title: "Apps", rows: seen(all.apps) },
    { title: "Games", rows: seen(all.games, by === "time" ? "size" : by) },
    { title: "Command line", rows: seen(all.tools) },
  ].filter((s) => s.rows.length));
  const hidden = $derived(pick(all.hidden, q, by, used));
  const upto = $derived(upTo(sections.map((s) => s.rows.length), built));
  const more = $derived(built < sections.reduce((n, s) => n + s.rows.length, 0));
  // What starts with Windows, by app. A hidden app keeps its name there.
  const names = $derived(new Map(rows.map((a) => [a.id, a.name]))), icons = $derived(new Map(rows.map((a) => [a.id, a])));
  const begin = $derived(starters(starts.list ?? [], names, stay));
  const groups = $derived([
    { title: "Opens with Windows", rows: find(begin.opens, q) },
    { title: "In the background", rows: find(begin.helpers, q) },
  ].filter((g) => g.rows.length));
  const off = $derived(find(begin.off, q));
  $effect(() => { if (view === "starts") { const now = (starts.list ?? []).filter((e) => e.on).map((e) => e.key); untrack(() => { if (now.some((k) => !stay.has(k))) stay = new Set([...stay, ...now]); }); } else untrack(() => (stay = new Set())); });
  const weigh = (l: Row[]) => l.reduce((n, a) => n + (a.size ?? 0), 0);
  const clock = (l: Row[]) => l.reduce((n, a) => n + (used[a.id]?.secs ?? 0), 0);
  /** What stands beside the head of a section: how much room its apps take, or how long they were used. */
  const sum = (l: Row[], title: string) => (by === "time" && title !== "Games" ? [spent({ secs: clock(l), week: 0, last: "" }), title === "Apps" && counted && sinceWhen(times.since, today)].filter(Boolean).join(" ") : weigh(l) ? room(weigh(l)) : "");
  const today = $derived(times && iso(new Date()));
  const shown = $derived(sections.flatMap((s) => s.rows));
  const total = $derived(weigh(shown));
  const there = $derived(list ? all.apps.length + all.games.length + all.tools.length : 0);
  const count = $derived(begin.opens.length + begin.helpers.length);
  const picked = $derived(menu && rows.find((a) => a.id === menu!.id));
  function show(a: Row, at: HTMLElement, more: { point?: { x: number; y: number }; offer?: boolean } = {}) {
    if (told?.id !== a.id || menu) told = null;
    menu = { id: a.id, at, ...more };
  }
  /** Enter in the search: the menu of the first app, where Open has the focus. So a second Enter starts it. */
  function first() {
    const a = shown[0] ?? hidden[0], at = document.querySelector<HTMLElement>(".main :is(.apps, .groups details[open]) button.app");
    if (q.trim() && a && at) { at.scrollIntoView({ block: "nearest" }); show(a, at); }
  }
</script>

<header class="page-head stays" use:strip={".find, .btn"}>
  <div>
    <h1 class="page-title rise" style="--d: 40ms">{there ? `${there} ${there === 1 ? "app" : "apps"}` : "Apps"}</h1>
    <p class="page-sub rise" style="--d: 70ms">{#if list}{#if shown.length}{total ? `${room(total)} in all.` : ""} {waiting(open, prefs.updatesAuto && !web)}{/if}{:else}Reading what is installed{/if}</p>
  </div>
  <Seek bind:q hint="Find an app" label="Search apps" marks onenter={view === "all" ? first : undefined} />
  <HeadArt name="empty/apps" />
</header>

<Problem text={problem || starts.problem || updates.problem} />

<div class="bar rise" style="--d: 80ms">
  {#if !web}<Segmented label="Show" options={[{ v: "all", label: "All apps" }, { v: "starts", label: `Starts with Windows${count ? ` ${count}` : ""}` }]} value={view} onchange={(v) => ((menu = null), (view = v))} />{/if}
  {#if view === "all"}
    <span class="right">
      {#if !web}
        <span class="auto"><span aria-hidden="true">Update by itself</span><Switch label="Update by itself" on={prefs.updatesAuto} onchange={save} /></span>
        {#if ready.length > 1}<button class="btn" disabled={updates.checking} onclick={() => updates.add(ready)}>Update all {ready.length}</button>{/if}
      {/if}
      <Segmented label="Sort" options={[{ v: "size", label: "Size" }, { v: "name", label: "Name" }, { v: "time", label: "Time" }]} value={by} onchange={(v) => (by = v)} />
    </span>
  {/if}
</div>

{#if view === "starts" && !web}
  {#if starts.list && list}
    {#each groups as g (g.title)}
      <section class="starts pane bare rise" style="--d: 100ms" aria-label={g.title}>
        <h2 class="media-h">{g.title}<span class="n">{g.rows.length}</span></h2>
        <ul>{#each g.rows as s (s.key)}<li>{@render starter(s)}</li>{/each}</ul>
      </section>
    {:else}<p class="none">{q ? "Nothing matches." : "Nothing starts with Windows."}</p>{/each}
    {#if off.length}<section class="groups pane bare" aria-label="Off"><Group title="Off" count={off.length} open={!!q}>{#snippet children(n)}<ul>{#each off.slice(0, n) as s (s.key)}<li>{@render starter(s)}</li>{/each}</ul>{/snippet}</Group></section>{/if}
  {:else if !starts.problem && !problem}{@render bones("Opens with Windows")}{/if}
{:else if list}
  {#each sections as s, i (s.title)}
    {#if upto[i] > 0}
      {@const timed = by === "time" && s.title !== "Games"}
      <section class="apps pane bare rise" style="--d: 100ms" aria-label={s.title}>
        <h2 class="media-h">{s.title}<span class="n">{s.rows.length}{sum(s.rows, s.title) ? ` · ${sum(s.rows, s.title)}` : ""}</span></h2>
        <ul>{#each s.rows.slice(0, upto[i]) as a (a.id)}<li>{@render row(a, timed, timed ? Math.max(1, used[s.rows[0].id]?.secs ?? 0) : 0)}</li>{/each}</ul>
      </section>
    {/if}
  {/each}
  {#if !shown.length && !hidden.length}<p class="none">{list.length ? "No app matches." : "No app found."}</p>{/if}
  {#if more}<span class="next" use:grow={{ more: () => (built += STEP * 2), ahead: 3000 }}></span>
  {:else if hidden.length || !web}
    <section class="groups pane bare rise" style="--d: 110ms" aria-label="More">
      {#if hidden.length}<Group title="Hidden" count={hidden.length} open={!!q}>{#snippet children(n)}<ul>{#each hidden.slice(0, n) as a (a.id)}<li>{@render row(a)}</li>{/each}</ul>{/snippet}</Group>{/if}
      {#if !web}
        <Group title="Folders with games" count={folders.length} line="Life OS takes each folder inside these for a game. Add one when a game is missing."><GameFolders {folders} onchange={(f) => ((folders = f), (problem = ""), load())} onproblem={(t) => (problem = t)} /></Group>
        <p class="end">{#if updates.state?.missing}Windows' install tool is missing. Get "App Installer" from the Microsoft Store, and new versions show here.{" "}{/if}<button class="link" onclick={windowsList}>Open Windows' own list</button></p>
      {/if}
    </section>
  {/if}
{:else if !problem}{@render bones("Apps")}{/if}

{#snippet bones(title: string)}
  <section class="apps" aria-hidden="true">
    <h2 class="media-h">{title}</h2>
    <ul>{#each { length: 12 } as _}<li><span class="row bare"><i class="pic"></i><i class="bone"></i></span></li>{/each}</ul>
  </section>
{/snippet}

{#snippet starter(s: Starter)}
  {@const a = icons.get(s.id)}
  <div class="row" class:many={s.entries.length > 1}>
    <AppIcon id={a?.id ?? `start:${s.entries[0].id}`} name={s.name} icon={a?.icon} windows={s.entries[0].windows} px={44} />
    <div class="what">{#if s.entries.length > 1 || s.entries[0].name !== s.name}<b class="name">{s.name}</b>{/if}<StartLine name={s.name} entries={s.entries} {starts} bin /></div>
  </div>
{/snippet}

{#snippet row(a: Row, timed = false, most = 0)}
  {@const time = timed && spent(used[a.id])}
  {@const up = of(a.id)}
  {@const busy = now(up)}
  {@const said = why(a, q)}
  <!-- svelte-ignore a11y_no_static_element_interactions (the right click: the button does the same with a key) -->
  <div class="row" class:gone={a.gone} class:on={menu?.id === a.id} oncontextmenu={(e) => { e.preventDefault(); show(a, e.currentTarget.querySelector("button")!, { point: e.clientX || e.clientY ? { x: e.clientX, y: e.clientY } : undefined }); }}>
    <AppIcon id={a.id} name={a.name} icon={a.icon} tool={a.tool} px={44} />
    <button class="app" aria-haspopup="dialog" aria-expanded={menu?.id === a.id} onclick={(e) => { if (menu?.id === a.id) menu = told = null; else show(a, e.currentTarget); }}><b class="name">{a.name}</b>{#if time && most}<span class="share" aria-hidden="true"><i style:transform="scaleX({used[a.id].secs / most})"></i></span>{/if}</button>
    {#if going.includes(a.id)}<span class="side" role="status">Uninstalling…</span>
    {:else if told?.bad && told.there && told.id === a.id}<span class="side bad">Not uninstalled</span>
    {:else if a.gone}<span class="side">Not on this PC any more</span>
    {:else if time}<span class="side time"><b>{time}</b>{lastly(used[a.id].last, today)}</span>
    {:else if timed}<span class="side"></span>
    {:else}<span class="side">{a.size ? room(a.size) : measuring && a.kind !== "other" ? "…" : ""}</span>{/if}
    {#if up && !up.held}
      {#if busy}<span class="new" class:waits={busy === "Waits"} role="status">{busy}</span>
      {:else if web}<span class="new" role="img" aria-label="New version {up.available}">{middle(up.available) || "New"}</span>
      {:else if up.running}<span class="new quiet" aria-label="New version of {a.name}: close it first" role="img">Close it first</span>
      {:else}<button class="new" aria-label="New version of {a.name}: {up.available}" onclick={(e) => show(a, e.currentTarget.parentElement!.querySelector("button")!, { offer: true })}>Update</button>{/if}
    {/if}
    {#if said}<div class="under"><span class="says">{said}</span></div>{/if}
  </div>
{/snippet}

{#if picked && menu}
  {#key picked.id}
    <AppMenu a={picked} at={menu.at} point={menu.point} offer={menu.offer} {web} fresh={now(of(picked.id)) ? undefined : of(picked.id)} full={updates.checking || !!updates.holding} wait={updates.checking || !!doing || !!updates.holding} going={going.includes(picked.id)} told={told?.id === picked.id ? told : null} used={picked.game ? undefined : used[picked.id]} {today} entries={(entries.by.get(picked.id) ?? []).filter((e) => !e.locked && !windowless(e))} {starts}
      onact={(command, text) => act(picked, command, text)} onmark={(m) => mark(picked, m)} onupdate={() => { const i = of(picked.id); menu = null; if (i) updates.add([i.id]); }} onhold={(on) => { const i = of(picked.id); menu = null; if (i) updates.hold(i.id, on); }} onwindows={windowsList} onclose={() => (menu = told = null)} />
  {/key}
{/if}

<style>
  .bar { display: flex; flex-wrap: wrap; align-items: center; justify-content: space-between; gap: 10px 22px; min-height: 40px; margin: 0 0 18px; }
  .right { display: flex; flex-wrap: wrap; align-items: center; gap: 8px 18px; margin-left: auto; }
  .auto { display: flex; align-items: center; gap: 10px; font-size: 14px; font-weight: 600; color: var(--ink-soft); }
  .apps, .starts { margin: 0 0 34px; }
  .n { margin-left: 8px; white-space: nowrap; font-size: 15px; font-weight: 400; letter-spacing: 0; color: var(--ink-faint); font-variant-numeric: tabular-nums; }
  ul { list-style: none; margin: 10px -10px 0; padding: 0; clear: both; display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 320px), 1fr)); gap: 2px 14px; }
  li { min-width: 0; }
  /* The icon, the name, the size and the new version on one line, the switch under the name. The button is the name, and it covers the row. */
  .row { position: relative; display: grid; grid-template-columns: auto minmax(0, 1fr) auto auto; align-items: center; align-content: start; column-gap: 14px; height: 100%; min-height: 60px; padding: 8px 10px; border-radius: 16px; transition: transform 140ms var(--ease-out), background-color 150ms var(--ease-out); }
  .row:has(> .under) > :global(.ic) { grid-row: 1 / span 2; align-self: start; }
  .row:has(> .app:active) { transform: scale(0.985); }
  .row.on { background: var(--hover); }
  @media (hover: hover) and (pointer: fine) { .row:has(> .app):hover { background: var(--hover); } }
  .what { grid-column: 2 / -1; min-width: 0; }
  .many { align-items: start; }
  .many .name { min-height: 26px; }
  .app { min-width: 0; padding: 0; text-align: left; }
  .app::after { content: ""; position: absolute; inset: 0; border-radius: 16px; }
  .name { min-width: 0; font-size: 15px; font-weight: 650; line-height: 1.3; overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; }
  .row:has(> .new) .name { -webkit-line-clamp: 3; line-clamp: 3; } /* the version takes room beside it */
  .side { grid-column: 3; font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .time { display: grid; justify-items: end; line-height: 1.3; font-size: 13px; }
  .time b { font-size: 15px; font-weight: 700; color: var(--ink); }
  .share { display: block; height: 4px; margin-top: 5px; border-radius: 999px; background: var(--hover); overflow: hidden; }
  .app .share i { display: block; height: 100%; border-radius: inherit; background: var(--accent); transform-origin: left; }
  .side.bad { color: var(--bad); }
  .under { grid-column: 2 / -1; pointer-events: none; } /* a press beside the switch opens the row */
  .under :global(:is(label, button)) { position: relative; z-index: 1; pointer-events: auto; }
  .says { display: block; font-size: 13px; line-height: 1.35; text-wrap: pretty; color: var(--ink-soft); }
  .new { grid-column: 4; position: relative; z-index: 1; display: inline-flex; align-items: center; min-height: 32px; padding: 0 12px; border-radius: 999px; background: var(--good); color: var(--card); font-size: 14px; font-weight: 700; font-variant-numeric: tabular-nums; white-space: nowrap; transition: transform 140ms var(--ease-out); }
  .new.waits { background: var(--hover); color: var(--ink-soft); }
  .new.quiet { min-width: 0; padding: 0 2px; background: none; color: var(--ink-soft); font-weight: 600; pointer-events: none; } /* a press opens the row: its menu says why */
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
  @media (max-width: 720px) {
    .link { min-height: 44px; }
    .bar { margin: 0 0 12px; }
    .right { justify-content: space-between; margin: 0; }
    button.new { min-height: 44px; }
  }
</style>

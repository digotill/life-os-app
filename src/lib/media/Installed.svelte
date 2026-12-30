<!-- The Games page: every game on this computer at the left, the page of the chosen one at the right. Each half scrolls by itself, the page does
     not. With less room the list comes first, and a press opens the page of a game in its place. "Covers" shows all of them as a wall.
     Only Play starts a game, through its own launcher, or its own program when it has none. -->
<script module lang="ts">
  export type Game = { name: string; /** the launcher, "folder", "seen" or "" */ source: string; /** its shop, "" for the other games, null when its shop is not on the PC */ shop: string | null; id: string; art: string | null; icon: string | null; /** Steam's wide picture */ wide: string | null; /** bytes, 0 when not known */ size?: number; /** its row on PC, Apps */ app: string; /** its name in the time played */ played: string };
  export const installed = () => invoke<Game[]>("games_installed");
  export const playtime = () => invoke<Played[]>("playtime_list");
</script>

<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { inDialog } from "$lib/idle/dialogs";
  import { leftAt, swap } from "$lib/motion";
  import { onPhone, phone } from "$lib/phone";
  import { launcher, type Folder } from "$lib/pc/app-rows";
  import { iconOf, wantIcon } from "$lib/pc/icons.svelte";
  import { prefs } from "$lib/prefs.svelte";
  import { remember, sameOr } from "$lib/remember";
  import Segmented from "$lib/settings/Segmented.svelte";
  import { closes } from "$lib/shell/first.svelte";
  import { onBack } from "$lib/ui/back";
  import { offerBack } from "$lib/undo.svelte";
  import { tick, untrack } from "svelte";
  import Add from "./Add.svelte";
  import AddBox from "./AddBox.svelte";
  import Banner from "./Banner.svelte";
  import Find from "./Find.svelte";
  import ForYou from "./ForYou.svelte";
  import GameList from "./GameList.svelte";
  import GamePage from "./GamePage.svelte";
  import History from "./History.svelte";
  import Line from "./Line.svelte";
  import Plan from "./Plan.svelte";
  import Tile from "./Tile.svelte";
  import type { Game as Known } from "$lib/discover/api";
  import { cost } from "$lib/discover/logic";
  import { likeName, seeGame } from "$lib/discover/see.svelte";
  import Time, { type Played } from "./Time.svelte";
  import { caseOf } from "./case";
  import { slug } from "./cover-logic";
  import { coversReady, posterOf, wantGames } from "./covers.svelte";
  import { inner } from "./dialog";
  import { LATER } from "./foryou-logic";
  import { gamesWithTime, listed, withUsed, type By } from "./games-logic";
  import { url } from "./library";
  import { earlyList, firstRead } from "./lists";
  import { near } from "./near";
  import { openSteam, owns } from "./open.svelte";

  type Kept = { games: Game[] | undefined; times: Played[] | undefined; at: string };
  const kept: Partial<Kept> = remember<Kept>("installed", (): Kept => ({ games, times, at }));
  let games: Game[] | undefined = $state.raw(kept.games ?? earlyList<Game[]>("installed"));
  let times: Played[] | undefined = $state.raw(kept.times ?? earlyList<Played[]>("playtime"));
  const before = localStorage.getItem("games.top") ?? ""; // the game on top last time, so the page holds its place in its colours
  const wait = Number(localStorage.getItem("games.n")) || 0; // and how many there were
  let problem = $state(""), unread = $state(""), untimed = $state(""); // of a press, of the list, and of the time played
  let started = $state("");

  /** The games and their time come together, or the order would change in front of him. The games are the slow ones. */
  async function load(from = "") {
    let bad = "";
    const time = (from ? firstRead("playtime", playtime) : playtime()).catch((e) => { bad = String(e); return times ?? []; }); // without it the games still show
    try {
      let used: Promise<Parameters<typeof withUsed>[2]> = Promise.resolve({});
      used = invoke<{ apps: Awaited<typeof used> }>("apps_used").then((u) => u.apps, () => ({}));
      const [g, own, more] = await Promise.all([from ? firstRead("installed", installed) : installed(), time, used]), t = withUsed(own, g, more);
      games = sameOr(games, g); times = sameOr(times, t); unread = ""; untimed = bad;
      localStorage.setItem("games.n", String(mine!.length)); localStorage.setItem("games.top", mine![0]?.name ?? "");
      wantGames(g);
    } catch (e) { unread = String(e); }
  }
  const mine = $derived(games && times && gamesWithTime(games, times));
  type Mine = NonNullable<typeof mine>[number];
  const idOf = (g: { source: string; id: string }) => g.source + g.id;
  const icons = $derived(Object.fromEntries((games ?? []).map((g) => [g.played, g])));
  const counted = $derived(!!times?.length || prefs.playtime);
  $effect(() => {
    untrack(() => load("first"));
    const back = () => load(); // back from a launcher that installed one
    window.addEventListener("focus", back);
    return () => window.removeEventListener("focus", back);
  });
  // The icon of each game that has no cover, once it is known which have one.
  $effect(() => { if (coversReady()) for (const g of games ?? []) if (!g.art && !g.icon && !posterOf(g.name)) wantIcon(g.app); });

  // ---- What shows ----
  const ORDER = "games.order", LOOK = "games.look"; // his choices, kept
  let by = $state<By>((["time", "name"] as const).find((v) => v === localStorage.getItem(ORDER)) ?? "played");
  let covers = $state(localStorage.getItem(LOOK) === "covers");
  let at = $state<string>(kept.at ?? "");
  type View = "" | "plan" | "picks" | "scores";
  let view = $state<View>("");
  const NAMES = { plan: LATER.games.toLowerCase(), picks: "picked for you", scores: "your ratings" };
  const list = $derived(mine && listed(mine, by));
  const chosen = $derived(mine?.find((g) => idOf(g) === at) ?? mine?.[0]); // the first one was played last
  let shown = $state(60); // the wall builds more as he comes near its end

  // Less than 860 px: one after the other. The first frame has to guess, as nothing is measured yet.
  let width = $state(innerWidth - (innerWidth > 720 && document.querySelector(".shell.side") ? 272 : 48));
  const narrow = $derived(phone.current || width < 860);
  let opened = $state(false); // with less room: the page of a game stands in place of the list
  const inPlace = $derived(!!view || opened);
  let left = $state<{ reveal: (focus?: boolean) => void }>(), right = $state<HTMLElement>(), page = $state<HTMLElement>(), spot = 0;
  const main = () => page?.closest("main");

  const setBy = (v: By) => { by = v; localStorage.setItem(ORDER, v); };
  function setCovers(on: boolean) {
    localStorage.setItem(LOOK, on ? "covers" : "list");
    swap(async () => { covers = on; view = ""; opened = false; await tick(); main()?.scrollTo(0, 0); if (!on) left?.reveal(); });
  }
  /** Changes what stands at the right. With less room, or out of the wall, the whole page changes. */
  function show(set: () => void) {
    const wall = covers;
    if (!wall && !narrow) { set(); right?.scrollTo(0, 0); return; }
    if (wall || !inPlace) spot = main()?.scrollTop ?? 0;
    swap(async () => { covers = false; set(); await tick(); main()?.scrollTo(0, 0); right?.scrollTo(0, 0); if (wall) left?.reveal(); if (narrow) right?.focus({ preventScroll: true }); });
  }
  function choose(g: Mine) {
    if (!narrow && !covers && !view && chosen && idOf(chosen) === idOf(g)) { at = idOf(g); return; }
    show(() => { at = idOf(g); view = ""; opened = true; });
  }
  const go = (to: View) => show(() => { view = to; opened = false; });
  /** Back to the list, or from a whole list to the game. */
  function shut() {
    if (!narrow) { view = ""; right?.scrollTo(0, 0); return; }
    const was = view;
    swap(async () => { view = ""; opened = false; await tick(); main()?.scrollTo(0, spot); if (was) page?.querySelector<HTMLElement>(`.foot [data-view="${was}"]`)?.focus({ preventScroll: true }); else left?.reveal(true); });
  }
  const over = $derived(!!view || (narrow && opened));
  $effect(() => (over ? onBack(shut) : undefined));
  closes(() => view || (narrow && opened), shut);
  function key(e: KeyboardEvent) {
    if (e.key !== "Escape" || e.defaultPrevented || !over || document.querySelector("[role=dialog]:not([inert] *)")) return;
    e.preventDefault(); shut();
  }

  const byName = (title: string) => mine?.find((g) => slug(g.name) === slug(title));
  // A planned or finished game that is installed opens here.
  owns("games", ({ title }) => { const g = byName(title); if (g) choose(g); return !!g; });

  // ---- What he does ----
  const away = onPhone(); // a phone cannot start a game: there the button opens its page in the shop
  async function play(g: Mine) {
    problem = "";
    if (away) return void openSteam(g.name).catch((e) => (problem = String(e)));
    if (started === idOf(g)) return;
    const shutCase = caseOf(), id = (started = idOf(g)); // its case is open while it starts
    try {
      await invoke("games_launch", { source: g.source, id: g.id });
      setTimeout(() => { shutCase(); if (started === id) started = ""; }, 4000);
    } catch (e) { shutCase(); if (started === id) started = ""; problem = String(e); }
  }
  async function drop(g: Mine) {
    const had = games, next = list && list[list.findIndex((x) => x.name === g.name) + 1];
    problem = "";
    games = games?.filter((x) => x.name !== g.name);
    if (narrow) shut(); else at = next ? idOf(next) : "";
    try { await invoke("apps_mark", { id: g.app, what: "not-game" }); offerBack("No longer a game:", g.name, async () => { await invoke("apps_mark", { id: g.app, what: "game" }); at = idOf(g); await load(); }); }
    catch (e) { games = had; at = idOf(g); problem = String(e); }
  }
  async function folder() {
    problem = "";
    try { await inDialog(invoke<Folder[]>("apps_folder_add")); await load(); } catch (e) { problem = String(e); }
  }
  // The games that Discover knows, under his own.
  let others = $state.raw<Known[]>([]), asked = "";
  async function look(q: string) { asked = q; const l = await likeName(q); if (asked === q) others = l; }
  let adding = $state(false), adds = $state<{ button: () => HTMLElement | null | undefined }>();
  const NONE = `No game found on ${away ? "the" : "this"} PC.${away ? "" : " Press Add, then Folder with games, and choose the folder they are in."}`;
</script>

<svelte:window onkeydown={key} />

{#snippet foot()}
  {#each [["plan", LATER.games], ["picks", "Picked for you"], ["scores", "Your ratings"]] as [v, label] (v)}
    <button data-view={v} aria-pressed={view === v} onclick={() => (view === v ? shut() : go(v as View))}>{label}</button>
  {/each}
  <Time list={times} {icons} />
{/snippet}

<h1 class="sr">Your games</h1>
<div class="page-games" class:fixed={!covers && !phone.current} class:narrow bind:this={page} bind:clientWidth={width}>
  <Line>
    <Find page="games" own={mine} onopen={(g) => choose(g)} {others} onq={look} saidOther={(g) => ["Discover", cost(g)].filter(Boolean).join(" · ")} onother={seeGame} />
    {#if !away}<Add bind:this={adds} choices={[["game", "Game"], ["folder", "Folder with games"]]} onpick={(w) => (w === "folder" ? folder() : (adding = true))} />{/if}
  </Line>
  {#if problem || unread || untimed}<p class="problem" role="alert">{problem || (unread ? `The games could not be read. ${unread}` : `The time played could not be read. ${untimed}`)}{#if !problem}<button class="btn sm" onclick={() => load()}>Try again</button>{/if}</p>{/if}
  {#if covers}
    <section class="card wall" aria-label="Games">
      <header><h2 class="media-h">Games{#if list}<span class="n">{list.length}</span>{/if}</h2><Segmented label="Look" value="covers" options={[{ v: "list", label: "List" }, { v: "covers", label: "Covers" }]} onchange={(v) => setCovers(v === "covers")} /></header>
      {#if list && !list.length}<p class="empty">{NONE}</p>
      {:else}
        <div class="tiles" aria-busy={!list}>
          {#each list?.slice(0, shown) ?? [] as g (idOf(g))}
            <Tile title={g.name} kind="game" still note={g.said || launcher(g.source)} art={g.art ? url(g.art) : ""} steam={g.source === "steam" ? g.id : ""} icon={iconOf(g.app, g.icon) || ""} label="Open {g.name}" onopen={() => choose(g)} />
          {/each}
          {#if !list}{#each { length: Math.min(24, wait || 6) } as _, i (i)}<span class="hold" data-skel aria-hidden="true"><i class="skel"></i></span>{/each}{/if}
          {#if list && list.length > shown}{#key shown}<span use:near={() => (shown += 60)}></span>{/key}{/if}
        </div>
      {/if}
      <div class="row">{@render foot()}</div>
    </section>
  {:else}
    <div class="panes">
      <div class="pane-l" class:gone={narrow && inPlace}>
        <GameList bind:this={left} {list} at={view && !narrow ? undefined : chosen} {by} onby={setBy} oncovers={() => setCovers(true)} onpick={(g) => choose(g)} moves={!narrow} {counted} {wait} empty={NONE} {foot} />
      </div>
      {#if !narrow || inPlace}
        <div class="pane-r nobar" tabindex="-1" bind:this={right}>
          {#if view}
            <section class="whole" use:inner={{ was: leftAt() }} aria-label={NAMES[view]}>
              <button class="btn sm back" onclick={shut}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Back</button>
              {#if view === "plan"}<Plan file="games" />{:else if view === "picks"}<ForYou page="games" />{:else}<History kind="played" />{/if}
            </section>
          {:else if chosen}
            <GamePage g={chosen} starting={started === idOf(chosen)} {counted} onplay={() => play(chosen!)} ondrop={() => drop(chosen!)} onback={narrow ? shut : undefined} />
          {:else if !mine && before}<Banner title={before} scene="games" />
          {:else}<Banner title="Your games" kind="games" scene="games" plain note={mine ? "The game you played last will stand here." : ""} />{/if}
        </div>
      {/if}
    </div>
  {/if}
</div>
{#if adding}<AddBox what="game" back={() => adds?.button()} {load} onclose={() => (adding = false)} />{/if}

<style>
  .sr { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); }
  .problem { flex: none; display: flex; align-items: center; gap: 12px; margin: 0 0 12px; color: var(--accent); font-size: 14px; }
  /* As high as the window: the list and the page scroll, and nothing around them. */
  .fixed { display: flex; flex-direction: column; height: calc(100dvh - var(--top)); min-height: 420px; margin-bottom: calc(-1 * var(--bottom)); }
  .fixed > :global(.line) { flex: none; }
  .panes { flex: 1; min-height: 0; display: grid; grid-template: minmax(0, 1fr) / 340px minmax(0, 1fr); gap: 16px; }
  .narrow .panes { grid-template-columns: minmax(0, 1fr); }
  .pane-l { display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr); min-width: 0; padding-bottom: 10px; }
  .pane-l.gone { display: none; }
  .pane-r { min-width: 0; outline: none; }
  .fixed .pane-r { overflow-y: auto; overscroll-behavior: contain; padding-bottom: 24px; border-radius: 26px 26px 0 0; }
  .back { margin-bottom: 18px; }
  .whole :global(.media-h) { margin-top: 0; }
  .wall { padding: 18px 20px 14px; }
  .wall header { display: flex; align-items: center; justify-content: space-between; gap: 12px; margin-bottom: 16px; }
  .n { margin-left: 8px; font-size: 15px; font-weight: 400; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .tiles { display: grid; grid-template-columns: repeat(auto-fill, minmax(168px, 1fr)); gap: 22px 18px; align-items: start; }
  .hold { padding-bottom: calc(8px + 2 * 15px * 1.4 + 13px * 1.35); }
  .hold .skel { display: block; aspect-ratio: 2 / 3; border-radius: 12px; }
  .empty { margin: 0; color: var(--ink-soft); }
  .row { display: flex; flex-wrap: wrap; gap: 2px; margin: 12px -10px 0; padding-top: 8px; border-top: 1px solid var(--card-line); }
  .row :global(> button) { min-height: 38px; padding: 6px 12px; border-radius: 13px; font-size: 14.5px; font-weight: 600; color: var(--ink-soft); }
  @media (hover: hover) and (pointer: fine) { .row :global(> button:hover) { background: var(--hover); color: var(--ink); } }
  @media (max-width: 720px) {
    .panes { display: block; }
    .pane-l { padding-bottom: 0; }
    .back { min-height: 44px; }
    .wall { padding: 14px 14px 10px; }
    .tiles { grid-template-columns: repeat(auto-fill, minmax(140px, 1fr)); gap: 20px 12px; }
    .row :global(> button) { min-height: 44px; }
  }
</style>

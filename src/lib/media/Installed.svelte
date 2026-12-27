<!-- The Games page: every game on this computer with the time played, in the room that Watch and Read have too (Room.svelte). A click starts
     one through its own launcher, or its own program when it has none. A game without a cover shows its icon on a paper one. -->
<script module lang="ts">
  export type Game = { name: string; /** the launcher, "folder", "seen" or "" */ source: string; /** the row it stands in: its shop, "" for the other games, null when its shop is not on the PC */ shop: string | null; id: string; art: string | null; icon: string | null; /** its row on PC, Apps */ app: string; /** its name in the time played */ played: string };
  export const installed = () => invoke<Game[]>("games_installed");
  export const playtime = () => invoke<Played[]>("playtime_list");
</script>

<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { inDialog } from "$lib/idle/dialogs";
  import { url } from "./library";
  import { caseOf } from "./case";
  import Room from "./Room.svelte";
  import Tile from "./Tile.svelte";
  import Time, { type Played } from "./Time.svelte";
  import { SHOPS, gamesWithTime, sinceWords } from "./games-logic";
  import { remember, sameOr } from "$lib/remember";
  import { earlyList, firstRead } from "./lists";
  import { openTitle, owns } from "./open.svelte";
  import { onPhone } from "$lib/phone";
  import { slug } from "./cover-logic";
  import { coversReady, posterOf } from "./covers.svelte";
  import { launcher, type Folder } from "$lib/pc/app-rows";
  import { iconOf, wantIcon } from "$lib/pc/icons.svelte";
  import { offerBack } from "$lib/undo.svelte";
  import { untrack } from "svelte";

  const kept = remember<{ games: Game[] | undefined; times: Played[] | undefined }>("installed", () => ({ games, times }));
  let games: Game[] | undefined = $state.raw(kept.games ?? earlyList<Game[]>("installed"));
  let times: Played[] | undefined = $state.raw(kept.times ?? earlyList<Played[]>("playtime"));
  const before = localStorage.getItem("games.top") ?? ""; // the game on top last time, so the page holds its place in its colours
  let problem = $state("");
  let started = $state("");
  const had: Record<string, number> = JSON.parse(localStorage.getItem("games.held") || "{}"); // how many each row had last time, so the page holds their places

  /** The games and their time come together, or the order would change in front of him. The games are the slow ones. */
  async function load(from = "") {
    const time = (from ? firstRead("playtime", playtime) : playtime()).catch(() => times ?? []); // without it the games still show
    try {
      const [g, t] = await Promise.all([from ? firstRead("installed", installed) : installed(), time]);
      games = sameOr(games, g); times = sameOr(times, t);
      localStorage.setItem("games.held", JSON.stringify(Object.fromEntries(SHOPS.map((s) => [s.v, mine!.filter((x) => x.of === s.v).length])))); localStorage.setItem("games.top", top?.name ?? "");
    } catch (e) { problem = String(e); }
  }
  const mine = $derived(games && times && gamesWithTime(games, times));
  type Mine = NonNullable<typeof mine>[number];
  const top = $derived(mine?.[0]);
  const icons = $derived(Object.fromEntries((games ?? []).map((g) => [g.played, g])));
  $effect(() => {
    untrack(() => load("first"));
    const back = () => load(); // back from a launcher that installed one
    window.addEventListener("focus", back);
    return () => window.removeEventListener("focus", back);
  });
  // The icon of each game that has no cover, once it is known which have one.
  $effect(() => { if (coversReady()) for (const g of games ?? []) if (!g.art && !g.icon && !posterOf(g.name)) wantIcon(g.app); });

  async function play(g: Game) {
    const shut = caseOf(); // its case is open while it starts
    problem = "";
    try {
      await invoke("games_launch", { source: g.source, id: g.id });
      started = g.id;
      setTimeout(() => { shut(); if (started === g.id) started = ""; }, 4000);
    } catch (e) { shut(); problem = String(e); }
  }
  async function drop(g: Game) {
    const before = games;
    games = games?.filter((x) => x.name !== g.name);
    try { await invoke("apps_mark", { id: g.app, what: "not-game" }); offerBack("No longer a game:", g.name, () => invoke("apps_mark", { id: g.app, what: "game" })); }
    catch (e) { games = before; problem = String(e); }
  }
  async function folder() {
    problem = "";
    try { await inDialog(invoke<Folder[]>("apps_folder_add")); await load(); } catch (e) { problem = String(e); }
  }
  // A phone cannot start a game: there a press opens its page, as for any other title.
  const away = onPhone();
  // A planned or finished game that is installed starts.
  if (!away) owns("games", (title) => {
    const s = slug(title), g = mine?.find((g) => slug(g.name) === s);
    if (g) play(g);
    return !!g;
  });
  const openMine = (g: Mine) => (away ? openTitle(g.name, "game").catch((e) => (problem = String(e))) : play(g));
</script>

{#if problem}<p class="problem" role="alert">{problem}</p>{/if}
<Room page="games" {before} {mine} {tile} {load} {folder} {time} id={(g) => g.source + g.id} onopen={openMine}
  stage={!mine ? undefined : top ? { title: top.name, kind: "game", tall: top.art ? url(top.art) : "", top: top.time ? "Play again" : "On this PC", note: started === top.id ? "Starting…" : top.time ? sinceWords(top.time) : launcher(top.source) || "Not played yet", cta: away ? "Open" : "Play", onplay: () => openMine(top!) } : null}
  rows={SHOPS.map((s) => ({ ...s, wait: Number(had[s.v]) || 0 }))} none={`No game found on ${away ? "the" : "this"} PC. Press Add, then Folder with games, and choose the folder they are in.`} />

{#snippet time()}<Time list={times} {icons} />{/snippet}

{#snippet tile(g: Mine)}
  <Tile title={g.name} kind="game" note={started === g.id ? "Starting…" : g.said || (g.of ? "" : launcher(g.source))} art={g.art ? url(g.art) : ""} steam={g.source === "steam" ? g.id : ""} icon={iconOf(g.app, g.icon) || ""} label="{away ? "Open" : "Play"} {g.name}" onopen={() => openMine(g)} acts={away ? undefined : choices} />
  {#snippet choices()}<button class="btn sm" aria-label="{g.name} is not a game" onclick={() => drop(g)}>Not a game</button>{/snippet}
{/snippet}

<style>
  .problem { margin: 0 0 12px; color: var(--accent); font-size: 13px; }
</style>

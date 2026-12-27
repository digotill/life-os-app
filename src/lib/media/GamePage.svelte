<!-- The page of one game, at the right of the list: its picture with Play, what was captured in it, the time played and what is known of it. -->
<script lang="ts">
  import { onPhone } from "$lib/phone";
  import { launcher } from "$lib/pc/app-rows";
  import { prefs } from "$lib/prefs.svelte";
  import Columns from "$lib/viz/Columns.svelte";
  import Banner from "./Banner.svelte";
  import Facts from "./Facts.svelte";
  import GameCaps from "./GameCaps.svelte";
  import type { Game } from "./Installed.svelte";
  import Score from "./Score.svelte";
  import type { Played } from "./Time.svelte";
  import Two from "./Two.svelte";
  import { lastDay, shortHours, sinceWords, weekBars } from "./games-logic";
  import { bytes } from "./lib-logic";
  import { url } from "./library";

  let { g, starting, counted, onplay, ondrop, onback }: { g: Game & { time?: Played }; /** Play was pressed a moment ago */ starting: boolean; /** the time played is counted, or was */ counted: boolean; onplay: () => void; ondrop: () => void; onback?: () => void } = $props();
  const away = onPhone(), t = $derived(g.time), bars = $derived(weekBars(t?.days));
</script>

<Banner title={g.name} scene="games" kind="game" top="Game" tall={g.art ? url(g.art) : ""} art={g.wide ? url(g.wide) : ""} note={starting ? "Starting…" : t ? sinceWords(t) : counted ? "Not played yet" : launcher(g.source) || "On this PC"} cta={away ? "Open" : "Play"} {onplay} {onback} />
<Two>
  <GameCaps name={g.name} />
  {#snippet side()}
    <section class="card" data-tell="The time you played it, and what is known of it." aria-label="Played">
      <h2 class="media-h">Played</h2>
      {#if t}
        <p class="all"><span class="serif-i">{shortHours(t.total)}</span> in all</p>
        {#if bars.length}<div class="week"><Columns cols={bars} height={80} id="game-week" /></div>{:else}<p class="none">{t.week ? "" : "Not played this week"}</p>{/if}
      {:else}<p class="none">{counted ? "Not played yet." : away || prefs.playtime ? "No time yet." : "The time is not counted yet. Switch it on in Time played."}</p>{/if}
      <Facts list={[["Shop", launcher(g.source) || (g.source === "folder" && "Own folder")], ["Last played", t && lastDay(t.last)], ["On this PC", !!g.size && bytes(g.size)]]} />
    </section>
    <section class="card" data-tell="Your stars; the first one puts it into your scores." aria-label="Your score">{#key g.name}<Score kind="played" title={g.name} />{/key}</section>
    {#if !away}<button class="not" aria-label="{g.name} is not a game" onclick={ondrop}>Not a game</button>{/if}
  {/snippet}
</Two>

<style>
  .card { padding: 18px 20px 20px; }
  p { margin: 0; color: var(--ink-soft); }
  .card > h2 { display: flex; align-items: center; min-height: 36px; }
  .all { margin-top: 2px; }
  .all span { margin-right: 4px; font-size: 46px; line-height: 1.1; color: var(--accent); font-variant-numeric: lining-nums; }
  .week { margin: 16px 0 34px; }
  .none { margin: 8px 0 16px; }
  .not { justify-self: start; min-height: 36px; padding: 6px 20px; font-size: 14px; color: var(--ink-soft); }
  .not:hover { color: var(--ink); text-decoration: underline; text-underline-offset: 3px; }
  @media (max-width: 720px) { .card { padding: 14px 16px 16px; } .not { min-height: 44px; padding-inline: 16px; } }
</style>

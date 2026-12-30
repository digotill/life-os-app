<!-- Updates: a card for each topic, the first one large, and the weather. On a card stands the biggest story he did not read. A press opens it over the
     page, and Next leads through the topic, then into the next one. The engine makes the page (src-tauri/src/updates), this only reads it. -->
<script lang="ts">
  import { afterNavigate, goto } from "$app/navigation";
  import { page as address } from "$app/state";
  import { fade } from "svelte/transition";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import { prefs } from "$lib/prefs.svelte";
  import { here, shows } from "$lib/shell/keep.svelte";
  import { up, canMake, coming, lessOf, openLink, openStory, showNext, tryAgain, watch } from "$lib/updates/updates.svelte";
  import { blank, groups, lead, leftIn, longDay, missing, opens, stands, topicState, trim } from "$lib/updates/logic";
  import type { Group } from "$lib/updates/logic";
  import { partsOf, topic } from "$lib/updates/topics";
  import { calm } from "$lib/updates/move";
  import Look from "$lib/updates/Look.svelte";
  import Open from "$lib/updates/Open.svelte";
  import Finds from "$lib/updates/Finds.svelte";
  import Rows from "$lib/updates/Rows.svelte";
  import { findsOf } from "$lib/updates/logic";
  import { linesOf } from "$lib/updates/logic";
  import Sky from "$lib/updates/Sky.svelte";
  import Story from "$lib/updates/Story.svelte";
  import Topics from "$lib/updates/Topics.svelte";
  import Weather from "$lib/updates/Weather.svelte";

  let open = $state<"" | "sky" | "topics" | { id: string }>("");
  let town = $state(false); // the weather opens with the field for a city
  $effect(() => watch(() => !!open));

  let now = $state(new Date());
  $effect(() => { const t = setInterval(() => (now = new Date()), 60_000); return () => clearInterval(t); });

  const none = $derived(up.page === null && up.late); // no page was ever made, and none comes
  const on = $derived(prefs.topics.length > 0);
  const e = $derived(trim(up.page ?? blank(up.day, prefs.topics, prefs.newsCountries), up.less, prefs.newsCountries));
  const every = $derived(groups(e, prefs.topics, prefs.newsCountries));
  const all = $derived(every.flatMap((g) => g.picks.map((p) => ({ p, g }))));
  const soon = $derived(coming()), mine = $derived(partsOf(prefs.topics, prefs.newsCountries));
  const old = $derived(!!up.page && up.page.date < up.day);
  const making = $derived(on && !none && !old && (up.page == null || e.waiting.some((p) => mine.includes(p)) || soon.length > 0));
  /** A topic has its card when it has a story, or while it is being made. */
  const cards = $derived(every.filter((g) => g.picks.length || (making && (g.id === "news" ? e.waiting.some((p) => p === "one" || p === "world") : topicState(e, g.id, soon.includes(g.id)) === "wait"))));
  const big = $derived(cards[0]), small = $derived(cards.slice(1));
  /** Four beside each other, or three when four would leave one alone in the last row. */
  const across = $derived(small.length > 4 && small.length % 4 === 1 && small.length % 3 !== 1 ? 3 : Math.min(4, small.length));
  const says = $derived(stands({ on, page: up.page, day: up.day, now, late: up.late, making, all: all.length > 0 && all.every(({ p }) => up.read.includes(p.s.id) || !opens(p.s)) }));
  const gone = $derived(!making && !old && cards.length < every.length ? missing(e, prefs.newsCountries) : "");

  const finds = $derived(findsOf(e, prefs.topics));
  const lines = $derived(linesOf(e, prefs.feeds));

  const at = $derived(typeof open === "object" ? all.findIndex(({ p }) => typeof open === "object" && p.s.id === open.id) : -1);
  const story = $derived(all[at]);
  function look(id: string) { openStory(id); open = { id }; }
  function shut() {
    open = ""; town = false; showNext();
    if (address.url.hash) goto(address.url.pathname, { replaceState: true, keepFocus: true, noScroll: true }); // or a restart opens it again
  }
  function step(by: number) {
    const next = all.slice(by > 0 ? at + 1 : 0, by > 0 ? undefined : at).filter(({ p }) => opens(p.s)).at(by > 0 ? 0 : -1);
    if (next) look(next.p.s.id); else if (by > 0) shut();
  }
  const after = $derived(all.slice(at + 1).find(({ p }) => opens(p.s)));
  function less() { const t = story.p.s.topic; shut(); lessOf(t); }

  // A link to /updates#town opens the field for the city.
  const mainPage = here();
  function toTown() { if (address.url.hash === "#town" && shows(mainPage)) { town = canMake(); open = "sky"; } }
  afterNavigate(toTown);
</script>

<svelte:window onhashchange={toTown} />

<div class="paper">
  <header class="page-head">
    <div>
      <h1 class="page-title">{longDay(e.date)}</h1>
      <p class="page-sub" aria-live="polite">{says}</p>
    </div>
    <div class="acts">
      {#if (none || gone || (e.claude && !making && !old)) && canMake() && !up.asked}<button class="btn" onclick={tryAgain}>Ask again</button>{/if}
      <button class="btn" aria-haspopup="dialog" onclick={() => (open = "topics")}>Topics</button>
    </div>
    <HeadArt name="empty/updates" />
  </header>
  {#if gone}<div class="alone" role="status"><p>{gone}</p></div>{/if} <!-- a long list of topics beside the title pushed it down -->
  {#if e.claude && !making && !old}<div class="alone"><p>{e.claude} These are the headlines of their sources.</p><KeyLink problem={e.claude} /></div>{/if}
  <Problem text={up.problem} />

  {#snippet card(g: Group, large = false)}
    {@const p = lead(g, up.read)}
    {#if p}{#key p.s.id}<div class="fill-in" in:fade={{ duration: calm() ? 0 : 240 }}><Story {p} name={g.name} left={leftIn(g, up.read)} big={large} onopen={() => look(p.s.id)} /></div>{/key}
    {:else}<div class="skel hold" aria-hidden="true"></div>{/if}
  {/snippet}
  <div class="first">
    <div class="top" class:only={!small.length}>
      <div class="hero">
        {#if big}{@render card(big, true)}
        {:else if making && up.page !== undefined || up.page === undefined && on}<div class="skel hold" aria-hidden="true"></div>
        {:else}<div class="card empty"><h2>{on ? "Nothing to read yet" : "No topic is on"}</h2>{#if !on}<button class="btn pri" onclick={() => (open = "topics")}>Choose topics</button>{/if}</div>{/if}
      </div>
      <Sky warning={e.warning} {now} onopen={() => (open = "sky")} />
    </div>
    {#if small.length}
      <div class="four" style:--n={across} style:--rows={Math.ceil(small.length / across)} aria-busy={making}>
        {#each small as g (g.id)}<div class="one" data-group={g.id}>{@render card(g)}</div>{/each}
      </div>
    {/if}
  </div>
  {#if finds.length}<Finds {finds} />{/if}
  {#if lines.length}<Rows feeds={lines} {now} />{/if}
</div>

{#if open === "sky"}
  <Look label="Weather" onclose={shut}>
    {#if e.warning}<div class="warning"><p><b>{e.warning.line}</b> {e.warning.from}</p>{#if e.warning.url}<button class="btn sm" onclick={() => openLink(e.warning!.url)}>What to do</button>{/if}</div>{/if}
    <Weather wait={making} {town} />
  </Look>
{:else if open === "topics"}
  <Look label="Topics" onclose={shut}>
    <h2>What do you want to hear about?</h2>
    <Topics coming={[...new Set([...e.waiting, ...soon])].filter((p) => (topic(p)?.own && prefs.topics.includes(p)) || (prefs.topics.includes("news") && prefs.newsCountries.some((c) => c === p)))} />
  </Look>
{:else if story}
  <Open p={story.p} name={story.g.name} place={story.g.picks.length > 1 ? `${story.g.picks.indexOf(story.p) + 1} of ${story.g.picks.length}` : ""} next={!after ? "" : after.g === story.g ? "Next" : `Next: ${after.g.name}`} onstep={step} onclose={shut} onless={story.p.s.topic === story.g.name ? undefined : less} />
{/if}

<style>
  .paper { container: paper / inline-size; }
  /* as high as the window: every topic is in sight. With more than four the small ones have rows of their own, and the page scrolls. */
  .first { display: flex; flex-direction: column; min-height: max(500px, calc(100dvh - var(--top) - var(--bottom) - 112px)); }
  .one { flex: 1 1 calc(100% / var(--n) - 18px); min-width: 0; min-height: 200px; }
  .alone { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; margin: -6px 0 16px; font-size: 15.5px; color: var(--ink-soft); }
  .alone p { margin: 0; }
  .top { flex: 1.7 1 330px; min-height: 0; display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr) clamp(240px, 25%, 330px); gap: 18px; }
  .four { flex: 1 1 calc(var(--rows) * 200px); min-height: 0; margin-top: 18px; display: flex; flex-wrap: wrap; gap: 18px; } /* the last row fills the width */
  .hero, .fill-in { min-width: 0; min-height: 0; height: 100%; }
  .hold { height: 100%; border-radius: 22px; }
  .empty { height: 100%; display: grid; place-content: center; justify-items: center; gap: 14px; border-radius: 26px; text-align: center; }
  .empty h2 { margin: 0; font-family: var(--serif); font-size-adjust: none; font-weight: 400; font-size: 42px; line-height: 1.1; }
  .warning { display: flex; align-items: center; justify-content: space-between; gap: 14px; margin: 0 48px 20px 0; }
  .warning p { margin: 0; font-size: 16px; line-height: 1.4; color: var(--ink-soft); overflow-wrap: anywhere; }
  .warning b { color: var(--ink); }
  .warning .btn { flex: none; }
  @container paper (max-width: 860px) { /* half a window: two and two */
    .top { flex-grow: 1.25; min-height: 250px; }
    .first { min-height: 560px; }
    .four { flex-grow: 1; min-height: 240px; gap: 14px; }
    .one { flex-basis: calc(50% - 14px); min-height: 150px; }
  }
  @media (max-width: 720px) {
    .first { min-height: 0; }
    .top { display: grid; grid-template: 330px auto / minmax(0, 1fr); flex: none; gap: 12px; }
    .top.only { grid-template-rows: auto auto; }
    .four { flex: none; gap: 12px; margin-top: 12px; }
    .one { flex: 1 0 100%; height: 190px; }
    .empty { min-height: 200px; }
    .empty h2 { font-size: 30px; }
    .warning { flex-wrap: wrap; }
  }
</style>

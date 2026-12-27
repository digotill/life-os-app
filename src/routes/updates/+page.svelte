<!-- Updates: one small newspaper for the day, and then it ends. The engine makes it each morning, this page only reads it.
     A part with nothing in it is not here. A part still being made has its place at once. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { url } from "$lib/media/library";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import Later from "$lib/ui/Later.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import { prefs } from "$lib/prefs.svelte";
  import { up, canMake, coming, openLink, showNext, tryAgain, watch } from "$lib/updates/updates.svelte";
  import { blank, longDay, missing, newsOf, oldName, quiet, readLine, stateOf, storiesOf, topicState, trim, type PartId } from "$lib/updates/logic";
  import { partsOf, topic } from "$lib/updates/topics";
  import { calm, glide, main } from "$lib/updates/move";
  import { WARN } from "$lib/updates/icons";
  import AiBar from "$lib/updates/AiBar.svelte";
  import Bars from "$lib/updates/Bars.svelte";
  import Good from "$lib/updates/Good.svelte";
  import Night from "$lib/updates/Night.svelte";
  import One from "$lib/updates/One.svelte";
  import OutCard from "$lib/updates/OutCard.svelte";
  import Part from "$lib/updates/Part.svelte";
  import Story from "$lib/updates/Story.svelte";
  import Topics from "$lib/updates/Topics.svelte";
  import Weather from "$lib/updates/Weather.svelte";
  import type { Edition } from "$lib/updates/types";

  const KINDS = { model: "New model", tool: "New tool", news: "News", make: "To make" };

  $effect(() => watch(() => (main()?.scrollTop ?? 0) > 60 || Object.values(up.open).some(Boolean)));

  const first: Edition = { ...blank(up.day), waiting: prefs.topics.includes("news") ? ["one", "world"] : prefs.topics.slice(0, 1) }; // for the moment before the file is read
  const none = $derived(up.page === null && up.late); // no page was ever made, and none comes
  const nothing = $derived(!prefs.topics.length); // every topic is off: there is only the weather
  const e = $derived(trim(up.page ?? (up.page === null ? blank(up.day, prefs.topics, prefs.newsCountries) : first), up.less, prefs.newsCountries));
  const old = $derived(!!up.page && up.page.date < up.day);
  const soon = $derived(coming()); // turned on a moment ago
  const at = (id: PartId) => stateOf(e, id) || (soon.includes(id) ? "wait" : "");
  const mine = $derived(partsOf(prefs.topics, prefs.newsCountries));
  const lists = $derived(newsOf(prefs.newsCountries));
  const making = $derived((e.waiting.some((p) => mine.includes(p)) || soon.length > 0) && !!up.page);
  const gone = $derived(missing(e, prefs.newsCountries));

  // New data changes heights: what stands lower glides to its new place.
  let lost = $state(""); // a picture whose file is gone leaves its words, not a broken frame
  let root = $state<HTMLElement>();
  let choosing = $state(false); // the card of the topics is open: it stays under the hand while parts come and go above it
  $effect.pre(() => {
    void up.page; void up.weather; void prefs.topics; void prefs.newsCountries;
    const done = untrack(() => {
      if (!root) return;
      const card = choosing ? root.querySelector<HTMLElement>("[data-part=topics]") : null, was = card?.getBoundingClientRect().top ?? 0;
      const move = glide([...root.querySelectorAll<HTMLElement>("[data-part]")]);
      return () => { if (card) main()?.scrollBy({ top: card.getBoundingClientRect().top - was, behavior: "instant" }); move(); };
    });
    if (done) tick().then(done);
  });
  const next = async () => { showNext(); await tick(); main()?.scrollTo({ top: 0, behavior: calm() ? "auto" : "smooth" }); };
</script>

{#snippet nextButton()}<button class="btn pri" onclick={next}>Show today's page</button>{/snippet}

{#snippet weather()}<Part id="weather" name="Weather" tell="The weather now and in the next hours; pick a city."><Weather wait={!none && (at("weather") === "wait" || making)} /></Part>{/snippet}

{#snippet news()}
  {@const some = lists.some(([id]) => at(id) === "full")}
  {#if lists.some(([id]) => at(id))}<Part id="news" name="News" tell="The biggest news, home first; press for more." busy={lists.some(([id]) => at(id) === "wait")}>
    <div class={some ? "pane bare" : ""}>{#each lists as [id, name], i (id)}
      {#if at(id) === "full"}<ul class:next={lists.slice(0, i).some(([b]) => at(b))}>{#each storiesOf(e, id) as s (s.id)}<Story {s} over={name} />{/each}</ul>{:else if at(id)}<Bars id="up.{id}" lines={2} h={210} />{/if}
    {/each}</div>
  </Part>{/if}
{/snippet}

{#snippet ai()}
  {#if at("ai")}<Part id="ai" name="AI" accent="news" tell="New AI models and tools, and if they fit your PC." busy={at("ai") === "wait"}>
    {#if at("ai") === "full"}<ul class="pane bare">{#each e.ai as a (a.id)}<Story s={a} over={KINDS[a.kind] ?? "News"} side={a.sizeGb || a.cloud || a.fits !== undefined ? bar : undefined} />{#snippet bar()}<AiBar {a} />{/snippet}{/each}</ul>{:else}<Bars id="up.ai" lines={5} h={440} />{/if}
  </Part>{/if}
{/snippet}

{#snippet out()}
  {#if at("out")}<Part id="out" name="New for" accent="you" tell="Big games that are out and big sales." busy={at("out") === "wait"}>
    {#if at("out") === "full"}<div class="outs pane bare">{#each e.out as o (o.id)}<OutCard {o} />{/each}</div>{:else}<Bars id="up.out" lines={3} h={174} />{/if}
  </Part>{/if}
{/snippet}

{#snippet good()}
  {#if at("good")}<Part id="good" name="Good to" accent="know" tell="Small things worth knowing, like the exchange rate." busy={at("good") === "wait"}>
    {#if at("good") === "full"}<Good lines={e.good} />{:else}<Bars id="up.good" lines={4} h={206} />{/if}
  </Part>{/if}
{/snippet}

{#snippet picture()}
  {#if at("picture")}<Part id="picture" name="Picture of" accent="the day" tell="One good photo for each day." middle busy={at("picture") === "wait"}>
    {#if e.picture}
      <figure>
        {#if lost !== e.picture.file}<img src={url(e.picture.file)} alt={e.picture.line} draggable="false" loading="lazy" decoding="async" onerror={() => (lost = e.picture!.file)} />{/if}
        <figcaption><p>{e.picture.line}</p><span>{e.picture.credit}</span>{#if e.picture.url}<button class="btn sm" onclick={() => openLink(e.picture!.url)}>More about it</button>{/if}</figcaption>
      </figure>
    {:else}<div class="pic"></div>{/if}
  </Part>{/if}
{/snippet}

{#snippet own(id: string, name: string)}
  {@const state = topicState(e, id, soon.includes(id))}
  {#if state}<Part {id} {name} tell="The biggest news about this, two stories at most." busy={state === "wait"}>
    {#if state === "full"}<ul class="pane bare">{#each e.topics!.find((t) => t.id === id)!.stories as s (s.id)}<Story {s} />{/each}</ul>
    {:else if state === "quiet"}<p class="quiet">{quiet(id)}</p>{:else}<Bars id="up.{id}" lines={2} h={76} />{/if}
  </Part>{/if}
{/snippet}

<div class="paper" bind:this={root} data-fold>
  <header class="page-head" data-part="head">
    <div>
      <h1 class="page-title">{longDay(e.date)}</h1>
      <p class="page-sub" aria-live="polite">
        {#if nothing}No topic is on. Choose some in the card below.
        {:else if none}There is no page yet. It comes when there is internet.
        {:else if up.page === null}Your first page is being made. It takes a few minutes.
        {:else if old && up.next}This is the page from {oldName(e.date, new Date())}. Today's is ready.
        {:else if old && up.late}This is the page from {oldName(e.date, new Date())}. Today's comes when there is internet.
        {:else if old}This is the page from {oldName(e.date, new Date())}. Today's is being made.
        {:else if making && up.late}Read what is here. The rest comes when there is internet.
        {:else if making}Being made now. Read what is here, the rest comes by itself.
        {:else if up.page}{readLine(e)}{:else}&nbsp;{/if}
      </p>
    </div>
    {#if up.next}{@render nextButton()}{/if}
    <HeadArt name="empty/updates" />
  </header>
  {#if e.claude && !making && !old}<div class="alone"><p>{e.claude} The news here are the headlines of their sources.</p><KeyLink problem={e.claude} /></div>{/if}
  <Problem text={up.problem} />

  {#if none && !nothing}
    <div class="end" data-part="none"><h2>Nothing to read yet</h2>{#if canMake()}<button class="btn" onclick={tryAgain}>Try again</button>{/if}</div>
    {@render weather()}
    <Topics bind:open={choosing} />
    <i hidden data-tell="The news of the day will stand here."></i>
  {:else}
    {#if e.warning}
      <div class="warning" data-part="warning" data-tell="A warning about the weather where you are." role="note">
        <svg viewBox="0 0 24 24" aria-hidden="true"><path d={WARN} /></svg>
        <p><b>{e.warning.line}</b> <span>{e.warning.from}</span></p>
        {#if e.warning.url}<button class="btn sm" onclick={() => openLink(e.warning!.url)}>What to do</button>{/if}
      </div>
    {/if}

    {#if at("one") && prefs.topics.includes("news")}<div data-part="one" data-tell="The biggest news of the day; press it for more.">{#key e.one?.id}<One s={e.one} {old} />{/key}</div>{/if}

    {@render weather()}

    {#snippet part(id: string)}
      {#if id === "news"}{@render news()}{:else if id === "ai"}{@render ai()}{:else if id === "out"}{@render out()}{:else if id === "good"}{@render good()}{:else if id === "picture"}{@render picture()}
      {:else}{@render own(id, topic(id)!.name)}{/if}
    {/snippet}
    <!-- What lies below the window is built after the page has come in. -->
    {#each prefs.topics as id, i (id)}{#if i}<Later>{@render part(id)}</Later>{:else}{@render part(id)}{/if}{/each}

    <Later>
    {#if e.night}<Part id="night" name="Last night's" accent="question" tell="What you asked last night, with its answer."><Night n={e.night} /></Part>{/if}

    <Topics bind:open={choosing} coming={[...new Set([...e.waiting, ...soon])].filter((p) => (topic(p)?.own && prefs.topics.includes(p)) || (prefs.topics.includes("news") && prefs.newsCountries.some((c) => c === p)))} />

    {#if up.page && !nothing}
      <footer class="end" data-part="end">
        {#if making}<h2>More is coming</h2><p>Some parts are still being made.</p>
        {:else if old}<h2>That was {oldName(e.date, new Date())}</h2><p>{up.next ? "Today's page is ready." : up.late ? "Today's page comes when there is internet." : "Today's page is being made."}</p>
        {:else}<h2>You are up to date</h2><p>The next page comes tomorrow morning.</p>{/if}
        {#if (gone || e.claude) && !making && !old}{#if gone}<p>{gone}</p>{/if}{#if canMake()}{#if up.asked}<p>Asked again. What answers comes by itself.</p>{:else}<button class="btn sm" onclick={tryAgain}>Ask again</button>{/if}{/if}{/if}
        {#if up.next}{@render nextButton()}{:else}<a class="btn" href="/">Back to Overview</a>{/if}
      </footer>
    {/if}
    </Later>
  {/if}
</div>

<style>
  .paper { container: updates / inline-size; max-width: 1180px; margin: 0 auto; }
  .paper > :global([data-part]) { margin-bottom: 52px; }
  @container updates (max-width: 860px) { .paper > :global([data-part]) { margin-bottom: 44px; } }
  .paper > .page-head { margin-bottom: 26px; }
  .alone { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 12px; margin: -6px 0 22px; font-size: 15.5px; color: var(--ink-soft); }
  .alone p { margin: 0; }
  .warning { display: flex; align-items: center; gap: 14px; padding: 0 4px; }
  .paper > .warning { margin-bottom: 22px; }
  .warning svg { flex: none; width: 24px; height: 24px; fill: none; stroke: var(--warn); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .warning p { flex: 1; min-width: 0; margin: 0; font-size: 16px; line-height: 1.4; overflow-wrap: anywhere; }
  .warning span { color: var(--ink-soft); font-size: 14px; }
  ul { margin: -14px 0 0; padding: 0; }
  ul.next { margin-top: 0; border-top: 1px solid var(--card-line); }
  :global(html[data-bg="pic"]) .pane.bare > ul { margin: 0; }
  .quiet { margin: 3px 0 0; font-size: 15.5px; color: var(--ink-soft); }
  .outs { display: grid; grid-template-columns: repeat(auto-fill, minmax(min(236px, 100%), 1fr)); gap: 24px; }
  figure { display: grid; justify-items: center; margin: 0; }
  figure img { display: block; max-width: 100%; max-height: 76vh; border-radius: 22px; } /* in the middle, in its own shape, never cut */
  .pic { width: 100%; aspect-ratio: 16 / 9; max-height: 460px; margin-bottom: 64px; border-radius: 22px; background: color-mix(in oklab, var(--ink) 7%, transparent); }
  figcaption { display: flex; flex-wrap: wrap; align-items: center; justify-content: center; gap: 4px 14px; max-width: 760px; margin-top: 12px; text-align: center; overflow-wrap: anywhere; }
  figcaption p { flex: 1 0 100%; margin: 0; font-size: 17px; }
  figcaption span { min-width: 0; font-size: 13.5px; color: var(--ink-soft); }
  .end { display: grid; justify-items: center; gap: 8px; padding: 18px 0 30px; text-align: center; }
  .end h2 { margin: 10px 0 0; font-family: var(--serif); font-size-adjust: none; font-weight: 400; font-size: 38px; line-height: 1.1; }
  .end p { margin: 0; font-size: 15.5px; color: var(--ink-soft); }
  .end > .btn { margin-top: 14px; }
  @media (max-width: 720px) {
    .paper > :global([data-part]) { margin-bottom: 34px; }
    .paper > .page-head { margin-bottom: 14px; }
    .paper > .warning { align-items: flex-start; margin-bottom: 16px; flex-wrap: wrap; gap: 6px 12px; }
    .warning p { flex-basis: calc(100% - 40px); }
    .warning .btn { margin-left: 36px; }
    ul { margin-top: -8px; }
    ul.next { margin-top: 0; }
    figure img, .pic { border-radius: 16px; }
    .pic { aspect-ratio: 4 / 3; }
    .end { padding: 6px 0 10px; }
    .end h2 { font-size: 29px; }
    .paper > .end { margin-bottom: 0; }
  }
</style>

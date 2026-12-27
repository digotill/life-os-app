<!-- The weather where the user is, and in the cities they added. A press on a city shows it in the big place.
     The first city is his town, for the whole app. A link to /updates#town opens the field for it. -->
<script lang="ts">
  import { tick } from "svelte";
  import { fade } from "svelte/transition";
  import { afterNavigate } from "$app/navigation";
  import { page } from "$app/state";
  import { here, shows } from "$lib/shell/keep.svelte";
  import { up, canMake, setCities, cityAway, cityFirst } from "./updates.svelte";
  import { canBeHere, clockOf, daysLine, hoursLeft, nowDegrees, oldSky, sameCity, skyOf, timeIn } from "./logic";
  import { SKY } from "./icons";
  import { calm } from "./move";
  import type { CityWeather } from "./types";
  import Bars from "./Bars.svelte";
  import Chart from "./Chart.svelte";

  let { wait }: { wait: boolean } = $props();
  let now = $state(new Date());
  $effect(() => { const t = setInterval(() => { const n = new Date(); if (n.getMinutes() !== now.getMinutes()) now = n; }, 2000); return () => clearInterval(t); });

  const names = $derived(up.cities.length ? up.cities : (up.weather ?? []).map((w) => w.name));
  const list = $derived(names.map((name, i) => ({ name, w: up.weather?.find((w) => sameCity(w.name, name)) ?? (up.weather?.length === names.length ? up.weather[i] : undefined) })));
  let pick = $state("");
  const at = $derived(Math.max(0, names.findIndex((n) => sameCity(n, pick))));
  const w = $derived(list[at]?.w);
  const hours = $derived(w ? hoursLeft(w, now) : []);
  /** What a city says in words: the sentence, then the numbers. */
  const words = (w: CityWeather) => {
    const old = oldSky(w, now), rise = clockOf(w.sunrise, w.zone), set = clockOf(w.sunset, w.zone), days = daysLine(w, now);
    return { say: old ? `${old} Newer weather comes with the internet.` : w.rain, more: `${old ? "" : `Feels like ${Math.round(w.feels)}°. `}${days ? `${days}. ` : ""}${rise && set ? `Sun from ${rise} to ${set}.`.replaceAll(" ", "\u00a0") : ""}` };
  };
  const mine = $derived(canMake() && !!pick && sameCity(pick, names[at] ?? "")); // a city that was pressed can be changed

  let adding = $state(false), text = $state(""), bad = $state(""), busy = $state(false);
  let field = $state<HTMLInputElement>(), plus = $state<HTMLButtonElement>();
  async function start() { adding = true; bad = ""; await tick(); field?.focus(); }
  const mainPage = here();
  let card = $state<HTMLElement>();
  function toTown() {
    if (page.url.hash !== "#town" || !shows(mainPage) || !canMake()) return;
    start().then(() => card?.scrollIntoView({ block: "nearest", behavior: "instant" }));
  }
  afterNavigate(toTown);
  async function stop() { adding = false; text = bad = ""; await tick(); plus?.focus(); }
  async function add(e: Event) {
    e.preventDefault();
    const name = text.trim();
    if (!name || busy) return;
    const old = [...names], have = names.find((n) => sameCity(n, name));
    if (have) { pick = have; return stop(); }
    busy = true; bad = "";
    try { const kept = await setCities([...names, name]); pick = kept.find((n) => !old.includes(n)) ?? name; await stop(); } catch (e) { bad = String(e); }
    busy = false;
    if (bad) { await tick(); field?.focus(); }
  }
</script>

<div class="card sky" bind:this={card} aria-busy={!w && wait}>
  {#if w}
    <div class="top">
      {#key w.name}
        <div class="big" in:fade={{ duration: calm() ? 0 : 180 }}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d={SKY[skyOf(w.icon)]} /></svg>
          <span class="deg">{nowDegrees(w, now)}°</span>
        </div>
      {/key}
      <!-- Every city stands here on top of the others, so the card is as tall as the longest one and never jumps. -->
      <div class="stack">
        {#each list as c, i (c.name)}
          {#if c.w}
            {@const say = words(c.w)}
            <div class="words" class:hide={i !== at} inert={i !== at} aria-hidden={i !== at}>
              <p class="where"><b>{c.w.name}</b>{#if c.w.here}, where you are{/if}</p>
              <p class="say">{say.say}</p>
              <p class="more">{say.more}</p>
              {#if c.w.note && !oldSky(c.w, now)}<p class="more">{c.w.note}</p>{/if}
            </div>
          {/if}
        {/each}
      </div>
    </div>
    {#if hours.length > 2}{#key w.name}<div class="line" in:fade={{ duration: calm() ? 0 : 180 }}><Chart {hours} zone={w.zone} /></div>{/key}{/if}
  {:else if wait || up.looking || up.weather === undefined}<Bars id="up.weather" lines={4} h={250} />
  {:else if names.length}<p class="none">No weather for {names[at]} yet. It comes with the internet.</p>
  {:else}<p class="none">{canMake() ? "Add your city, and the whole app has its weather." : "Add your city on the laptop to see its weather here."}</p>{/if}

  {#if names.length > 1 || canMake()}
    <div class="row">
      {#if names.length}<div class="cities swipe nobar" role="group" aria-label="Cities">
        {#each list as c, i (c.name)}
          <button class="btn city" aria-pressed={i === at} onclick={() => (pick = c.name)}>
            <span class="n">{c.name}</span>{#if c.w}<span class="s">{timeIn(c.w.zone, now)}</span><span class="s">{nowDegrees(c.w, now)}°</span>{/if}
          </button>
        {/each}
        {#if !adding && canMake()}{@render plusButton()}{/if}
      </div>{:else if !adding}{@render plusButton()}{/if}
      {#if mine && !adding}
        <div class="acts">
          {#if w && canBeHere(w, list[0]?.w)}<button class="btn sm" onclick={() => { const n = names[at]; cityFirst(n); pick = n; }}>I am here now</button>{/if}
          <button class="btn sm" aria-label="Remove {names[at]}" onclick={() => { const n = names[at]; pick = ""; cityAway(n); }}>Remove</button>
        </div>
      {/if}
      {#if adding}
        <form onsubmit={add}>
          <input class="field" bind:this={field} bind:value={text} placeholder="Name of a city" aria-label="Name of a city" aria-invalid={!!bad} aria-describedby={bad ? "city-bad" : undefined} maxlength="80" spellcheck="false" autocomplete="off"
            onkeydown={(e) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); stop(); } }} />
          <button class="btn pri" disabled={!text.trim() || busy}>{busy ? "Looking" : "Add"}</button>
          <button class="btn" type="button" onclick={stop}>Cancel</button>
        </form>
      {/if}
      {#if bad}<p class="bad" id="city-bad" role="alert">{bad}</p>{/if}
    </div>
  {/if}
</div>
<svelte:window onhashchange={toTown} />

{#snippet plusButton()}<button class="btn city plus" bind:this={plus} onclick={start}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 6v12M6 12h12" /></svg>Add a city</button>{/snippet}

<style>
  .sky { position: relative; padding: 24px 26px 20px; }
  .top { display: flex; align-items: flex-start; gap: 30px; }
  .big { flex: none; display: flex; align-items: center; gap: 14px; min-width: 190px; }
  .big svg { width: 58px; height: 58px; fill: none; stroke: var(--updates); stroke-width: 1.3; stroke-linecap: round; stroke-linejoin: round; }
  .deg { font-family: var(--serif); font-size-adjust: none; font-size: 84px; line-height: 1; letter-spacing: -0.03em; font-variant-numeric: tabular-nums; }
  .stack { flex: 1; min-width: 0; display: grid; }
  .words { grid-area: 1 / 1; min-width: 0; overflow-wrap: anywhere; }
  .hide { visibility: hidden; }
  p { margin: 0; }
  .where { font-size: 14px; color: var(--ink-soft); }
  .where { max-width: calc(100% - 220px); }
  .where b { color: var(--ink); }
  .say { margin: 3px 0 6px; font-size: 22px; font-weight: 700; line-height: 1.28; letter-spacing: -0.015em; text-wrap: balance; }
  .more { font-size: 15px; line-height: 1.5; color: var(--ink-soft); text-wrap: pretty; }
  .acts { position: absolute; top: 18px; right: 20px; display: flex; gap: 8px; } /* a free corner, so nothing moves when they show */
  .line { margin-top: 16px; }
  .none { padding: 4px 0 12px; font-size: 16px; color: var(--ink-soft); }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 18px; }
  .cities { display: contents; }
  .city { gap: 8px; max-width: min(100%, 300px); font-size: 13.5px; box-shadow: none; }
  .city .n { overflow: hidden; text-overflow: ellipsis; }
  .city .s { flex: none; font-weight: 500; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .city[aria-pressed="true"] { background: var(--updates-fill); border-color: transparent; color: var(--updates-ink); }
  .city[aria-pressed="true"] .s { color: inherit; }
  .plus { color: var(--updates); }
  form { display: flex; gap: 8px; min-width: 0; }
  .field { width: 220px; }
  .bad { flex-basis: 100%; font-size: 14px; color: var(--bad); }
  @media (max-width: 720px) {
    .sky { padding: 16px 16px 14px; }
    .top { flex-direction: column; gap: 10px; }
    .big { gap: 10px; }
    .big svg { width: 44px; height: 44px; }
    .deg { font-size: 60px; }
    .stack { width: 100%; }
    .say { font-size: 18px; }
    .more { font-size: 14px; }
    .cities { display: flex; gap: 8px; margin: 0 -16px; padding: 0 16px; }
    :global(html) .cities.swipe { max-width: calc(100% + 32px); }
    .row { margin-top: 14px; }
    form { width: 100%; }
    .acts { position: static; }
    .where { max-width: none; }
    .field { flex: 1; }
  }
</style>

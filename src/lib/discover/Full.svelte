<!-- The page of one game: its picture with what it is, then pictures out of it, what is worth knowing, and others like it. -->
<script lang="ts">
  import { onPhone } from "$lib/phone";
  import { inner } from "$lib/media/dialog";
  import Facts from "$lib/media/Facts.svelte";
  import Two from "$lib/media/Two.svelte";
  import { inPlan } from "$lib/media/open.svelte";
  import { invoke } from "@tauri-apps/api/core";
  import type { Snippet } from "svelte";
  import Front from "./Front.svelte";
  import Pic from "./Pic.svelte";
  import { full, type Full, type Game } from "./api";
  import { dayName, lead, runs, verdict, ways, when } from "./logic";

  let { g, today, tags, was, off, onback, onplan, onno, onfilm, onsteam, onfree, more }: { g: Game; today: string; /** Steam's words, by number */ tags: Record<number, string>; was: number; off: boolean; onback: () => void; onplan: () => void; onno: () => void; onfilm: () => void; onsteam: () => void; onfree: () => void; /** the row of games like it */ more: Snippet<[Game[]]> } = $props();
  // What is known stands at once. What it needs is asked once, and comes into places that are kept for it.
  let got = $state.raw<Full>(), at = $state(0);
  $effect.pre(() => { const id = g.id; let on = true; got = undefined; at = 0; full(id).then((f) => { if (on) got = f; }, () => { if (on) got = { needs: null, like: [], tags: [] }; }); return () => (on = false); });
  const shots = $derived(Object.keys(g.pics ?? {}).filter((k) => k.startsWith("shot")).sort());
  const known = $derived(g.tags.map((t) => tags[t]).filter(Boolean)), kinds = $derived(known.length ? known : (got?.tags ?? []));
  const plans = $derived(inPlan(g.name, "game")), day = $derived(when(g, today)), waits = $derived(got ? "" : "…");
  const free = $derived(g.why.startsWith("free "));
  function key(e: KeyboardEvent) {
    const n = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (!n || e.ctrlKey || e.altKey || e.shiftKey) return;
    e.preventDefault(); e.stopPropagation();
    at = (at + n + shots.length) % shots.length;
    (e.currentTarget as HTMLElement).querySelectorAll<HTMLElement>(".few button")[at]?.focus({ preventScroll: true });
  }
</script>

<section use:inner={{ was, grow: `game-${g.id}` }} aria-label={g.name}>
  <Front {g} top={free ? "Free at Epic Games" : kinds.slice(0, 2).join(", ") || lead(g, today)} {onback}>
    {#snippet words()}
      {#if g.text}<p class="text">{g.text}</p>{/if}
      <div class="do">
        <button class="btn" class:pri={!plans} aria-pressed={plans} aria-label="{plans ? "In " : ""}Play later: {g.name}" onclick={onplan}><svg viewBox="0 0 16 16" aria-hidden="true"><path d={plans ? "M3.5 8.5l3 3 6-7" : "M8 3v10M3 8h10"} /></svg>Play later</button>
        {#if g.film && !onPhone()}<button class="btn" onclick={onfilm}><svg class="play" viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.2v9.6L12.6 8z" /></svg>Trailer</button>{/if}
        {#if free}<button class="btn" onclick={onfree}>Epic Games</button>{:else}<button class="btn" onclick={onsteam}>Steam</button>{/if}
      </div>
    {/snippet}
  </Front>
  <Two>
    {#if shots.length}
      <!-- svelte-ignore a11y_no_static_element_interactions -->
      <div class="shots" onkeydown={key}>
        <button class="big" aria-label="Next picture of {g.name}" onclick={() => (at = (at + 1) % shots.length)}><Pic {g} what={shots[at]} now /></button>
        {#if shots.length > 1}<div class="few nobar">{#each shots as s, i (s)}<button aria-label="Picture {i + 1}" aria-pressed={i === at} tabindex={i === at ? 0 : -1} onclick={() => (at = i)}><Pic {g} what={s} /></button>{/each}</div>{/if}
      </div>
    {:else if !g.text}<p class="none">Epic Games says no more about it here.</p>{/if}
    {#snippet side()}
      <section class="card" aria-label="About {g.name}">
        {#if g.reviews >= 10}<p class="all"><span class="serif-i">{g.percent}%</span> like it</p>{:else if g.soon}<p class="all"><span class="serif-i day">{g.about || dayName(g.date, today)}</span></p>{/if}
        <Facts list={[["Reviews", g.reviews >= 10 && verdict(g).split(" of ")[1]], [g.soon ? "Comes" : "Out", !(g.soon && g.reviews < 10) && day], ["Now", g.early && "Not finished yet"], ["Free until", free && dayName(g.why.slice(5), today)], ["Cheaper until", !free && !!g.off && !!g.until && dayName(g.until, today)], ["Made by", g.maker], ["Players", ways(g.ways)], ["Controller", g.ways.includes(28) && "Yes"], ["Runs on", !free && runs(g)], ["Size", got ? got.needs?.size : waits], ["Memory", got ? got.needs?.memory : waits], ["Graphics", got?.needs?.graphics]]} />
      </section>
      <button class="not" onclick={onno}>{off ? "Show it again" : "Not for me"}</button>
    {/snippet}
  </Two>
  {#if !got || got.like.length}<div class="more">{@render more(got?.like ?? [])}</div>{/if}
</section>

<style>
  .text { margin: 0; font-size: 18px; line-height: 1.4; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 4; line-clamp: 4; overflow: hidden; }
  .do { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 16px; }
  .do .btn { min-height: 48px; padding-inline: 20px; font-size: 17px; }
  .play { fill: currentColor; stroke: none; }
  .shots { min-width: 0; }
  .big { position: relative; display: block; width: 100%; padding: 0; aspect-ratio: 16 / 9; border-radius: 20px; overflow: hidden; box-shadow: var(--shadow); }
  .few { display: flex; gap: 10px; margin-top: 10px; overflow-x: auto; padding: 4px; margin-inline: -4px; }
  .few button { position: relative; flex: 1 0 84px; padding: 0; aspect-ratio: 16 / 9; border-radius: 10px; }
  .few button::after { content: ""; position: absolute; inset: 0; border-radius: inherit; border: 3px solid transparent; }
  .few button[aria-pressed="true"]::after { border-color: var(--accent); }
  .card { padding: 18px 20px 20px; }
  .card :global(dd) { font-size: 16px; }
  .all { margin: 0 0 10px; font-size: 18px; color: var(--ink-soft); }
  .all span { margin-right: 4px; font-size: 54px; line-height: 1.05; color: var(--accent); font-variant-numeric: lining-nums; }
  .all .day { font-size: 40px; }
  .none { margin: 0 6px; color: var(--ink-soft); }
  .not { justify-self: start; min-height: 44px; padding: 6px 20px; font-size: 15.5px; color: var(--ink-soft); }
  .not:hover { color: var(--ink); text-decoration: underline; text-underline-offset: 3px; }
  .more { margin-top: 34px; }
  @media (max-width: 720px) { .do { gap: 8px; } .do .btn { padding-inline: 14px; } .text { font-size: 16px; } .card { padding: 14px 16px 16px; } .few button { flex-basis: 78px; min-height: 44px; } .big { border-radius: 16px; } }
</style>

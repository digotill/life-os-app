<!-- "Watch on Crunchyroll": opens a title in the best service the user has, in the browser, or in its app on the phone. The other ways are
     behind the small arrow. A line says what to know: who has it when none of theirs does, another name, an old answer.
     The saved answer stands at once; a newer one comes after and takes its place without moving anything. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { onPhone } from "$lib/phone";
  import { prefs } from "$lib/prefs.svelte";
  import { saving } from "$lib/run";
  import Select from "$lib/ui/Select.svelte";
  import { after, country, drop, knownOf, look, places, setPlace, openWay, openInfo } from "./where.svelte";
  import { alsoCalled, before, joint, kindOf, lineOf, nextOf, placeOf, source, waysTo, type At, type Found, type Way } from "./where-logic";

  let { title, kind, found, small = false, quiet = false }: { title: string; kind: string; /** a search has the answer already */ found?: Found; /** a row of a list: no line for how far they are */ small?: boolean; /** beside a bigger button */ quiet?: boolean } = $props();

  const k = $derived(kindOf(kind));
  $effect(() => { if (k && !found) { title; untrack(() => look(title, k)); } });

  const known = $derived(knownOf(title, k));
  const f = $derived(found ?? known?.found);
  const here = $derived(country());
  const place = $derived(k ? placeOf(places.all, title, k) : undefined);
  const next = $derived(f && nextOf(f, place));
  const ways = $derived(f && waysTo(f, { country: here, ticked: prefs.services, last: place?.service, next }));
  const line = $derived(f && ways && lineOf(f, ways, { country: here, ticked: prefs.services }));
  const best = $derived(ways?.mine[0]);
  const verb = $derived(k === "manga" ? "Read" : "Watch");
  const HOW = { episode: "", title: "", search: "It opens a search for the title.", front: "It opens the front page. Search for the title there." };

  let trouble = $state("");
  const act = async (go: () => Promise<unknown>) => { trouble = ""; try { await go(); } catch (e) { trouble = String(e); } };
  const open = (w: Way) => act(() => openWay(w, f!, next ?? null));

  // The other ways: the ticked ones first, then the ones not ticked, then the page the answer came from.
  const more = $derived(!ways || !f ? [] : [
    ...ways.mine.slice(1).map((w) => ({ value: w.id, label: [w.name, w.note].filter(Boolean).join(" · ") })),
    ...ways.rest.map((w) => ({ value: w.id, label: `${w.name} · not ticked` })),
    ...(f.page ? [{ value: "info", label: `Its page on ${source(f.kind)}` }] : []),
  ]);
  function other(v: string) {
    if (v === "info") return act(() => openInfo(f!.page));
    const w = [...ways!.mine, ...ways!.rest].find((w) => w.id === v);
    if (w) open(w);
  }

  // How far they are: the number of the next one, to set by hand.
  const unit = $derived(k === "manga" ? "chapter" : "episode");
  function move(to: At, el: HTMLInputElement) {
    if (!f || !Number.isInteger(to.number) || to.number < 1 || to.number > 99_999 || !Number.isInteger(to.season) || to.season > 999) { el.value = String(el.dataset.now); return; }
    act(async () => { await saving(setPlace(title, k, before(f, to), place?.service ?? best?.id ?? "")); if (after.asked?.title === title) drop(); }); // set by hand: nothing left to ask
  }
  const notes = $derived.by(() => {
    if (!f) return [];
    const old = known?.problem && !found ? `Saved ${new Date(f.at * 1000).toLocaleDateString("en-GB", { day: "numeric", month: "long" })}. ${known.problem}` : "";
    return [alsoCalled(f) && !small ? `As ${alsoCalled(f)}.` : "", best ? [best.note && `${best.note}.`, HOW[best.to]].filter(Boolean).join(" ") : "", !next && place && k !== "movie" && !small ? "You have seen all there is." : "", old].filter(Boolean);
  });
</script>

{#if k}
  <div class="on" class:small>
    {#if !f && known?.problem}
      <button class="btn" onclick={() => look(title, k)}>Try again</button>
    {:else if !f}
      <span class="hold" data-skel aria-hidden="true"></span>
    {:else if best}
      <span class="two" class:one={!more.length} class:quiet>
        <button class="btn" class:pri={!quiet} onclick={() => open(best!)}>{verb} on {best.name}</button>
        {#if more.length}<Select class="arrow" label="Other ways to {verb.toLowerCase()} {title}" options={more} bind:value={() => "", () => {}} onchange={other} />{/if}
      </span>
    {:else if ways?.rest.length && !prefs.services.length && !small}
      <a class="btn" href="/settings#s-watch">Tick your services</a>
    {/if}
    {#if next && !small && (place || best)}
      <span class="next">Next:
        {#if next.season}<label>season <input class="field" type="number" inputmode="numeric" min="1" max="999" value={next.season} data-now={next.season} aria-label="Next season" onchange={(e) => move({ season: e.currentTarget.valueAsNumber, number: 1 }, e.currentTarget)} /></label>{/if}
        <label>{unit} <input class="field" type="number" inputmode="numeric" min="1" max="99999" value={next.number} data-now={next.number} aria-label="Next {unit}" onchange={(e) => move({ season: next.season, number: e.currentTarget.valueAsNumber }, e.currentTarget)} /></label>
      </span>
    {/if}
    <p class="line" role="status">
      {#if trouble}<span class="bad">{trouble}</span>
      {:else if !f}{known?.problem ?? ""}
      {:else if line}
        {line.text}{#each line.who as w, i (typeof w === "string" ? w : w.id)}{i ? joint(i, line.who.length).replace(",", "") : " "}<span class="who">{#if typeof w === "string"}{w}{:else}<button onclick={() => open(w)}>{w.name}</button>{/if}{i < line.who.length - 2 ? "," : ""}</span>{/each}{line.end}
        {#if f.state === "key"}{#if onPhone()}Add it in Settings on the laptop.{:else}<a href="/settings#s-watch">How to get one</a>{/if}{/if}
        {notes.join(" ")}
        {#if !small && f.state === "" && source(k) === "TMDB"}<span class="from">From TMDB and JustWatch.</span>{/if}
      {/if}
    </p>
  </div>
{/if}

<style>
  /* One row: the button, the number, then the line, which goes under them where there is no room. The height is there before the answer is. */
  .on { display: flex; flex-wrap: wrap; align-items: center; gap: 6px 16px; min-width: 0; min-height: 36px; }
  .hold { width: 190px; height: 36px; border-radius: 999px; background: color-mix(in oklab, currentColor 13%, transparent); animation: in 200ms var(--ease-out) 80ms backwards; }
  @keyframes in { from { opacity: 0; } }
  /* One pill in two parts: the button, and the arrow for the other ways. */
  .two { display: inline-flex; min-width: 0; max-width: 100%; --sel-bg: var(--accent); }
  .two .btn { display: block; min-width: 0; overflow: hidden; text-overflow: ellipsis; line-height: 1.3; }
  .two:not(.one) .btn { border-radius: 999px 0 0 999px; padding-right: 14px; }
  .two :global(.sel.arrow) { flex: none; justify-content: center; gap: 0; width: 44px; margin-left: 1px; padding: 0 5px 0 0; border-radius: 0 999px 999px 0; color: var(--accent-ink); }
  .two :global(.sel.arrow .txt) { display: none; }
  .quiet { --sel-bg: var(--glass); }
  .quiet :global(.sel.arrow) { border: 1px solid var(--card-line); color: var(--ink); }
  .next { display: inline-flex; flex-wrap: wrap; align-items: center; gap: 6px; font-size: 14px; color: var(--ink-soft); }
  .next label { display: inline-flex; align-items: center; gap: 6px; }
  .next input { width: 4.2em; padding: 3px 4px; text-align: center; font-variant-numeric: tabular-nums; appearance: textfield; -moz-appearance: textfield; }
  .next input::-webkit-inner-spin-button { appearance: none; margin: 0; }
  .line { flex: 1 1 260px; min-width: 0; margin: 0; font-size: 13px; line-height: 1.45; color: var(--ink-soft); text-wrap: pretty; }
  .line :is(button, a) { margin: -4px 0; padding: 4px 0; color: var(--ink); font-size: inherit; text-decoration: underline; text-underline-offset: 3px; text-decoration-color: color-mix(in srgb, currentColor 40%, transparent); }
  .who { white-space: nowrap; } /* a comma never starts a line */
  .from { color: var(--ink-faint); }
  .bad { color: var(--accent); }
  .small { gap: 4px 12px; min-height: 32px; }
  .small .btn, .small :global(.sel.arrow) { min-height: 32px; padding-block: 5px; font-size: 13px; }
  @media (max-width: 720px) {
    .on { min-height: 44px; }
    .hold { height: 44px; }
    .btn, .small .btn, .small :global(.sel.arrow), .next input { min-height: 44px; }
    .line { flex-basis: 100%; }
    .line :is(button, a) { display: inline-block; margin: -12px 0; padding: 12px 2px; }
  }
</style>

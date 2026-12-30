<!-- An earlier day to read: his words set like a page of a book. A press on them opens the day with the cursor at that place, and the
     button in the corner does it for a key and a finger. To mark words is not a press. A day with nothing in it gets one kind line. -->
<script lang="ts">
  import { fly } from "svelte/transition";
  import Art from "$lib/art/Art.svelte";
  import { fmtDate } from "$lib/fmt";
  import { parse } from "$lib/plan-logic";
  import { nothing, pageOf, paragraphs, placeIn, type Pieces } from "./look-logic";

  let { date, text, grateful, ago, dir, found = "", p, onwrite }: {
    date: string; text: string; grateful: string[]; /** "Yesterday" */ ago: string;
    /** 1 when the page was turned forward, -1 back. */ dir: number; /** The line a search found on this day. */ found?: string;
    /** What else the day held (DayBits.svelte), once it is known. */ p?: Pieces; /** Opens the day: the cursor goes to this place of the text, or of the line of thanks with this number. */ onwrite: (at?: number, thanks?: number) => void;
  } = $props();

  const lines = $derived(paragraphs(text)), thanks = $derived(grateful.map((g, i) => ({ g: g.trim(), i })).filter((x) => x.g));
  const words = $derived(lines.length + thanks.length > 0);
  const short = $derived(lines.length === 1 && text.length < 130); // one line stands in the middle, more is set as a page
  const at = $derived(parse(date));

  let marked = false; // words were marked when the press began: it only lets go of them
  const marks = () => !!getSelection()?.toString();
  function press(e: MouseEvent) {
    const l = (e.target as Element).closest<HTMLElement>("[data-l], [data-g]");
    if (marked || marks()) return;
    const c = document.caretPositionFromPoint?.(e.clientX, e.clientY), n = l && c && l.contains(c.offsetNode) ? c.offset : Infinity;
    if (l?.dataset.g) { const g = +l.dataset.g; onwrite(Math.min(n + grateful[g].length - grateful[g].trimStart().length, grateful[g].length), g); }
    else onwrite(l?.dataset.l ? placeIn(text, +l.dataset.l, n) : undefined);
  }
</script>

<article class="look" aria-label="{ago}, {fmtDate(at, { day: 'numeric', month: 'long' })}">
  {#key date}
    <section class="card page rise" in:fly={{ x: 26 * dir, duration: 260 }}>
      <p class="run">{ago}</p>
      <h2>{fmtDate(at, { weekday: "long" })}<br /><span>{fmtDate(at, { day: "numeric", month: "long" })}</span></h2>
      <svg class="orn" viewBox="0 0 120 12" aria-hidden="true"><path d="M4 6h40M76 6h40M60 2l4 4-4 4-4-4z" /></svg>
      {#if words}
        <!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
        <div class="words" onpointerdown={() => (marked = marks())} onclick={press}>
          {#each lines as l, i}<p data-l={i} class:short class:item={l.item} class:hit={!!found && l.text.includes(found)}>{l.text}</p>{/each}
          {#if thanks.length}<div class="thanks" class:alone={!lines.length}><b>Grateful for</b>{#each thanks as { g, i } (i)}<p data-g={i} class:hit={!!found && g.includes(found)}>{g}</p>{/each}</div>{/if}
        </div>
      {:else if p}
        <div class="none" in:fly={{ y: 8, duration: 260 }}>
          {#if nothing(p)}<Art name="empty/journal" width={170} /><p>Nothing was kept on this day.</p>
          {:else}<p>No words on this day.</p>{/if}
        </div>
      {:else}<div class="none"></div>{/if}
      {#if words}<button class="btn sm change" onclick={() => onwrite()}>Change</button>{/if}
      <p class="folio">Day {pageOf(date)} of {date.slice(0, 4)}</p>
    </section>
  {/key}
</article>

<style>
  .look { min-width: 0; }
  .page { position: relative; display: grid; justify-items: center; min-height: 340px; padding: 30px clamp(22px, 8cqi, 72px) 20px; container-type: inline-size; }
  .run, .folio { margin: 0; font-size: 14px; color: var(--ink-soft); }
  h2 { margin: 12px 0 0; text-align: center; font-family: var(--serif); font-size-adjust: none; font-weight: 400; font-size: 21px; line-height: 1.15; color: var(--ink-soft); }
  h2 span { font-style: italic; font-size: 44px; line-height: 1.05; color: var(--accent); }
  .orn { width: 120px; height: 12px; margin: 14px 0 20px; fill: none; stroke: var(--gold); stroke-width: 1.2; }
  .words { width: 100%; max-width: 31em; font-family: var(--serif); font-size-adjust: none; font-size: 23px; line-height: 1.46; overflow-wrap: anywhere; hyphens: auto; user-select: text; cursor: text; }
  .words p { margin: 0; text-wrap: pretty; }
  .words p + p:not(.item) { text-indent: 1.3em; }
  .words > .short { text-align: center; font-size: 1.12em; text-wrap: balance; }
  .words > p:first-child:not(.item, .short)::first-letter { float: left; margin: 0.06em 0.09em 0 0; font-size: 3.05em; line-height: 0.78; color: var(--accent); }
  .words .item { padding-left: 1.3em; text-indent: -0.9em; }
  .words .item::before { content: "–"; margin-right: 0.4em; color: var(--accent); }
  .hit { border-radius: 6px; background: var(--gold-soft); box-shadow: 0 0 0 5px var(--gold-soft); }
  .thanks { margin-top: 26px; text-align: center; font-style: italic; }
  .thanks.alone { margin-top: 0; }
  .thanks b { display: block; margin-bottom: 4px; font: normal 600 19px/1.4 var(--sans); color: var(--ink-soft); }
  .thanks p + p { text-indent: 0 !important; }
  .none { display: grid; justify-items: center; align-content: center; gap: 10px; min-height: 120px; text-align: center; font-size: 17px; color: var(--ink-soft); }
  .none p { margin: 0; max-width: 24em; text-wrap: balance; }
  .folio { align-self: end; margin-top: 24px; font-variant-numeric: tabular-nums; }
  /* The button comes with the pointer or a key, so the page stays a page. A finger always sees it. */
  .change { position: absolute; right: 18px; top: 18px; transition: opacity 150ms var(--ease-out); }
  @media (hover: hover) and (pointer: fine) { .change { opacity: 0; } .page:hover .change, .change:focus-visible { opacity: 1; } }
  @media (max-width: 720px) {
    .change { right: 10px; top: 10px; min-height: 44px; }
    .page { min-height: 300px; padding: 20px 20px 16px; }
    h2 span { font-size: 36px; }
    .words { font-size: 21px; }
  }
</style>

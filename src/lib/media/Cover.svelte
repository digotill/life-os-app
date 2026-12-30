<!-- A poster for a title: its saved picture, else `art` (Steam's own file), else a cut-paper cover (paper.ts) with its first letter, in a look picked by the title.
     A title with no picture asks for one by itself (covers.svelte.ts). `fill` takes the width of its parent. An optional progress edge.
     A right-click opens the picture picker, everywhere. With `onopen` the cover is a button and a left click opens the thing. -->
<script lang="ts">
  import { posterOf, pickCover, want, coversKnown } from "./covers.svelte";
  import { drawings, LETTER, shapeOf } from "./paper";

  let { title, w = 44, progress = -1, kind = "", like = kind, onopen, fill = false, art = "", steam = "", icon = "", soon = false, grow }: { title: string; w?: number; progress?: number; kind?: string; /** its kind, for a title that must not ask for a picture */ like?: string; onopen?: () => void; fill?: boolean; art?: string; steam?: string; /** a game's own icon, in place of the letter */ icon?: string; /** its picture is on its way: no letter meanwhile */ soon?: boolean; /** an id the small and the big cover share, so one grows into the other (shell/grow.ts) */ grow?: string } = $props();
  const look = $derived([...title].reduce((a, c) => (a * 31 + c.charCodeAt(0)) >>> 0, 7) % 6);
  const letter = $derived((title.match(/[\p{L}\p{N}]/u)?.[0] ?? "·").toUpperCase());
  const pic = $derived(posterOf(title) || art);
  let broken = $state(""); // a saved picture that would not load shows the letter
  let ready = $state(""); // the picture fades in once it is here
  // While a picture is on its way, or it is not known yet if there is one, the place is quiet. The letter and its colour are for a title without one.
  const quiet = $derived(pic ? broken !== pic : soon || (!icon && !coversKnown()));
  $effect(() => { if (!pic && !soon) want(title, kind, steam); });
  // A picture the browser still has shows at once, with no fade.
  const here = (i: HTMLImageElement) => { if (i.complete && i.naturalWidth) ready = i.src; };
  // The picture itself says which one it is: it may come when its tile already leaves the page.
  const srcOf = (e: Event) => (e.currentTarget as HTMLImageElement).getAttribute("src") ?? "";
  const shape = $derived(shapeOf(like));
  let drew = $state(""); // the title whose letter was on the screen: it stays under its picture till that has faded in, never an empty place between
  $effect.pre(() => { if (!quiet && (!pic || broken === pic)) { drawings(); drew = title; } });
  const menu = (e: MouseEvent) => { e.preventDefault(); e.stopPropagation(); pickCover(title, kind); };
</script>

{#snippet face()}
  {#if !quiet || (pic && drew === title)}
    <svg class="art v{look}" viewBox="0 0 200 300" aria-hidden="true"><use href="#cover-{shape}" />{#if !icon}<text x="98" y={LETTER[shape][0]} font-size={LETTER[shape][1]} text-anchor="middle">{letter}</text>{/if}</svg>
    {#if icon}<img class="icon in" src={icon} alt="" draggable="false" decoding="async" />{/if}
  {/if}
  {#if pic && broken !== pic}<img {@attach here} src={pic} alt="" class:in={!!ready} draggable="false" decoding="async" loading="lazy" onload={(e) => (ready = srcOf(e))} ontransitionend={() => (drew = "")} onerror={(e) => (broken = srcOf(e))} />{/if}
  {#if progress >= 0}<span class="pg"><span style:transform="scaleX({Math.min(1, progress)})"></span></span>{/if}
{/snippet}

{#if onopen}
  <button class="cover tap" data-shape={shape} class:quiet data-grow={grow} class:fill style:--w="{w}px" aria-label="Open {title}" onclick={(e) => { e.stopPropagation(); onopen(); }} oncontextmenu={menu}>{@render face()}</button>
{:else}
  <span class="cover" data-shape={shape} class:quiet data-grow={grow} class:fill style:--w="{w}px" aria-hidden="true" oncontextmenu={menu}>{@render face()}</span>
{/if}

<style>
  .cover { position: relative; flex: none; display: grid; place-items: center; width: var(--w); aspect-ratio: 2 / 3; padding: 0; border-radius: 7px; overflow: hidden; container-type: inline-size; box-shadow: 0 6px 14px -8px color-mix(in srgb, var(--shade) 50%, transparent); }
  .fill { width: 100%; border-radius: 12px; box-shadow: var(--shadow); }
  /* A manga or a comic is a book: square at its back, with the fold along it. */
  .fill[data-shape="manga"] { border-radius: 4px 11px 11px 4px; }
  .fill[data-shape="manga"]::after { content: ""; position: absolute; inset: 0; border-radius: inherit; pointer-events: none; background: linear-gradient(90deg, rgb(255 255 255 / 0.26), rgb(0 0 0 / 0.1) 1.4%, transparent 3.4%, rgb(0 0 0 / 0.34) 5%, rgb(255 255 255 / 0.16) 6.4%, transparent 11%); }
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; pointer-events: none; opacity: 0; transition: opacity 220ms var(--ease-out); }
  img.in { opacity: 1; }
  .icon { inset: auto; top: 50cqw; width: 46cqw; height: 46cqw; object-fit: contain; filter: drop-shadow(0 6px 10px rgb(0 0 0 / 0.28)); } /* on the screen of the paper game */
  .art { position: absolute; inset: 0; width: 100%; height: 100%; }
  .art text { fill: var(--art-5); }
  .tap { transition: transform 140ms var(--ease-out), box-shadow 140ms var(--ease-out); }
  .tap:hover { transform: scale(1.06); box-shadow: 0 0 0 2px var(--accent), 0 6px 14px -8px color-mix(in srgb, var(--shade) 50%, transparent); }
  .tap.fill:hover { transform: none; }
  .quiet { background: var(--hover); }
  /* The case behind a cover that opens (case.ts): the inside with its disc, or the pages of a comic, and the spine. Dark at the hinge, where the front throws its shadow. */
  :global(.case) { position: absolute; pointer-events: none; --deep: color-mix(in oklab, var(--case) 52%, #120b0d); }
  :global(.case > *) { position: absolute; inset: 0; border-radius: 12px; }
  :global(.case > i) { background: linear-gradient(90deg, rgb(0 0 0 / 0.5) 60%, transparent), radial-gradient(circle closest-side at 56% 50%, var(--deep) 0 17%, transparent 18%), radial-gradient(circle closest-side at 56% 50%, #e9e2ea 0 97%, transparent 98%), var(--deep); box-shadow: var(--shadow); }
  :global(.case[data-of="manga"] > i) { background: linear-gradient(90deg, rgb(0 0 0 / 0.5) 60%, transparent), repeating-linear-gradient(90deg, #f3ecdf 0 2px, #cfc4b2 2px 3px) content-box, var(--deep); padding: 5px 5px 5px 0; }
  :global(.case > b) { right: auto; width: calc(var(--spine) + 6px); border-radius: 5px 0 0 5px; background: linear-gradient(90deg, rgb(0 0 0 / 0.35), rgb(255 255 255 / 0.28) 30%, transparent 70%, rgb(0 0 0 / 0.35)), color-mix(in oklab, var(--case) 74%, #120b0d); }

  .pg { position: absolute; left: 0; right: 0; bottom: 0; height: 6px; background: color-mix(in srgb, var(--card) 78%, transparent); }
  .pg span { position: absolute; inset: 0; background: var(--accent); transform-origin: left; }
</style>

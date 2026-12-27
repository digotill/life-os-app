<script module lang="ts">
  let broken = $state.raw<string[]>([]); // pictures that would not load
</script>

<!-- The picture of a game on the Clips page. It fills its parent: the game's art, else `frame`, a picture from a clip, else a drawn
     tile. A poster in a box that lies shows whole. Desktop is no game and is drawn as a screen. A new picture fades in over the one
     before it, so the box is never empty. -->
<script lang="ts">
  import Cover from "./Cover.svelte";
  import { url } from "./library";
  import { gameNames } from "./names";
  import { coversKnown, gameArt } from "./covers.svelte";
  import { DESKTOP, LOOSE, isWhole, pictures, type GameArt, type Picture } from "./clips-logic";

  let { game, frame = "", was, stand = false, now = false }: {
    game: string; frame?: string; /** the art of the last visit, until the list of art is here */ was?: GameArt;
    /** the box stands, so the poster comes first */ stand?: boolean; /** drawn in the same frame, for a picture that flies */ now?: boolean;
  } = $props();
  const NONE: GameArt = { wide: "", poster: "" };
  // Before the list of art is here, a frame would have to make room for the art a moment later: only a game known to have none shows it.
  const line = $derived.by(() => {
    const f = frame && url(frame);
    if (game === DESKTOP) return [];
    if (game === LOOSE) return pictures(NONE, f);
    return coversKnown() ? pictures(gameArt(gameNames(game)), f, stand) : pictures(was ?? NONE, was ? f : "", stand);
  });
  const best = $derived(line.find((p) => !broken.includes(p.src)));
  let under = $state.raw<typeof best>(); // the last one that came: it stays until the next has faded in
  const two = $derived(best && under && under.src !== best.src ? [under, best] : best ? [best] : []);

  // A picture the browser still has shows at once, the rest fade in on the plain ground.
  const show = (i: HTMLImageElement, p: Picture) => {
    if (!i.complete || !i.naturalWidth) return;
    i.classList.toggle("whole", !p.frame && isWhole(i.naturalWidth, i.naturalHeight, stand));
    i.classList.add("in");
  };
</script>

<span class="gp" aria-hidden="true">
  {#if game === DESKTOP}<span class="desk"><svg viewBox="0 0 48 48"><rect x="6" y="9" width="36" height="24" rx="4" /><path d="M24 33v7M16 40h16" /></svg></span>
  {:else if !best && coversKnown()}<Cover title={game} like="game" fill />{/if}
  {#each two as p (p.src)}
    <img src={p.src} class:in={now} alt="" decoding={now ? "sync" : "async"} loading={now ? "eager" : "lazy"} draggable="false" {@attach (i) => show(i, p)}
      onload={(e) => { show(e.currentTarget as HTMLImageElement, p); setTimeout(() => (under = p), 260); }} onerror={() => (broken = [...broken, p.src])} />
  {/each}
</span>

<style>
  /* The ground is a calm tone of the area, never grey or black. A press goes to the folder, not to the picture. */
  .gp { position: absolute; inset: 0; display: block; overflow: hidden; border-radius: inherit; background: linear-gradient(160deg, var(--gold-soft), var(--accent-tint)); pointer-events: none; container-type: size; }
  img { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: cover; opacity: 0; transition: opacity 220ms var(--ease-out); }
  img:global(.in) { opacity: 1; }
  /* A card on the ground, none of it cut. Everything goes by the width of the box, so the picture is the same small and large and nothing snaps when a folder folds into its card. */
  img:global(.whole) { inset: 0; width: auto; height: auto; max-width: 95cqw; max-height: calc(100cqh - 5cqw); margin: auto; border-radius: 2.1cqw; box-shadow: 0 1.8cqw 5cqw -2.1cqw rgb(0 0 0 / 0.5); }
  .desk { position: absolute; inset: 0; display: grid; place-items: center; color: var(--accent); }
  .desk svg { width: 25%; fill: none; stroke: currentColor; stroke-width: 2.4; stroke-linecap: round; stroke-linejoin: round; }
  /* A cover stands, the box lies: its middle shows, and its own round corners stay outside. The letter of a paper game stands in that middle,
     85 of its 200 parts high, so a very wide box makes the cover narrower and never cuts it. */
  .gp :global(.cover) { position: absolute; inset: 50% 0 auto; width: min(100%, 230cqh); margin: 0 auto; transform: translateY(-50%); border-radius: 0; box-shadow: none; }
</style>

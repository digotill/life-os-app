<!-- One picture or film as large as the window allows, and never larger than it is. Its small copy stands there from the first frame, in
     the right shape and size, and it is the small copy that flies (fly.ts). The full one is read when the flight has landed, and
     comes on top then. The pictures beside it are read ahead after that. Put it in a {#key}: each picture
     is a new one. `data-flies`: it opens out of its tile. -->
<script lang="ts">
  import { tick, untrack, type Snippet } from "svelte";
  import { ahead, hereOf, hold, holds, need, wideOf, type Full } from "./ahead";
  import { landed } from "./fly";

  let { src, small = "", ratio = 0, wide = 0, light = false, cloud = false, alt = "", near = [], film = false, video = $bindable(), onsize, onfail, onready, children }: {
    /** "" while it is still being made: then the small copy stands there alone */ src: string; small?: string; /** width / height when it is known */ ratio?: number; /** how wide the full one is in pixels, when that is known */ wide?: number;
    /** the file is small, so the picture may be small too */ light?: boolean; /** it lies only in OneDrive, and is fetched when it is read */ cloud?: boolean; alt?: string; /** what to load next */ near?: string[];
    film?: boolean; video?: HTMLVideoElement; /** its real size, once that is known */ onsize?: (w: number, h: number) => void; onfail?: () => void; /** the full picture stands there */ onready?: () => void; /** lies over the picture, and flies with it */ children?: Snippet;
  } = $props();
  // svelte-ignore state_referenced_locally
  const known = wide || (film ? 0 : wideOf(src));
  let el = $state<HTMLElement>();
  let stood = $state(false); // a film is read when its flight is over: to start one takes the graphics chip away from it
  $effect(() => { if (film) void tick().then(() => landed(el!)).then(() => (stood = true)); });
  let broken = $state(false), late = $state(false), sharp = $state(false), full: Full | undefined;
  let size = $state<[number, number]>(); // of the full picture
  let guess = $state<[number, number]>(); // of the small copy
  const shape = $derived.by(() => { const real = size && size[0] / size[1], was = ratio || (guess && guess[0] / guess[1]) || 0; return real && Math.abs(was / real - 1) > 0.02 ? real : was || 4 / 3; }); // a hair is the rounding of the small copy: nothing moves for that
  /** Until its size is known, one that may be small stands no larger than its small copy: it may grow, it never stands large first. */
  const most = $derived(size?.[0] || known || (light && guess?.[0]) || 0);
  function sized(w: number, h: number) { if (!w || !h || size) return; size = [w, h]; onsize?.(w, h); }
  function lay(f: Full, fades: boolean) {
    const was = full?.el;
    full = f; sharp = true;
    Object.assign(f.el, { className: fades ? "big" : "big in", alt });
    el!.prepend(f.el);
    if (fades) { void f.el.offsetWidth; f.el.classList.add("in"); }
    if (was && was !== f.el) was.remove();
    sized(f.w, f.h);
  }
  $effect(() => {
    const u = src;
    if (film || !u) return;
    let gone = false, then: ReturnType<typeof setTimeout> | undefined;
    const free = need(u);
    untrack(async () => {
      await tick(); // the view around it knows by then whether the picture flies
      const now = hereOf(u), sizeless = light && !known; // nobody knows yet how large that one stands: it is read at once, or it would open twice
      // The opening has the computer for itself: to read a large file beside it made it stutter. Until it stands the small copy is enough.
      if (!now && !sizeless) await landed(el!);
      if (gone) return;
      // A held arrow key passes many pictures: only the one he rests on is read. One that may be small is needed for its size.
      if (!now && small && !holds(u) && !sizeless) await new Promise((r) => setTimeout(r, 90));
      if (gone) return;
      const slow = setTimeout(() => (late = !gone), 700); // one that takes its time says so
      const f = now ?? (await hold(u));
      clearTimeout(slow);
      if (gone) return;
      late = false;
      if (!f) return void (broken = true);
      const flies = landed(el!);
      if (flies) await flies;
      if (gone) return;
      lay(f, !now || !!flies); // read before he came to it: it is sharp from the first frame
      onready?.();
      then = setTimeout(() => ahead([u, ...near]), 60);
    });
    return () => { gone = true; free(); clearTimeout(then); };
  });
  /** Two fingers make it larger than the window: now the file itself is worth its time. */
  function zooms(node: HTMLElement) {
    let asked = "";
    const at = node.closest("[data-swipe]"), more = async () => {
      if (!full?.less || asked === src) return;
      asked = src;
      const u = src, i = new Image();
      i.src = u;
      await i.decode().catch(() => {});
      if (u === src && i.naturalWidth && node.isConnected) lay({ el: i, w: i.naturalWidth, h: i.naturalHeight, less: false }, false);
    };
    at?.addEventListener("zoomed", more);
    return () => at?.removeEventListener("zoomed", more);
  }
  const fromSmall = (i: HTMLImageElement) => { if (i.naturalWidth) guess = [i.naturalWidth, i.naturalHeight]; };
</script>

<span class="bp" bind:this={el} {@attach zooms} data-flies style:--r={shape} style:max-width={most ? `${most}px` : undefined}>
  <!-- svelte-ignore a11y_media_has_caption -->
  {#if film}<video class="big in" bind:this={video} src={stood ? src : undefined} poster={small || undefined} autoplay onloadedmetadata={(e) => sized(e.currentTarget.videoWidth, e.currentTarget.videoHeight)} onerror={() => onfail?.()}></video>{/if}
  {#if small}<img class="small" src={small} alt={sharp ? "" : alt} draggable="false" decoding="sync" use:fromSmall onload={(e) => fromSmall(e.currentTarget as HTMLImageElement)} onerror={(e) => ((e.currentTarget as HTMLElement).hidden = true)} />{/if}
  {@render children?.()}
  {#if broken}<span class="no" role="status">{cloud ? "It is only in OneDrive and did not come. Is the internet on?" : "This picture could not be shown."}</span>
  {:else if late}<span class="no" role="status">{cloud ? "Getting it from OneDrive" : "Loading"}</span>{/if}
</span>

<style>
  /* --bp-w and --bp-h: the room the view around it leaves. */
  .bp { position: relative; display: block; width: min(var(--bp-w), calc(var(--bp-h) * var(--r))); aspect-ratio: var(--r); overflow: hidden; border-radius: inherit; background: var(--hover); }
  .bp :global(:is(img, video, canvas)) { position: absolute; inset: 0; width: 100%; height: 100%; object-fit: contain; user-select: none; }
  .bp :global(:is(.small, canvas)) { object-fit: cover; }
  .bp :global(.big) { z-index: 1; opacity: 0; transition: opacity 160ms var(--ease-out); }
  .bp :global(.big.in) { opacity: 1; }
  .no { position: absolute; z-index: 1; left: 50%; bottom: 16px; translate: -50% 0; width: max-content; max-width: calc(100% - 24px); padding: 4px 14px; border-radius: 999px; font-size: 14px; color: var(--ink); background: var(--card); text-align: center; }
</style>

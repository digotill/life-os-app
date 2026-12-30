<!-- The photo frame: full screen, photos cross-fade with a slow zoom, with the time, the date and the album name.
     A move of the mouse, a click or any key ends it, and the window goes back to how it was. -->
<script lang="ts">
  import { onBack } from "$lib/ui/back";
  import { leaves } from "$lib/shell/keep.svelte";
  import { untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { photoPreview, url, type Clip } from "./library";
  import { portal } from "./portal";

  // `shuffle` picks at random (the whole library), else the photos run oldest first (an album).
  let { photos, name, shuffle, onclose }: { photos: Clip[]; name: string; shuffle: boolean; onclose: () => void } = $props();
  $effect(() => onBack(onclose));

  const SHOW = 8000;
  type Slide = { id: number; pic: HTMLImageElement; back: HTMLCanvasElement };
  let slides = $state.raw<Slide[]>([]); // the one on top fades in over the one before
  let none = $state(false);
  let now = $state(new Date());

  /** Loads and decodes a photo, and makes its blurred backdrop once: a tiny copy, stretched, so nothing is blurred live. */
  async function slide(c: Clip, id: number): Promise<Slide> {
    const src = /\.hei[cf]$/i.test(c.path) ? (await photoPreview(c.path, c.key, true)).path : c.path;
    const pic = new Image();
    pic.alt = "";
    pic.src = url(src);
    await pic.decode();
    const back = document.createElement("canvas");
    back.width = 64;
    back.height = Math.max(1, Math.round((64 * pic.naturalHeight) / pic.naturalWidth));
    const g = back.getContext("2d")!;
    g.filter = "blur(3px)";
    g.drawImage(pic, -6, -6, back.width + 12, back.height + 12); // past the edges, so the blur leaves no dark rim
    return { id, pic, back };
  }
  const put = (node: HTMLElement, el: Element) => void node.append(el);

  $effect(() => untrack(() => {
    const all = photos; // closed while it opens: `photos` is gone before this is
    let live = true, timer: ReturnType<typeof setTimeout>, at = -1, id = 0;
    const step = () => (at = shuffle ? (at + 1 + Math.floor(Math.random() * Math.max(1, all.length - 1))) % all.length : (at + 1) % all.length);
    const wait = (ms: number) => new Promise((r) => (timer = setTimeout(r, ms)));
    /** The next photo that loads; a broken one is passed over, and after ten in a row the frame gives up. */
    async function next() {
      for (let n = 0; live && n < Math.min(10, all.length); n++) {
        try { return await slide(all[step()], id++); } catch { /* the next one */ }
      }
    }
    (async () => {
      let coming = next();
      for (;;) {
        const s = await coming;
        if (!live) return;
        if (!s) { none = !slides.length; return; }
        slides = [...slides.slice(-1), s];
        if (all.length < 2) return;
        coming = next(); // loaded while this one shows
        await wait(SHOW);
      }
    })();
    const clock = setInterval(() => (now = new Date()), 1000);

    const win = getCurrentWindow();
    const was = win.isFullscreen().catch(() => false);
    was.then((full) => { if (!full && live) win.setFullscreen(true).catch(() => {}); });
    let lock: WakeLockSentinel | undefined;
    navigator.wakeLock?.request("screen").then((l) => { if (live) lock = l; else l.release(); }, () => {});

    // before the page's own keys, so a Delete that ends the frame deletes nothing
    const key = (e: KeyboardEvent) => { e.preventDefault(); e.stopImmediatePropagation(); onclose(); };
    // screen coordinates: going full screen moves the page under a mouse that is still
    let from: [number, number] | undefined;
    const since = performance.now();
    const move = (e: PointerEvent) => {
      if (!from || performance.now() - since < 600) from = [e.screenX, e.screenY];
      else if (Math.hypot(e.screenX - from[0], e.screenY - from[1]) > 6) onclose();
    };
    window.addEventListener("keydown", key, true);
    window.addEventListener("pointermove", move);
    const back = document.activeElement as HTMLElement | null;
    return () => {
      live = false;
      clearTimeout(timer);
      clearInterval(clock);
      window.removeEventListener("keydown", key, true);
      window.removeEventListener("pointermove", move);
      lock?.release().catch(() => {});
      was.then((full) => { if (!full) win.setFullscreen(false).catch(() => {}); });
      back?.focus();
    };
  }));
  leaves(() => onclose());
  const focus = (el: HTMLElement) => queueMicrotask(() => el.focus()); // after the portal has moved it
</script>

<div class="pf" use:portal use:focus transition:fade={{ duration: 300 }} role="dialog" aria-modal="true" aria-label="Slideshow" tabindex="-1" onclick={onclose} onkeydown={onclose}>
  {#each slides as s (s.id)}
    <div class="slide">
      <div class="back" use:put={s.back}></div>
      <div class="pic" use:put={s.pic}></div>
    </div>
  {/each}
  {#if none}<p class="none">No photo could be shown.</p>{/if}
  <p class="out" aria-hidden="true">Press any key to go back</p>
  <div class="when">
    <span class="time">{now.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" })}</span>
    <span class="date">{now.toLocaleDateString("en-GB", { weekday: "long", day: "numeric", month: "long" })}</span>
    {#if name}<span class="alb">{name}</span>{/if}
  </div>
</div>

<style>
  .pf { position: fixed; inset: 0; z-index: 200; overflow: hidden; background: #000; box-shadow: var(--over) #000; color: #fff; cursor: none; outline: none; }
  .slide { position: absolute; inset: 0; background: #000; animation: in 1.6s ease-in-out both; }
  .back, .pic { position: absolute; inset: 0; }
  .back { opacity: 0.55; }
  .back :global(canvas) { display: block; width: 100%; height: 100%; object-fit: cover; }
  .pic { animation: zoom 10s linear both; }
  .pic :global(img) { display: block; width: 100%; height: 100%; object-fit: contain; }
  .when { position: absolute; left: 0; bottom: 0; display: grid; padding: 60px 120px 34px 44px; font-family: var(--serif); text-shadow: 0 1px 14px rgb(0 0 0 / 0.7); background: radial-gradient(farthest-side at 0 100%, rgb(0 0 0 / 0.5), transparent); font-variant-numeric: tabular-nums; }
  .time { font-size: 84px; line-height: 1; }
  .date { font-size: 27px; }
  .alb { margin-top: 6px; font-size: 18px; font-style: italic; opacity: 0.75; }
  .out { position: absolute; right: 44px; bottom: 34px; margin: 0; font-size: 17px; text-shadow: 0 1px 14px rgb(0 0 0 / 0.7); animation: tell 7s ease both; }
  .none { position: absolute; inset: 0; display: grid; place-items: center; }
  @keyframes in { from { opacity: 0; } }
  @keyframes tell { 0% { opacity: 0; } 12%, 80% { opacity: 0.85; } 100% { opacity: 0; } }
  @keyframes zoom { to { transform: scale(1.035); } }
</style>

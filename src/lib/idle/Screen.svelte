<!-- The idle screen: one slow scene after the other. It lies over the page and hides it with opacity only, so
     scroll, focus and drafts stay as they are. Which press ends it is in away.svelte.ts. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { onPhone } from "$lib/phone";
  import { portal } from "$lib/media/portal";
  import { windowSize } from "$lib/shell/half-place";
  import { prefs } from "$lib/prefs.svelte";
  import { rateOf } from "$lib/prefs-logic";
  import { idle, onNext, spotted } from "./away.svelte";
  import { stayAwake } from "$lib/wellbeing/awake";
  import { scenes } from "./scenes";

  type Battery = EventTarget & { charging: boolean };
  let { n }: { n: number } = $props(); // its number in idle.screens
  let ground = $state(""); // full: the scene covers the page. plain: no scene could come over it, so black does.
  let going = $state(false); // the page is live again, and what is left of the scene takes nothing
  let fades: Animation[] = [], film: ReturnType<typeof scenes> | undefined, box: HTMLElement;
  const shell = () => document.querySelector<HTMLElement>(".shell");
  const back = () => { for (const f of fades) f.cancel(); fades = []; shell()?.style.removeProperty("will-change"); };

  let watch: ReturnType<typeof setInterval> | undefined, spare: ReturnType<typeof setTimeout> | undefined, trimmed = false;
  let plugged = $state(true), seen = $state(true);
  /** Once a second: can anybody see the window? The web view itself draws on when it is made small, lies behind another window, or when the screen
      is dark or locked, so Windows is asked (away.rs). Then the scene stands still, and goes on once it is seen again: it never goes black by itself. */
  async function look() {
    const now = document.visibilityState === "visible" && (onPhone() || await invoke<boolean>("window_seen").catch(() => true));
    if (going) return;
    seen = now;
    film?.still(!seen);
  }
  // On the charger the screen stays on for it: Windows would turn it off, and all that is left to see is black. On battery Windows decides.
  $effect(() => { if (mine && plugged && seen && !onPhone()) return stayAwake(); });
  /** Under a scene the web view gives back what it holds for the page, above all on the graphics chip (away.rs). Not before the scene stands:
      the page would jerk on its way out. */
  const trim = (on: boolean) => { if (on !== trimmed && !onPhone()) { trimmed = on; invoke("window_rest", { on }).catch(() => {}); } };

  function show(el: HTMLCanvasElement) {
    const off = new AbortController();
    watch = setInterval(look, 1000);
    // Once the scene covers the page it is out of sight, and nothing behind it is drawn.
    const hide = (delay: number) => {
      back();
      const under = [...document.querySelectorAll<HTMLElement>(".shell, body > *")].filter((e) => e !== el.parentElement && getComputedStyle(e).display !== "contents");
      fades = under.map((e) => e.animate({ opacity: [0, 0] }, { duration: 1, delay, fill: "forwards" }));
    };
    film = scenes(el, {
      pull: (transform) => {
        const page = shell(), before = fades;
        if (!page) return;
        page.style.willChange = "transform"; // its picture is made once and only turned
        fades = [page.animate({ transform: [transform, transform] }, { duration: 1, fill: "forwards" })];
        for (const f of before) f.cancel();
      },
      covered: () => { ground = "full"; hide(0); },
      plain: () => { ground = "plain"; hide(950); },
    }, { first: idle.first, every: prefs.idleEvery, out: prefs.idleOut });
    spare = setTimeout(() => trim(true), 6000);
    (navigator as Navigator & { getBattery?: () => Promise<Battery> }).getBattery?.().then((b) => {
      const charge = () => { film!.slow = !b.charging; plugged = b.charging; };
      charge();
      b.addEventListener("chargingchange", charge, { signal: off.signal });
    }, () => {});
    return { destroy() { off.abort(); clearInterval(watch); clearTimeout(spare); trim(false); film!.stop(); back(); } };
  }

  const gone = () => { idle.screens = idle.screens.filter((s) => s !== n); };
  /** The page is back in this frame, and the scene over it lets it through from the pressed point on (leave.ts). With no picture for that, or
      while the black still comes, all of it fades: 180 ms here are 250 at Normal. */
  function leave() {
    const all = windowSize(), { x, y } = spotted.at ?? { x: all.w / 2, y: all.h / 2 }, canvas = box.querySelector("canvas")!;
    const fade = (duration: number) => box.animate({ opacity: [1, 0] }, { duration, easing: "ease-out", fill: "forwards" }).finished.then(gone, gone);
    const black = canvas.getAnimations().some((a) => a.playState === "running"), pace = Math.max(1, rateOf("normal") / rateOf(prefs.speed));
    going = true;
    clearInterval(watch); clearTimeout(spare); trim(false);
    if (!black && film?.leave(x, y, pace, gone)) {
      ground = ""; back();
      let asked = false;
      onNext(() => { if (asked || !idle.screens.includes(n)) return; asked = true; film?.rest(); back(); fade(50); });
    } else { film?.rest(); back(); fade(180); }
  }
  const mine = $derived(idle.open && idle.times === n);
  $effect(() => { if (!mine) untrack(leave); });
</script>

<div class="idle {ground}" data-idle-screen use:portal bind:this={box} inert={going}>
  <p role="status">Life OS rests. Click or tap to go back.</p>
  <canvas use:show aria-hidden="true"></canvas>
</div>

<style>
  /* The screen of the laptop is 1645.7 x 1028.6 points, and a size rounded down leaves a part of a pixel open below, where the page shines through.
     So the black goes over each edge, and the canvas over the right and the lower one (`fit` in scenes.ts). */
  .idle { position: fixed; inset: 0 -4px -4px 0; z-index: 10000; overflow: hidden; cursor: none; touch-action: none; user-select: none; }
  .full, .plain { box-shadow: var(--over) #000; }
  p { position: absolute; width: 1px; height: 1px; margin: 0; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }
  /* The scene comes in by itself (enter.ts), over a page that shows through. Black is under it once it covers the page. */
  .full { background: #000; }
  canvas { display: block; min-width: 100%; min-height: 100%; }
  /* The canvas fades in and the box fades out: a click in the middle of the first fade makes no flash. */
  .plain canvas { background: #000; animation: come 900ms ease-in-out both; }
  @keyframes come { from { opacity: 0; } }
</style>

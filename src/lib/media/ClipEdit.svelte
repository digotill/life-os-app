<!-- Makes a clip shorter or smaller, over the whole window. Save makes a copy beside the original (clipedit.rs), which is only read. The two
     ends are pulled on the strip or moved with the arrow keys; the frame is the one of the photo editor (crop-logic.ts). -->
<script lang="ts">
  import { fade } from "svelte/transition";
  import { invoke } from "@tauri-apps/api/core";
  import Segmented from "$lib/settings/Segmented.svelte";
  import { saving } from "$lib/run";
  import { onBack } from "$lib/ui/back";
  import { Sure } from "$lib/sure.svelte";
  import { leaves } from "$lib/shell/keep.svelte";
  import { url } from "./library";
  import { pull, same, WHOLE, type Frame, type Grip } from "./crop-logic";
  import { frameOf, pullEnd, shapesFor, sizesFor, tenths, type Shape, type Span } from "./clip-edit-logic";
  import { dialog, stands } from "./dialog";
  import { portal } from "./portal";

  let { path, name, back, onsaved, onclose }: { path: string; name: string; back: () => HTMLElement | null | undefined; onsaved: (path: string) => unknown; onclose: () => void } = $props();

  let v = $state<HTMLVideoElement>(), room = $state({ w: 0, h: 0 }), size = $state({ w: 0, h: 0 }), long = $state(0);
  let span = $state<Span>({ from: 0, to: 0 }), at = $state(0), paused = $state(true);
  let shape = $state<Shape>("all"), frame = $state<Frame>({ ...WHOLE }), side = $state(0);
  let busy = $state(false), pct = $state(0), problem = $state("");
  const NAMES = { all: "Whole", wide: "Wide", square: "Square", tall: "Tall", own: "" };
  const GRIPS: [Grip, string][] = [["nw", "Top left corner"], ["n", "Top side"], ["ne", "Top right corner"], ["e", "Right side"], ["se", "Bottom right corner"], ["s", "Bottom side"], ["sw", "Bottom left corner"], ["w", "Left side"]];

  const fit = $derived(size.w ? Math.min(room.w / size.w, room.h / size.h) : 0);
  const stage = $derived({ w: size.w * fit, h: size.h * fit });
  const short = $derived(Math.round(Math.min(size.w * frame.w, size.h * frame.h)));
  const sizes = $derived(sizesFor(short)), smaller = $derived(sizes.includes(side) ? side : 0);
  const whole = $derived(same(0, frame)), uncut = $derived(span.from < 0.05 && span.to > long - 0.05);
  const plain = $derived(whole && uncut && !smaller);

  function known() {
    if (!v || long) return;
    long = Number.isFinite(v.duration) ? v.duration : 0;
    size = { w: v.videoWidth, h: v.videoHeight };
    span = { from: 0, to: long };
    if (!long || !size.w) problem = "This clip cannot be edited here.";
    else pictures();
  }
  const seek = (t: number) => { if (v) { v.currentTime = at = t; } };
  function toggle() {
    if (!v || !long) return;
    if (!v.paused) return v.pause();
    if (v.currentTime < span.from || v.currentTime >= span.to - 0.05) seek(span.from);
    v.play().catch(() => {});
  }
  /** It plays only what stays, round and round. */
  function tick() {
    if (!v) return;
    at = v.currentTime;
    if (!v.paused && at >= span.to) seek(span.from);
  }

  // ---- The strip ----
  const MANY = 12;
  let strip = $state<HTMLElement>(), gone = false;
  $effect(() => () => { gone = true; });
  /** Small pictures along the strip, one after the other, from a second reader: the one on show stays where it is. */
  async function pictures() {
    const film = document.createElement("video"), on = (name: string, go: () => void) => new Promise<void>((ok, bad) => { film.addEventListener(name, () => ok(), { once: true }); film.addEventListener("error", bad, { once: true }); go(); });
    film.muted = true; film.preload = "auto";
    try {
      await on("loadeddata", () => (film.src = url(path)));
      const h = 96, w = Math.max(8, Math.round((h * film.videoWidth) / film.videoHeight));
      for (let n = 0; n < MANY && !gone; n++) {
        await on("seeked", () => (film.currentTime = Math.max(0.01, (long * (n + 0.5)) / MANY)));
        const c = strip?.querySelectorAll("canvas")[n];
        if (!c) break;
        c.width = w; c.height = h;
        c.getContext("2d")!.drawImage(film, 0, 0, w, h);
      }
    } catch { /* the strip stays plain */ }
    film.removeAttribute("src"); film.load();
  }
  const timeAt = (x: number) => { const b = strip!.getBoundingClientRect(); return Math.max(0, Math.min(1, (x - b.left) / b.width)) * long; };
  let held = "" as "" | "from" | "to" | "at", off = 0;
  function hold(e: PointerEvent, what: "from" | "to" | "at") {
    if (e.button || busy || !long) return;
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    held = what; v?.pause();
    off = what === "at" ? 0 : timeAt(e.clientX) - span[what];
    drag(e);
  }
  function drag(e: PointerEvent) {
    if (!held) return;
    const t = timeAt(e.clientX) - off;
    if (held === "at") return seek(Math.max(span.from, Math.min(span.to, t)));
    span = pullEnd(span, held, t, long);
    seek(held === "from" ? span.from : Math.max(span.from, span.to - 0.05));
  }
  const drop = () => (held = "");
  function nudge(e: KeyboardEvent, end: "from" | "to") {
    const by = { ArrowLeft: -1, ArrowRight: 1, ArrowDown: -1, ArrowUp: 1 }[e.key];
    if (!by || busy) return;
    e.preventDefault(); e.stopPropagation();
    v?.pause();
    span = pullEnd(span, end, span[end] + by * (e.shiftKey ? 1 : 0.1), long);
    seek(span[end]);
  }

  // ---- The frame ----
  const least = () => ({ w: 48 / stage.w, h: 48 / stage.h });
  let grab: { id: number; grip: Grip; x: number; y: number; was: Frame } | undefined;
  function down(e: PointerEvent, grip: Grip) {
    if (e.button || grab || busy) return;
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    grab = { id: e.pointerId, grip, x: e.clientX, y: e.clientY, was: { ...frame } };
  }
  function move(e: PointerEvent) {
    if (grab?.id !== e.pointerId) return;
    frame = pull(grab.was, grab.grip, (e.clientX - grab.x) / stage.w, (e.clientY - grab.y) / stage.h, least());
    if (grab.grip) shape = same(0, frame) ? "all" : "own";
  }
  const up = (e: PointerEvent) => { if (grab?.id === e.pointerId) grab = undefined; };
  function arrows(e: KeyboardEvent, grip: Grip) {
    const by = e.shiftKey ? 0.05 : 0.01, d = { ArrowLeft: [-by, 0], ArrowRight: [by, 0], ArrowUp: [0, -by], ArrowDown: [0, by] }[e.key];
    if (!d || busy) return;
    e.preventDefault(); e.stopPropagation();
    frame = pull(frame, grip, d[0], d[1], least());
    if (grip) shape = same(0, frame) ? "all" : "own";
  }

  // ---- Save ----
  async function save() {
    if (busy || plain || !long) return;
    busy = true; pct = 0; problem = "";
    v?.pause();
    const look = setInterval(() => invoke<number>("clip_edit_pct").then((n) => (pct = n), () => {}), 400);
    let made = "";
    const want = { from: span.from, to: uncut ? long : span.to, side: smaller, frame: whole ? null : [frame.x, frame.y, frame.w, frame.h] };
    try { made = await saving(invoke<string>("clip_edit", { path, want })); } catch (e) { if (e !== "Stopped") problem = String(e); }
    clearInterval(look);
    busy = false;
    if (made && !gone) onsaved(made);
  }
  const stop = () => invoke("clip_edit_stop").catch(() => {});
  const sure = new Sure();
  /** Escape and Cancel end the work first, then close. With changes that no copy has, they ask once. False: it stays. */
  function leave() {
    if (busy) { stop(); return false; }
    let ends = plain;
    if (!ends) sure.hit("leave", () => (ends = true));
    if (ends) onclose();
    return ends;
  }
  $effect(() => onBack(leave));
  leaves(() => v?.pause());
  function key(e: KeyboardEvent) {
    const button = e.target instanceof HTMLButtonElement && !e.target.matches(".mid, .grip, .end");
    if (e.key === "Escape") leave();
    else if (e.key === " " && !button) toggle();
    else if (e.key !== "Tab" && !(button && /^(Enter| |Arrow)/.test(e.key))) { e.stopPropagation(); return; }
    else return;
    e.preventDefault(); e.stopPropagation();
  }
</script>

<svelte:window onkeydown={key} />

<div class="clipedit" data-scheme="dark" use:portal use:stands={false} use:dialog={back} transition:fade={{ duration: 160 }} role="dialog" tabindex="-1" aria-modal="true" aria-label="Edit {name}" data-nohold>
  <header data-tauri-drag-region="deep"><h2>{name}</h2><button class="x" aria-label="Close" onclick={leave}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button></header>
  <div class="room" bind:clientWidth={room.w} bind:clientHeight={room.h}>
    <div class="stage" style:width="{stage.w}px" style:height="{stage.h}px">
      <!-- svelte-ignore a11y_media_has_caption -->
      <video bind:this={v} src={url(path)} preload="auto" playsinline onloadeddata={known} ontimeupdate={tick} onplay={() => (paused = false)} onpause={() => (paused = true)} onended={() => { seek(span.from); v?.play().catch(() => {}); }} onerror={() => (problem = "This clip cannot be edited here.")}></video>
      {#if fit}
        <div class="cut" class:off={whole} style:left="{frame.x * 100}%" style:top="{frame.y * 100}%" style:width="{frame.w * 100}%" style:height="{frame.h * 100}%">
          <button class="mid" aria-label={whole ? (paused ? "Play" : "Pause") : "Move the frame"} onclick={() => whole && toggle()} onpointerdown={(e) => down(e, "")} onpointermove={move} onpointerup={up} onpointercancel={up} onkeydown={(e) => arrows(e, "")}></button>
          {#each GRIPS as [g, says] (g)}<button class="grip {g}" aria-label={says} onpointerdown={(e) => down(e, g)} onpointermove={move} onpointerup={up} onpointercancel={up} onkeydown={(e) => arrows(e, g)}></button>{/each}
        </div>
      {/if}
    </div>
  </div>

  <div class="time">
    <button class="btn play" disabled={!long || busy} onclick={toggle}>{paused ? "Play" : "Pause"}</button>
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="strip" bind:this={strip} onpointerdown={(e) => hold(e, "at")} onpointermove={drag} onpointerup={drop} onpointercancel={drop}>
      <div class="pics">{#each { length: MANY } as _, n (n)}<canvas></canvas>{/each}</div>
      {#if long}
        <span class="dim" style:width="{(span.from / long) * 100}%"></span><span class="dim right" style:width="{(1 - span.to / long) * 100}%"></span>
        <span class="kept" style:left="{(span.from / long) * 100}%" style:right="{(1 - span.to / long) * 100}%"></span>
        <span class="now" style:left="{(at / long) * 100}%"></span>
        {#each ["from", "to"] as const as end (end)}
          <button class="end {end}" role="slider" aria-label={end === "from" ? "Start" : "End"} aria-valuemin="0" aria-valuemax={long} aria-valuenow={span[end]} aria-valuetext={tenths(span[end])} style:left="{(span[end] / long) * 100}%"
            onpointerdown={(e) => hold(e, end)} onpointermove={(e) => { e.stopPropagation(); drag(e); }} onpointerup={drop} onpointercancel={drop} onkeydown={(e) => nudge(e, end)}></button>
        {/each}
      {/if}
    </div>
    <span class="len">{tenths(span.to - span.from)}</span>
  </div>

  <div class="bar">
    {#if size.w}
      <span class="lab">Shape</span>
      <Segmented options={shapesFor(size.w, size.h).map((s) => ({ v: s, label: NAMES[s] }))} value={shape} label="Shape" onchange={(s) => { if (busy) return; shape = s; frame = frameOf(s, size.w, size.h); }} />
      {#if sizes.length > 1}
        <span class="lab">Size</span>
        <Segmented options={sizes.map((s) => ({ v: String(s), label: s ? `${s}p` : "As it is" }))} value={String(smaller)} label="Size" onchange={(s) => { if (!busy) side = +s; }} />
      {/if}
    {/if}
    <span class="gap"></span>
    <button class="btn" class:pri={!busy && !!sure.key} onclick={leave}>{busy ? "Stop" : sure.key ? "Drop the changes?" : "Cancel"}</button>
    <button class="btn pri" disabled={busy || plain || !long} onclick={save}>{busy ? `Saving ${pct}%` : "Save a copy"}</button>
  </div>
  <p class="line" role={problem ? "alert" : "status"}>{problem || "The original stays as it is."}</p>
</div>

<style>
  .clipedit { position: fixed; inset: 0; z-index: 50; display: grid; grid-template-columns: minmax(0, 1fr); grid-template-rows: auto minmax(0, 1fr) auto auto auto; gap: 14px; padding: 12px 28px 16px; color: #fff; background: rgb(12 6 8); box-shadow: var(--over) rgb(12 6 8); outline: none; }
  header { display: flex; align-items: center; gap: 12px; margin-right: -12px; }
  h2 { flex: 1; min-width: 0; margin: 0; font-size: 17px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .x { flex: none; display: grid; place-items: center; width: 44px; height: 44px; border-radius: 50%; color: #fff; }
  .x svg { width: 18px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  @media (hover: hover) and (pointer: fine) { .x:hover { background: rgb(255 255 255 / 0.16); } }
  .room { display: grid; place-items: center; min-width: 0; min-height: 0; overflow: clip; overflow-clip-margin: 24px; }
  .stage { position: relative; }
  video { display: block; width: 100%; height: 100%; }
  /* All around the frame is darker, as in the photo editor. The shadow is cut at the edge of the picture. */
  .cut { position: absolute; outline: 2px solid #fff; outline-offset: -2px; box-shadow: 0 0 0 4000px rgb(12 6 8 / 0.66); touch-action: none; }
  .cut.off { outline-color: transparent; }
  .mid { position: absolute; inset: 0; width: 100%; padding: 0; border-radius: 0; cursor: move; touch-action: none; }
  .off .mid { cursor: default; }
  .grip { position: absolute; display: grid; place-items: center; width: 44px; height: 44px; margin: -22px; padding: 0; border-radius: 0; background: none; touch-action: none; }
  .grip::before { content: ""; width: 14px; height: 14px; border-radius: 50%; background: #fff; box-shadow: 0 1px 6px rgb(0 0 0 / 0.5); }
  .n::before, .s::before { width: 26px; height: 6px; border-radius: 3px; }
  .e::before, .w::before { width: 6px; height: 26px; border-radius: 3px; }
  .n, .nw, .ne { top: 0; } .s, .sw, .se { top: 100%; } .e, .w { top: 50%; }
  .w, .nw, .sw { left: 0; } .e, .ne, .se { left: 100%; } .n, .s { left: 50%; }
  .n, .s { cursor: ns-resize; } .e, .w { cursor: ew-resize; } .nw, .se { cursor: nwse-resize; } .ne, .sw { cursor: nesw-resize; }

  .time, .bar { position: relative; z-index: 1; display: flex; align-items: center; gap: 14px; }
  .play { min-width: 78px; min-height: 40px; justify-content: center; }
  .strip { position: relative; flex: 1; min-width: 0; height: 56px; margin: 0 10px; border-radius: 10px; background: rgb(255 255 255 / 0.1); cursor: pointer; touch-action: none; }
  .pics { display: flex; height: 100%; border-radius: 10px; overflow: hidden; }
  canvas { flex: 1 1 0; width: 0; min-width: 0; height: 100%; object-fit: cover; }
  .dim { position: absolute; top: 0; bottom: 0; left: 0; border-radius: 10px 0 0 10px; background: rgb(12 6 8 / 0.74); pointer-events: none; }
  .dim.right { left: auto; right: 0; border-radius: 0 10px 10px 0; }
  .kept { position: absolute; top: 0; bottom: 0; border-block: 3px solid var(--accent); pointer-events: none; }
  .now { position: absolute; top: -4px; bottom: -4px; width: 2px; margin-left: -1px; border-radius: 1px; background: #fff; pointer-events: none; }
  .end { position: absolute; top: 0; width: 24px; height: 100%; padding: 0; background: none; cursor: ew-resize; touch-action: none; }
  .end::before { content: ""; position: absolute; top: 0; bottom: 0; width: 12px; background: var(--accent); }
  .end::after { content: ""; position: absolute; top: 50%; width: 2px; height: 18px; margin-top: -9px; border-radius: 1px; background: var(--accent-ink); }
  .from { margin-left: -12px; } .from::before { right: 12px; border-radius: 8px 0 0 8px; } .from::after { right: 17px; }
  .to { margin-left: -12px; } .to::before { left: 12px; border-radius: 0 8px 8px 0; } .to::after { left: 17px; }
  .len { min-width: 52px; text-align: right; font-variant-numeric: tabular-nums; }
  .bar { flex-wrap: wrap; gap: 10px 12px; }
  .bar > .btn { min-height: 40px; }
  .lab { font-size: 14px; color: var(--ink-soft); }
  .lab:not(:first-child) { margin-left: 8px; }
  .gap { flex: 1; }
  .line { position: relative; z-index: 1; margin: 0; font-size: 13px; text-align: right; color: var(--ink-soft); overflow-wrap: anywhere; }
  .line[role="alert"] { color: #fff; }
</style>

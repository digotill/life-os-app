<!-- Crop and turn one photo, over the big view. Save makes a new picture beside the original, which is only read. The frame is pulled at
     its corners and sides, moved from its middle, and the arrow keys move the part that has the focus. -->
<script lang="ts">
  import { cutOf, pull, same, turnLeft, turnRight, WHOLE, type Frame, type Grip } from "./crop-logic";
  import { flushSync, tick } from "svelte";
  import { onBack } from "$lib/ui/back";

  let { src, lossless, onsave, onclose }: { src: string; /** a picture without loss stays one */ lossless: boolean; onsave: (pic: Blob) => Promise<unknown>; onclose: () => void } = $props();
  let img = $state<HTMLImageElement>();
  let box = $state<HTMLElement>();
  let room = $state({ w: 0, h: 0 }); // for the picture
  let size = $state({ w: 0, h: 0 }); // of the picture itself
  let turn = $state(0), spin = $state(0); // quarter turns to the right; `spin` goes on past 4, so the picture never turns the long way
  let frame = $state<Frame>({ ...WHOLE });
  let busy = $state(false), problem = $state("");
  const LEAST = 48; // px on the screen

  const shape = $derived(turn % 2 ? { w: size.h, h: size.w } : size); // as it stands on the screen
  const fit = $derived(size.w ? Math.min(room.w / shape.w, room.h / shape.h, 4) : 0); // a tiny one is shown larger, or nobody can hold its corners
  const stage = $derived({ w: shape.w * fit, h: shape.h * fit });
  const plain = $derived(same(turn, frame));
  const GRIPS: [Grip, string][] = [["nw", "Top left corner"], ["n", "Top side"], ["ne", "Top right corner"], ["e", "Right side"], ["se", "Bottom right corner"], ["s", "Bottom side"], ["sw", "Bottom left corner"], ["w", "Left side"]];
  $effect(() => onBack(leave));

  // It opens out of the photo in the big view and goes back into it. The picture itself moves, the rest fades in around it.
  let stands = $state(false), leaves = false;
  const photo = () => box?.closest(".view")?.querySelector<HTMLElement>("[data-flies]")?.getBoundingClientRect();
  /** Moves the picture between the place of the photo and its own. */
  function fly(back: boolean) {
    const how = { duration: back ? 180 : 260, easing: "cubic-bezier(0.23, 1, 0.32, 1)", fill: back ? "forwards" : "backwards" } as const, turns = (l: Keyframe[]) => (back ? l.reverse() : l);
    const stage = box!.querySelector<HTMLElement>(".stage")!, own = stage.getBoundingClientRect(), a = photo();
    const all = [...box!.querySelectorAll<HTMLElement>(".ground, .cut, .bar, .line")].map((e) => e.animate(turns([{ opacity: 0 }, { opacity: 1 }]), how));
    if (a?.width && own.width && turn % 2 === 0) all.push(stage.animate(turns([{ transformOrigin: "0 0", transform: `translate(${a.left - own.left}px, ${a.top - own.top}px) scale(${a.width / own.width}, ${a.height / own.height})` }, { transformOrigin: "0 0", transform: "none" }]), how));
    else all.push(stage.animate(turns([{ opacity: 0 }, { opacity: 1 }]), how));
    return Promise.all(all.map((x) => x.finished)).catch(() => {});
  }
  async function there(i: HTMLImageElement) {
    size = { w: i.naturalWidth, h: i.naturalHeight };
    await i.decode().catch(() => {}); // read before it moves
    await tick();
    if (stands || leaves || !box) return;
    stands = true;
    flushSync();
    fly(false);
  }
  async function leave() {
    if (leaves || busy) return;
    leaves = true;
    if (stands) await fly(true);
    onclose();
  }

  function rotate(right: boolean) {
    frame = right ? turnRight(frame) : turnLeft(frame);
    spin += right ? 1 : -1;
    turn = ((spin % 4) + 4) % 4;
  }
  let held: { id: number; grip: Grip; x: number; y: number; was: Frame } | undefined;
  const least = () => ({ w: LEAST / stage.w, h: LEAST / stage.h });
  function down(e: PointerEvent, grip: Grip) {
    if (e.button || held || busy) return;
    e.stopPropagation();
    (e.currentTarget as HTMLElement).setPointerCapture(e.pointerId);
    held = { id: e.pointerId, grip, x: e.clientX, y: e.clientY, was: { ...frame } };
  }
  function move(e: PointerEvent) {
    if (held?.id !== e.pointerId) return;
    frame = pull(held.was, held.grip, (e.clientX - held.x) / stage.w, (e.clientY - held.y) / stage.h, least());
  }
  const up = (e: PointerEvent) => { if (held?.id === e.pointerId) held = undefined; };
  function arrows(e: KeyboardEvent, grip: Grip) {
    const by = e.shiftKey ? 0.05 : 0.01, d = { ArrowLeft: [-by, 0], ArrowRight: [by, 0], ArrowUp: [0, -by], ArrowDown: [0, by] }[e.key];
    if (!d || busy) return;
    e.preventDefault();
    frame = pull(frame, grip, d[0], d[1], least());
  }

  async function save() {
    if (busy || plain || !img) return;
    busy = true; problem = "";
    try {
      const c = cutOf(size.w, size.h, turn, frame), at = document.createElement("canvas");
      at.width = c.w; at.height = c.h;
      const g = at.getContext("2d")!;
      g.translate(-c.x, -c.y);
      g.translate(shape.w / 2, shape.h / 2);
      g.rotate((turn * Math.PI) / 2);
      g.drawImage(img, -size.w / 2, -size.h / 2, size.w, size.h); // the browser has turned it already, as the camera says
      const pic = await new Promise<Blob | null>((r) => at.toBlob(r, lossless ? "image/png" : "image/jpeg", 0.95));
      if (!pic) throw "This picture is too large to edit here.";
      await onsave(pic);
    } catch (e) { problem = typeof e === "string" ? e : "This picture could not be edited."; }
    busy = false;
  }
  // The keys stay in here: an arrow must not go on to the next photo, nor Delete take it away.
  function key(e: KeyboardEvent) {
    if (e.key === "Escape") { leave(); e.preventDefault(); }
    else if (e.key === "Tab") return;
    else if (e.key === "Enter" && !(e.target as Element).closest?.("button")) { save(); e.preventDefault(); }
    e.stopPropagation();
  }
</script>

<svelte:window onkeydowncapture={(e) => { if (box?.contains(e.target as Node)) return; key(e); }} />

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="crop" class:stands bind:this={box} onkeydown={key} data-nohold>
  <div class="ground"></div>
  <div class="room" bind:clientWidth={room.w} bind:clientHeight={room.h}>
    <div class="stage" style:width="{stage.w}px" style:height="{stage.h}px">
      <img bind:this={img} {src} crossorigin="anonymous" alt="The one you edit" draggable="false" decoding="async"
        style:width="{size.w * fit}px" style:height="{size.h * fit}px" style:transform="translate(-50%, -50%) rotate({spin * 90}deg)"
        onload={(e) => there(e.currentTarget as HTMLImageElement)} onerror={() => { stands = true; problem = "This picture could not be shown."; }} />
      {#if fit}
        <div class="cut" style:left="{frame.x * 100}%" style:top="{frame.y * 100}%" style:width="{frame.w * 100}%" style:height="{frame.h * 100}%">
          <button class="mid" aria-label="Move the frame" onpointerdown={(e) => down(e, "")} onpointermove={move} onpointerup={up} onpointercancel={up} onkeydown={(e) => arrows(e, "")}></button>
          {#each GRIPS as [g, name] (g)}
            <button class="grip {g}" aria-label={name} onpointerdown={(e) => down(e, g)} onpointermove={move} onpointerup={up} onpointercancel={up} onkeydown={(e) => arrows(e, g)}></button>
          {/each}
        </div>
      {/if}
    </div>
  </div>
  <div class="bar">
    <button class="btn round" aria-label="Turn left" disabled={busy} onclick={() => rotate(false)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 9.5h9.5a6 6 0 0 1 0 12H9M8 5L3.5 9.5 8 14" /></svg></button>
    <button class="btn round" aria-label="Turn right" disabled={busy} onclick={() => rotate(true)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 9.5h-9.5a6 6 0 0 0 0 12H15M16 5l4.5 4.5L16 14" /></svg></button>
    <span class="gap"></span>
    <button class="btn" onclick={leave}>Cancel</button>
    <button class="btn pri" disabled={busy || plain || !fit} onclick={save}>{busy ? "Saving…" : "Save a copy"}</button>
  </div>
  <p class="line" role="status" class:bad={!!problem}>{problem || "The original stays as it is."}</p>
</div>

<style>
  .crop { position: absolute; inset: 0; z-index: 3; display: grid; grid-template-rows: minmax(0, 1fr) auto auto; gap: 12px; justify-items: center; padding: 64px 28px 18px; opacity: 0; } /* nothing of it shows before the picture is read */
  .crop.stands { opacity: 1; }
  .ground { position: absolute; inset: 0; background: rgb(12 6 8); }
  .room { display: grid; place-items: center; width: 100%; min-height: 0; }
  .room { position: relative; }
  .stage { position: relative; }
  img { position: absolute; left: 50%; top: 50%; max-width: none; transition: transform 200ms var(--ease-out); user-select: none; }
  /* All around the frame is darker: its shadow reaches over the whole picture. */
  .cut { position: absolute; box-shadow: 0 0 0 4000px rgb(8 4 6 / 0.62); outline: 2px solid #fff; outline-offset: -2px; touch-action: none; }
  .mid { position: absolute; inset: 0; width: 100%; padding: 0; border-radius: 0; cursor: move; touch-action: none;
    background: linear-gradient(90deg, transparent calc(33.33% - 0.5px), rgb(255 255 255 / 0.35) 0 calc(33.33% + 0.5px), transparent 0 calc(66.66% - 0.5px), rgb(255 255 255 / 0.35) 0 calc(66.66% + 0.5px), transparent 0), linear-gradient(transparent calc(33.33% - 0.5px), rgb(255 255 255 / 0.35) 0 calc(33.33% + 0.5px), transparent 0 calc(66.66% - 0.5px), rgb(255 255 255 / 0.35) 0 calc(66.66% + 0.5px), transparent 0); }
  .grip { position: absolute; display: grid; place-items: center; width: 44px; height: 44px; margin: -22px; padding: 0; border-radius: 0; background: none; touch-action: none; }
  .grip::before { content: ""; width: 16px; height: 16px; border-radius: 50%; background: #fff; box-shadow: 0 1px 6px rgb(0 0 0 / 0.5); }
  .n::before, .s::before { width: 26px; height: 6px; border-radius: 3px; }
  .e::before, .w::before { width: 6px; height: 26px; border-radius: 3px; }
  .n, .nw, .ne { top: 0; } .s, .sw, .se { top: 100%; } .e, .w { top: 50%; }
  .w, .nw, .sw { left: 0; } .e, .ne, .se { left: 100%; } .n, .s { left: 50%; }
  .n, .s { cursor: ns-resize; } .e, .w { cursor: ew-resize; } .nw, .se { cursor: nwse-resize; } .ne, .sw { cursor: nesw-resize; }
  .bar, .line { position: relative; z-index: 1; } /* over the shadow of the frame */
  .bar { display: flex; align-items: center; gap: 8px; width: min(100%, 520px); }
  .bar .btn { min-height: 44px; }
  .gap { flex: 1; }
  .round { width: 44px; padding: 0; justify-content: center; }
  .round svg { width: 20px; fill: none; stroke: currentColor; stroke-width: 1.9; stroke-linecap: round; stroke-linejoin: round; }
  .line { margin: 0; font-size: 13px; color: var(--ink-soft); }
  .line.bad { color: var(--ink); }
  @media (max-width: 720px) { .crop { padding: calc(24px + env(safe-area-inset-top)) 22px calc(12px + env(safe-area-inset-bottom)); } .bar { gap: 6px; } .bar .btn:not(.round) { padding: 4px 12px; font-size: 14.5px; } }
</style>

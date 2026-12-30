<!-- The task in the air: a mouse picks a row up by moving 4 px, a finger by resting on it. It follows the pointer, a line shows where it
     lands, a shut project opens under it, and the page scrolls near its edges. Escape puts it back. -->
<script lang="ts">
  import { tick, untrack } from "svelte";
  import { holdFirst, keepStill } from "$lib/calendar/finger";
  import { portal } from "$lib/media/portal";
  import { edgeSpeed, scroller } from "$lib/ui/dragscroll";
  import type { Desk } from "./desk.svelte";
  import { kindOf } from "./logic";

  let { desk, root }: { desk: Desk; root: HTMLElement | undefined } = $props();

  type Flight = { id: string; key: string; w: number; dx: number; dy: number; name: string; kind: string; pointer: number };
  let air = $state.raw<Flight | null>(null);
  let ghost = $state<HTMLElement>();
  let x = 0, y = 0, frame = 0, was = 0;
  let resting = "", since = 0; // the shut project under it, and since when
  let landed: Animation | undefined;
  $effect(() => keepStill(() => !!air && !desk.landing));

  /** For `onpointerdown` on the list. */
  export function grab(e: PointerEvent) {
    const row = (e.target as Element).closest<HTMLElement>("[data-task]");
    if (e.button !== 0 || !row || (e.target as Element).closest("form")) return;
    if (e.pointerType !== "mouse") return holdFirst(e, () => lift(row, e, e.clientX, e.clientY));
    const move = (m: PointerEvent) => { if (Math.hypot(m.clientX - e.clientX, m.clientY - e.clientY) > 4) { off(); lift(row, e, m.clientX, m.clientY); } };
    const off = () => { removeEventListener("pointermove", move); removeEventListener("pointerup", off); };
    addEventListener("pointermove", move);
    addEventListener("pointerup", off);
  }

  async function lift(row: HTMLElement, e: PointerEvent, px: number, py: number) {
    landed?.finish(); // the last one lands at once
    const key = row.dataset.task!, id = row.closest<HTMLElement>("[data-group]")?.dataset.group ?? "";
    const it = desk.rows(desk.group(id)!).open.find((r) => r.key === key)?.it;
    if (!it || !root || air) return;
    const r = row.getBoundingClientRect();
    const w = Math.min(420, r.width * 0.8); // narrower than a row, so the line under it can be seen
    air = { id, key, w, dx: Math.min(e.clientX - r.left, w - 24), dy: e.clientY - r.top, ...kindOf(it.text), pointer: e.pointerId };
    desk.held = key;
    [x, y] = [px, py];
    try { root.setPointerCapture(e.pointerId); } catch {} // the click after it then belongs to the list, not to the row
    for (const [n, f] of on) addEventListener(n, f as EventListener, true);
    await tick();
    was = performance.now();
    follow();
    frame = requestAnimationFrame(step);
  }

  const at = () => `translate(${x - air!.dx}px, ${y - air!.dy}px)`;
  const follow = () => { if (ghost && air) ghost.style.transform = at(); };
  const cards = () => [...(root?.querySelectorAll<HTMLElement>("[data-group]") ?? [])];

  function step(now: number) {
    if (!air) return;
    frame = requestAnimationFrame(step);
    const dt = Math.min(50, now - was) / 1000, pane = root && scroller(root);
    was = now;
    if (pane) {
      const p = pane.getBoundingClientRect(), pad = parseFloat(getComputedStyle(pane).paddingTop) || 0;
      pane.scrollTop += edgeSpeed(y, p.top + Math.min(pad, 80), Math.min(p.bottom, innerHeight)) * dt;
    }
    look(now);
  }

  /** Over which project it is, and between which rows. */
  function look(now: number) {
    // Two columns stand side by side: only the lists of the one it is over, or next to.
    const all = cards().map((c) => ({ c, b: c.getBoundingClientRect() })), far = (b: DOMRect) => Math.max(b.left - x, x - b.right, 0);
    const least = Math.min(...all.map(({ b }) => far(b))), near = all.filter(({ b }) => far(b) === least), list = near.map(({ c }) => c), boxes = near.map(({ b }) => b);
    let i = boxes.findIndex((b) => y < b.bottom + 7);
    if (i < 0) i = list.length - 1;
    const card = list[i], box = boxes[i], id = card?.dataset.group;
    if (!id) return;
    if (desk.folded.has(id)) {
      if (resting !== id) [resting, since] = [id, now];
      else if (now - since > 500) { desk.fold(id, false); resting = ""; }
      return spot(id, Infinity, 0);
    }
    resting = "";
    if (desk.group(id)?.is === "main") return spot(id, Infinity, 0); // it goes by date
    const there = [...card.querySelectorAll<HTMLElement>("[data-at]")], rows = there.map((r) => r.getBoundingClientRect()); // of a long list only the rows near by are there
    const n = rows.filter((r) => y > (r.top + r.bottom) / 2).length;
    const edge = n < rows.length ? rows[n].top : (rows.at(-1)?.bottom ?? card.querySelector("header")!.getBoundingClientRect().bottom);
    spot(id, n < there.length ? +there[n].dataset.at! : +(there.at(-1)?.dataset.at ?? -1) + 1, edge - box.top);
  }
  function spot(id: string, n: number, top: number) {
    const s = desk.spot, to = Math.round(top);
    if (s?.id !== id || s.at !== n || s.y !== to) desk.spot = { id, at: n, y: to };
  }

  const move = (e: PointerEvent) => { if (e.pointerId === air?.pointer) { [x, y] = [e.clientX, e.clientY]; follow(); } };
  const up = (e: PointerEvent) => { if (e.pointerId === air?.pointer) drop(true); };
  const cancel = () => drop(false);
  const key = (e: KeyboardEvent) => { if (e.key === "Escape") { e.preventDefault(); e.stopPropagation(); cancel(); } };
  const on = [["pointermove", move], ["pointerup", up], ["pointercancel", cancel], ["blur", cancel], ["keydown", key]] as const;
  function let_go() {
    cancelAnimationFrame(frame);
    for (const [n, f] of on) removeEventListener(n, f as EventListener, true);
  }

  async function drop(yes: boolean) {
    if (!air) return;
    let_go();
    const { id, key: k } = air, s = desk.spot, from = at();
    desk.spot = null;
    const now = (yes && s && desk.move(id, k, s.id, Number.isFinite(s.at) ? s.at : desk.rows(desk.group(s.id)!).open.length)) || k;
    desk.held = "";
    desk.landing = now;
    await tick();
    // Where it will stand once the cards have come to rest: a card that glides now carries its row along.
    const row = root?.querySelector<HTMLElement>(`[data-task="${CSS.escape(now)}"]`) ?? null;
    const goal = row ?? cards().find((c) => c.dataset.group === (s?.id ?? id)) ?? null;
    const b = goal?.getBoundingClientRect(), card = goal?.closest<HTMLElement>("[data-group]");
    const off = (n: Element | null | undefined) => (n ? new DOMMatrix(getComputedStyle(n).transform).m42 : 0);
    const to = b ? `translate(${b.left}px, ${b.top - off(card) - (row ? off(row) : 0)}px)` : from;
    landed = ghost?.animate([{ transform: from, opacity: 1 }, { transform: to, opacity: row ? 1 : 0 }], { duration: 220, easing: "cubic-bezier(0.23, 1, 0.32, 1)", fill: "both" });
    await landed?.finished.catch(() => {});
    landed = undefined;
    air = null;
    desk.landing = "";
  }
  $effect(() => () => untrack(() => { let_go(); desk.held = desk.landing = ""; desk.spot = null; }));
</script>

{#if air}
  <div class="ghost float" use:portal bind:this={ghost} style:max-width="{air.w}px" aria-hidden="true">
    <i></i><span>{air.name}</span>{#if air.kind}<b>{air.kind}</b>{/if}
  </div>
{/if}

<style>
  .ghost { position: fixed; z-index: 60; top: 0; left: 0; display: flex; align-items: center; gap: 12px; width: max-content; min-height: 32px; margin: 0 -12px; padding: 6px 12px; box-sizing: content-box; border-radius: 14px; pointer-events: none; will-change: transform; }
  i { flex: none; width: 24px; height: 24px; border-radius: 50%; border: 1.5px solid var(--ink-faint); }
  span { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  b { flex: none; padding: 3px 10px; border-radius: 999px; background: var(--gold-soft); font-size: 12px; font-weight: 600; }
</style>

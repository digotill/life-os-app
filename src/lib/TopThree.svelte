<!-- The three things that matter today: add, edit inline, tick off, drag or Alt+arrow to reorder. -->
<script lang="ts">
  import { tick } from "svelte";
  import { confetti } from "$lib/delight";
  import { cubicOut } from "svelte/easing";
  import { fade, fly } from "svelte/transition";
  import { boxOf } from "$lib/shell/half-place";
  import type { Gone, Item } from "$lib/today";
  import { holdFirst, keepStill } from "$lib/calendar/finger";

  // onsave gets the line that was removed, so the page can offer Undo once the file has it.
  // `bare`: only the lines, for a card that has its own title and field. `ontick` hears a tick, not a new order or new words.
  let { items = $bindable(), onsave, nextId, bare = false, ontick }: {
    items: Item[]; onsave: (gone?: Gone) => void; nextId: () => number; bare?: boolean; ontick?: (it: Item) => void;
  } = $props();

  let draft = $state("");
  let editing = $state<number | null>(null);
  let editText = $state("");
  let dragId = $state<number | null>(null); // the row lifted under the pointer
  let landing = $state<number | null>(null); // the row still sliding into its slot after a drop
  let said = $state(""); // read out by screen readers after a move
  let popped = $state<number | null>(null); // the tick that pops: only one just ticked, not every done row on load
  let byKey = false; // a key-press reorder moves at once
  let list: HTMLOListElement;

  const left = $derived(items.filter((i) => !i.done).length);

  function add(e: SubmitEvent) {
    e.preventDefault();
    const text = draft.trim();
    if (!text) return;
    items.push({ id: nextId(), text, done: false });
    draft = "";
    onsave();
  }

  function toggle(it: Item, e?: MouseEvent) {
    it.done = !it.done;
    popped = it.done ? it.id : null;
    if (it.done && items.length >= 3 && items.every((i) => i.done) && e?.currentTarget instanceof Element) {
      const b = boxOf(e.currentTarget);
      confetti(b.left + b.width / 2, b.top + b.height / 2);
    }
    onsave();
    ontick?.(it);
  }

  function startEdit(it: Item) {
    if (dragged) return; // the click that ends a drag is not an edit
    // A row press keeps focus where it is, so the open edit gets no blur: save it here.
    const open = items.find((i) => i.id === editing);
    if (open) commit(open);
    editing = it.id;
    editText = it.text;
  }

  async function commit(it: Item, refocus = false) {
    if (editing !== it.id) return;
    editing = null;
    const text = editText.trim();
    if (text !== it.text) {
      if (text) { it.text = text; onsave(); }
      else remove(it); // all its words taken out
    }
    if (refocus) {
      await tick();
      rowOf(it.id)?.querySelector<HTMLElement>(".text")?.focus();
    }
  }

  function remove(it: Item) {
    const at = items.indexOf(it);
    items.splice(at, 1);
    onsave({ line: { text: it.text, done: it.done }, at });
  }

  function focusOnMount(el: HTMLInputElement) {
    el.focus();
    el.select();
  }

  const rowOf = (id: number) => list?.querySelector<HTMLElement>(`:scope > li[data-id="${id}"]`);

  $effect(() => keepStill(() => dragId !== null));

  /* Drag to reorder. Nothing moves in the DOM until the drop: the lifted row follows the pointer
     with a transform and the others slide aside with CSS transitions, so pointer capture holds and
     every slot, the last one too, is a drop target. On drop the order changes once and `settle`
     slides each row from where it is on screen into its new slot. */
  type Drag = {
    id: number; pointer: number; y0: number; base: number; from: number; to: number;
    rows: HTMLElement[]; tops: number[]; heights: number[]; live: boolean;
  };
  let drag: Drag | null = null;
  let dragged = false;

  const unlisten = () => {
    window.removeEventListener("pointermove", move);
    window.removeEventListener("pointerup", up);
    window.removeEventListener("pointercancel", up);
  };
  // Leaving the page mid-drag must not leave these on the window.
  $effect(() => unlisten);

  function down(e: PointerEvent, it: Item) {
    const t = e.target as Element;
    if (e.button !== 0 || drag || editing === it.id || t.closest("input, .tick, .remove")) return;
    const finger = e.pointerType === "touch";
    if (!finger) e.preventDefault(); // no focus jump or text selection; a plain click still fires
    const rows = items.map((i) => rowOf(i.id)!);
    if (rows.some((r) => !r)) return;
    drag = { id: it.id, pointer: e.pointerId, y0: e.clientY, base: 0, from: items.indexOf(it), to: items.indexOf(it), rows, tops: [], heights: [], live: false };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
    window.addEventListener("pointercancel", up);
    // From the grip the drag starts at once; elsewhere on the row only after a small move.
    if (t.closest(".grip")) lift(e);
    else if (finger) holdFirst(e, () => drag?.pointer === e.pointerId && lift(e));
  }

  function lift(e: PointerEvent) {
    const d = drag!;
    d.live = true;
    // Catch rows mid-slide: keep each where it is on screen, then measure its real slot.
    const seen = d.rows.map((r) => r.getBoundingClientRect().top);
    d.rows.forEach((r) => {
      r.getAnimations().forEach((a) => a.cancel());
      r.style.transition = "none";
      r.style.transform = "";
    });
    d.tops = d.rows.map((r) => r.getBoundingClientRect().top);
    d.heights = d.rows.map((r) => r.offsetHeight);
    d.rows.forEach((r, i) => (r.style.transform = `translateY(${seen[i] - d.tops[i]}px)`));
    d.base = seen[d.from] - d.tops[d.from];
    void list.offsetHeight; // commit those positions before the transitions switch on
    d.rows.forEach((r, i) => (r.style.transition = i === d.from ? "none" : "transform 200ms var(--ease-out)"));
    d.y0 = e.clientY;
    d.rows[d.from].setPointerCapture(e.pointerId);
    clearTimeout(landTimer);
    landing = null;
    dragId = d.id;
    dragged = true;
    place(e);
  }

  function place(e: PointerEvent) {
    const d = drag!;
    const h = d.heights[d.from], n = d.rows.length - 1;
    // The lifted row stays inside the list: never above the first row or below the last.
    const raw = d.base + e.clientY - d.y0;
    const dy = Math.min(Math.max(raw, d.tops[0] - d.tops[d.from]), d.tops[n] + d.heights[n] - h - d.tops[d.from]);
    const mid = d.tops[d.from] + h / 2 + raw; // the slot follows the pointer; only the drawn row is held inside
    // The slot is where the lifted row's middle sits among the other rows' middles.
    let to = d.from;
    d.rows.forEach((_, j) => {
      const m = d.tops[j] + d.heights[j] / 2;
      if (j > d.from && mid > m) to = j;
      if (j < d.from && mid < m && to >= d.from) to = j;
    });
    d.to = to;
    d.rows.forEach((r, j) => {
      if (j === d.from) r.style.transform = `translateY(${dy}px) scale(1.015)`;
      else if (j > d.from && j <= to) r.style.transform = `translateY(${-h}px)`;
      else if (j < d.from && j >= to) r.style.transform = `translateY(${h}px)`;
      else r.style.transform = "translateY(0px)";
    });
  }

  function move(e: PointerEvent) {
    const d = drag;
    if (!d || e.pointerId !== d.pointer) return;
    if (!d.live && (e.pointerType === "touch" || Math.abs(e.clientY - d.y0) < 4)) return; // a finger swipes: the page's
    if (!d.live) lift(e);
    else place(e);
  }

  let landTimer: ReturnType<typeof setTimeout>;

  async function up(e: PointerEvent) {
    const d = drag;
    if (!d || e.pointerId !== d.pointer) return;
    drag = null;
    unlisten();
    setTimeout(() => (dragged = false)); // after the click this pointerup fires
    if (!d.live) return;
    dragId = null;
    landing = d.id;
    landTimer = setTimeout(() => (landing = null), 260);
    const same = items.length === d.rows.length && items.every((it, i) => rowOf(it.id) === d.rows[i]);
    if (e.type === "pointerup" && same && d.to !== d.from) {
      // The rows keep their drag transforms here, so the slide starts from where they are.
      reorder(d.from, d.to);
      await tick();
    }
    // Rows whose slot did not change glide back from wherever they are.
    d.rows.forEach((r) => {
      if (!r.style.transform) return;
      r.style.transition = "transform 220ms var(--ease-out)";
      r.style.transform = "";
    });
  }

  function reorder(from: number, to: number) {
    const [it] = items.splice(from, 1);
    items.splice(to, 0, it);
    said = `${it.text}, moved to ${to + 1} of ${items.length}`;
    onsave();
  }

  /** animate: slides a row from where it was on screen into its new slot, drag transform included. */
  function settle(node: HTMLElement, { from }: { from: DOMRect; to: DOMRect }) {
    node.style.transition = "none";
    node.style.transform = "";
    const to = node.getBoundingClientRect();
    const dy = from.top + from.height / 2 - (to.top + to.height / 2);
    const s = from.height / to.height;
    return {
      duration: byKey ? 0 : 220,
      easing: cubicOut,
      css: (t: number, u: number) => `transform: translateY(${u * dy}px) scale(${t + u * s})`,
    };
  }

  // Alt+Up and Alt+Down anywhere on a row, or the arrow keys on the grip.
  async function keys(e: KeyboardEvent, it: Item) {
    if ((e.target as Element).closest("input")) return;
    if (!e.altKey && !(e.target as Element).closest(".grip")) return;
    const by = e.key === "ArrowUp" ? -1 : e.key === "ArrowDown" ? 1 : 0;
    if (!by) return;
    e.preventDefault();
    const from = items.indexOf(it);
    const to = from + by;
    if (to < 0 || to >= items.length) return;
    const focused = document.activeElement as HTMLElement | null;
    byKey = true;
    reorder(from, to);
    await tick();
    byKey = false;
    if (focused && document.activeElement !== focused) focused.focus();
  }
</script>

<section class={bare ? "bare" : "card top"} data-tell="Your three main things; drag them into your order.">
  {#if !bare}<header>
    <h2>Top 3</h2>
    {#if items.length}
      <span class="count">{left ? `${left} to go` : "All done"}</span>
    {/if}
  </header>{/if}

  <ol bind:this={list}>
    {#each items as it, i (it.id)}
      <!-- svelte-ignore a11y_no_noninteractive_element_interactions (keys come from the buttons inside) -->
      <li
        data-id={it.id}
        class:done={it.done}
        class:dragging={dragId === it.id}
        class:landing={landing === it.id}
        class:pop={popped === it.id}
        onpointerdown={(e) => down(e, it)}
        onkeydown={(e) => keys(e, it)}
        animate:settle
        in:fly={{ y: 6, duration: 200 }}
        out:fade={{ duration: 120 }}
      >
        <button class="tick" aria-pressed={it.done} aria-label={it.done ? `Mark "${it.text}" not done` : `Mark "${it.text}" done`} onclick={(e) => toggle(it, e)}>
          <span class="num serif-i">{i + 1}</span>
          <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 8.4l2.6 2.6L12 5.4" /></svg>
        </button>

        {#if editing === it.id}
          <input data-prose data-at
            class="edit"
            bind:value={editText}
            use:focusOnMount
            onblur={() => commit(it)}
            onkeydown={(e) => {
              // preventDefault: else Enter's keypress lands on the refocused row and opens the edit again.
              if (e.key === "Enter") { e.preventDefault(); commit(it, true); }
              if (e.key === "Escape") { editing = null; tick().then(() => rowOf(it.id)?.querySelector<HTMLElement>(".text")?.focus()); }
            }}
            aria-label="Edit"
          />
        {:else}
          <button class="text" onclick={() => startEdit(it)}><span>{it.text}</span></button>
        {/if}

        <div class="tools">
          <button class="tool grip" aria-label="Drag to reorder, or press Alt and an arrow key">
            <svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="6" cy="4" r="1.1" /><circle cx="10" cy="4" r="1.1" /><circle cx="6" cy="8" r="1.1" /><circle cx="10" cy="8" r="1.1" /><circle cx="6" cy="12" r="1.1" /><circle cx="10" cy="12" r="1.1" /></svg>
          </button>
          <button class="tool remove" aria-label={`Delete "${it.text}"`} onclick={() => remove(it)}>
            <svg viewBox="0 0 16 16" aria-hidden="true"><path class="x" d="M5 5l6 6M11 5l-6 6" /></svg>
          </button>
        </div>
      </li>
    {/each}
  </ol>
  <span class="said" role="status">{said}</span>

  {#if bare}<!-- its card has the field -->
  {:else if items.length < 3}
    <form onsubmit={add}>
      <input class="field" data-prose data-at bind:value={draft} placeholder={items.length ? "Add another, then press Enter" : "What matters most today? Press Enter to add"} aria-label="Add to Top 3" />
    </form>
  {/if}
</section>

<style>
  .top { padding: 20px 22px 18px; }
  header { display: flex; align-items: baseline; justify-content: space-between; margin-bottom: 8px; }
  h2 { margin: 0; font-size: 17px; font-weight: 600; }
  .count { font-size: 12px; color: var(--ink-faint); font-variant-numeric: tabular-nums; }

  ol { list-style: none; margin: 0; padding: 0; }
  li {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 48px;
    padding: 4px 0;
    border-bottom: 1px solid var(--card-line);
    background: none;
    transition: box-shadow 200ms var(--ease-out);
  }
  li:last-child { border-bottom-color: transparent; }
  li.dragging, li.landing { z-index: 1; }
  li.dragging { background: var(--glass-solid); box-shadow: var(--shadow); border-radius: 10px; border-bottom-color: transparent; cursor: grabbing; }

  .tick {
    position: relative;
    flex: none;
    width: 28px; height: 28px;
    border-radius: 50%;
    display: grid; place-items: center;
    background: var(--hover);
    transition: background-color 200ms var(--ease-out), transform 160ms var(--ease-out);
  }
  .tick:active { transform: scale(0.9); }
  .num { font-size: 17px; line-height: 1; color: var(--ink-soft); transition: opacity 120ms var(--ease-out); }
  .tick svg {
    position: absolute; width: 16px; height: 16px;
    fill: none; stroke: var(--accent-ink); stroke-width: 2; stroke-linecap: round; stroke-linejoin: round;
    stroke-dasharray: 14; stroke-dashoffset: 14;
    transition: stroke-dashoffset 220ms var(--ease-out) 60ms;
  }
  .done .tick { background: var(--accent); }
  .done.pop .tick { animation: pop 280ms var(--ease-out); }
  .done .num { opacity: 0; }
  .done .tick svg { stroke-dashoffset: 0; }
  @keyframes pop { 40% { transform: scale(1.14); } }

  .text {
    flex: 1; min-width: 0;
    text-align: left; padding: 6px 0; overflow-wrap: anywhere;
    font-size: 14px; color: var(--ink);
    cursor: default;
    transition: color 200ms var(--ease-out);
  }
  /* The strike draws across from the left when ticked. A background, so it follows the text onto a second line. */
  .text span { background: linear-gradient(currentColor, currentColor) no-repeat 0 55% / 0 1.5px; transition: background-size 240ms var(--ease-out); }
  .done .text { color: var(--ink-faint); }
  .done .text span { background-size: 100% 1.5px; }

  .edit {
    flex: 1; min-width: 0;
    padding: 6px 8px; margin-left: -8px;
    border: 1px solid var(--card-line); border-radius: 10px;
    background: var(--hover);
    outline: none;
  }
  .edit:focus { border-color: var(--gold); }

  .tools { display: flex; gap: 2px; opacity: 0; transition: opacity 150ms var(--ease-out); }
  li:focus-within .tools, li.dragging .tools { opacity: 1; }
  @media (hover: hover) and (pointer: fine) {
    li:hover .tools { opacity: 1; }
    .tool:hover { background: var(--hover); color: var(--ink); }
  }
  .tool {
    width: 28px; height: 28px; border-radius: 8px;
    display: grid; place-items: center;
    color: var(--ink-faint);
    transition: background-color 150ms var(--ease-out), color 150ms var(--ease-out);
  }
  .tool svg { width: 16px; height: 16px; fill: currentColor; }
  .tool .x { fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; }
  .grip { cursor: grab; }
  .grip { touch-action: none; }
  .dragging .grip, .dragging .text { cursor: grabbing; }
  .said { position: absolute; width: 1px; height: 1px; overflow: hidden; clip-path: inset(50%); white-space: nowrap; }

  form { margin-top: 10px; }
  form input {
    width: 100%;
    padding: 11px 14px;
    outline: none;
    transition: box-shadow 150ms var(--ease-out);
  }
  form input::placeholder { color: var(--ink-faint); }
  form input:focus { box-shadow: 0 0 0 1px var(--gold); }
  /* A finger has no hover: Remove shows, a hold on the row drags it. */
  @media (max-width: 720px), (hover: none) {
    .tools { opacity: 1; }
    .grip { display: none; }
    .tool, .tick { position: relative; }
    .tool::after, .tick::after { content: ""; position: absolute; inset: -8px; }
    .text { min-height: 44px; }
  }
</style>

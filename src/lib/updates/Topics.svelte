<!-- What Updates tells about: the last card of the page. Closed it says what is on; open, every topic is a chip. A press turns one on or
     off, and it goes to its place in the other group. The ones that are on are dragged into their order (a finger holds first), or moved
     with Alt and an arrow. Under them stand the countries whose home news is shown, one to three, while News is on. The list lives here while one is held and is saved once, when it is let go. -->
<script lang="ts">
  import { tick } from "svelte";
  import { flip as glide } from "svelte/animate";
  import { holdFirst, keepStill } from "$lib/calendar/finger";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import { move } from "$lib/prefs-logic";
  import { prefs } from "$lib/prefs.svelte";
  import { follow, followCountry, setTopics } from "./updates.svelte";
  import { COUNTRIES, countriesSay, MOST_COUNTRIES } from "./countries";
  import { offOf, shortList, slotOf, topic } from "./topics";
  import { calm } from "./move";
  import Unfold from "$lib/ui/Unfold.svelte";

  let { open = $bindable(false), coming = [] }: { open?: boolean; /** topics and countries that are being made now */ coming?: string[] } = $props();
  const ICON: Record<string, string> = { news: "/updates", picture: "/photos", games: "/media/games", films: "/media/watch", books: "/media/read", phones: "/settings#phone" };
  const iconOf = (id: string) => ICON[id] ?? `/updates#${id}`;

  let live = $state<string[] | null>(null); // while a chip is held
  const on = $derived(live ?? prefs.topics);
  const all = $derived([...on, "", ...offOf(on)]); // "" is the line between the two groups
  const lands = $derived(prefs.newsCountries);
  const stuck = (id: string) => (lands.includes(id) ? lands.length === 1 : lands.length === MOST_COUNTRIES); // one at least, three at most

  let box = $state<HTMLElement>();
  let held = $state(""), dx = $state(0), dy = $state(0);
  let grab = { x: 0, y: 0 }, at = { x: 0, y: 0 }; // where in the chip it was taken, and where the pointer is, both from the corner of the list
  let moved = false; // a drag ends with a click: that one turns nothing off
  const chip = (id: string) => box?.querySelector<HTMLElement>(`[data-topic="${id}"]`);

  /** The held chip goes with the pointer, but not out of the list. */
  function stay() {
    const el = chip(held);
    if (!el || !box) return;
    dx = Math.min(Math.max(at.x - grab.x, 0), box.clientWidth - el.offsetWidth) - el.offsetLeft;
    dy = Math.min(Math.max(at.y - grab.y, 0), box.clientHeight - el.offsetHeight) - el.offsetTop;
  }
  function take(id: string, e: PointerEvent) {
    const el = chip(id), r = box!.getBoundingClientRect();
    if (!el) return;
    live = [...prefs.topics];
    held = id; moved = true;
    at = { x: e.clientX - r.left, y: e.clientY - r.top };
    grab = { x: at.x - el.offsetLeft, y: at.y - el.offsetTop };
    stay();
    addEventListener("pointermove", go);
    addEventListener("pointerup", drop);
    addEventListener("pointercancel", drop);
  }
  function go(e: PointerEvent) {
    if (!live || !box) return;
    const r = box.getBoundingClientRect(), from = live.indexOf(held);
    at = { x: e.clientX - r.left, y: e.clientY - r.top };
    stay();
    // the places in the layout, not on the screen: the others may be on their way
    const others = live.filter((id) => id !== held).map((id) => chip(id)!).map((c) => ({ left: c.offsetLeft, top: c.offsetTop, width: c.offsetWidth, height: c.offsetHeight }));
    const to = slotOf(others, at.x, at.y);
    if (to !== from) { live = move(live, from, to); tick().then(stay); }
  }
  function drop() {
    removeEventListener("pointermove", go);
    removeEventListener("pointerup", drop);
    removeEventListener("pointercancel", drop);
    const next = live;
    held = ""; dx = dy = 0; live = null;
    if (next && next.join() !== prefs.topics.join()) setTopics(next);
    setTimeout(() => { moved = false; });
  }
  function down(id: string, e: PointerEvent) {
    moved = false;
    if (e.button !== 0 || !on.includes(id)) return;
    if (e.pointerType === "touch") return holdFirst(e, () => take(id, e));
    // a mouse that moves drags, one that stands still presses
    const { clientX, clientY } = e;
    const away = (m: PointerEvent) => { if (Math.hypot(m.clientX - clientX, m.clientY - clientY) > 5) { off(); take(id, e); go(m); } };
    const off = () => { removeEventListener("pointermove", away); removeEventListener("pointerup", off); removeEventListener("pointercancel", off); };
    addEventListener("pointermove", away); addEventListener("pointerup", off); addEventListener("pointercancel", off);
  }
  function press(id: string) { if (!moved) follow(id); }
  function key(id: string, e: KeyboardEvent) {
    const by = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[e.key], i = on.indexOf(id);
    if (!e.altKey || !by || i < 0) return;
    e.preventDefault();
    if (on[i + by]) setTopics(move([...on], i, i + by));
    tick().then(() => chip(id)?.focus()); // a button that moves in the page lets go of the keyboard
  }
  $effect(() => keepStill(() => !!held));
  $effect(() => () => { removeEventListener("pointermove", go); removeEventListener("pointerup", drop); removeEventListener("pointercancel", drop); });
</script>

<section class="card" data-part="topics" data-box data-still data-tell="Choose what Updates tells you about, and in which order.">
  <button class="head" aria-expanded={open} aria-controls="up-topics" onclick={() => (open = !open)}>
    <span class="text"><b>Topics</b><span class="now">{shortList(prefs.topics)}</span></span>
    <span class="few" aria-hidden="true">{#each prefs.topics.slice(0, 7) as id (id)}<TabIcon of={iconOf(id)} />{/each}</span>
    <svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
  </button>
  <Unfold show {open} id="up-topics">
    <div class="in">
      <p class="hint">Press a topic to turn it on or off. Drag one that is on to change the order of the page.</p>
      <div class="chips" bind:this={box}>
        {#each all as id (id)}
          <div class="slot" class:line={!id} class:held={held === id && !!id} style:transform={held === id && id ? `translate(${dx}px, ${dy}px)` : null} data-topic={id || null} animate:glide={{ duration: calm() || held === id ? 0 : 260 }}>
            {#if id}
              {@const is = on.includes(id)}
              <button class="chip" aria-pressed={is} onpointerdown={(e) => down(id, e)} onclick={() => press(id)} onkeydown={(e) => key(id, e)}>
                <TabIcon of={iconOf(id)} />{topic(id)!.name}
                <svg class="mark" viewBox="0 0 16 16" aria-hidden="true"><path d={is ? "M3.8 8.4l2.8 2.8 5.6-6" : "M8 3.6v8.8M3.6 8h8.8"} /></svg>
              </button>
            {:else}<h3>{on.length === all.length - 1 ? "You follow all of them" : "More to follow"}</h3>{/if}
          </div>
        {/each}
      </div>
      {#if on.includes("news")}
        <h3 id="up-lands">News from</h3>
        <div class="chips lands" role="group" aria-labelledby="up-lands">
          {#each COUNTRIES as c (c.id)}
            {@const is = lands.includes(c.id)}
            <button class="chip" aria-pressed={is} aria-disabled={stuck(c.id)} data-country={c.id} onclick={() => followCountry(c.id)}>
              {c.label}<svg class="mark" viewBox="0 0 16 16" aria-hidden="true"><path d={is ? "M3.8 8.4l2.8 2.8 5.6-6" : "M8 3.6v8.8M3.6 8h8.8"} /></svg>
            </button>
          {/each}
        </div>
        <p class="hint lands-say" aria-live="polite">{countriesSay(lands)}</p>
      {/if}
      <p class="say" aria-live="polite">{coming.length ? `${shortList(coming)} ${coming.length > 1 ? "are" : "is"} being made now. It takes a minute or two.` : "Topics like Anime show two stories at most, and only big ones: something is out, a date, a prize or a record. Nothing comes twice."}</p>
    </div>
  </Unfold>
</section>

<style>
  .card { padding: 0; }
  .head { display: flex; align-items: center; gap: 18px; width: 100%; min-height: 72px; padding: 12px 22px; text-align: left; border-radius: var(--radius); }
  .text { flex: 1; min-width: 0; display: grid; gap: 2px; }
  .text b { font-size: 18px; letter-spacing: -0.01em; }
  .now { font-size: 14.5px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .few { flex: none; display: flex; gap: 10px; --ic: 21px; --ic-m: 0; --ic-lit: var(--updates); color: var(--ink-soft); }
  .chev { flex: none; width: 18px; height: 18px; fill: none; stroke: var(--ink-soft); stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 240ms var(--ease-out); }
  [aria-expanded="true"] .chev { transform: rotate(180deg); }
  .in { padding: 0 22px 20px; }
  .hint, .say { margin: 0; max-width: 72ch; font-size: 14px; line-height: 1.45; color: var(--ink-soft); }
  .say { margin-top: 16px; }
  .chips { position: relative; display: flex; flex-wrap: wrap; gap: 10px; margin-top: 14px; }
  .slot { position: relative; }
  .slot.line { flex: 1 0 100%; }
  .slot.held { z-index: 2; }
  #up-lands { margin-top: 24px; }
  .chips.lands { margin-top: 10px; }
  .lands .chip[aria-pressed="true"] { cursor: pointer; }
  .lands .chip[aria-disabled="true"] { cursor: default; }
  .lands .chip[aria-disabled="true"][aria-pressed="false"] { border-style: dashed; }
  .lands-say { margin-top: 10px; }
  h3 { margin: 10px 0 0; font-size: 14.5px; font-weight: 700; color: var(--ink-soft); }
  .chip {
    --ic: 20px; --ic-m: 0; display: flex; align-items: center; gap: 9px; min-height: 40px; padding: 6px 12px 6px 14px; border-radius: 999px; font-size: 15px; font-weight: 600; white-space: nowrap;
    border: 1px solid var(--card-line); color: var(--ink-soft); --ic-lit: var(--ink-soft); user-select: none; -webkit-user-select: none; -webkit-touch-callout: none;
    transition: background-color 180ms var(--ease-out), color 180ms var(--ease-out), border-color 180ms var(--ease-out), transform 120ms var(--ease-out), box-shadow 160ms var(--ease-out);
  }
  .chip[aria-pressed="true"] { background: color-mix(in oklab, var(--updates) 14%, transparent); border-color: color-mix(in oklab, var(--updates) 34%, transparent); color: var(--ink); --ic-lit: var(--updates); cursor: grab; }
  .chip:active { transform: scale(0.97); }
  .held .chip { background: color-mix(in oklab, var(--updates) 22%, var(--card)); box-shadow: 0 8px 22px rgb(0 0 0 / 0.2); transform: scale(1.03); cursor: grabbing; }
  .mark { flex: none; width: 15px; height: 15px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .chip[aria-pressed="true"] .mark { stroke: var(--updates); }
  @media (hover: hover) and (pointer: fine) { .head:hover .now { color: var(--ink); } .chip[aria-pressed="false"]:hover { background: var(--soft); color: var(--ink); } }
  @media (max-width: 720px) { .head { padding: 12px 16px; } .few { display: none; } .in { padding: 0 16px 16px; } .chips { gap: 8px; } .chip { min-height: 44px; } }
  @media (prefers-reduced-motion: reduce) { .chev, .chip { transition: none; } }
</style>

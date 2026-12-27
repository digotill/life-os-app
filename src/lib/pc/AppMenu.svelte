<!-- What one app can do: it opens beside the app's row, or at the mouse after a right click. Open has the focus, so Enter twice
     opens an app. After a press on the green version it offers the new version first.
     It lives on <body>, so the page's scroller does not cut it. A scroll, a press outside or Escape shuts it. -->
<script lang="ts">
  import { untrack } from "svelte";
  import { room } from "$lib/pc/activity-logic";
  import { portal } from "$lib/media/portal";
  import { onBack } from "$lib/ui/back";
  import { pop } from "$lib/ui/pop";
  import AppIcon from "./AppIcon.svelte";
  import { about, type Mark, type Row } from "./app-rows";
  import { note, question, type Update } from "./apps-logic";
  import { whatIs } from "./what";

  let { a, at, point, offer, web, fresh, full, wait, windowless, going, told, onact, onmark, onupdate, onhold, onwindows, onclose }: {
    a: Row; /** the row it belongs to */ at: HTMLElement; /** where the mouse was */ point?: { x: number; y: number }; /** the new version first */ offer?: boolean; web: boolean; /** its new version */ fresh?: Update; /** the versions are being looked for, or a hold is on its way */ full: boolean; /** the same, or an update is on its way: Update stands in line then */ wait: boolean;
    /** it has no window that Windows could open at sign-in */ windowless: boolean; /** Windows uninstalls it now */ going: boolean;
    told: { text: string; bad?: boolean; there?: boolean } | null;
    onact: (command: "app_open" | "app_uninstall", text: string) => void; onmark: (what: Mark) => void; onupdate: () => void; onhold: (on: boolean) => void; onwindows: () => void; onclose: () => void;
  } = $props();
  const tile = untrack(() => at), from = untrack(() => point); // the page forgets them as soon as the pop-up closes
  const row = tile.closest(".row") ?? tile;
  const known = $derived(whatIs(a.name, a.publisher));
  let box = $state<HTMLElement>();
  let asks = $state(false); // the question before an uninstall
  let news = $state(untrack(() => !!offer));

  let stood = 0;
  /** Under the row or the mouse, or over it when there is more room, and never out of the window. */
  function place(node: HTMLElement) {
    const go = () => {
      const t = row.getBoundingClientRect(), r = from ? new DOMRect(from.x, from.y) : new DOMRect(t.x, t.y, Math.min(t.width, 340), t.height), w = node.offsetWidth, h = node.offsetHeight, up = r.bottom + h + 14 > innerHeight && r.top > innerHeight - r.bottom;
      const x = Math.max(8, Math.min(from ? r.left : r.left + r.width / 2 - w / 2, innerWidth - w - 8)), y = Math.max(8, Math.min(up ? r.top - h - 4 : r.bottom + 4, innerHeight - h - 8));
      stood = t.top;
      node.style.translate = `${Math.round(x)}px ${Math.round(y)}px`;
      node.style.transformOrigin = `${r.left + r.width / 2 - x}px ${up ? "100%" : "0"}`;
    };
    go();
    const ro = new ResizeObserver(go); // the question is taller than the buttons
    ro.observe(node);
    return { destroy: () => ro.disconnect() };
  }
  const shut = (back: boolean) => { onclose(); if (back) tile.focus({ preventScroll: true }); };
  $effect(() => onBack(() => shut(true)));
  $effect(() => { asks; news; (box?.querySelector<HTMLElement>("[data-first]") ?? box)?.focus({ preventScroll: true }); });
  function key(e: KeyboardEvent) {
    if (e.key === "Escape") { e.stopPropagation(); if (asks) asks = false; else shut(true); return; }
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key], all = [...(box?.querySelectorAll<HTMLElement>("button:not(:disabled)") ?? [])];
    if (!step || !all.length) return;
    e.preventDefault(); e.stopPropagation();
    all[(all.indexOf(document.activeElement as HTMLElement) + step + all.length) % all.length].focus();
  }
  const outside = (e: PointerEvent) => { const t = e.target as Node; if (!box?.contains(t) && !tile.contains(t)) shut(false); };
</script>

<svelte:window onpointerdown={outside} onresize={() => shut(false)} onscrollcapture={() => { if (Math.abs(row.getBoundingClientRect().top - stood) > 2) shut(false); }} />

<div class="menu float" role="dialog" aria-label={a.name} tabindex="-1" bind:this={box} use:portal use:place transition:pop|global onkeydown={key}
  onfocusout={(e) => { const to = e.relatedTarget as Node | null; if (to && !box?.contains(to) && to !== tile) shut(false); }}>
  <div class="head">
    <AppIcon id={a.id} name={a.name} icon={a.icon} tool={a.tool} px={44} />
    <div><b>{a.name}</b>{#if known}<span>{known.line}</span>{/if}<span>{[a.size ? room(a.size) : "", about(a)].filter(Boolean).join(" · ")}</span></div>
  </div>
  {#if web}<p>Opening and uninstalling work on the laptop.</p>
  {:else if going}<p class="told" role="status">Uninstalling. This can take a minute.</p>
  {:else if asks}
    <p><b>Uninstall {a.name}?</b> {question(a)}</p>
    <div class="two"><button class="btn" data-first onclick={() => (asks = false)}>Keep it</button><button class="btn pri" onclick={() => { asks = false; onact("app_uninstall", a.kind === "app" ? "Its uninstaller is open." : "Epic is open."); }}>Yes, uninstall</button></div>
  {:else if news && fresh}
    <p><b>Version {fresh.available} is out.</b> You have {fresh.version}. {note(fresh)}</p>
    <div class="two"><button class="btn" aria-label="Hold {a.name} back" disabled={wait} onclick={() => onhold(true)}>Hold back</button><button class="btn pri" data-first aria-label="Update {a.name}" disabled={full || fresh.running} onclick={onupdate}>{fresh.ok === false ? "Try again" : "Update"}</button></div>
  {:else}
    {#if told}<p class="told" class:bad={told.bad} role="status">{told.text}</p>{#if told.there}<button class="li" onclick={onwindows}>Open Windows' own list</button>{/if}{/if}
    {#if a.gone}<button class="li" data-first aria-label="Take {a.name} off the list" onclick={() => onmark("out")}>Take it off the list</button>
    {:else if a.hidden}<button class="li" data-first aria-label="Show {a.name} again" onclick={() => onmark("show")}>Show again</button>
    {:else}
      {#if a.open}<button class="li go" data-first aria-label={a.tool ? `Open ${a.name} in Terminal` : `Open ${a.name}`} onclick={() => onact("app_open", a.tool ? "Opening a terminal" : "Opening")}>{a.tool ? "Open in Terminal" : "Open"}</button>{/if}
      {#if fresh?.held}<button class="li" aria-label="Let {a.name} update" disabled={wait} onclick={() => onhold(false)}>Let it update again</button>
      {:else if fresh}<button class="li" onclick={() => (news = true)}>New version {fresh.available}</button>{/if}
      {#if !a.tool && a.kind !== "other"}<button class="li" onclick={() => onmark(a.game ? "not-game" : "game")}>{a.game ? "Not a game" : "This is a game"}</button>{/if}
      {#if a.kind !== "other"}<button class="li" onclick={() => onmark("hide")}>Hide</button>{/if}
      {#if a.uninstall}<button class="li off" aria-label="Uninstall {a.name}" onclick={() => (asks = true)}>Uninstall</button>{/if}
      {#if windowless}<p class="still">It has no window, so Windows cannot start it at sign-in.</p>{/if}
    {/if}
  {/if}
</div>

<style>
  .menu { position: fixed; top: 0; left: 0; z-index: 90; width: min(290px, calc(100vw - 16px)); padding: 8px; border-radius: 20px; outline: none; }
  .head { display: flex; align-items: center; gap: 12px; padding: 8px 8px 10px; }
  .head div { min-width: 0; display: grid; gap: 1px; }
  .head b { font-size: 15.5px; overflow-wrap: anywhere; }
  .head span { font-size: 13px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .li { display: flex; align-items: center; width: 100%; min-height: 40px; padding: 6px 12px; border-radius: 12px; text-align: left; font-size: 14.5px; font-weight: 600; color: var(--ink); overflow-wrap: anywhere; }
  .li:disabled { color: var(--ink-soft); cursor: default; }
  .li:focus-visible { outline-offset: -2px; }
  .off { color: var(--bad); }
  @media (hover: hover) and (pointer: fine) { .li:not(:disabled):hover { background: var(--hover); } }
  p { margin: 0; padding: 4px 12px 12px; font-size: 14px; line-height: 1.45; color: var(--ink-soft); overflow-wrap: anywhere; }
  p b { color: var(--ink); }
  .told { padding-block: 0 8px; font-weight: 600; }
  .told.bad { color: var(--bad); }
  .still { padding-block: 6px 8px; font-size: 13px; }
  .two { display: flex; flex-wrap: wrap; gap: 8px; padding: 0 8px 8px; }
  .two .btn { flex: 1; }
  @media (max-width: 720px) { .li { min-height: 44px; } }
</style>

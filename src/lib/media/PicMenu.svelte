<!-- The menu of a picture: a right click on its tile, or the menu key. -->
<script module lang="ts">
  export type Act = { label: string; run: () => unknown; /** asked twice */ sure?: boolean };
  export type Menu = { x: number; y: number; label: string; acts: Act[]; /** lines over the choices, only to read */ head?: string[] };
  /** The menu for a right click, or for the menu key on a tile: that one says no place. A finger that holds picks, so it gets none, but where `held` says that a hold is free. */
  export function menuAt(e: MouseEvent, label: string, acts: Act[], held = false, head?: string[]): Menu | undefined {
    if (!held && (e as PointerEvent).pointerType === "touch") return;
    e.preventDefault();
    const r = (e.currentTarget as HTMLElement).getBoundingClientRect(), key = !e.clientX && !e.clientY;
    return { x: key ? r.left + 12 : e.clientX, y: key ? r.top + 12 : e.clientY, label, acts, head };
  }
</script>

<script lang="ts">
  import { portal } from "./portal";
  import { onBack } from "$lib/ui/back";
  import { pop } from "$lib/ui/pop";
  import "$lib/ui/menu.css";

  let { x, y, acts, label, head, onclose }: Menu & { onclose: () => void } = $props();
  let el = $state<HTMLElement>();
  let asked = $state("");
  const back = document.activeElement as HTMLElement | null;
  $effect(() => onBack(() => shut()));

  function place(node: HTMLElement) { // inside the window, and grown from the pointer
    const left = Math.max(8, Math.min(x, innerWidth - node.offsetWidth - 8)), top = y + node.offsetHeight + 8 > innerHeight ? Math.max(8, y - node.offsetHeight) : y;
    Object.assign(node.style, { left: `${left}px`, top: `${top}px`, transformOrigin: `${x - left}px ${top < y ? "100%" : "0"}` });
    node.querySelector("button")?.focus({ preventScroll: true });
  }
  function shut() { onclose(); back?.focus({ preventScroll: true }); }
  function press(a: Act) {
    if (a.sure && asked !== a.label) return void (asked = a.label);
    shut();
    a.run();
  }
  function key(e: KeyboardEvent) {
    const all = [...el!.querySelectorAll("button")], at = all.indexOf(document.activeElement as HTMLButtonElement);
    const to = { ArrowDown: at + 1, ArrowUp: at - 1, Home: 0, End: all.length - 1 }[e.key];
    if (to !== undefined) all[(to + all.length) % all.length].focus();
    else if (e.key === "Escape" || e.key === "Tab") shut();
    else return;
    e.preventDefault();
    e.stopPropagation();
  }
</script>

<svelte:window onpointerdowncapture={(e) => { if (!el?.contains(e.target as Node)) onclose(); }} onblur={onclose} onresize={onclose} onwheelcapture={(e) => { if (!el?.contains(e.target as Node)) onclose(); }} />

<div bind:this={el} use:portal use:place class="selmenu float" role="menu" tabindex="-1" aria-label={label} onkeydown={key} transition:pop|global>
  {#if head}<p class="head">{#each head as line, i (i)}<span>{line}</span>{/each}</p>{/if}
  {#each acts as a, i (i)}
    <button class="opt" role="menuitem" onclick={() => press(a)} onpointermove={(e) => e.currentTarget.focus({ preventScroll: true })}>{asked === a.label ? "Sure?" : a.label}</button>
  {/each}
</div>

<style>
  .selmenu { min-width: 180px; max-height: calc(100dvh - 16px); scrollbar-width: none; }
  .head { display: grid; max-width: 260px; margin: 0; padding: 8px 12px 6px; font-size: 13px; line-height: 1.35; color: var(--ink-soft); overflow-wrap: anywhere; }
  .head span:first-child { font-size: 14.5px; font-weight: 650; color: var(--ink); }
  .opt { width: 100%; text-align: left; }
  .opt:focus { background: var(--hover); }
</style>

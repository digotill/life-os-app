<!-- Type or pick: the app's own <datalist>. The page keeps its own input, with its own look and binding, and marks it
     data-combo="id"; this draws the list under whichever of them has the focus. A value that is not listed is fine. -->
<script lang="ts">
  import { tick } from "svelte";
  import { portal } from "$lib/media/portal";
  import { comboMatches } from "./combo";
  import "./menu.css";
  import { pop } from "./pop";
  import { keyboardMoves } from "./touch";

  let { id, options }: { id: string; options: readonly string[] } = $props();

  let field = $state<HTMLInputElement | null>(null); // the input the list is open for
  let typed = $state("");
  let at = $state(-1); // nothing is highlighted until an arrow is pressed, so Enter keeps what was typed
  let list = $state<HTMLElement>();
  const shown = $derived(field ? comboMatches(options, typed) : []);

  const mine = (t: EventTarget | null) => (t instanceof HTMLInputElement && t.dataset.combo === id && !t.disabled && !t.readOnly ? t : null);
  function show(el: HTMLInputElement, q = "") { field = el; typed = q; at = -1; }
  const hide = () => (field = null);
  function pick(v: string) {
    const el = field!;
    el.value = v;
    el.dispatchEvent(new Event("input", { bubbles: true })); // the page's bind:value hears it
    hide();
  }
  function input(e: Event) {
    const el = mine(e.target);
    if (el && document.activeElement === el) show(el, el.value);
  }
  function key(e: KeyboardEvent) {
    const el = mine(e.target);
    if (!el) return;
    const k = e.key, open = field === el && shown.length > 0;
    const step = k === "ArrowDown" ? 1 : k === "ArrowUp" ? -1 : 0;
    if (step) {
      if (!open) show(el);
      else at = at < 0 && step < 0 ? shown.length - 1 : (at + step + shown.length) % shown.length;
      tick().then(() => list?.querySelector(".at")?.scrollIntoView({ block: "nearest" }));
    } else if (!open) return;
    else if (k === "Enter" && at >= 0) pick(shown[at]);
    else if (k === "Escape") hide();
    else {
      if (k === "Tab" && at >= 0) pick(shown[at]);
      else if (k === "Tab" || k === "Enter") hide(); // Enter goes on to the form
      return;
    }
    e.preventDefault();
    e.stopPropagation();
  }
  let fit = () => {}; // place the open list again
  const moved = () => (keyboardMoves() ? fit() : hide());
  // Under the input, or above it when the list would run off the window.
  function place(node: HTMLElement, _count: number) {
    const set = () => {
      if (!field) return;
      const r = field.getBoundingClientRect(), under = innerHeight - r.bottom - 20, over = r.top - 20;
      node.style.maxHeight = "";
      const up = node.offsetHeight > under && over > under;
      const h = Math.min(node.offsetHeight, 320, up ? over : under);
      node.style.maxHeight = `${h}px`;
      node.style.minWidth = `${r.width}px`;
      node.style.left = `${Math.max(8, Math.min(r.left, innerWidth - node.offsetWidth - 8))}px`;
      node.style.top = `${up ? r.top - 6 - h : r.bottom + 6}px`;
      node.style.transformOrigin = `24px ${up ? "100%" : "0"}`;
    };
    set();
    fit = set;
    return { update: set };
  }
</script>

<svelte:window
  onfocusout={(e) => e.target === field && hide()}
  onclick={(e) => { const el = mine(e.target); if (el && field !== el) show(el); }}
  oninputcapture={input}
  onkeydowncapture={key}
  onresize={moved}
  onscrollcapture={(e) => field && e.target !== list && moved()}
/>

{#if field && shown.length}
  <!-- The press must not take the focus from the input. -->
  <div bind:this={list} use:portal use:place={shown.length} class="selmenu float" transition:pop role="listbox" tabindex="-1" aria-label={field.getAttribute("aria-label")} onpointerdown={(e) => e.preventDefault()}>
    {#each shown as o, i (o)}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <div class="opt" class:on={o === field.value} class:at={i === at} role="option" tabindex="-1" aria-selected={o === field.value} data-value={o} onpointermove={() => (at = i)} onclick={() => pick(o)}>
        <span class="txt">{o}</span>
      </div>
    {/each}
  </div>
{/if}

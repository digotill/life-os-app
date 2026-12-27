<!-- `@` in a note, a to-do or the journal: the names of people.md, right under the letters. A field asks for it with `data-at`.
     The layout has the one copy. Same list as Combo; the text stays plain, so `@Mum` is only `@Mum` in the file. -->
<script lang="ts">
  import { tick } from "svelte";
  import { portal } from "$lib/media/portal";
  import { boxOf, sidesOf } from "$lib/shell/half-place";
  import { keyboardMoves } from "$lib/ui/touch";
  import "$lib/ui/menu.css";
  import { pop } from "$lib/ui/pop";
  import { typedAt, whoFits } from "./at";
  import { people } from "./life";

  type Field = HTMLTextAreaElement | HTMLInputElement;
  let names = $state<string[]>([]);
  let field = $state<Field | null>(null); // where a name is typed now
  let from = $state(0); // its `@`
  let q = $state("");
  let at = $state(0);
  let shut = -1; // the `@` that was picked for or closed: its list stays away
  let list = $state<HTMLElement>();
  const fit = $derived(field ? whoFits(names, q) : { names: [], whole: false });

  const mine = (t: EventTarget | null) => ((t instanceof HTMLTextAreaElement || t instanceof HTMLInputElement) && "at" in t.dataset ? t : null);
  const hide = () => (field = null);

  function input(e: Event) {
    const el = mine(e.target), caret = el?.selectionStart ?? null;
    if (!el || caret === null || caret !== el.selectionEnd || document.activeElement !== el) return;
    const now = typedAt(el.value.slice(0, caret));
    if (now?.at !== shut) shut = -1;
    if (!now || now.at === shut) return hide();
    if (field !== el || from !== now.at) people().then((all) => (names = [...new Set(all.map((p) => p.name))])).catch(() => (names = [])); // read anew for each `@`
    [field, from, q] = [el, now.at, now.q];
    at = whoFits(names, q).whole ? -1 : 0;
    fresh();
  }
  /** One edit that Ctrl+Z takes back. */
  function pick(name: string) {
    const el = field!, end = el.selectionStart!, next = el.value[end] ?? "";
    shut = from;
    hide();
    el.setSelectionRange(from, end);
    document.execCommand("insertText", false, `@${name}${/[\s.,;:!?)]/.test(next) ? "" : " "}`);
  }
  function key(e: KeyboardEvent) {
    if (!field || e.target !== field || !fit.names.length || e.isComposing) return;
    const n = fit.names.length, step = e.key === "ArrowDown" ? 1 : e.key === "ArrowUp" ? -1 : 0;
    if (step) {
      at = at < 0 ? (step > 0 ? 0 : n - 1) : (at + step + n) % n;
      tick().then(() => list?.querySelector(".at")?.scrollIntoView({ block: "nearest" }));
    } else if ((e.key === "Enter" || e.key === "Tab") && at >= 0 && !e.shiftKey) pick(fit.names[at]);
    else if (e.key === "Escape") { shut = from; hide(); }
    else { if (/^(Arrow|Home|End|Page)/.test(e.key)) hide(); return; }
    e.preventDefault();
    e.stopPropagation();
  }

  const LOOK = ["fontFamily", "fontSize", "fontWeight", "fontStyle", "fontSizeAdjust", "letterSpacing", "wordSpacing", "lineHeight", "textIndent", "padding", "borderWidth", "borderStyle", "boxSizing", "tabSize"] as const;
  /** Where the `@` stands on the screen. A field does not tell, so a hidden copy with the same look and words does. */
  function spot(el: Field) {
    const copy = document.createElement("div"), mark = document.createElement("span"), look = getComputedStyle(el), box = boxOf(el), long = el instanceof HTMLTextAreaElement, z = box.width / el.offsetWidth || 1; // a half of the window shows its fields smaller
    for (const k of LOOK) copy.style[k] = look[k];
    Object.assign(copy.style, { position: "fixed", left: "0", top: "0", visibility: "hidden", width: `${long ? el.clientWidth : el.offsetWidth}px`, whiteSpace: long ? "pre-wrap" : "pre", overflowWrap: "break-word" });
    mark.textContent = "@";
    copy.append(el.value.slice(0, from), mark);
    document.body.append(copy);
    const m = mark.getBoundingClientRect();
    copy.remove();
    const top = long ? box.top + (m.top - el.scrollTop) * z : box.top;
    return { left: box.left + (m.left - el.scrollLeft) * z, top, bottom: long ? top + m.height * z : box.bottom };
  }
  let fresh = () => {};
  function place(node: HTMLElement, _: unknown) {
    const set = () => {
      if (!field) return;
      const r = spot(field), side = sidesOf(field), h = node.offsetHeight, up = r.bottom + 6 + h > (visualViewport?.height ?? innerHeight) - 8 && r.top - 6 - h > 8;
      node.style.left = `${Math.max(side.left + 8, Math.min(r.left - 12, side.right - node.offsetWidth - 8))}px`;
      node.style.top = `${up ? r.top - 6 - h : r.bottom + 6}px`;
      node.style.transformOrigin = `24px ${up ? "100%" : "0"}`;
    };
    set();
    fresh = set;
    return { update: set, destroy: () => (fresh = () => {}) };
  }
  const moved = () => (keyboardMoves() ? fresh() : hide());
</script>

<svelte:window
  oninputcapture={input}
  onkeydowncapture={key}
  onpointerdown={(e) => field && !list?.contains(e.target as Node) && hide()}
  onfocusout={(e) => { if (e.target === field) hide(); if (mine(e.target)) shut = -1; }}
  onresize={() => field && moved()}
  onscrollcapture={(e) => field && e.target !== list && e.target !== field && moved()}
/>

{#if field && fit.names.length}
  <!-- The press must not take the focus from the field. -->
  <div bind:this={list} use:portal use:place={fit.names} class="selmenu float" transition:pop role="listbox" tabindex="-1" aria-label="People" onpointerdown={(e) => e.preventDefault()}>
    {#each fit.names as n, i (n)}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <div class="opt" class:at={i === at} role="option" tabindex="-1" aria-selected={i === at} onpointermove={() => (at = i)} onclick={() => pick(n)}><span class="txt">{n}</span></div>
    {/each}
  </div>
{/if}

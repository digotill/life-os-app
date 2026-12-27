<!-- A pill that opens a floating list: the app's own <select>. Use it like one: bind:value, options of "text" or { value, label }.
     The list lives on <body> (portal) so no card or scroll box clips it, and opens upward near the bottom of the window.
     Size and colour: class="sm", and --sel-bg on any parent. -->
<script lang="ts">
  import { tick } from "svelte";
  import { portal } from "$lib/media/portal";
  import "./menu.css";
  import { pop } from "./pop";
  import { onBack } from "./back";
  import { keyboardMoves } from "./touch";
  import { lidOf } from "$lib/shell/half-place";

  type Opt = string | { value: string; label: string };
  let { value = $bindable(""), options, label, onchange, class: cls = "" }: {
    value?: string; options: readonly Opt[]; label: string; onchange?: (v: string) => void; class?: string;
  } = $props();

  const opts = $derived(options.map((o) => (typeof o === "string" ? { value: o, label: o } : o)));
  const shown = $derived(opts.find((o) => o.value === value)?.label ?? value);
  const uid = $props.id();
  let open = $state(false);
  let at = $state(0);
  let btn = $state<HTMLButtonElement>();
  let list = $state<HTMLElement>();
  let typed = "";
  let typedAt = 0;

  async function show(i = opts.findIndex((o) => o.value === value)) {
    at = Math.max(0, i);
    open = true;
    await tick();
    list?.focus();
    list?.querySelector(".on")?.scrollIntoView({ block: "nearest" });
  }
  function hide(back = true) { open = false; if (back) btn?.focus({ preventScroll: true }); }
  // The page moved under the open list: it closes, or is placed again when only the phone's keyboard came.
  let stood = 0; // where the button was when the list was placed
  function moved(back: boolean) {
    if (!open || !btn || (back && Math.abs(btn.getBoundingClientRect().top - stood) < 2)) return;
    if (list && keyboardMoves()) place(list); else hide(back);
  }
  $effect(() => (open ? onBack(() => hide()) : undefined));
  function pick(i: number) {
    const o = opts[i];
    if (!o) return;
    if (o.value !== value) { value = o.value; onchange?.(o.value); }
    hide();
  }
  // Below the button, or above it when the list would run off the window and there is more room.
  function place(node: HTMLElement) {
    node.style.maxHeight = "";
    const r = btn!.getBoundingClientRect(), under = innerHeight - r.bottom - 14, over = r.top - 6 - lidOf(btn!);
    stood = r.top;
    const up = node.offsetHeight > under && over > under;
    const h = Math.min(node.offsetHeight, up ? over : under);
    node.style.left = `${Math.max(8, Math.min(r.left, innerWidth - node.offsetWidth - 8))}px`;
    node.style.top = `${up ? r.top - 6 - h : r.bottom + 6}px`;
    node.style.minWidth = `${r.width}px`;
    node.style.maxHeight = `${h}px`;
    node.style.transformOrigin = `${Math.min(24, r.width / 2)}px ${up ? "100%" : "0"}`;
  }
  function move(i: number) {
    at = (i + opts.length) % opts.length;
    tick().then(() => list?.querySelector(".at")?.scrollIntoView({ block: "nearest" }));
  }
  function key(e: KeyboardEvent) {
    const k = e.key;
    if (k === "Tab") { hide(false); return; }
    e.stopPropagation(); // Escape and arrows belong to the list, not to the page behind it
    if (k === "Escape") hide();
    else if (k === "ArrowDown") move(at + 1);
    else if (k === "ArrowUp") move(at - 1);
    else if (k === "Home") move(0);
    else if (k === "End") move(opts.length - 1);
    else if (k === "Enter" || k === " ") pick(at);
    else if (k.length === 1 && !e.ctrlKey && !e.metaKey && !e.altKey) {
      const now = Date.now();
      typed = now - typedAt > 700 ? k.toLowerCase() : typed + k.toLowerCase();
      typedAt = now;
      // One letter pressed again and again walks the matches; a longer word searches from the current item.
      const rep = typed.length > 1 && [...typed].every((c) => c === typed[0]);
      const q = rep ? typed[0] : typed;
      const from = typed.length > 1 && !rep ? at : at + 1;
      for (let n = 0; n < opts.length; n++) {
        const i = (from + n) % opts.length;
        if (opts[i].label.toLowerCase().startsWith(q)) { move(i); break; }
      }
    } else return;
    e.preventDefault();
  }
  function bkey(e: KeyboardEvent) {
    if (["ArrowDown", "ArrowUp", "Enter", " "].includes(e.key)) { e.preventDefault(); show(); }
  }
  function outside(e: PointerEvent) {
    const t = e.target as Node;
    if (open && !list?.contains(t) && !btn?.contains(t)) hide(false);
  }
</script>

<svelte:window onpointerdown={outside} onresize={() => moved(false)} onscrollcapture={(e) => e.target !== list && moved(true)} />

<button
  bind:this={btn}
  type="button"
  class="sel {cls}"
  class:open
  aria-haspopup="listbox"
  aria-expanded={open}
  aria-label={label}
  onclick={() => (open ? hide(false) : show())}
  onkeydown={bkey}
>
  <span class="txt">{shown}</span>
  <svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6.5l4 4 4-4" /></svg>
</button>

{#if open}
  <div
    bind:this={list}
    use:portal
    use:place
    class="selmenu float"
    transition:pop
    role="listbox"
    tabindex="-1"
    aria-label={label}
    aria-activedescendant="{uid}-{at}"
    onkeydown={key}
    onfocusout={(e) => { if (!list?.contains(e.relatedTarget as Node) && e.relatedTarget !== btn) hide(false); }}
  >
    {#each opts as o, i (o.value)}
      <!-- svelte-ignore a11y_click_events_have_key_events -->
      <div
        id="{uid}-{i}"
        role="option"
        class="opt"
        class:on={o.value === value}
        class:at={i === at}
        aria-selected={o.value === value}
        data-value={o.value}
        tabindex="-1"
        onpointermove={() => (at = i)}
        onclick={() => pick(i)}
      >
        <span class="txt">{o.label}</span>
        {#if o.value === value}<svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg>{/if}
      </div>
    {/each}
  </div>
{/if}

<style>
  .sel {
    display: inline-flex; align-items: center; justify-content: space-between; gap: 8px;
    min-height: 36px; max-width: 100%; padding: 6px 12px 6px 14px;
    border-radius: 999px; background: var(--sel-bg, var(--hover)); color: var(--ink);
    font-size: 14px; font-weight: 600; text-align: left;
    transition: transform 120ms var(--ease-out), background-color 150ms var(--ease-out);
  }
  .sel:active { transform: scale(0.97); }
  .sel.sm { min-height: 28px; padding: 2px 9px 2px 12px; font-size: 12.5px; color: var(--ink-soft); }
  @media (max-width: 720px) { .sel, .sel.sm { min-height: 44px; } }
  .txt { min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .sel svg { flex: none; width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; transition: transform 160ms var(--ease-out); }
  .sel.open svg { transform: rotate(180deg); }
  @media (hover: hover) and (pointer: fine) { .sel:hover { background: color-mix(in oklab, var(--accent) 16%, var(--sel-bg, var(--hover))); } }
</style>

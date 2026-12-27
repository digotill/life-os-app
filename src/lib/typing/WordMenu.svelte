<!-- The right-click menu of the app, in place of the browser's own. In a field: what the word under the pointer should be, "Add to
     your words", Undo, Cut, Copy, Paste and Select all. On other text: Copy, when some is picked. A page that has a menu of its own
     at that spot (`preventDefault`) keeps it. The field keeps the focus while the menu is open, so nothing saves or closes under it.
     The layout has the one copy, before watchTyping(): its keys come first. -->
<script lang="ts">
  import { portal } from "$lib/media/portal";
  import { pop } from "$lib/ui/pop";
  import { onPhone } from "$lib/phone";
  import { boxOf, spotOf } from "$lib/shell/half-place";
  import { undo } from "$lib/undo.svelte";
  import "$lib/ui/menu.css";
  import { wordAt } from "./autocorrect";
  import { addMine, suggest } from "./spelling";
  import { put, type Field } from "./watch";

  type Act = { label: string; run: () => unknown; icon?: keyof typeof ICONS; keys?: string; off?: boolean; fix?: boolean };
  /** Lines on a grid of 24, like the icons of the pages. */
  const ICONS = {
    add: "M12 5.2Q11.9 12 12 18.8M5.2 12Q12 11.9 18.8 12",
    undo: "M8.6 5.4Q6.3 7.4 4.3 9.6Q6.3 11.9 8.8 13.8M4.8 9.6Q9.6 9.4 14.2 9.6C17.6 9.8 19.8 12 19.8 14.7C19.8 17.6 17.6 19.4 14.4 19.4Q12.6 19.5 11 19.4",
    cut: "M6.4 15.2C7.7 15.2 8.7 16.2 8.7 17.5C8.7 18.8 7.7 19.8 6.4 19.8C5.1 19.8 4.1 18.8 4.1 17.5C4.1 16.2 5.1 15.2 6.4 15.2zM17.6 15.2C18.9 15.2 19.9 16.2 19.9 17.5C19.9 18.8 18.9 19.8 17.6 19.8C16.3 19.8 15.3 18.8 15.3 17.5C15.3 16.2 16.3 15.2 17.6 15.2zM7.8 15.6Q12.2 9.9 16.4 4.2M16.2 15.6Q11.8 9.9 7.6 4.2",
    copy: "M10.6 8.6Q14.4 8.4 18.2 8.6C19.4 8.6 20.2 9.4 20.2 10.6Q20.4 14.4 20.2 18.2C20.2 19.4 19.4 20.2 18.2 20.2Q14.4 20.4 10.6 20.2C9.4 20.2 8.6 19.4 8.6 18.2Q8.4 14.4 8.6 10.6C8.6 9.4 9.4 8.6 10.6 8.6zM15.4 5.6C15.3 4.5 14.6 3.8 13.4 3.8Q9.6 3.6 5.8 3.8C4.6 3.8 3.8 4.6 3.8 5.8Q3.6 9.6 3.8 13.4C3.8 14.6 4.5 15.3 5.6 15.4",
    paste: "M8.4 5Q7.4 4.9 6.6 5C5.4 5 4.6 5.8 4.6 7Q4.4 13 4.6 18.6C4.6 19.8 5.4 20.6 6.6 20.6Q12 20.8 17.4 20.6C18.6 20.6 19.4 19.8 19.4 18.6Q19.6 13 19.4 7C19.4 5.8 18.6 5 17.4 5Q16.6 4.9 15.6 5M9.8 3.2Q12 3.1 14.2 3.2C15 3.2 15.5 3.7 15.5 4.5Q15.6 5.2 15.5 5.8C15.5 6.6 15 7.1 14.2 7.1Q12 7.2 9.8 7.1C9 7.1 8.5 6.6 8.5 5.8Q8.4 5.2 8.5 4.5C8.5 3.7 9 3.2 9.8 3.2z",
    all: "M4 8.4Q3.9 7.2 4 6C4 4.8 4.8 4 6 4Q7.2 3.9 8.4 4M15.6 4Q16.8 3.9 18 4C19.2 4 20 4.8 20 6Q20.1 7.2 20 8.4M20 15.6Q20.1 16.8 20 18C20 19.2 19.2 20 18 20Q16.8 20.1 15.6 20M8.4 20Q7.2 20.1 6 20C4.8 20 4 19.2 4 18Q3.9 16.8 4 15.6M8.4 10Q12 9.9 15.6 10M8.4 14Q11 13.9 13.4 14",
  };
  const TEXT = "textarea, [contenteditable='true'], input:not([type=checkbox], [type=radio], [type=range], [type=button], [type=submit], [type=file], [type=color])";
  /** Fields without words: code, dates, numbers, keys and names that are typed as they are. */
  const BARE = "[data-plain], [data-date], [spellcheck=false], [inputmode=decimal], [inputmode=numeric], input:not([type=text], [type=search], :not([type]))";

  let menu = $state.raw<{ x: number; y: number; acts: Act[] } | null>(null);
  let at = $state(-1); // the lit row
  let asked = 0; // a newer press, or a key, makes an answer that is still on its way late

  const command = (name: string) => () => document.execCommand(name);
  /** As Ctrl+V: a page that takes pictures or links gets them first. */
  async function paste(el: HTMLElement) {
    const data = new DataTransfer();
    try {
      for (const item of await navigator.clipboard.read()) for (const type of item.types) {
        if (type === "text/plain") data.setData(type, await (await item.getType(type)).text());
        else if (type.startsWith("image/")) data.items.add(new File([await item.getType(type)], "picture.png", { type }));
      }
    } catch { return void (undo.problem = "Press Ctrl + V to paste"); }
    const text = data.getData("text/plain");
    if (el.dispatchEvent(new ClipboardEvent("paste", { clipboardData: data, bubbles: true, cancelable: true })) && text) document.execCommand("insertText", false, text);
  }

  async function wordActs(el: Field): Promise<Act[]> {
    if (el.matches(BARE) || el.readOnly) return [];
    const hit = wordAt(el.value, el.selectionStart ?? 0, el.selectionEnd ?? 0);
    if (!hit) return [];
    const { fixes, wrong } = await suggest(hit.word);
    const acts: Act[] = fixes.map((fix) => ({ label: fix, fix: true, run: () => { if (put(el, hit.from, hit.word, fix)) el.setSelectionRange(hit.from + fix.length, hit.from + fix.length); } }));
    if (wrong && hit.word.length > 1) acts.push({ label: "Add to your words", icon: "add", run: () => addMine(hit.word).catch((e) => (undo.problem = `Not added. ${e}`)) });
    return acts;
  }

  async function open(e: MouseEvent) {
    const on = e.target as Element, el = on.closest?.<HTMLElement>(TEXT) ?? null;
    if (e.defaultPrevented) return;
    // A finger on the phone gets the phone's own handles and menu.
    if (el && onPhone() && (e as PointerEvent).pointerType === "touch") return;
    e.preventDefault();
    if (on.closest?.(".wordmenu")) return;
    const turn = ++asked, picked = getSelection()?.toString() ?? "";
    menu = null;
    let acts: Act[] = [];
    if (el) {
      const field = el.matches("input, textarea") ? (el as Field) : null, fixed = !!field?.readOnly, secret = el.matches("[type=password]");
      acts = [
        { label: "Undo", icon: "undo", keys: "Ctrl Z", off: fixed || (!!field && !document.queryCommandEnabled("undo")), run: command("undo") },
        { label: "Cut", icon: "cut", keys: "Ctrl X", off: fixed || secret || !picked, run: command("cut") },
        { label: "Copy", icon: "copy", keys: "Ctrl C", off: secret || !picked, run: command("copy") },
        { label: "Paste", icon: "paste", keys: "Ctrl V", off: fixed, run: () => paste(el) },
        { label: "Select all", icon: "all", keys: "Ctrl A", off: !!field && !field.value, run: command("selectAll") },
      ];
      if (field) acts = [...(await wordActs(field)), ...acts];
    } else if (picked.trim() && getSelection()!.containsNode(on, true)) acts = [{ label: "Copy", icon: "copy", keys: "Ctrl C", run: command("copy") }];
    if (turn !== asked || !acts.length) return;
    const box = boxOf(on), { x, y } = spotOf(e), keyed = e.button !== 2; // the menu key and Shift+F10 may name no place
    at = keyed ? acts.findIndex((a) => !a.off) : -1;
    menu = { x: x || box.left + 12, y: (y || box.top + 12) + (keyed ? 14 : 0), acts }; // under the line of the caret
  }

  function place(node: HTMLElement, { x, y }: { x: number; y: number }) { // inside the window, and grown from the pointer
    const w = node.offsetWidth, h = node.offsetHeight, up = y + h + 8 > innerHeight;
    const left = Math.max(8, Math.min(x, innerWidth - w - 8)), top = up ? Math.max(8, y - h) : y;
    Object.assign(node.style, { left: `${left}px`, top: `${top}px`, transformOrigin: `${x - left}px ${y - top}px` });
  }
  const close = () => { asked++; menu = null; };
  function press(a: Act) {
    if (a.off) return;
    close();
    a.run();
  }
  function key(e: KeyboardEvent) {
    if (/^(Control|Shift|Alt|Meta)$/.test(e.key)) return;
    asked++;
    if (!menu) return;
    const acts = menu.acts, step = { ArrowDown: 1, ArrowUp: -1, Home: 1, End: -1 }[e.key];
    if (step) {
      let to = e.key === "Home" ? -1 : e.key === "End" || (step < 0 && at < 0) ? acts.length : at;
      do to = (to + step + acts.length) % acts.length; while (acts[to].off);
      at = to;
    } else if (e.key === "Enter" || e.key === " ") { if (acts[at]) press(acts[at]); else close(); }
    else { close(); if (e.key !== "Escape" && e.key !== "Tab") return; } // any other key does what it always does
    e.preventDefault();
    e.stopImmediatePropagation();
  }
  const away = (e: Event) => { if (!(e.target instanceof Element && e.target.closest(".wordmenu"))) close(); };
</script>

<svelte:window oncontextmenu={open} onkeydowncapture={key} onpointerdowncapture={away} onwheelcapture={away} onscrollcapture={(e) => menu && away(e)} onresize={close} onblur={close} />

{#if menu}
  {#key menu}
    <div use:portal use:place={menu} class="selmenu float wordmenu" role="menu" tabindex="-1" aria-label="Text" transition:pop|global
      onpointerdown={(e) => e.stopPropagation()} onmousedown={(e) => e.preventDefault()} onpointerleave={() => (at = -1)}>
      {#each menu.acts as a, i (a.label)}
        {#if i && a.icon === "undo"}<hr />{/if}
        <button class="opt" class:at={at === i} class:fix={a.fix} role="menuitem" tabindex="-1" aria-disabled={a.off} onclick={() => press(a)} onpointermove={() => (at = a.off ? -1 : i)}>
          {#if a.icon}<svg viewBox="0 0 24 24" aria-hidden="true"><path d={ICONS[a.icon]} /></svg>{/if}
          <span class="txt">{a.label}</span>
          {#if a.keys}<kbd>{a.keys}</kbd>{/if}
        </button>
      {/each}
    </div>
  {/key}
{/if}

<style>
  .wordmenu { min-width: 208px; max-width: calc(100vw - 16px); max-height: calc(100vh - 16px); }
  .opt { width: 100%; justify-content: flex-start; gap: 10px; text-align: left; }
  .wordmenu .opt svg { width: 17px; height: 17px; stroke-width: 1.9; color: var(--ink-soft); }
  .fix { color: var(--accent); }
  .opt[aria-disabled="true"] { opacity: 0.45; cursor: default; }
  kbd { margin-left: auto; padding-left: 18px; font: inherit; font-size: 12px; color: var(--ink-faint); }
  hr { margin: 5px 12px; border: 0; border-top: 1px solid var(--card-line); }
</style>

<!-- A tool, large on the page of Jarvis, with the talk beside it while it is made or changed (src/lib/make, src-tauri/src/make). -->
<script lang="ts">
  import { tick } from "svelte";
  import PicMenu, { menuAt, type Menu } from "$lib/media/PicMenu.svelte";
  import { hold } from "$lib/mind/autosave";
  import { onBack } from "$lib/ui/back";
  import { closes } from "$lib/shell/first.svelte";
  import { spring } from "$lib/projects/motion";
  import Frame from "./Frame.svelte";
  import Talk from "./Talk.svelte";
  import { busy, copy, here, leave, load, make, remove, rename, step } from "./make.svelte";
  import { after, before } from "./make-logic";

  const tool = $derived(make.tools?.find((t) => t.name === make.open));
  const gone = $derived(!!make.open && !!make.tools && !tool && !here());
  const name = $derived(make.open || make.job?.title || "A new tool");
  /** Another value opens the tool anew: another version, or the same one after a repair. */
  const turn = $derived(`${tool?.version}.${make.mended[make.open] ?? 0}`);
  const old = $derived(tool ? before(tool) : 0), next = $derived(tool ? after(tool) : 0);
  $effect(() => onBack(leave));
  closes(() => true, leave);

  let pane = $state<HTMLElement>(), both = $state<HTMLElement>();
  /** The talk comes beside the tool, or goes: the tool slides from its old edge to its new place, and never jumps. */
  async function beside() {
    const was = pane?.getBoundingClientRect().left ?? 0;
    make.chat = !make.chat;
    await tick();
    if (!pane) return;
    const by = pane.getBoundingClientRect().left - was, how = spring(300, 1), round = getComputedStyle(pane).borderRadius;
    for (const a of pane.getAnimations()) if (a.id === "beside") a.cancel();
    if (by > 1) pane.animate([{ transform: `translateX(${-by}px)` }, { transform: "none" }], { ...how, id: "beside" });
    if (by < -1) pane.animate([{ clipPath: `inset(0 0 0 ${-by}px round ${round})` }, { clipPath: `inset(0 0 0 0 round ${round})` }], { ...how, id: "beside" });
    if (make.chat) both?.querySelector(".talk")?.animate([{ opacity: 0, transform: "translateX(-14px)" }, { opacity: 1, transform: "none" }], { ...how, delay: 60, fill: "backwards" });
  }

  let problem = $state(""), menu = $state<Menu>(), editing = $state(false), words = $state("");
  $effect(() => { make.open; problem = ""; editing = false; });
  const does = (f: () => Promise<unknown>) => { problem = ""; f().catch((e) => { problem = String(e); load(); }); };
  let stepping = false;
  const go = (to: number) => { if (!to || !tool || stepping) return; stepping = true; const of = tool.name; does(() => step(of, to).finally(() => (stepping = false))); };
  const acts = (of: string) => [
    { label: "Rename", run: () => { words = of; editing = true; problem = ""; } },
    { label: "Copy", run: () => does(() => copy(of)) },
    { label: "Take away", run: () => does(() => remove(of)) },
  ];

  let saving: Promise<boolean> | undefined;
  /** False when the name did not reach the file: the field stays, with what was typed. */
  const keep = () => (saving ??= (async () => {
    try {
      if (words.trim() && words.trim() !== make.open) await rename(make.open, words);
      editing = false;
      problem = "";
      return true;
    } catch (e) { problem = String(e); return false; }
  })().finally(() => (saving = undefined)));
  $effect(() => { if (editing) return hold(keep); });
  function key(e: KeyboardEvent) {
    if (e.isComposing || !["Enter", "Escape"].includes(e.key)) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Enter") keep(); else { editing = false; problem = ""; }
  }
  const begin = (el: HTMLInputElement) => { el.focus({ preventScroll: true }); el.select(); };
</script>

<div class="bench"><div class="one" class:talks={make.chat || make.front}>
  <header>
    <button class="btn sm back" onclick={leave}><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M11.5 4.5L6 10l5.5 5.5" /></svg>Back</button>
    {#if editing}<input class="field" data-prose maxlength="60" aria-label="Name of this tool" bind:value={words} use:begin onkeydown={key} onblur={() => { if (editing) keep(); }} />
    {:else}<h1>{name}</h1>{/if}
    {#if tool}
      <div class="steps" data-tell="One step back to the version before, and forward again.">
        <button class="round" aria-label="One step back" disabled={!old || busy()} onclick={() => go(old)}><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M7 4.5L3.5 8 7 11.5M4 8h8a4 4 0 0 1 0 8H8" /></svg></button>
        <button class="round" aria-label="One step forward" disabled={!next || busy()} onclick={() => go(next)}><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M13 4.5L16.5 8 13 11.5M16 8H8a4 4 0 0 0 0 8h4" /></svg></button>
      </div>
      <button class="btn sm" aria-expanded={make.chat} data-stays onclick={beside}>{make.chat ? "Only the tool" : "Change it"}</button>
      <button class="round" aria-label="Rename, copy or take away" aria-haspopup="menu" onclick={(e) => (menu = menuAt(e, tool.name, acts(tool.name), true))}><svg viewBox="0 0 20 20" aria-hidden="true"><path class="dots" d="M5 10h.01M10 10h.01M15 10h.01" /></svg></button>
    {/if}
  </header>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  <div class="both" bind:this={both}>
    <section class="card pane" bind:this={pane} aria-label={name} data-tell="The tool itself, in a frame that reaches nothing else.">
      {#if tool}<Frame name={tool.name} {turn} onkeepfail={(why) => (problem = why)} />
      {:else if gone}<div class="empty"><p>This tool is not there any more.</p><button class="btn" onclick={leave}>Back</button></div>
      {:else}<pre class="written" aria-hidden="true">{here() ? make.job?.tail : ""}</pre>{/if}
    </section>
    {#if make.chat || make.front}<Talk {tool} />{/if}
  </div>
</div></div>
{#if menu}{#key menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/key}{/if}

<style>
  p { margin: 0; }
  .problem { color: var(--bad); font-size: 15px; overflow-wrap: anywhere; }
  .bench { container: make / inline-size; } /* half a window counts, not the window */
  .one { display: flex; flex-direction: column; gap: 10px; height: calc(100dvh - var(--top) - var(--bottom)); min-height: 420px; }
  .one > header { display: flex; align-items: center; gap: 8px; min-height: 40px; }
  h1 { flex: 1; min-width: 0; margin: 0 4px; font-size: 24px; line-height: 1.15; overflow-wrap: anywhere; }
  .field { flex: 1; font-size: 20px; }
  .steps { display: flex; }
  .round { flex: none; width: 36px; height: 36px; display: grid; place-items: center; border-radius: 999px; color: var(--ink-soft); }
  .round:disabled { opacity: 0.35; }
  .round svg { width: 20px; height: 20px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .round .dots { stroke-width: 2.6; }
  .both { flex: 1; min-height: 0; display: grid; grid-template-columns: minmax(0, 1fr); gap: 18px; }
  .talks .both { grid-template-columns: minmax(290px, 370px) minmax(0, 1fr); }
  .talks .pane { order: 2; }
  .pane { position: relative; min-width: 0; min-height: 0; padding: 0; overflow: hidden; }
  .written { margin: 0; height: 100%; padding: 22px 26px; display: flex; align-items: flex-end; overflow: hidden; font: 13px/1.5 ui-monospace, Consolas, monospace; white-space: pre-wrap; overflow-wrap: anywhere; color: var(--ink-soft); mask-image: linear-gradient(transparent, #000 70%); }
  .empty { height: 100%; display: grid; align-content: center; justify-items: center; gap: 12px; }
  @media (hover: hover) and (pointer: fine) { .round:not(:disabled):hover { background: var(--hover); color: var(--ink); } }
  /* A narrow page, or half a window: the tool above, the talk under it, and the page scrolls. */
  @container make (max-width: 820px) {
    .one.talks { height: auto; }
    .talks .both { grid-template-columns: minmax(0, 1fr); }
    .talks .pane { order: 0; height: clamp(300px, 84dvh - var(--top) - var(--bottom) - var(--rest, 206px), 620px); } /* with the talk and its box it fills the window */
    .talks .both :global(.turns) { max-height: 16dvh; padding-top: 12px; overscroll-behavior: auto; mask-image: linear-gradient(transparent, #000 12px); }
  }
  @media (max-width: 720px) {
    .pane { --rest: 140px; }
    .one > header { flex-wrap: wrap; justify-content: flex-end; }
    .one > header > :is(h1, .field) { flex: 1 1 150px; min-width: 150px; }
    h1 { font-size: 20px; }
    header .btn { min-height: 44px; }
    .round { width: 44px; height: 44px; }
  }
  @media (max-width: 480px) { .pane { --rest: 190px; } } /* the buttons stand under the name there */
</style>

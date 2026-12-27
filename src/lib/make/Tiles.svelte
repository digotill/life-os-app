<!-- The tools, the last used first. A press opens one; a right click, or the small button, renames, copies or takes it away. -->
<script lang="ts">
  import { tick } from "svelte";
  import Art from "$lib/art/Art.svelte";
  import PicMenu, { menuAt, type Menu } from "$lib/media/PicMenu.svelte";
  import { near } from "$lib/media/near";
  import { hold } from "$lib/mind/autosave";
  import { ymd } from "$lib/plan-logic";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { busy, copy, enter, load, make, remove, rename } from "./make.svelte";
  import { doing, lastUsed, way, type Tool } from "./make-logic";

  const STEP = 48; // tiles that are built at a time
  let shown = $state(STEP);
  let menu = $state<Menu>(), at = $state("");
  let editing = $state(""), words = $state(""), problem = $state("");
  let saving: Promise<boolean> | undefined;
  const today = $derived((make.tools, ymd(new Date())));

  /** What the tool does. Its first version says that, a later one says only what was changed. */
  const line = (t: Tool) => { const v = way(t)[0]; return v?.said || v?.wish || ""; };
  const does = (f: () => Promise<unknown>) => { problem = ""; f().catch((e) => { problem = String(e); load(); }); };
  const acts = (t: Tool) => [
    { label: "Rename", run: () => { editing = words = t.name; problem = ""; } },
    { label: "Copy", run: () => does(() => copy(t.name)) },
    { label: "Take away", run: () => does(() => remove(t.name)) },
  ];
  const open = (e: MouseEvent, t: Tool) => { menu = menuAt(e, t.name, acts(t), true); at = t.name; };

  /** False when the name did not reach the file: the field stays open then, with what was typed. */
  const keep = () => (saving ??= (async () => {
    try {
      if (words.trim() && words.trim() !== editing) await rename(editing, words);
      editing = problem = "";
      return true;
    } catch (e) { problem = String(e); return false; }
  })().finally(() => (saving = undefined)));
  $effect(() => { if (editing) return hold(keep); });
  async function key(e: KeyboardEvent, i: number) {
    if (e.isComposing || !["Enter", "Escape"].includes(e.key)) return;
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") editing = problem = ""; else if (!(await keep())) return;
    tick().then(() => document.querySelectorAll<HTMLElement>("[data-tool]")[i]?.focus({ preventScroll: true }));
  }
  const start = (el: HTMLInputElement) => { el.focus({ preventScroll: true }); el.select(); };
</script>

<section aria-label="Your tools" data-tell="Your tools, the last used first; press one to open it.">
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  {#if make.failed && !make.tools}
    <p class="problem" role="alert">Your tools cannot be read: {make.failed}</p><button class="btn sm" onclick={load}>Read them again</button>
  {:else if !make.tools}<Skeleton id="make-tools" cards={3} lines={2} min={230} />
  {:else if !make.tools.length && !busy()}
    <div class="none"><Art name="empty/make" width={190} /><p>Ask Jarvis for a small tool, such as a timer. It will stand here.</p></div>
  {:else}
    <h2>Tools</h2>
    <ul>
      {#if busy() && !make.job?.tool}
        <li class="card on" data-grow="tool:"><button class="tile" onclick={() => enter("")}><b>{make.job?.title || "A new tool"}</b><span class="line" role="status">{make.job ? doing(make.job) : "Thinks"}</span></button></li>
      {/if}
      {#each make.tools.slice(0, shown) as t, i (t.name)}
        <li class="card" data-grow="tool:{t.name}" class:open={menu && at === t.name}>
          {#if editing === t.name}
            <input class="field" data-prose maxlength="60" aria-label="Name of this tool" bind:value={words} use:start onkeydown={(e) => key(e, i)} onblur={() => { if (editing === t.name) keep(); }} />
          {:else}
            <button class="tile" data-tool={t.name} onclick={() => enter(t.name)} oncontextmenu={(e) => open(e, t)}>
              <b>{t.name}</b>
              <span class="line">{line(t)}</span>
              <small>{busy() && make.job?.tool === t.name ? doing(make.job) : lastUsed(t.used, today)}</small>
            </button>
            <button class="more" aria-label="Rename, copy or take away {t.name}" aria-haspopup="menu" onclick={(e) => open(e, t)}><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M5 10h.01M10 10h.01M15 10h.01" /></svg></button>
          {/if}
        </li>
      {/each}
    </ul>
    {#if shown < make.tools.length}{#key shown}<div class="end" use:near={() => (shown += STEP)}></div>{/key}{/if}
  {/if}
</section>
{#if menu}{#key menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/key}{/if}

<style>
  h2 { margin: 0 0 10px; font-size: 20px; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; grid-template-columns: repeat(auto-fill, minmax(min(230px, 100%), 1fr)); gap: 14px; }
  li { position: relative; display: grid; min-width: 0; min-height: 122px; padding: 0; transition: transform 160ms var(--ease-out); }
  .tile { display: flex; flex-direction: column; gap: 4px; min-width: 0; padding: 16px 44px 14px 18px; border-radius: inherit; text-align: left; }
  b { font-size: 19px; line-height: 1.2; overflow-wrap: anywhere; }
  .line { font-size: 14.5px; line-height: 1.35; color: var(--ink-soft); overflow-wrap: anywhere; display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 3; line-clamp: 3; overflow: hidden; }
  small { margin-top: auto; padding-top: 6px; font-size: 13px; color: var(--ink-soft); }
  .on { border-color: var(--accent); }
  .more { position: absolute; top: 8px; right: 8px; width: 34px; height: 34px; display: grid; place-items: center; border-radius: 999px; color: var(--ink-soft); }
  svg { width: 20px; fill: none; stroke: currentColor; stroke-width: 2.6; stroke-linecap: round; }
  .field { align-self: start; margin: 12px; min-height: 40px; font-size: 18px; }
  .problem { margin: 0 0 10px; color: var(--bad); font-size: 14.5px; overflow-wrap: anywhere; }
  .none { display: grid; justify-items: center; gap: 10px; padding: 18px 0; text-align: center; }
  .none p { margin: 0; color: var(--ink-soft); }
  .end { height: 1px; }
  @media (hover: hover) and (pointer: fine) {
    li:hover { transform: translateY(-2px); }
    .more { opacity: 0; }
    li:is(:hover, .open) .more, .more:focus-visible { opacity: 1; }
    .more:hover { background: var(--hover); color: var(--ink); }
  }
  @media (max-width: 720px) { li { min-height: 96px; } .more { width: 44px; height: 44px; top: 4px; right: 4px; } }
</style>

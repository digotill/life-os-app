<!-- The earlier chats with Jarvis. A right click on one, or its small button, opens a menu: a new name in place, or delete with Undo. -->
<script lang="ts">
  import { tick } from "svelte";
  import PicMenu, { menuAt, type Menu } from "$lib/media/PicMenu.svelte";
  import { near } from "$lib/media/near";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { hold } from "./autosave";
  import { heads, jarvis, remove, rename, type Head } from "./jarvis.svelte";

  let { onpick }: { onpick: (id: string) => void } = $props();
  const STEP = 40; // rows that are built at a time: the rest comes as one scrolls down
  let shown = $state(STEP);
  let menu = $state<Menu>(), at = $state(""); // and the chat it is for
  let editing = $state(""), words = $state(""), problem = $state("");
  let saving: Promise<boolean> | undefined;

  const load = () => heads().then(() => undefined, (e) => (problem = String(e)));
  $effect(() => { load(); window.addEventListener("focus", load); return () => window.removeEventListener("focus", load); });

  const acts = (c: Head) => [
    { label: "Rename", run: () => { editing = c.id; words = c.title; problem = ""; } },
    { label: "Delete", sure: true, run: () => { problem = ""; remove(c).catch((e) => { problem = String(e); load(); }); } },
  ];
  const open = (e: MouseEvent, c: Head) => { menu = menuAt(e, c.title, acts(c), true); at = c.id; };

  /** False when the name did not reach the laptop's file: the field stays open then, with what was typed. */
  const keep = () => (saving ??= (async () => {
    const c = jarvis.heads?.find((x) => x.id === editing);
    try {
      if (c && words.trim().replace(/\s+/g, " ") !== c.title) await rename(c, words);
      editing = problem = "";
      return true;
    } catch (e) { problem = String(e); return false; }
  })().finally(() => (saving = undefined)));
  // A click on the open tab, or a change of page, keeps the name first. Only Escape throws it away.
  $effect(() => { if (editing) return hold(keep); });

  const back = (id: string) => tick().then(() => document.querySelector<HTMLElement>(`[data-chat="${id}"]`)?.focus({ preventScroll: true }));
  async function key(e: KeyboardEvent, id: string) {
    if (e.isComposing || !["Enter", "Escape"].includes(e.key)) return;
    e.preventDefault(); // Escape would close the whole list
    e.stopPropagation();
    if (e.key === "Escape") editing = problem = ""; else if (!(await keep())) return;
    back(id);
  }
  const start = (el: HTMLInputElement) => { el.focus({ preventScroll: true }); el.select(); };
</script>

<section class="card chats" data-tell="Your earlier chats; a right click renames or deletes one." aria-label="Earlier chats">
  {#if !jarvis.heads}<Skeleton id="jarvis-chats" lines={5} />
  {:else if !jarvis.heads.length}<p>No earlier chats yet.</p>
  {:else}
    <ul>
      {#each jarvis.heads.slice(0, shown) as c (c.id)}
        <li class:on={c.id === jarvis.chat?.id} class:open={menu && at === c.id}>
          {#if editing === c.id}
            <input class="field" data-prose maxlength="120" aria-label="Name of this chat" bind:value={words} use:start onkeydown={(e) => key(e, c.id)} onblur={() => { if (editing === c.id) keep(); }} />
          {:else}
            <button class="name" data-chat={c.id} aria-current={c.id === jarvis.chat?.id ? "true" : undefined} onclick={() => onpick(c.id)} oncontextmenu={(e) => open(e, c)}><span>{c.title}</span></button>
            <button class="more" aria-label="Rename or delete {c.title}" aria-haspopup="menu" onclick={(e) => open(e, c)}><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M5 10h.01M10 10h.01M15 10h.01" /></svg></button>
          {/if}
        </li>
      {/each}
    </ul>
    {#if shown < jarvis.heads.length}{#key shown}<div class="end" use:near={() => (shown += STEP)}></div>{/key}{/if}
  {/if}
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
</section>
{#if menu}{#key menu}<PicMenu {...menu} onclose={() => (menu = undefined)} />{/key}{/if}

<style>
  .chats { padding: 8px; }
  ul { list-style: none; margin: 0; padding: 0; }
  li { display: flex; align-items: center; min-height: 44px; border-radius: 14px; transition: background-color 120ms var(--ease-out); }
  li.on { background: color-mix(in oklab, var(--accent) 14%, transparent); }
  .name { flex: 1; min-width: 0; min-height: 44px; padding: 8px 14px; border-radius: 14px; text-align: left; }
  .name span { display: block; overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .more { flex: none; width: 36px; height: 36px; margin-right: 4px; display: grid; place-items: center; border-radius: 999px; color: var(--ink-soft); }
  .more svg { width: 20px; fill: none; stroke: currentColor; stroke-width: 2.6; stroke-linecap: round; }
  .field { flex: 1; margin: 0 6px; min-height: 36px; }
  p { margin: 0; padding: 8px 14px; color: var(--ink-soft); }
  p.problem { color: var(--bad); }
  .end { height: 1px; }
  @media (hover: hover) and (pointer: fine) {
    li:hover, li.open { background: var(--hover); }
    .more { opacity: 0; }
    li:is(:hover, .open) .more, .more:focus-visible { opacity: 1; }
    .more:hover { background: var(--hover); color: var(--ink); }
  }
  @media (max-width: 720px) { .more { width: 44px; height: 44px; margin: 0; } }
</style>

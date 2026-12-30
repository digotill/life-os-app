<!-- Jarvis > Terminal: Claude Code or OpenCode in a real terminal, in a folder that was chosen for it (term.svelte.ts, src-tauri/src/term.rs).
     Leaving this view or the page lets it run on. Closing Life OS ends it, and asks first (shell/closing.ts). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { prefs } from "$lib/prefs.svelte";
  import { closes } from "$lib/shell/first.svelte";
  import { onBack } from "$lib/ui/back";
  import Select from "$lib/ui/Select.svelte";
  import { APPS, codeFolders, nameOf, short, type App } from "./term-logic";
  import { apps, end, leave, pick, right, stands, start, term } from "./term.svelte";

  const WHERE = "make.folder"; // the same choice as in OpenIn
  const LAST = "term.app"; // the program that was opened last
  let again = $state(false); // the last talk in that folder goes on
  let have = $state<Record<App, boolean>>(), failed = $state("");
  let folder = $state(localStorage.getItem(WHERE) ?? "");
  const folders = $derived(codeFolders(prefs.makeFolders)), at = $derived(folders.includes(folder) ? folder : (folders[0] ?? ""));
  const twice = $derived(new Set(folders.map(short)).size < folders.length);
  const here = $derived(have ? APPS.filter((a) => have![a.id]) : []);
  const last = $derived(here.find((a) => a.id === localStorage.getItem(LAST)) ?? here[0]);
  const none = $derived(have ? APPS.filter((a) => !have![a.id]) : []);
  let picking = $state(false);
  const choose = (f: string) => { folder = f; localStorage.setItem(WHERE, f); };
  /** Opens a program at once. Without a folder, or for `other` one, he picks it first. */
  async function open(app: App, other = !at) {
    if (picking || term.starting) return;
    let to: string | undefined = at;
    if (other) { picking = true; to = await pick(); picking = false; if (!to) return; choose(to); }
    localStorage.setItem(LAST, app);
    start(app, to, again && !other);
  }
  const look = () => { failed = ""; apps().then((a) => (have = a), (e) => (failed = String(e))); };
  $effect(() => { untrack(look); });
  closes(() => true, leave);
  // Escape belongs to the program while one is on the page.
  $effect(() => (term.was ? undefined : onBack(leave)));

  let sure = $state(false); // End was pressed once
  $effect(() => { if (!sure) return; const t = setTimeout(() => (sure = false), 4000); return () => clearTimeout(t); });
  function ends() { if (sure) { sure = false; end(); } else sure = true; }
  // What is typed into the terminal is no key of Life OS: Ctrl+K, Ctrl+F and Ctrl+J go to the program.
  const own = (node: HTMLElement) => { const stop = (e: Event) => e.stopPropagation(); node.addEventListener("keydown", stop); return { destroy: () => node.removeEventListener("keydown", stop) }; };
</script>

<div class="term">
  <header>
    <button class="btn sm back" onclick={leave}><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M11.5 4.5L6 10l5.5 5.5" /></svg>Back</button>
    <h1>{term.was ? nameOf(term.app) : "Terminal"}{#if term.was}{" "}<small>{short(term.folder)}</small>{/if}</h1>
    {#if term.on}<button class="btn sm" onclick={ends}>{sure ? "Press again to end" : "End"}</button>
    {:else if term.was && !term.starting}
      <span class="soft" role="status">It has ended.</span>
      <button class="btn sm" onclick={() => start(term.app, term.folder)}>Start again</button>
    {/if}
  </header>
  {#if term.problem && term.was}<p class="problem" role="alert">{term.problem}</p>{/if}
  <div class="card termpane" class:off={!term.was} data-scheme="dark">
    {#if term.was}<!-- svelte-ignore a11y_no_static_element_interactions --><div class="screen" use:stands use:own oncontextmenu={right}></div>{/if}
  </div>
  {#if !term.was}
    <section class="card pick">
      <h2>Have something built or changed</h2>
      <p>Tell Claude Code or OpenCode what you want, such as "make me a website". They do the work in the folder you pick.</p>
      {#if failed}<p class="problem" role="alert">{failed}</p><button class="btn sm" onclick={look}>Try again</button>
      {:else if !have}<div class="room" aria-hidden="true"></div>
      {:else if !here.length}<p>Neither Claude Code nor OpenCode is on this laptop. Install one, then look again.</p><button class="btn sm" onclick={look}>Look again</button>
      {:else}
        {#if term.problem}<p class="problem" role="alert">{term.problem}</p>{/if}
        {#if at}
        <div class="row">
          <span class="soft">Folder</span>
          {#if folders.length > 1}<Select class="sm" label="Folder" value={at} options={folders.map((f) => ({ value: f, label: twice ? f : short(f) }))} onchange={choose} />
          {:else}<span class="where">{short(at)}</span>{/if}
          <button class="btn sm" disabled={picking || term.starting} onclick={() => open(last.id, true)}>Pick another folder</button>
        </div>
        {:else if !term.problem}<p class="soft">First you pick a folder. Take one that holds only the work, not all of OneDrive.</p>{/if}
        <div class="row">{#each here as a, i (a.id)}<button class="btn" class:pri={!i} disabled={picking || term.starting} onclick={() => open(a.id)}>{at ? "Open" : "Pick a folder for"} {a.name}</button>{/each}
          {#if at}<label class="soft again"><input type="checkbox" bind:checked={again} />Go on from last time</label>{/if}</div>
        <p class="soft">They can change files and run programs on this laptop.{#if none.length}{" "}{none[0].name} is not on this laptop.{/if}</p>
      {/if}
    </section>
  {/if}
</div>

<style>
  p { margin: 0; }
  .term { position: relative; display: flex; flex-direction: column; gap: 10px; height: calc(100dvh - var(--top) - var(--bottom)); min-height: 320px; }
  header { display: flex; align-items: center; gap: 8px; min-height: 40px; }
  h1 { flex: 1; min-width: 0; margin: 0 4px; font-size: 24px; line-height: 1.15; overflow-wrap: anywhere; }
  h1 small { font-size: 18px; font-weight: 400; color: var(--ink-soft); }
  .back svg { width: 16px; height: 16px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .soft { color: var(--ink-soft); font-size: 14.5px; }
  .problem { color: var(--bad); font-size: 15px; overflow-wrap: anywhere; }
  /* Never see-through: the letters are drawn for one plain ground. */
  .termpane { --term-pick: color-mix(in srgb, var(--accent) 35%, var(--card)); flex: 1; min-height: 0; padding: 12px 6px 12px 14px; overflow: hidden; background: var(--card); color: var(--ink); backdrop-filter: none; }
  .termpane.off { visibility: hidden; }
  .screen { height: 100%; }
  .screen :global(textarea) { opacity: 0 !important; transition: none; outline: none; } /* where the letters go in: the block shows the place */
  .screen :global(.xterm-viewport), .screen :global(.xterm-scrollable-element) { background: transparent; }
  .pick { position: absolute; inset: 56px 0 auto; width: min(560px, 100%); margin: 6dvh auto 0; padding: 24px; display: grid; gap: 14px; justify-items: start; }
  h2 { margin: 0; font-size: 20px; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; }
  .again { display: inline-flex; align-items: center; gap: 8px; min-height: 44px; }
  .where { overflow-wrap: anywhere; }
  .room { height: 84px; }
</style>

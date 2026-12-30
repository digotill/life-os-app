<!-- For bigger work: Claude or OpenCode opens with a folder you chose in Jarvis, Settings and the words of the box typed in (make/open.rs).
     It is there only when Windows knows one of the two and, under an empty chat, once a folder was chosen. Nothing is sent by itself. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import Select from "$lib/ui/Select.svelte";
  import { prefs } from "$lib/prefs.svelte";

  let { words, tool }: { words: string; /** its folder is copied to the chosen one first */ tool?: string } = $props();
  const WHERE = "make.folder";
  let apps = $state<{ claude: boolean; opencode: boolean }>();
  let folder = $state(localStorage.getItem(WHERE) ?? "");
  let said = $state(""), problem = $state(""), going = $state(false);
  $effect(() => { invoke<{ claude: boolean; opencode: boolean }>("make_apps").then((a) => (apps = a), () => {}); });
  const at = $derived(prefs.makeFolders.includes(folder) ? folder : (prefs.makeFolders[0] ?? ""));
  const short = (f: string) => f.split(/[\\/]/).filter(Boolean).at(-1) ?? f;
  const twice = $derived(new Set(prefs.makeFolders.map(short)).size < prefs.makeFolders.length);
  $effect(() => { tool; said = problem = ""; });

  async function open(app: "claude" | "opencode", name: string) {
    if (going) return;
    going = true;
    said = problem = "";
    try {
      await invoke("make_open", { app, folder: at, words, tool: tool ?? null });
      said = `${name} opens in ${short(at)}. Send your words there yourself.`;
    } catch (e) { problem = String(e); }
    going = false;
  }
</script>

{#if (apps?.claude || apps?.opencode) && (at || tool)}
  <div class="open pane bare words">
    <span>{tool ? "Go on with a copy in" : "Bigger work? Open it in"}</span>
    {#if at}
      {#if apps.claude}<button class="btn sm" disabled={going} onclick={() => open("claude", "Claude")}>Claude</button>{/if}
      {#if apps.opencode}<button class="btn sm" disabled={going} onclick={() => open("opencode", "OpenCode")}>OpenCode</button>{/if}
      {#if prefs.makeFolders.length > 1}<Select class="sm" label="Folder" value={at} options={prefs.makeFolders.map((f) => ({ value: f, label: twice ? f : short(f) }))} onchange={(f) => { folder = f; localStorage.setItem(WHERE, f); }} />
      {:else}<span class="where">folder {short(at)}</span>{/if}
    {:else}
      <span class="where">{apps.claude && apps.opencode ? "Claude or OpenCode." : apps.claude ? "Claude." : "OpenCode."}</span> <a class="btn sm" href="/jarvis/settings#s-make">Choose a folder first</a>
    {/if}
    {#if problem}<p class="problem" role="alert">{problem}</p>{:else if said}<p role="status">{said}</p>{/if}
  </div>
{/if}

<style>
  .open { justify-self: center; --pane-y: 8px; display: flex; flex-wrap: wrap; align-items: center; gap: 6px 8px; font-size: 14px; color: var(--ink-soft); }
  .where { min-width: 0; overflow-wrap: anywhere; }
  p { flex-basis: 100%; margin: 0; overflow-wrap: anywhere; }
  .problem { color: var(--bad); }
  @media (max-width: 720px) { .btn { min-height: 44px; } }
</style>

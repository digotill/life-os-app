<!-- Jarvis > Settings: the key for Claude and the folders it may open in, what Jarvis may do, and the list he keeps. Each switch says what
     leaves the laptop. A link such as #s-key goes to its part. The model is chosen beside the talk, and folders of notes in Second brain. -->
<script lang="ts">
  import { tick } from "svelte";
  import { afterNavigate } from "$app/navigation";
  import { page } from "$app/state";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { MORES } from "$lib/mind/more-logic";
  import Remembers from "$lib/mind/Remembers.svelte";
  import { onPhone } from "$lib/phone";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import ClaudeKey from "$lib/settings/ClaudeKey.svelte";
  import MakeFolders from "$lib/settings/MakeFolders.svelte";
  import Row from "$lib/settings/Row.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import VoiceRow from "$lib/settings/JarvisVoice.svelte";
  import { here as keptPage, shows } from "$lib/shell/keep.svelte";
  import Problem from "$lib/ui/Problem.svelte";

  let problem = $state("");
  const fail = (e: unknown) => (problem = String(e));
  const MAY = MORES.filter((m) => m.pref !== "jarvisMemory"); // that one stands over its list
  const mine = keptPage();
  const toHash = () => { if (shows(mine) && page.url.hash) tick().then(() => document.getElementById(page.url.hash.slice(1))?.scrollIntoView({ behavior: "instant", block: "start" })); };
  afterNavigate(toHash);
</script>

<svelte:window onhashchange={toHash} />

<div class="set">
  <header class="page-head">
    <div><h1 class="page-title rise" style="--d: 40ms">Settings</h1></div>
    <HeadArt name="empty/settings" />
  </header>
  <Problem text={problem} />
  <div class="two rise" class:one={onPhone()} style="--d: 90ms">
    {#if !onPhone()} <!-- a paired phone can say yes to none of it -->
      <section class="card" id="s-may">
        <h2>What Jarvis may do</h2>
        {#each MAY as m (m.pref)}
          <Row label={m.name} help={m.goes}><Switch label={m.name} on={prefs[m.pref]} onchange={(on) => setPref(m.pref, on).then(() => (problem = ""), fail)} /></Row>
        {/each}
      </section>
    {/if}
    <div class="col">
      {#if !onPhone()}
        <section class="card" id="s-claude">
          <h2>Claude</h2>
          <ClaudeKey onerror={fail} />
          <MakeFolders />
        </section>
        <section class="card" id="s-voice"><h2>Talking</h2><VoiceRow onerror={fail} /></section>
      {/if}
      <div id="s-remembers"><Remembers /></div>
    </div>
  </div>
</div>

<style>
  .set { max-width: 1240px; margin: 0 auto; }
  .two { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1fr); gap: 14px; align-items: start; }
  .one { grid-template-columns: minmax(0, 1fr); }
  .col { display: grid; gap: 14px; min-width: 0; }
  .set :is(section, #s-remembers) { scroll-margin-top: calc(var(--top) + 4px); }
  section { padding: 16px 20px 8px; }
  h2 { margin: 0 0 2px; font-size: 19px; font-weight: 700; }
  h2 + :global(.row)::before { display: none; }
  section :global(.row) { padding-inline: 0; scroll-margin-top: calc(var(--top) + 60px); }
  section :global(.row::before) { left: 0; }
  section :global(.row > .text) { flex-basis: 150px; }
  @media (max-width: 900px) { .two { grid-template-columns: minmax(0, 1fr); } }
  @container half (max-width: 900px) { .two { grid-template-columns: minmax(0, 1fr); } }
</style>

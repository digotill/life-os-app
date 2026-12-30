<!-- Adding a YouTube video by its link, in the window of AddBox.svelte. It downloads at 1080p into 02_Files\Media\YouTube. How far a download is stands on the page. -->
<script lang="ts">
  import { linkFor } from "./channels-logic";
  import { yt } from "./yt.svelte";

  let link = $state(""), said = $state(""), problem = $state("");
  let busy = $state(false);
  let input: HTMLInputElement;

  async function submit(e: SubmitEvent) {
    e.preventDefault();
    const typed = link.trim();
    if (!typed || busy) return;
    said = "";
    const to = linkFor(typed, "video");
    problem = to.problem;
    if (problem) return;
    busy = true;
    try {
      if (await yt.start(to.link)) {
        said = "It downloads now. You find it under Videos.";
        if (link.trim() === typed) link = ""; // free for the next link, unless he typed one meanwhile
        input?.focus();
      } else { problem = yt.problem; yt.problem = ""; }
    } catch (x) { problem = String(x); }
    busy = false;
  }
</script>

<form onsubmit={submit}>
  <!-- svelte-ignore a11y_autofocus -->
  <input class="field" autofocus bind:this={input} bind:value={link} oninput={() => (problem = said = "")} placeholder="Link of a YouTube video" aria-label="YouTube link" spellcheck="false" autocomplete="off" />
  <button class="btn pri" disabled={!link.trim() || busy}>Add</button>
</form>
<div class="under">
  {#if problem}<p class="problem" role="alert">{problem}</p>
  {:else if said}<p role="status">{said}</p>
  {:else}<p>It is saved on this PC, and plays here without YouTube.</p>{/if}
</div>

<style>
  form { display: flex; gap: 10px; }
  input { flex: 1; min-width: 0; min-height: 42px; padding: 6px 16px; border-radius: 999px; }
  .under { min-height: 64px; padding-top: 14px; font-size: 14px; color: var(--ink-soft); }
  .under p { margin: 0; }
  .under .problem { color: var(--accent); }
  @media (max-width: 720px) { input { min-height: 46px; font-size: 16px; } }
</style>

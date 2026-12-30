<!-- In the window Topics: what you like, in your own words. The news puts it first, and GitHub is searched for it. Saved when the field is left. -->
<script lang="ts">
  import { prefs, setPref } from "$lib/prefs.svelte";

  // svelte-ignore state_referenced_locally
  let text = $state(prefs.likes), wrong = $state("");
  async function save() {
    wrong = "";
    if (text.trim() === prefs.likes) return;
    try { await setPref("likes", text.trim()); } catch (e) { wrong = String(e); }
  }
  $effect(() => () => { save(); }); // the window may shut while the field is held
</script>

<section>
  <h3><label for="up-likes">What you like</label></h3>
  <input id="up-likes" class="field" maxlength="200" autocomplete="off" placeholder="music, films, space" bind:value={text} onblur={save} onkeydown={(e) => { if (e.key === "Enter") save(); }} />
  <p class={{ wrong }} role={wrong ? "alert" : null}>{wrong || "The news puts this first, from tomorrow's page on."}</p>
</section>

<style>
  h3 { margin: 24px 0 0; font-size: 14.5px; font-weight: 700; color: var(--ink-soft); }
  .field { width: 100%; margin-top: 10px; }
  p { margin: 6px 0 0; font-size: 14px; color: var(--ink-soft); }
  .wrong { color: var(--bad); }
</style>

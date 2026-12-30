<!-- The field for the name of a face: names that are in People are offered. Without a word in it the button is Hide, if there is one. -->
<script lang="ts">
  import { attempt, takeFocus } from "$lib/run";
  import { nameIt } from "./naming";

  let { id, name = "", first = false, onnamed, onagain, onhide, onproblem }: {
    /** the group of the face */ id: number; name?: string; /** the cursor stands in it at once */ first?: boolean;
    onnamed: (name: string) => unknown; /** after an Undo */ onagain: () => unknown; onhide?: () => void; onproblem: (what: string) => void;
  } = $props();
  // svelte-ignore state_referenced_locally
  let typed = $state(name), busy = $state(false);
  async function save(e: SubmitEvent) {
    e.preventDefault();
    const n = typed.trim();
    if (!n || busy) return;
    busy = true;
    onproblem("");
    await attempt(() => nameIt(id, n, onagain), () => {}, onproblem).then((ok) => ok && onnamed(n));
    busy = false;
  }
</script>

<form class="namer" onsubmit={save}>
  <input class="field" data-combo="known-people" bind:value={typed} placeholder="Name" use:takeFocus={first} aria-label="Name of this person" autocomplete="off" spellcheck="false" maxlength="80" />
  {#if typed.trim() || !onhide}<button class="btn pri sm" disabled={!typed.trim() || busy}>Save</button>{:else}<button type="button" class="btn sm" onclick={onhide}>Hide</button>{/if}
</form>

<style>
  .namer { display: flex; gap: 6px; }
  .field { flex: 1; min-width: 0; width: 100%; min-height: 36px; font-size: 14.5px; }
  .btn { flex: none; min-width: 62px; min-height: 36px; font-size: 13.5px; }
  @media (max-width: 720px) { .field, .btn { min-height: 44px; } }
</style>

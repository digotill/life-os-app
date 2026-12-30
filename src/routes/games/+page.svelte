<!-- Games: the page itself is lib/media/Installed.svelte. -->
<script module lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { list as plan } from "$lib/media/api";
  import { list as history } from "$lib/media/history-api";
  import { installed, playtime } from "$lib/media/Installed.svelte";
  import { wantGames } from "$lib/media/covers.svelte";
  import { early } from "$lib/media/lists";
  early("installed", async () => { const all = await installed(); wantGames(all); return all; });
  early("playtime", playtime);
  early("history.played", () => history("played"));
  early("plan.games", () => plan("games"));
  early("foryou.games", () => invoke("foryou_list", { page: "games" }));
</script>

<script lang="ts">
  import Installed from "$lib/media/Installed.svelte";
</script>

<Installed />

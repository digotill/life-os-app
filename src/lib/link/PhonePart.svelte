<!-- Settings > Phone: the connection, and the inbox that the background process files (phone.rs). It shows only while the switch in the code
     is on (`PHONE` in on.ts). In a file of its own, so Search does not find its words while it is off. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import Part from "$lib/settings/Part.svelte";
  import Row from "$lib/settings/Row.svelte";
  import PhoneLink from "./PhoneLink.svelte";

  let { open = $bindable(), onerror }: { open?: boolean; onerror: (e: unknown) => void } = $props();
  type Inbox = { exists: boolean; waiting: number; filed: string[] };
  let inbox = $state<Inbox | null>(null);
  const load = () => invoke<Inbox>("phone_info").then((p) => (inbox = p), () => {});
  const make = () => invoke("phone_create").then(load, onerror);
  $effect(() => {
    load();
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });
</script>

<Part id="phone" title="Phone" icon="/settings#phone" line="Pair it, and its inbox" tell="Life OS on your phone." bind:open>
  <PhoneLink {onerror} />
  <Row label="Phone inbox" help={!inbox ? "…" : !inbox.exists ? "Write a line on your phone, like \"spent 12 on lunch\", and Life OS files it." : inbox.waiting ? `${inbox.waiting} waiting to be filed.` : "Ready. New lines are filed within a minute."}>
    {#snippet detail()}
      {#each inbox?.filed ?? [] as l, i (i)}<p>{l}</p>{/each}
    {/snippet}
    {#if inbox && !inbox.exists}<button class="btn sm" onclick={make}>Make it</button>{/if}
  </Row>
</Part>

<style>
  p { margin: 2px 0 0 14px; font-size: 13px; color: var(--ink-soft); overflow-wrap: anywhere; user-select: text; }
</style>

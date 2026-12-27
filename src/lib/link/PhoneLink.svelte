<!-- Settings > Phone, on the laptop only: turn the connection on, pair a phone with a code, and take one away. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import Row from "$lib/settings/Row.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import { fmtDate, fmtTime } from "$lib/fmt";
  import { saving } from "$lib/run";
  import { Sure } from "$lib/sure.svelte";
  import { qrPath } from "./qr";

  type Phone = { id: string; name: string; added: number; seen: number };
  type Info = { on: boolean; port: number; host: string; listening: boolean; error: string; phones: Phone[]; left: number };
  let { onerror }: { onerror: (e: unknown) => void } = $props();
  const sure = new Sure(); // a phone that is gone has to be paired again

  let info = $state<Info | null>(null);
  let host = $state("");
  let busy = $state(false), making = $state(false);
  let code = $state<{ code: string; url: string } | null>(null);
  let left = $state(0);
  let said = $state("");
  const picture = $derived(code?.url ? qrPath(code.url) : null);
  const when = (s: number) => { const d = new Date(s * 1000); return `${fmtDate(d, { day: "numeric", month: "short" })} at ${fmtTime(d, { hour: "2-digit", minute: "2-digit" })}`; };

  async function run(job: () => Promise<Info>) {
    busy = true;
    try { info = await job(); host = info.host; } catch (e) { onerror(e); }
    busy = false;
  }
  $effect(() => { run(() => invoke<Info>("link_info")); return stop; });

  const set = (on: boolean) => { stop(); said = ""; return run(() => saving(invoke<Info>("link_set", { on, host }))); };
  const remove = (p: Phone) => run(() => invoke<Info>("link_remove", { id: p.id }));

  // It can take longer than the switch waits for: a port that is taken is tried again each 10 seconds.
  $effect(() => {
    if (!info?.on || info.listening) return;
    const t = setInterval(() => invoke<Info>("link_info").then((i) => { if (!busy) info = i; }, () => {}), 3000);
    return () => clearInterval(t);
  });

  let timer: ReturnType<typeof setInterval> | undefined;
  let round = 0; // an answer that comes after Cancel, or after the page was left, is not for the code of now
  function stop() {
    round++;
    clearInterval(timer);
    if (code) invoke("link_pair_stop").catch(() => {});
    code = null;
  }
  async function pair() {
    stop(); said = "";
    const mine = round;
    making = true;
    try {
      const got = await invoke<{ code: string; seconds: number; url: string }>("link_pair").finally(() => (making = false));
      if (mine !== round) { invoke("link_pair_stop").catch(() => {}); return; }
      const had = new Set(info?.phones.map((p) => p.id));
      code = got;
      left = got.seconds;
      timer = setInterval(async () => {
        left--;
        const at = await invoke<Info>("link_info").catch(() => undefined);
        if (!at || mine !== round) return;
        info = at;
        const now = info.phones.find((p) => !had.has(p.id));
        if (now) said = `${now.name} is paired.`;
        else if (left <= 0 || !info.left) said = "That code has ended. Make a new one.";
        else return;
        clearInterval(timer);
        code = null;
      }, 1000);
    } catch (e) { onerror(e); }
  }
</script>

<Row label="Life OS on your phone" help={!info ? "…" : info.error || (info.listening ? "On. Only paired phones get in, through Tailscale." : info.on ? "Starting. It needs Life OS in the tray." : "Off. Nothing can connect.")}>
  <Switch label="Life OS on your phone" on={!!info?.on} disabled={!info || busy} onchange={set} />
</Row>
{#if info?.on}
  <Row label="Tailscale address" help="Leave it empty and Life OS finds it. It ends in .ts.net.">
    <input class="field txt" bind:value={host} placeholder="laptop.name.ts.net" aria-label="Tailscale address" autocomplete="off" spellcheck="false" onchange={() => set(true)} />
  </Row>
  <Row label="Pair a phone" help={said || "The code works for 2 minutes, for one phone."}>
    {#snippet detail()}
      {#if code}
        <div class="pair">
          {#if picture}
            <svg viewBox="-4 -4 {picture.size + 8} {picture.size + 8}" role="img" aria-label="QR picture of {code.url}" shape-rendering="crispEdges"><rect x="-4" y="-4" width="100%" height="100%" fill="#fff" /><path d={picture.d} fill="#000" /></svg>
          {/if}
          <div>
            <p>{code.url ? "1. Point the phone's camera here, or open" : "1. Add the Tailscale address above first."} {#if code.url}<b>{code.url}</b>{/if}</p>
            <p>2. Type this code on the phone:</p>
            <p class="code" aria-label="Code {code.code}">{code.code.slice(0, 3)} {code.code.slice(3)}</p>
            <p>{Math.floor(left / 60)}:{String(Math.max(0, left % 60)).padStart(2, "0")} left</p>
          </div>
        </div>
      {/if}
    {/snippet}
    {#if code}<button class="btn sm" onclick={stop}>Cancel</button>{:else}<button class="btn sm" disabled={!info.listening || making} onclick={pair}>Show a code</button>{/if}
  </Row>
{/if}
{#each info?.phones ?? [] as p (p.id)}
  <Row label={p.name} help="Last here {when(p.seen)}. Paired {when(p.added)}.">
    <button class="btn sm" disabled={busy} onclick={() => sure.hit(p.id, () => remove(p))} onblur={() => sure.key === p.id && (sure.key = "")} aria-label={sure.key === p.id ? `Confirm: remove ${p.name}` : `Remove ${p.name}`}>{sure.key === p.id ? "Remove?" : "Remove"}</button>
  </Row>
{/each}

<style>
  .txt { width: 260px; max-width: 100%; }
  .pair { display: flex; flex-wrap: wrap; gap: 20px; align-items: center; margin-top: 12px; font-size: 13px; }
  .pair svg { width: 176px; height: 176px; border-radius: 10px; }
  .pair p { margin: 0 0 6px; }
  .pair b { overflow-wrap: anywhere; user-select: text; }
  .code { font-size: 34px; font-weight: 700; letter-spacing: 0.08em; font-variant-numeric: tabular-nums; }
</style>

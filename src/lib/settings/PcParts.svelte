<!-- PC > Settings: a screenshot, a clip and a recording, then dictation with your words, the pill, and what lies over all windows.
     The small jobs of this PC show only while one of them needs a look; one that waits for a yes asks in the bell. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import { fmtDate, fmtTime } from "$lib/fmt";
  import Problem from "$lib/ui/Problem.svelte";
  import Capture from "./Capture.svelte";
  import Dictation from "./Dictation.svelte";
  import PillSays from "./PillSays.svelte";
  import Row from "./Row.svelte";
  import OnTop from "./OnTop.svelte";
  import Dictionary from "./Dictionary.svelte";
  import Waiting, { type Script } from "$lib/shell/Waiting.svelte";

  type Info = {
    dictation: boolean;
    model: string;
    model_found: boolean;
    background: boolean;
    tasks: { spaces: { key: string; me: string; at: string | null; lines: string[] | null }[]; log: string; waiting: Script[] };
  };
  let info = $state<Info | null>(null);
  let problem = $state("");
  const fail = (e: unknown) => (problem = String(e));
  function loadInfo() {
    invoke<Info>("settings_info").then((i) => (info = i), fail);
    invoke<{ set: boolean; current: boolean }>("tasks_admin_info").then((a) => (admin = a), () => {});
  }
  $effect(() => {
    untrack(loadInfo);
    window.addEventListener("focus", loadInfo); // back from Explorer or the Windows settings
    return () => window.removeEventListener("focus", loadInfo);
  });
  const open = (what: string) => invoke("settings_open", { what }).then(() => (problem = ""), fail);

  // ---- Admin tasks: set up through the Windows admin prompt ----
  let admin = $state<{ set: boolean; current: boolean } | null>(null);
  let settingUp = $state(false);
  let asked = $state(false); // one was answered here: its Undo stays
  async function setUpAdmin() {
    settingUp = true;
    try { await invoke("tasks_admin_setup"); problem = ""; } catch (e) { fail(e); }
    settingUp = false;
    loadInfo();
  }

  function when(at: string) {
    const d = new Date(at);
    if (isNaN(+d)) return at;
    const time = fmtTime(d, { hour: "2-digit", minute: "2-digit" });
    const days = Math.round((new Date().setHours(0, 0, 0, 0) - new Date(d).setHours(0, 0, 0, 0)) / 864e5);
    if (days === 0) return `today at ${time}`;
    if (days === 1) return `yesterday at ${time}`;
    return `${fmtDate(d, { day: "numeric", month: "short" })} at ${time}`;
  }
  // ", 2 done · 1 failed", or ", nothing to do" when the run had no lines at all.
  function summary(lines: string[]) {
    const n = (p: string) => lines.filter((l) => l.startsWith(p)).length;
    const parts = [[n("done "), "done"], [n("failed "), "failed"], [n("needs you"), "need you"], [n("waiting for you"), "wait for you"]].filter(([c]) => c).map(([c, w]) => `${c} ${w}`);
    return parts.length ? `, ${parts.join(" · ")}` : lines.length ? "" : ", nothing to do";
  }
  const spaceName = (k: string) => (k === "onedrive" ? "Jobs in OneDrive" : k === "dropbox" ? "Jobs in Dropbox" : k);
  /** Most people have no such scripts, and with all well nothing speaks of them. */
  const jobs = $derived(!!info?.tasks.spaces.length || !!admin?.set);
  const jobsBad = $derived(jobs && (!!info && !info.background || !!admin?.set && !admin.current || !!info?.tasks.spaces.some((s) => s.lines?.some((l) => /^(failed |needs you)/.test(l)))));
</script>

<Problem text={problem} />
{#if jobsBad}
  <section class="card" id="s-jobs">
    <h2>Small jobs need a look</h2>
    <Row label="Small jobs on this PC" help={!info ? "…" : info.background ? "Scripts that keep this PC in order. They run at start, after a change and every hour." : "Life OS is not in the tray, by the clock, so no jobs run. Sign in again, or start it."}>
      {#snippet detail()}
        {#each info?.tasks.spaces ?? [] as s (s.key)}
          <p class="status">
            <span class="led" class:good={info?.background && s.at} aria-hidden="true"></span>
            <b>{spaceName(s.key)}</b>
            {#if !s.me}this PC is not on its list of PCs{:else if s.at}last run {when(s.at)}{summary(s.lines ?? [])}{:else}no run yet{/if}
          </p>
          {#each (s.lines ?? []).filter((l) => !l.startsWith("done ") && !l.startsWith("waiting for you")).slice(0, 3) as l}
            <p class="line">{l}</p>
          {/each}
        {/each}
      {/snippet}
      <button class="btn sm" onclick={() => open("tasks-log")}>See past runs</button>
    </Row>
    <Row label="Jobs that need Windows permission" help={admin === null ? "…" : !admin.set ? "Set this up once, and Windows asks you once." : admin.current ? "Set up. Each of these jobs still asks you." : "Set up for an older Life OS. Update it."}>
      {#if admin && (!admin.set || !admin.current)}<button class="btn sm" disabled={settingUp} onclick={setUpAdmin}>{settingUp ? "Waiting for Windows…" : admin.set ? "Update" : "Set up"}</button>{/if}
    </Row>
  </section>
{/if}
<Capture />
<div class="talk">
  {#if info?.dictation}
    <section class="card" id="s-talk">
      <h2>Dictation</h2>
      <Dictation model={info.model_found ? "" : info.model} onerror={fail} />
    </section>
  {/if}
  <section class="card" id="s-words">
    <h2>Dictionary</h2>
    <Dictionary speech={info?.dictation} onerror={fail} />
  </section>
</div>
<div class="three">
  <section class="card" id="s-pill">
    <h2>Pill</h2>
    <PillSays onerror={fail} />
  </section>
  <section class="card" id="s-top">
    <h2>Always on top</h2>
    <OnTop onerror={fail} />
  </section>
</div>
{#if info?.tasks.waiting.length || asked} <!-- his own scripts, in no other place: nothing else speaks of them -->
  <section class="card" id="s-asks">
    <h2>Small jobs</h2>
    <Waiting items={info?.tasks.waiting ?? []} onerror={fail} ondone={() => { asked = true; loadInfo(); }} />
  </section>
{/if}

<style>
  .card { padding: 16px 20px 10px; scroll-margin-top: calc(var(--top) + 4px); }
  h2 { margin: 0 0 2px; font-size: 19px; font-weight: 700; }
  h2 + :global(.row)::before { display: none; }
  .card :global(.row) { padding-inline: 0; }
  .card :global(.row::before), .card :global(.fold > summary::before), .card :global(.fold > .in::before) { left: 0; }
  .card :global(.fold > summary) { --in: 0px; }
  .three { display: grid; grid-template-columns: repeat(auto-fit, minmax(270px, 1fr)); gap: 14px; align-items: start; }
  .talk { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 440px), 1fr)); gap: 14px; align-items: start; }
  .status { margin: 8px 0 0; font-size: 13px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .status b { margin-right: 4px; font-weight: 600; color: var(--ink); }
  .line { margin: 2px 0 0 14px; font-size: 13px; color: var(--ink-soft); overflow-wrap: anywhere; user-select: text; }
  .led { display: inline-block; width: 7px; height: 7px; margin-right: 7px; border-radius: 50%; background: var(--warn); vertical-align: 1px; }
  .led.good { background: var(--good); }
</style>

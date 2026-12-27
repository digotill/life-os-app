<!-- Settings > PC: the keys for a screenshot, a clip and a recording, the pill, dictation, and what runs by itself. The search of General
     shows these parts too (routes/settings/+page.svelte). -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { untrack } from "svelte";
  import { fmtDate, fmtTime } from "$lib/fmt";
  import { setPref } from "$lib/prefs.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Capture from "./Capture.svelte";
  import Dictation from "./Dictation.svelte";
  import Fold from "./Fold.svelte";
  import Part from "./Part.svelte";
  import PillSays from "./PillSays.svelte";
  import Row from "./Row.svelte";
  import Switch from "./Switch.svelte";

  let { open: opened = $bindable({}) }: { /** which parts are open */ open?: Record<string, boolean> } = $props();
  type Info = {
    dictation: boolean;
    startup: { command: string | null; off: boolean };
    background: boolean;
    tasks: { spaces: { key: string; me: string; at: string | null; lines: string[] | null }[]; log: string };
  };
  let info = $state<Info | null>(null);
  let problem = $state("");
  const fail = (e: unknown) => (problem = String(e));
  const save = (k: Parameters<typeof setPref>[0], v: never) => setPref(k, v).then(() => (problem = ""), fail);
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
  async function setUpAdmin() {
    settingUp = true;
    try { await invoke("tasks_admin_setup"); problem = ""; } catch (e) { fail(e); }
    settingUp = false;
    loadInfo();
  }

  // ---- Start-up ----

  let starting = false;
  async function setStartup(on: boolean) {
    if (starting) return; // Windows takes a moment, and two at once would cross
    starting = true;
    try {
      const startup = await invoke<Info["startup"]>("settings_startup", { on });
      if (info) info.startup = startup;
      problem = "";
    } catch (e) {
      fail(e);
    }
    starting = false;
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
  /** Most people have no such scripts: then nothing speaks of them. */
  const jobs = $derived(!!info?.tasks.spaces.length || !!admin?.set);
  const jobsOff = $derived(jobs && (!!info && !info.background || !!admin?.set && !admin.current));
</script>

<Problem text={problem} />
<Part id="capture" title="Capture" icon="/settings/capture" line="Screenshots, clips and recordings" tell="Keys for a screenshot, a clip and a recording." bind:open={opened.capture}>
  <Capture live={!!opened.capture} />
</Part>
<Part id="pill" title="Pill" icon="/settings#pill" line="What it may say, and its blur" tell="When the pill may show, and for what." bind:open={opened.pill}>
  <PillSays onerror={fail} />
</Part>
{#if info?.dictation}
  <Part id="talk" title="Dictation" icon="/settings#talk" line="Talk, and it types for you" tell="Talk, and it types for you." bind:open={opened.talk}>
    <Dictation {save} />
  </Part>
{/if}
<Part id="start" title="This PC" icon="/settings#start" line={jobs ? "Start at sign-in, small jobs" : "Start at sign-in"} flag={jobsOff ? "Needs a look" : ""} tell={jobs ? "Start at sign-in, and small jobs." : "Start at sign-in."} bind:open={opened.start}>
  <Row label="Start at sign-in" help={!info ? "…" : info.startup.off ? "Windows has it switched off. This switch turns it on again." : "Quietly in the tray, by the clock."}>
    {#snippet detail()}
      {#if info?.startup.command}<p class="path">{info.startup.command}</p>{/if}
    {/snippet}
    {#if info}
      <Switch label="Start Life OS at sign-in" on={!!info.startup.command && !info.startup.off} onchange={setStartup} />
    {/if}
  </Row>
  {#if jobs}<Fold label="Small jobs" hint="Scripts that keep this PC in order" flag={jobsOff ? "Needs a look" : ""}>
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
  </Fold>{/if}
</Part>

<style>
  .path { margin: 6px 0 0; font-size: 12.5px; color: var(--ink-soft); overflow-wrap: anywhere; user-select: text; }
  .status { margin: 8px 0 0; font-size: 13px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .status b { margin-right: 4px; font-weight: 600; color: var(--ink); }
  .line { margin: 2px 0 0 14px; font-size: 13px; color: var(--ink-soft); overflow-wrap: anywhere; user-select: text; }
  .led { display: inline-block; width: 7px; height: 7px; margin-right: 7px; border-radius: 50%; background: var(--warn); vertical-align: 1px; }
  .led.good { background: var(--good); }
</style>

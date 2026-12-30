<!-- The evening page: what is still in your head, said or typed for five minutes. It is a brain dump of its own, saved while it comes.
     Then each thought is kept, or goes to tomorrow with one press, and the window turns dark. -->
<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import { fade } from "svelte/transition";
  import { portal } from "$lib/media/portal";
  import { dialog } from "$lib/media/dialog";
  import { addItem } from "$lib/plan";
  import { when, ymd } from "$lib/plan-logic";
  import { onPhone } from "$lib/phone";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { typedDay } from "$lib/typed-day";
  import { onBack } from "$lib/ui/back";
  import Problem from "$lib/ui/Problem.svelte";
  import Select from "$lib/ui/Select.svelte";
  import { ear, listen, stop, takesWords } from "./dump-ear.svelte";
  import { withSaid } from "./dump-logic";
  import { evening } from "./evening.svelte";
  import { nextDay, thoughts, TIMES } from "./evening-logic";
  import { Keeper } from "./keep.svelte";
  import { dumpText } from "./kinds";
  import Thoughts from "./Thoughts.svelte";

  const FIVE = 300;
  const mic = !onPhone();
  let at = $state<"say" | "sort" | "dark">("say");
  let body = $state(""), problem = $state(""), busy = $state(false), secs = $state(0);
  let box = $state<HTMLTextAreaElement>(), done = $state<HTMLButtonElement>();
  const text = new Keeper(dumpText, () => ({ body }), (v) => { body = v.body; });
  text.open("", { v: { body: "" }, mtime: 0 });
  const letGo = !mic ? () => {} : takesWords({ put: (lines) => { body = lines.reduce((t, l) => withSaid(t, l.text, l.fresh), body); text.edit(); tick().then(() => box?.scrollTo({ top: box.scrollHeight })); }, save: () => text.flush() });
  onDestroy(letGo);

  // Five minutes from the first word. Then it says so and takes no word away.
  $effect(() => {
    if (at !== "say" || !(ear.on || body.trim())) return;
    const t = setInterval(() => (secs += 1), 1000);
    return () => clearInterval(t);
  });

  type Row = { words: string; /** what the to-do says, and its day */ text: string; date: string; on: boolean; sent: boolean };
  let rows = $state<Row[]>([]);
  const today = ymd(new Date());
  async function sort() {
    if (busy) return;
    busy = true;
    await stop();
    const ok = await text.flush();
    busy = false;
    if (!ok) return;
    if (!body.trim()) return void dark();
    // A day in the words is where it goes. All the rest is only kept, until it is pressed.
    rows = thoughts(body).map((words) => { const r = typedDay(words, new Date()); return { words, text: r.date ? r.text : words, date: r.date || nextDay(new Date()), on: !!r.date, sent: false }; });
    at = "sort";
    await tick();
    done?.focus();
  }
  async function dark() {
    if (busy) return;
    busy = true; problem = "";
    await tick(); // the press that asked for the dark must not end it
    try {
      for (const r of rows) if (r.on && !r.sent) { await addItem("todo.md", r.text, r.date); r.sent = true; } // pressed again after a fault, none comes twice
      at = "dark";
      setPref("eveningDone", Date.now()).catch(() => {});
    } catch (e) { problem = `Your words are saved, but not all of them are in To-do. ${e}`; }
    busy = false;
  }
  async function shut() {
    if (at !== "dark") { await stop(); if (!(await text.flush())) return; }
    away();
  }
  const away = () => { evening.open = false; window.dispatchEvent(new Event("focus")); }; // the lists behind it read again
  $effect(() => onBack(() => shut()));
  /** In the dark any key or press brings the app back, and does nothing else. */
  function wake(e: Event) { if (at === "dark") { e.preventDefault(); e.stopPropagation(); if (!(e as KeyboardEvent).repeat) away(); } }
  const key = (e: KeyboardEvent) => { if (at === "dark") return wake(e); if (e.key === "Escape" && !e.defaultPrevented) { e.preventDefault(); e.stopPropagation(); shut(); } };
  const start = (el: HTMLElement) => el.focus();
  const first = (el: HTMLElement) => void el.querySelector("textarea")?.focus(); // after `portal`: a node that is moved loses the focus
</script>

<!-- `data-watched`: no scene lights up over it (idle/away.svelte.ts) -->
<!-- svelte-ignore a11y_no_noninteractive_element_interactions, a11y_click_events_have_key_events -->
<div class="evening nobar {at}" data-watched data-scheme="dark" use:portal use:dialog use:first role="dialog" aria-modal="true" aria-label="Evening" tabindex="-1" onkeydown={key} onclick={wake} transition:fade={{ duration: 300 }}>
  {#if at === "dark"}
    <p class="gone" in:fade={{ duration: 700 }}>{rows.length ? "All of it is written down. You can let go." : "Good night."}</p>
  {:else}
    <button class="x" aria-label="Close" onclick={shut}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M4 4l8 8M12 4l-8 8" /></svg></button>
    <div class="mid">
      <h1 class="serif-i">{at === "say" ? "What is still in your head?" : "All of it is written down."}</h1>
      <Problem text={text.problem || ear.problem || problem} drop={text.problem ? () => text.drop() : undefined} />
      {#if at === "say"}
        <textarea bind:this={box} bind:value={body} use:start data-prose aria-label="What is still in your head" placeholder={mic ? "Say it or type it" : "Type it"} oninput={() => text.edit()} onblur={() => text.flush()}></textarea>
        <div class="time" role="progressbar" aria-label="Five minutes" aria-valuemin="0" aria-valuemax={FIVE} aria-valuenow={Math.min(secs, FIVE)}><i style:transform="scaleX({Math.min(1, secs / FIVE)})"></i></div>
        <div class="acts">
          {#if mic}<button class="btn mic" class:on={ear.on} aria-pressed={ear.on} disabled={ear.writes} onclick={() => (ear.on ? stop() : listen())}><i style:transform="scale({ear.on ? 1 + 0.9 * ear.bars[ear.bars.length - 1] : 1})" aria-hidden="true"></i>{ear.writes ? "Writing" : ear.on ? "Stop listening" : "Listen"}</button>{/if}
          <button class="btn" class:pri={!!body.trim() || ear.on} disabled={busy} onclick={sort}>{body.trim() || ear.on ? "That is all" : "Nothing tonight"}</button>
        </div>
        <p class="soft" role="status">{secs >= FIVE ? "Five minutes. Stop when you like." : ""}</p>
        <div class="ask"><span>Asks every evening at</span><Select class="sm" label="When the evening page asks" value={prefs.eveningAt} options={[...new Set([...TIMES, prefs.eveningAt])].map((value) => ({ value, label: value || "Never" }))} onchange={(v) => setPref("eveningAt", v).catch((e) => (problem = String(e)))} /></div>
      {:else}
        <p class="soft">Press what tomorrow needs. The rest stays in Brain dump.</p>
        <div class="rows nobar"><Thoughts rows={rows.map((r) => ({ words: r.words, says: r.on ? when(r.date, today) : "Kept", on: r.on, off: r.sent || busy }))} onpress={(i) => (rows[i].on = !rows[i].on)} /></div>
        <div class="acts"><button class="btn" disabled={busy} onclick={() => { if (!rows.some((r) => r.sent)) at = "say"; }}>Back</button><button class="btn pri" bind:this={done} disabled={busy} onclick={dark}>Good night</button></div>
      {/if}
    </div>
  {/if}
</div>

<style>
  .evening { position: fixed; inset: 0 -4px -4px 0; z-index: 90; display: grid; place-items: center; padding: 40px 24px; overflow-y: auto; background: #14100f; color: var(--ink); outline: none; transition: background-color 900ms var(--ease-out); }
  .evening.dark { background: #000; cursor: none; }
  .gone { font-size: 22px; color: #8d8380; animation: out 1800ms 5s var(--ease-out) forwards; }
  @keyframes out { to { opacity: 0; } }
  .x { position: absolute; top: 20px; right: 24px; display: grid; place-items: center; width: 44px; height: 44px; border-radius: 50%; color: var(--ink-soft); }
  svg { width: 16px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; }
  .mid { display: grid; gap: 18px; width: min(680px, 100%); }
  h1 { margin: 0; font-size: 52px; font-weight: 400; line-height: 1.1; text-align: center; text-wrap: balance; }
  textarea { width: 100%; height: min(300px, 36vh); padding: 20px 24px; border: 0; border-radius: 24px; resize: none; background: rgb(255 255 255 / 0.06); color: inherit; font: inherit; font-size: 18px; line-height: 1.6; }
  textarea:focus-visible { outline: 1px solid rgb(255 255 255 / 0.2); }
  .time { height: 3px; border-radius: 9px; overflow: hidden; background: rgb(255 255 255 / 0.08); }
  .time i { display: block; height: 100%; background: rgb(255 255 255 / 0.4); transform-origin: left; transition: transform 1s linear; }
  .acts { display: flex; justify-content: center; gap: 12px; }
  .acts .btn { min-height: 48px; padding: 8px 26px; font-size: 16px; }
  .mic i { width: 10px; height: 10px; border-radius: 50%; background: currentColor; opacity: 0.6; transition: transform 90ms linear; }
  .mic.on i { background: var(--accent); opacity: 1; }
  .soft { min-height: 1.5em; margin: 0; text-align: center; color: var(--ink-soft); }
  .ask { display: flex; align-items: center; justify-content: center; gap: 10px; font-size: 14px; color: var(--ink-soft); }
  .rows { max-height: 46vh; overflow-y: auto; }
  @media (max-width: 720px) { h1 { font-size: 34px; } .acts { flex-wrap: wrap; } .acts .btn { flex: 1 1 140px; } }
</style>

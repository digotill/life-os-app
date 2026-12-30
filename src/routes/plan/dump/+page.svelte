<!-- Brain dump: one press, and everything said becomes text until the next press, also while other pages are open. Typing works at the same
     time. One file for each in brain-dump\. The words stay as they came; Jarvis can sort them into tasks, bugs and ideas under them. -->
<script lang="ts">
  import { onDestroy, tick } from "svelte";
  import { fmtDate } from "$lib/fmt";
  import { attempt } from "$lib/run";
  import { deleteDump, dumps, moveLine, sortDump, type Dump } from "$lib/mind/dump";
  import { clockOf, countWords, firstWords, withSaid } from "$lib/mind/dump-logic";
  import { evening } from "$lib/mind/evening.svelte";
  import { ear, listen, stop, takesWords, type Line } from "$lib/mind/dump-ear.svelte";
  import DumpSteps from "$lib/mind/DumpSteps.svelte";
  import { Keeper } from "$lib/mind/keep.svelte";
  import { dumpText } from "$lib/mind/kinds";
  import PickTodos from "$lib/mind/PickTodos.svelte";
  import SaveLine from "$lib/mind/SaveLine.svelte";
  import { onPhone } from "$lib/phone";
  import { parse, ymd } from "$lib/plan-logic";
  import { remember } from "$lib/remember";
  import { opensAt, opensOnNew } from "$lib/shell/new.svelte";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import { calm } from "$lib/claude";
  import { offerBack } from "$lib/undo.svelte";

  const mic = !onPhone(); // the microphone of the laptop is not for a phone
  const kept = remember("dump", () => ({ list }));
  let list: Dump[] = $state.raw(kept.list ?? []);
  let body = $state("");
  let problem = $state("");
  let picking = $state(false); // the thoughts stand as rows, to send to To-do without Jarvis
  let ready = $state(false); // the text of today stands in the field
  let box = $state<HTMLTextAreaElement>();
  const text = new Keeper(dumpText, () => ({ body }), (v) => { body = v.body; });

  async function load() {
    try { list = await dumps(); problem = ""; return true; } catch (e) { problem = String(e); return false; }
  }
  const write = (d?: Dump) => text.open(d?.file ?? "", { v: { body: d?.body ?? "" }, mtime: d?.mtime ?? 0 });
  const ofToday = () => list.find((d) => d.at.startsWith(ymd(new Date())));
  let day = ymd(new Date()), touched = 0; // the day of the last look, and the time of the last word
  /** The page can stay open for days: a new day begins with a dump of its own. Not in the middle of one. */
  async function newDay() {
    const now = ymd(new Date()), was = text.id;
    if (now === day || ear.on || ear.writes || Date.now() - touched < 3_600_000 || !(await text.flush())) return;
    day = now;
    await load();
    if (text.id === was) write(ofToday());
  }
  let letGo = () => {}, gone = false;
  (async () => {
    await text.ready;
    await load();
    write(ofToday()); // the one of today goes on
    ready = true;
    if (gone) return;
    letGo = takesWords({ put: hear, save: () => text.flush() });
  })();
  onDestroy(() => { gone = true; letGo(); });
  $effect(() => {
    const f = async () => {
      if (!ready) return;
      await newDay();
      const there = await text.look(async () => { const ok = await load(), d = list.find((x) => x.file === text.id); return ok && text.id ? d && { v: { body: d.body }, mtime: d.mtime } : { v: { body }, mtime: 0 }; });
      if (!there) write(); // deleted elsewhere
    };
    window.addEventListener("focus", f);
    return () => window.removeEventListener("focus", f);
  });

  // ---- Words that were heard ----

  let typedAt = -Infinity;
  /** They go under all that stands there. The cursor stays with what he types; one that only waited at the end goes along. */
  function hear(lines: Line[]) {
    const el = box, inIt = !!el && document.activeElement === el, busy = inIt && performance.now() - typedAt < 2000;
    const [a, b, top] = [el?.selectionStart ?? 0, el?.selectionEnd ?? 0, el?.scrollTop ?? 0];
    const follows = !el || el.scrollHeight - el.scrollTop - el.clientHeight < 40, last = a === body.length;
    touched = Date.now();
    body = lines.reduce((t, l, i) => withSaid(t, l.text, l.fresh || (busy && !i)), body);
    text.edit();
    tick().then(() => {
      if (!el) return;
      if (inIt) { if (last && !busy) el.setSelectionRange(body.length, body.length); else el.setSelectionRange(a, b); }
      el.scrollTop = follows ? el.scrollHeight : top;
    });
  }

  // ---- One and the others ----

  /** Opens another one, or an empty one. What is being said belongs to the one that is open, so that ends first. */
  async function show(d?: Dump) {
    day = ymd(new Date());
    await stop();
    if (!(await text.flush())) return;
    await load();
    write(d && list.find((x) => x.file === d.file));
    picking = false;
    await tick();
    if (!d) box?.focus(); else box?.scrollIntoView({ block: "center" });
  }
  opensOnNew(() => { if (mic) listen(); });
  opensAt("evening", () => (evening.open = true)); // the note of the evening leads here
  opensAt("dump", async (f) => { day = ymd(new Date()); await text.ready; await load(); const d = list.find((x) => x.file === f); if (d) show(d); });

  async function remove() {
    await stop();
    if (!(await text.flush()) || !text.id) return;
    const file = text.id;
    if (await attempt(() => deleteDump(file), load, (m) => (problem = m))) { write(); picking = false; }
  }

  // ---- Sorted ----

  const open = $derived(list.find((d) => d.file === text.id));
  let sorting = $state(""), wrong = $state(""); // the file that Jarvis reads now, and why he could not
  async function sort() {
    wrong = "";
    if (sorting || !(await text.flush()) || !text.id) return;
    const file = (sorting = text.id);
    try { await sortDump(file); } catch (e) { wrong = String(e); }
    await again(); // the file has a new time, and To-do may show too
    sorting = "";
    await tick();
    if (!wrong && file === text.id && !ear.on) document.querySelector(".walk")?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }
  const PARTS = [["bugs", "Bugs"], ["ideas", "Ideas"]] as const;
  const parts = $derived(PARTS.map(([key, name]) => ({ key, name, all: open?.sorted?.[key] ?? [] })).filter((p) => p.all.length));

  async function pick() { if (picking) picking = false; else if ((await text.flush()) && text.id) picking = true; }

  /** After a change of the file: its new time belongs to the text in the field too. */
  const again = async () => { await load(); window.dispatchEvent(new Event("focus")); };
  async function takeUp(words: string) {
    const file = text.id, at = open?.sorted?.ideas.findIndex((t) => t.text === words) ?? 0;
    if (file && (await attempt(() => moveLine(file, words, "ideas", "tasks", 0), again, (m) => (problem = m)))) offerBack("Taken up:", words, async () => { await moveLine(file, words, "tasks", "ideas", at); await again(); });
  }

  let copied = $state("");
  async function copy(what: string, words: string) {
    try { await navigator.clipboard.writeText(words); copied = what; setTimeout(() => { if (copied === what) copied = ""; }, 1600); } catch (e) { problem = String(e); }
  }

  // ---- Earlier ones ----

  const FIRST = 12;
  let most = $state(FIRST);
  const others = $derived(list.filter((d) => d.file !== text.id));
  const when = (d: Dump) => (d.at ? `${fmtDate(parse(d.at.slice(0, 10)), { weekday: "short", day: "numeric", month: "short" })}, ${d.at.slice(11)}` : d.file);
  const words = $derived(countWords(body));
  const many = (n: number) => `${n.toLocaleString("en-GB")} ${n === 1 ? "word" : "words"}`;
</script>

<header class="page-head">
  <div><h1 class="page-title rise">Brain dump</h1></div>
  <div class="acts rise" style="--d: 40ms">
    <!-- First, so Evening keeps its place when it comes. -->
    {#if body.trim()}<button class="btn" onclick={() => show()}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>New</button>{/if}
    <button class="btn" onclick={async () => { await stop(); if (await text.flush()) evening.open = true; }}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M13 9.6A5.6 5.6 0 0 1 6.4 3 5.6 5.6 0 1 0 13 9.6z" /></svg>Evening</button>
  </div>
</header>
<Problem text={text.problem || problem} drop={text.problem ? () => text.drop() : undefined} />

<section class="card dump rise" style="--d: 60ms" data-tell="Say or type all that is on your mind">
  {#if mic}
    <div class="talk">
      <button class="mic" class:on={ear.on} aria-pressed={ear.on} aria-label={ear.on ? "Stop listening" : "Start listening"} disabled={!ready || ear.writes} onclick={() => (ear.on ? stop() : listen())}>
        <i style:transform="scale({ear.on ? 1 + 0.45 * ear.bars[ear.bars.length - 1] : 1})" aria-hidden="true"></i>
        <svg viewBox="0 0 24 24" aria-hidden="true">{#if ear.on}<rect class="full" x="7.5" y="7.5" width="9" height="9" rx="2" />{:else}<rect x="9" y="3" width="6" height="11" rx="3" /><path d="M5.5 11.5a6.5 6.5 0 0 0 13 0M12 18v3" />{/if}</svg>
      </button>
      <div class="how">
        <b role="status">{ear.on ? "Listening" : ear.writes ? "Writing your last words" : "Press and talk"}{#if ear.on}<span class="time" aria-hidden="true">{clockOf(ear.secs)}</span>{/if}</b>
        <span class:bad={!!ear.problem}>{ear.problem || (ear.on ? "Open any page you like, it goes on until you stop it." : ear.note)}</span>
      </div>
    </div>
  {/if}
  {#if ready}
    <textarea class="scrolls" data-at bind:this={box} bind:value={body} oninput={() => { typedAt = performance.now(); touched = Date.now(); text.edit(); }} onblur={() => text.flush()} rows="9" placeholder={mic ? "Or type it here" : "Type it here"} aria-label="Brain dump"></textarea>
  {:else}<div class="wait"><Skeleton id="dump" cards={1} lines={6} h={220} /></div>{/if}
  <footer class:none={!words && !text.id}>
    <span class="left">{#if words}{many(words)}{/if}</span>
    <SaveLine of={text} />
    <button class="btn" disabled={!words} onclick={() => copy("all", body)}>{copied === "all" ? "Copied" : "Copy all"}</button>
    <button class="btn" disabled={!text.id} onclick={remove}>Delete</button>
    {#if !open?.sorted}<button class="btn" aria-expanded={picking} disabled={!words || ear.writes} onclick={pick}>Pick to-dos</button>{/if}
    <button class="btn" class:pri={!!words && !ear.on && !open?.sorted} disabled={!words || !!sorting || ear.writes} onclick={sort}>{sorting ? "Jarvis sorts it" : open?.sorted ? "Sort again" : "Sort with Jarvis"}</button>
  </footer>
  {#if wrong}<div class="wrong" role="alert"><p class:bad={!calm(wrong)}>{wrong}</p><KeyLink problem={wrong} /></div>{/if}
</section>

{#if picking && text.id && words && !open?.sorted}<PickTodos file={text.id} {body} onproblem={(m) => (problem = m)} />{/if}
{#if open?.sorted?.tasks.length}
  <DumpSteps dump={open} load={again} copied={copied === "tasks"} oncopy={() => copy("tasks", open?.sorted?.tasks.map((t) => `- ${t.text}`).join("\n") ?? "")} />
{/if}
{#if parts.length}
  <div class="parts">
    {#each parts as p (p.key)}
      <section class="card" data-tell="What Jarvis found in your words">
        <h2><span>{p.name} <small>{p.all.length}</small></span>
          <button class="btn sm copy" aria-label="Copy {p.name.toLowerCase()}" onclick={() => copy(p.key, p.all.map((t) => `- ${t.text}`).join("\n"))}>{copied === p.key ? "Copied" : "Copy"}</button>
        </h2>
        <ul>
          {#each p.all as t, i (i)}
            <li><span class="what">{t.text}</span>
              {#if p.key === "ideas"}<button class="btn sm" aria-label="Do it: {t.text}" onclick={() => takeUp(t.text)}>Do it</button>{/if}
            </li>
          {/each}
        </ul>
      </section>
    {/each}
  </div>
{/if}

{#if others.length}
  <section class="card" data-tell="Your earlier brain dumps">
    <h2>Earlier</h2>
    <ul class="old">
      {#each others.slice(0, most) as d (d.file)}
        <li><button onclick={() => show(d)}><span class="when">{when(d)}</span><span class="first">{firstWords(d.body) || "Empty"}</span><span class="n">{many(countWords(d.body))}</span></button></li>
      {/each}
    </ul>
    {#if others.length > most}<button class="btn sm" onclick={() => (most += 40)}>Show more</button>{/if}
  </section>
{/if}

<style>
  section { margin-bottom: 16px; padding: 20px 22px; }
  .talk { display: flex; align-items: center; gap: 18px; margin-bottom: 14px; }
  .mic { position: relative; flex: none; display: grid; place-items: center; width: 64px; height: 64px; border-radius: 50%; background: var(--accent); color: var(--accent-ink); transition: transform 120ms var(--ease-out), opacity 120ms; }
  .mic:active { transform: scale(0.96); }
  .mic:disabled { opacity: 0.5; }
  .mic i { position: absolute; inset: 0; border-radius: 50%; background: var(--accent); opacity: 0; transition: transform 90ms linear, opacity 160ms; }
  .mic.on i { opacity: 0.28; }
  .mic svg { position: relative; width: 28px; height: 28px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .full { fill: currentColor; }
  .how { min-width: 0; display: grid; gap: 2px; }
  .how b { font-size: 18px; font-weight: 650; }
  .time { margin-left: 10px; font-weight: 500; font-variant-numeric: tabular-nums; color: var(--ink-soft); }
  .how > span { min-height: 1.5em; font-size: 14px; color: var(--ink-soft); overflow-wrap: anywhere; }
  .how .bad, .bad { color: var(--bad); }
  textarea { display: block; width: 100%; min-height: 240px; max-height: max(240px, calc(100dvh - 400px)); field-sizing: content; overflow-y: auto; resize: none; border: 0; background: none; padding: 8px 0 4px; font-size: 16.5px; line-height: 1.6; }
  textarea:focus-visible { outline: none; } /* the caret says where you are */
  .wait { min-height: 240px; }
  footer { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; margin-top: 12px; }
  .left { margin-right: auto; font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  footer .btn { justify-content: center; }
  .none .btn { visibility: hidden; } /* nothing to copy or sort yet, and the row keeps its height */
  footer .btn:nth-of-type(1) { min-width: 92px; } /* "Copied" takes no other room */
  footer .btn:last-child { min-width: 148px; }
  .wrong { display: flex; flex-wrap: wrap; align-items: center; justify-content: flex-end; gap: 8px 12px; margin-top: 10px; font-size: 14px; }
  .wrong p { margin: 0; }
  .parts { display: grid; grid-template-columns: repeat(auto-fit, minmax(290px, 1fr)); align-items: start; gap: 0 16px; }
  h2 { display: flex; align-items: center; gap: 8px; min-height: 30px; margin: 0 0 6px; font-size: 16px; font-weight: 650; }
  h2 > span { margin-right: auto; }
  small { font-size: 14px; font-weight: 500; color: var(--ink-soft); }
  .copy { min-width: 66px; justify-content: center; }
  ul { list-style: none; margin: 0; padding: 0; }
  .parts li { display: flex; align-items: center; gap: 10px; min-height: 40px; padding: 6px 0; border-top: 1px solid var(--line); }
  .parts li:first-child { border-top: 0; }
  .what { flex: 1; min-width: 0; overflow-wrap: anywhere; font-size: 14.5px; line-height: 1.45; }
  li .btn { flex: none; }
  .old button { display: flex; align-items: baseline; gap: 14px; width: calc(100% + 20px); margin: 0 -10px; min-height: 40px; padding: 9px 10px; border-radius: 12px; text-align: left; font-size: 14.5px; }
  @media (hover: hover) and (pointer: fine) { .old button:hover { background: var(--soft); } }
  .when { flex: none; min-width: 164px; white-space: nowrap; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .first { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .n { flex: none; font-size: 13px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  @media (max-width: 720px) {
    .old button { flex-wrap: wrap; gap: 2px 14px; min-height: 44px; }
    .first { order: 3; flex: 1 1 100%; }
    .when { min-width: 0; flex: 1; }
    section { padding: 16px; }
    footer .btn { flex: 1 1 auto; }
    .none .btn { display: none; }
    .left { flex: 1 1 40%; }
  }
</style>

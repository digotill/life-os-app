<!-- Jarvis: a chat with the user's Claude about the Life OS folder (jarvis.rs). Answers show as they are written; the pages it
     read are linked under each one; changes show as cards. With no internet, the lines of the files answer (ask.rs).
     An empty chat greets, with the box in the middle; the first question moves it down to its place. Below it stand the small tools that
     Jarvis built (src/lib/make): one that is opened takes the page, and Back leads here. So does the terminal (src/lib/term). -->
<script lang="ts">
  import { untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { isTauri } from "@tauri-apps/api/core";
  import { afterNavigate, goto } from "$app/navigation";
  import { nowAt } from "$lib/moved";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { jarvis, busy, send, stop, fresh, heads, open, press, shots, type Card, type Turn, type Used } from "$lib/mind/jarvis.svelte";
  import { fileName, waiting, wordsOf } from "$lib/mind/jarvis-logic";
  import { listen, mic, stop as quiet } from "$lib/mind/mic.svelte";
  import { show as talkHere, speak } from "$lib/mind/helper.svelte";
  import { talk as aloud } from "$lib/mind/talk.svelte";
  import { likely, PLAN } from "$lib/mind/jarvis-start";
  import { facts } from "$lib/mind/jarvis-facts";
  import { asJpeg } from "$lib/mind/jpeg";
  import { MODELS, more, pictureIn, type Model } from "$lib/mind/more-logic";
  import { begin as helpWith, close as helped, help } from "$lib/mind/help.svelte";
  import { calm, needsKey } from "$lib/claude";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import Select from "$lib/ui/Select.svelte";
  import Chats from "$lib/mind/Chats.svelte";
  import DayHelp from "$lib/mind/DayHelp.svelte";
  import Answer from "$lib/mind/Answer.svelte";
  import { hrefOf, type Passage } from "$lib/mind/ask-logic";
  import LocalFind from "$lib/mind/LocalFind.svelte";
  import { onBack } from "$lib/ui/back";
  import { onPhone, phone } from "$lib/phone";
  import Bench from "$lib/make/Bench.svelte";
  import OpenIn from "$lib/make/OpenIn.svelte";
  import Tiles from "$lib/make/Tiles.svelte";
  import { hear, load, make, show as showTool } from "$lib/make/make.svelte";
  import Term from "$lib/term/View.svelte";
  import { enter as toTerm, term } from "$lib/term/term.svelte";
  import { opensAt } from "$lib/shell/new.svelte";
  import { prefs, setPref } from "$lib/prefs.svelte";
  import { fmtDate } from "$lib/fmt";
  import { clock } from "$lib/media/lib-logic";
  import { parse } from "$lib/plan-logic";
  import { spring } from "$lib/projects/motion";
  import { remember, sameOr } from "$lib/remember";
  import { closes } from "$lib/shell/first.svelte";
  import { leaves } from "$lib/shell/keep.svelte";

  // The microphone is the one of the laptop; a phone has it on its own keyboard.
  const desk = isTauri();
  leaves(() => void quiet()); // what he said stands in the box when he is back
  leaves(() => { if (needsKey(jarvis.error)) jarvis.error = ""; }); // its button leads to the key: back from there the question can go out again

  // The tools of this page. A paired phone has none: they are built and run on the laptop.
  const tools = !onPhone();
  $effect(() => { if (!tools) return; untrack(() => { hear(); load(); }); window.addEventListener("focus", load); return () => window.removeEventListener("focus", load); });
  opensAt("tool", (name) => { if (tools) { term.show = false; showTool(name); } });
  // The one field finds the parts of this page by name: /jarvis?open=terminal
  opensAt("open", (part) => {
    if (part === "remembers") return void goto("/jarvis/settings#s-remembers", { replaceState: true });
    if (part === "terminal") { if (tools) toTerm(); return; }
    Object.assign(make, { open: "", front: false });
    term.show = false;
    shut();
    if (part === "plan" || part === "now") helpWith(part);
  });
  const bench = $derived(!!make.open || make.front);

  let field = $state<HTMLTextAreaElement>();
  let talk = $state<HTMLDivElement>();
  let bar = $state<HTMLFormElement>();
  let past = $state(false); // the list of earlier chats is open
  const shut = () => { past = false; };
  const kept = remember("jarvis", () => ({ asks }));
  let asks: string[] = $state.raw(kept.asks ?? []); // the likely questions
  let stick = true; // the talk follows the answer, until one scrolls up
  let early = $state(false); // a first question that went out just now

  // A question stands in the talk from the moment it is sent. The first one waits a moment: with no key the box need not move at all.
  const turns = $derived<Turn[]>([...(jarvis.chat?.turns ?? []), ...(jarvis.asking && !early ? [{ q: jarvis.asking, a: "", doing: "Thinks", files: [], cards: [], problem: "", done: false, pic: !!jarvis.showing }] : [])]);
  const shot = (n: number) => shots[`${jarvis.chat?.id}.${n}`] ?? (n === jarvis.chat?.turns.length || !jarvis.chat ? jarvis.showing : "");
  const empty = $derived(!turns.length && !jarvis.offline);
  /** The greeting shows, with the box in the middle. */
  const start = $derived(empty && !past && !help.kind && !bench && !term.show);
  /** An own question rises to its place; one that was there already stands. */
  const rise = (node: HTMLElement, sent: boolean) => { if (sent) node.animate([{ opacity: 0, transform: "translateY(10px) scale(0.97)" }, { opacity: 1, transform: "none" }], spring(360, 0.9)); };

  $effect(() => { jarvis.ask; if (field && !phone.current) field.focus({ preventScroll: true }); });
  $effect(() => (mic.on ? onBack(() => void quiet(false)) : undefined));
  $effect(() => (past ? onBack(shut) : undefined));
  closes(() => past, shut);
  const helps = $derived(!!help.kind && !turns.length && !past && !bench && !term.show); // What now? and Plan my day stand in place of the greeting
  $effect(() => (helps ? onBack(helped) : undefined));
  closes(() => helps, helped);
  // The key and what may be sent stood here once: an old address such as /jarvis#s-key goes on to the tab Settings.
  afterNavigate(({ to }) => { const at = to ? to.url.pathname + to.url.hash : "", now = nowAt(at); if (at.startsWith("/jarvis#") && now !== at) void goto(now, { replaceState: true }); });

  // The box goes from the middle to its place at the end, and back, from wherever it is.
  let was = 0;
  $effect.pre(() => { start; was = untrack(() => bar?.getBoundingClientRect().top ?? NaN); });
  $effect(() => {
    start;
    const node = untrack(() => bar);
    if (!node || Number.isNaN(was)) return;
    for (const a of node.getAnimations()) if (a.id === "box") a.cancel();
    const by = was - node.getBoundingClientRect().top;
    if (Math.abs(by) > 1) node.animate([{ transform: `translateY(${by}px)` }, { transform: "none" }], { ...spring(210, 0.95), id: "box" });
  });

  // The likely questions are worked out when the greeting comes, and when the window does. While he looks at them they stand still.
  let looks = 0;
  async function look() {
    const mine = ++looks, now = new Date();
    const [f, all] = await Promise.all([facts(now), heads().catch(() => [])]);
    if (mine !== looks) return;
    asks = sameOr(asks, likely(f, { calendar: desk || prefs.jarvisCalendar, plan: desk || prefs.jarvisPlan }, all.filter((c) => c.asked).map((c) => ({ q: c.asked, at: +c.id }))));
  }
  $effect(() => {
    if (!start) return;
    untrack(look);
    window.addEventListener("focus", look);
    return () => window.removeEventListener("focus", look);
  });
  const shown = $derived(phone.current ? asks.slice(0, 3) : asks);
  const pressed = (q: string) => (q === PLAN ? helpWith("plan") : say(q));

  $effect(() => {
    turns.length; turns.at(-1)?.a; turns.at(-1)?.cards.length; turns.at(-1)?.done; jarvis.offline; past;
    if (talk && stick && !past && !empty) talk.scrollTop = talk.scrollHeight;
  });
  // The keyboard and the bottom bar of a phone make the talk shorter: its end stays in view.
  $effect(() => {
    if (!talk) return;
    const end = talk, seen = new ResizeObserver(() => { if (stick && !past && !empty) end.scrollTop = end.scrollHeight; });
    seen.observe(end);
    return () => seen.disconnect();
  });
  // How long the wait is, once a second and only while there is one.
  let now = $state(0), online = $state(true);
  $effect(() => {
    if (!busy()) return;
    const tick = () => { now = Date.now(); online = navigator.onLine; };
    tick();
    const t = setInterval(tick, 1000);
    return () => clearInterval(t);
  });
  const secs = (from: number) => Math.max(0, Math.round((now - from) / 1000));

  const scrolled = () => (stick = !talk || talk.scrollHeight - talk.scrollTop - talk.clientHeight < 80);

  // A picture leaves only with the button or Enter, once its Yes was given.
  const ready = $derived(!mic.on && !mic.writes && (jarvis.picture ? prefs.jarvisPicture : !!jarvis.draft.trim()));
  function say(text: string, picture = "") {
    stick = true;
    if (start) { early = true; setTimeout(() => (early = false), 160); }
    shut();
    told = false;
    send(text, picture);
    if (!phone.current) field?.focus(); // the pressed button goes away
  }
  const go = () => { if (ready) say(jarvis.draft, jarvis.picture); };
  const submit = (e: SubmitEvent) => { e.preventDefault(); go(); };
  // Enter sends and Shift+Enter breaks the line. While the microphone is on Enter stops it. On a phone Enter breaks the line: there is the button.
  const keys = (e: KeyboardEvent) => { if (e.key === "Enter" && !e.shiftKey && !e.isComposing && !phone.current) { e.preventDefault(); if (mic.on) quiet(); else go(); } };

  /** A pasted picture becomes a new, smaller one from its pixels alone. What the box shows is what leaves. */
  async function paste(e: ClipboardEvent) {
    const file = desk && e.clipboardData ? pictureIn(e.clipboardData.files, e.clipboardData.types) : undefined;
    if (!file) return;
    e.preventDefault();
    jarvis.error = "";
    try { jarvis.picture = await asJpeg(file); } catch { jarvis.error = "This picture cannot be read. Copy it again."; }
  }
  const allow = () => setPref("jarvisPicture", true).then(() => field?.focus()).catch((e) => (jarvis.error = String(e)));

  const talking = () => { field?.focus(); if (mic.on) quiet(); else listen(); };

  function earlier() { const on = !past; shut(); past = on; jarvis.error = ""; }
  function pick(id: string) { past = false; stick = true; open(id); }
  function again() { shut(); fresh(); field?.focus(); }

  /** The answer stands still until Yes or No is pressed on this card (`gate` in jarvis.rs). */
  const waits = (c: Card) => c.id.startsWith("ask") && c.state === "asks";
  let told = $state(false); // what the model is good for, said once it is chosen
  const choose = (m: string) => setPref("model", m as Model).then(() => (told = true)).catch((e) => (jarvis.error = String(e)));

  /** "Notes: Gift ideas", "Journal: 2 Dec", "To-do". */
  function label(f: Used) {
    const n = fileName(f.file);
    if (!f.file.includes("/")) return f.name;
    return `${f.name}: ${/^\d{4}-\d\d-\d\d$/.test(n) ? fmtDate(parse(n), { day: "numeric", month: "short" }) : n}`;
  }

  let copied = $state(-1); // the answer whose words were just copied
  async function copy(n: number, answer: string) {
    try { await navigator.clipboard.writeText(wordsOf(answer)); } catch { jarvis.error = "Nothing was copied. Mark the words and press Ctrl + C."; return; }
    copied = n;
    setTimeout(() => { if (copied === n) copied = -1; }, 1600);
  }

  /** The page of a file an answer read, open at that file where the page can. */
  const show = (f: Used) => goto(f.file.includes("/") ? hrefOf({ route: f.route, file: f.file, title: fileName(f.file), find: "" } as Passage) : f.route);
</script>

{#snippet trouble()}
  {#if jarvis.error}<div class="row mid"><p class="problem center" class:calm={calm(jarvis.error)} role="alert">{jarvis.error}</p><KeyLink problem={jarvis.error} /></div>
  {:else if told && !start}<p class="soft center" role="status">{MODELS.find((m) => m.id === prefs.model)?.say}</p>{/if}
{/snippet}

{#if term.show}<Term />{:else if bench}<Bench />{:else}
<div class="jarvis" class:start>
  <header class="page-head">
    <div><h1 class="page-title">Jarvis</h1></div>
    <div class="acts">
      {#if tools}<Select class="sm" label="Model" value={prefs.model} options={MODELS.map((m) => ({ value: m.id, label: m.name }))} onchange={choose} />{/if}
      <button class="btn sm" onclick={earlier} aria-expanded={past}>{phone.current ? "Earlier" : "Earlier chats"}</button>
      {#if desk}<button class="btn sm" onclick={toTerm}>{term.on ? "Terminal runs" : "Terminal"}</button>{/if}
      {#if !empty || past}<button class="btn sm" onclick={again}>{phone.current ? "New" : "New chat"}</button>{/if}
    </div>
    <HeadArt name="empty/jarvis" />
  </header>

  <div class="talk nobar" bind:this={talk} onscroll={scrolled}>
    {#if past}
      <Chats onpick={pick} />
    {:else if empty}
      {#if help.kind}<div class="helping"><DayHelp /></div>
      {:else}
        <div class="hello">
          <h2 class="rise">Hello <span class="serif-i">{prefs.name || "friend"}</span></h2>
          <p class="rise" style="--d: 40ms">What can I help with today?</p>
        </div>
      {/if}
    {:else}
      {#key jarvis.room}
      <div class="turns" aria-live="polite">
        {#each turns as t, n (n)}
          {@const last = n === turns.length - 1 && !jarvis.offline}
          <div class="q" use:rise={!t.done}>{#if t.pic}{@const s = shot(n)}{#if s}<img src={s} alt="The one you sent" />{:else}<small>With a picture</small>{/if}{/if}{t.q}</div>
          <div class="a pane">
            <Answer turn={t} doing={t.cards.some(waits) ? "Waits for your Yes" : jarvis.stopping ? "Stops" : waiting(t.doing, secs(jarvis.since), secs(jarvis.heard), online)} onpress={press} onopen={goto} />
            {#if t.problem && last}<div class="row"><button class="btn sm" onclick={() => say(t.q, t.pic ? shot(n) : "")}>Ask again</button></div>{/if}
            {#if t.done && (t.a.trim() || t.files.length)}
              <div class="row" aria-label={t.files.length ? "Files used" : undefined}>
                {#each t.files as f (f.file)}
                  {#if f.route}<button class="btn sm file" onclick={() => show(f)}>{label(f)}</button>{/if}
                {/each}
                {#if t.a.trim()}<button class="btn sm copy" aria-label={copied === n ? "Copied" : "Copy the answer"} onclick={() => copy(n, t.a)}>{copied === n ? "Copied" : "Copy"}</button>{/if}
              </div>
            {/if}
          </div>
        {/each}
        {#if jarvis.offline}
          <p class="q">{jarvis.offline}</p>
          <div class="a pane">
            <p class="problem">You are offline, so Jarvis cannot answer. These lines in your files may help.</p>
            <LocalFind question={jarvis.offline} />
            <div class="row"><button class="btn sm" onclick={() => say(jarvis.offline, jarvis.picture)}>Ask again</button></div>
          </div>
        {/if}
      </div>
      {/key}
    {/if}
  </div>

  {#if !start}{@render trouble()}{/if}
  {#if jarvis.picture}
    <section class="card shot" aria-label="The picture for Jarvis">
      <img src={jarvis.picture} alt="What you pasted" />
      <div>
        {#if prefs.jarvisPicture}<p>This picture goes to Claude when you press Send.</p>
        {:else}<p>{more("jarvisPicture").goes}</p>{/if}
        <div class="row">
          {#if !prefs.jarvisPicture}<button class="btn pri sm" onclick={allow}>Yes, allow pictures</button>{/if}
          <button class="btn sm" onclick={() => { jarvis.picture = ""; field?.focus(); }}>Take it out</button>
        </div>
      </div>
    </section>
  {/if}
  <form class="say pane" class:hears={mic.on} bind:this={bar} onsubmit={submit}>
    <textarea data-at bind:this={field} bind:value={jarvis.draft} rows="1" placeholder={mic.on ? "Listening" : mic.writes ? "Writing your words" : "Ask or tell Jarvis"} aria-label="Your message" onpaste={paste} onkeydown={keys}></textarea>
    {#if desk && !phone.current}
      {#if mic.on}
        <span class="ear" aria-hidden="true" in:fade={{ duration: 120 }}>
          {#each mic.bars as b, i (i)}<i style:transform="scaleY({0.14 + 0.86 * b})"></i>{/each}
          <b>{clock(mic.secs)}</b>
        </span>
      {/if}
      {#if !mic.on && !mic.writes && !jarvis.draft.trim() && !busy()}
        <button type="button" class="round" aria-label="Speak with Jarvis" disabled={!!aloud.step} onclick={() => { void talkHere("/jarvis"); void speak(); }}><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M3.5 8.5v3M7 5.5v9M10.5 3v14M14 6.5v7M17 8.5v3" /></svg></button>
      {/if}
      <button type="button" class="round" class:on={mic.on} class:writes={mic.writes} aria-label={mic.on ? "Stop talking" : "Talk"} aria-pressed={mic.on} aria-busy={mic.writes} disabled={mic.writes || !!aloud.step} onmousedown={(e) => e.preventDefault()} onclick={talking}>
        <svg viewBox="0 0 20 20" aria-hidden="true"><rect x="7.5" y="2.5" width="5" height="9" rx="2.5" /><path d="M4.5 9.5a5.5 5.5 0 0 0 11 0M10 15v2.5" /></svg>
      </button>
    {/if}
    {#if busy()}
      <button type="button" class="round go" aria-label="Stop" onclick={stop}><svg viewBox="0 0 20 20" aria-hidden="true"><rect x="6" y="6" width="8" height="8" rx="1.5" class="solid" /></svg></button>
    {:else}
      <button type="submit" class="round go" aria-label="Send" disabled={!ready}><svg viewBox="0 0 20 20" aria-hidden="true"><path d="M10 16V4.5M5 9.5l5-5 5 5" /></svg></button>
    {/if}
  </form>

  {#if start}
    <div class="below">
      {@render trouble()}
      <ul class="try" aria-label="Likely questions">
        {#each shown as q, i (q)}<li class="rise" style="--d: {i * 30}ms"><button class="btn" onclick={() => pressed(q)}>{q}</button></li>{/each}
      </ul>
      <div class="afoot pane bare words">
      <div class="row mid also">
        <button onclick={() => helpWith("now")}>What now?</button>
        {#if !shown.includes(PLAN)}<button onclick={() => helpWith("plan")}>Plan my day</button>{/if}
        <a href="/jarvis/settings#s-remembers">What Jarvis remembers</a>
      </div>
      <p class="soft note" role="status">{told ? MODELS.find((m) => m.id === prefs.model)?.say : "What it reads is sent to Claude, over your key. It cannot delete."}</p>
      </div>
    </div>
    {#if tools}<div class="tools"><Tiles /><OpenIn words={jarvis.draft} /></div>{/if}
  {/if}
</div>
{/if}

<style>
  .jarvis { height: calc(100dvh - var(--top) - var(--bottom)); min-height: 280px; display: flex; flex-direction: column; gap: 10px; }
  .jarvis > * { width: 100%; max-width: 760px; margin-inline: auto; }
  .jarvis > .page-head { max-width: none; margin-bottom: 0; }
  .talk { flex: 1; min-height: 0; overflow-y: auto; overscroll-behavior: contain; padding: 10px 2px 4px; mask-image: linear-gradient(transparent, #000 14px); }
  /* An empty chat: the box stands at one height, with the tools in view below it, and nothing that comes in moves it. The page scrolls. */
  .jarvis.start { height: auto; min-height: calc(100dvh - var(--top) - var(--bottom)); }
  .start .talk { flex: none; min-height: max(150px, 22dvh); overflow: visible; mask-image: none; }
  .start .talk { display: flex; flex-direction: column; justify-content: flex-end; padding: 10px 2px 14px; }
  .jarvis > .tools { max-width: 1080px; margin-top: 18px; display: grid; gap: 18px; }
  .tools > :global(.open) { justify-content: center; }
  .hello { text-align: center; overflow-wrap: anywhere; }
  .hello h2 { margin: 0; font-size: 44px; font-weight: 700; letter-spacing: -0.025em; line-height: 1.1; }
  .hello .serif-i { font-size: 1.08em; color: var(--accent); }
  .hello p { margin: 6px 0 0; font-size: 20px; color: var(--ink-soft); }
  .helping { min-height: 100%; display: flex; flex-direction: column; align-items: center; justify-content: safe center; }
  .below { display: flex; flex-direction: column; align-items: center; gap: 12px; padding: 10px 2px 4px; }
  /* Two rows of room, so what stands under them stays when they come. */
  .try { list-style: none; margin: 0; padding: 0; min-height: 86px; display: flex; flex-wrap: wrap; justify-content: center; align-content: flex-start; gap: 10px; max-width: 640px; }
  .try .btn { min-height: 38px; padding: 6px 16px; white-space: normal; box-shadow: none; }
  .afoot { display: grid; justify-items: center; gap: 6px; --pane-y: 8px; }
  .also :is(button, a) { min-height: 30px; padding: 2px 10px; border-radius: 999px; font-size: 14px; color: var(--ink-soft); }
  .also a { display: inline-flex; align-items: center; text-decoration: none; }
  .note { margin: 0; max-width: 56ch; font-size: 13.5px; text-align: center; }
  .soft { color: var(--ink-soft); }
  .center { margin: 0; text-align: center; }
  .shot { display: flex; flex-wrap: wrap; align-items: center; gap: 10px 16px; padding: 12px; }
  .shot img { max-width: min(100%, 420px); max-height: min(34vh, 300px); border-radius: 12px; }
  .shot > div { flex: 1 1 220px; min-width: 0; display: grid; gap: 8px; }
  .shot p { margin: 0; font-size: 14px; color: var(--ink-soft); }
  .also a { display: inline-flex; align-items: center; text-decoration: none; }
  /* On a wallpaper an answer lies on glass, and nothing masks that glass: it would see nothing behind it (look.css). */
  :global(html[data-bg="pic"]) .talk { mask-image: none; }
  :global(html[data-bg="pic"]) .a { padding: 12px 16px 14px; border: 1px solid var(--glass-edge); border-radius: 20px; background: var(--glass); box-shadow: var(--shadow), var(--glass-shine); }
  .turns { display: flex; flex-direction: column; gap: 14px; }
  .q { align-self: flex-end; max-width: 78%; margin: 8px 0 0; padding: 11px 18px; border-radius: 22px 22px 6px 22px; background: var(--accent); color: var(--accent-ink); font-size: 17px; white-space: pre-wrap; overflow-wrap: anywhere; text-shadow: none; }
  .q img { display: block; max-width: 100%; max-height: 240px; margin-bottom: 8px; border-radius: 12px; }
  .q small { display: block; font-size: 13px; }
  .a { min-width: 0; padding: 0 2px; display: flex; flex-direction: column; gap: 9px; }
  .a .problem { margin: 0; font-size: 15.5px; }
  .row { display: flex; flex-wrap: wrap; align-items: center; gap: 8px; }
  .mid { justify-content: center; }
  .calm { color: var(--ink-soft); }
  .file { max-width: 100%; white-space: normal; overflow-wrap: anywhere; text-align: left; }
  .copy { min-width: 66px; justify-content: center; } /* "Copied" takes no other room */
  .say { display: flex; align-items: flex-end; gap: 6px; padding: 6px 6px 6px 18px; border-radius: 26px; background: var(--glass-see) var(--glass); border: 1px solid var(--glass-edge); box-shadow: var(--shadow), var(--glass-shine); }
  textarea { flex: 1; min-width: 0; field-sizing: content; min-height: 40px; max-height: 160px; padding: 8px 0; border: 0; background: none; box-shadow: none; resize: none; font-size: 17px; line-height: 1.4; color: var(--ink); }
  textarea:focus-visible { outline: none; }
  .say:focus-within, .say.hears { border-color: var(--accent); }
  .ear { flex: none; height: 40px; display: flex; align-items: center; gap: 3px; color: var(--accent); }
  .ear i { width: 3px; height: 20px; border-radius: 2px; background: currentColor; transition: transform 90ms linear; }
  .ear b { min-width: 4ch; margin-left: 5px; font-size: 14px; font-weight: 600; font-variant-numeric: tabular-nums; }
  .round { flex: none; width: 40px; height: 40px; display: grid; place-items: center; border-radius: 999px; color: var(--ink-soft); transition: transform 120ms var(--ease-out), background-color 150ms var(--ease-out); }
  .round:active { transform: scale(0.94); }
  .round.on { background: color-mix(in oklab, var(--accent) 20%, transparent); color: var(--accent); }
  .round.writes { opacity: 0.5; }
  .round.go { background: var(--accent); color: var(--accent-ink); }
  .round.go:disabled { opacity: 0.4; }
  .round svg { width: 20px; height: 20px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .round .solid { fill: currentColor; stroke: none; }
  @media (hover: hover) and (pointer: fine) {
    .round:not(.go):hover { background: var(--hover); }
    .also :is(button, a):hover { background: var(--hover); color: var(--ink); }
  }
  @media (max-width: 720px) {
    .page-head > div:first-child { flex: 1 1 0; } /* the buttons stand beside the short title */
    .hello h2 { font-size: 36px; }
    .hello p { font-size: 18px; }
    .try { min-height: 148px; gap: 8px; }
    .try .btn { min-height: 44px; }
    .also { gap: 0 4px; }
    .also :is(button, a) { min-height: 44px; }
    .q { max-width: 86%; }
    .row .btn { min-height: 44px; }
    .round { width: 44px; height: 44px; }
    /* An answer that comes in scrolls the talk; that is no reason for the bottom bar to leave a hole under the box. */
    :global(html[data-holds~="jarvis"] .shell .chrome.away:not(.typing)) { transform: none; }
    /* The bottom bar leaves while the box has the keyboard, so the box sits right above the keyboard. Android's Back
       closes the keyboard and brings the bar back, but the box keeps the focus. */
    :global(.shell:has(.chrome.away):has(.jarvis textarea:focus)) { --bottom: var(--floor); }
  }
</style>

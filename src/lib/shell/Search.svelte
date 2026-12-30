<!-- The one field (Ctrl+K, Ctrl+F, Ctrl+J, the button Anything): it finds, adds and asks. The first row says what Enter does before it is
     pressed. What is sure is done ("milk", "lunch Friday 13:00", "coffee £3.40", guess.ts; "add milk", do-logic.ts); else it finds, and
     what could be added stands under that. What was done stands here with Undo. A question goes to Jarvis, and the answer comes in its place.
     It finds pages, every line of the user's own files, then the text written on a page. A press on such a line opens its page: the list folds
     away and the bar waits at the lower edge, and the words are marked on the page until it closes. On the laptop it opens the apps too. -->
<script module lang="ts">
  type Doc = { href: string; where: string; lines: string[] };
  let read: Promise<Doc[]> | undefined; // the text of every page, read from the source the first time Search opens
  let ran = false; // an answer was still being written when the field closed: it stands there at the next opening
  let left = ""; // a question that could not go out, for the next opening
  let apps = $state.raw<Row[] | null>(null), appsAt = 0; // what is installed here, kept from the opening before
</script>

<script lang="ts">
  import { tick, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import { invoke, isTauri } from "@tauri-apps/api/core";
  import { goto } from "$app/navigation";
  import { from as comesFrom, pop } from "$lib/ui/pop";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import { nowAt } from "$lib/moved";
  import { AREAS, HOMES, PAGES } from "$lib/nav";
  import { makeOne } from "$lib/own/acts";
  import { hideWish, wish } from "$lib/own/logic";
  import { hideOrShow, menuNames } from "./hide";
  import { prefs } from "$lib/prefs.svelte";
  import { isOff } from "$lib/prefs-logic";
  import { fmtDate } from "$lib/fmt";
  import { addressOf, around, fold, PARTS, pageText, readable, routesOf, split } from "$lib/search-text";
  import { Marks } from "./find";
  import { busy as writes, fresh, jarvis, open as openTalk, press, send, stop } from "$lib/mind/jarvis.svelte";
  import { waiting } from "$lib/mind/jarvis-logic";
  import { listen, mic, stop as quiet } from "$lib/mind/mic.svelte";
  import Answer from "$lib/mind/Answer.svelte";
  import Chats from "$lib/mind/Chats.svelte";
  import LocalFind from "$lib/mind/LocalFind.svelte";
  import KeyLink from "$lib/ui/KeyLink.svelte";
  import { calm } from "$lib/claude";
  import { onPhone, phone } from "$lib/phone";
  import { everywhere } from "$lib/mind/find.svelte";
  import { focus as clock } from "$lib/focus.svelte";
  import { dismiss, takeBack, undo } from "$lib/undo.svelte";
  import type { Item as Line } from "$lib/plan";
  import { acts, needs, said, todoOf, type Act, type Known } from "./do-logic";
  import { done, guess, row } from "./guess";
  import AppIcon from "$lib/pc/AppIcon.svelte";
  import { startable, type Row } from "$lib/pc/app-rows";

  /** `kept`: the page the bar came along to with a hit, "" before the first one. `talk`: open with the last talk. `area`: the open page, for what to try. */
  let { onclose, button, kept = $bindable(""), talk = false, area = "", news = [], onspeak }: { onclose: () => void; /** starts the spoken talk, on the laptop */ onspeak?: () => void; button: () => Element | undefined; kept?: string; talk?: boolean; area?: string; /** pages that open with an empty form */ news?: { label: string; href: string }[] } = $props();

  type Item = { href: string; label: string; where: string; file?: string; route?: string; text?: boolean; act?: Act<Line>; /** done by the field itself */ run?: () => unknown; /** the line above it */ group?: string; app?: Row; /** an open to-do, or one that was ticked here */ todo?: Line };
  type Data = { file: string; line: number; text: string; route: string };

  const off = (href: string) => isOff(AREAS, prefs.hidden, href);
  let q = $state(everywhere.words || left); // what a page asked to look for, once
  everywhere.words = left = "";
  let picked = $state<number>(); // by the arrow keys
  // The first frame holds the lines in view, the next one all of them: it opens as fast with icons as without.
  let whole = $state(false);
  $effect(() => { let f = requestAnimationFrame(() => (f = requestAnimationFrame(() => (whole = true)))); return () => cancelAnimationFrame(f); });
  let docs = $state.raw<Doc[]>([]);
  let data = $state.raw<Data[]>([]);
  let answered = $state(""); // the words `data` is for: until then it holds the lines of the words before, those that still fit
  let pressed = false; // Enter came before the answer

  const files = import.meta.glob(["/src/routes/**/+page.svelte", "/src/lib/settings/{Backup,Capture,ClaudeKey,Dictation,HomeFolder,MakeFolders,PcParts,PillSays,Dictionary}.svelte"], { query: "?raw", import: "default" }) as Record<string, () => Promise<string>>;
  const nameOf = (href: string) => PAGES.find((p) => p.href === href.split("#")[0])?.label ?? href;
  $effect(() => {
    read ??= Promise.all(Object.entries(files).filter(([f]) => !(PARTS[f] && onPhone())).map(async ([f, load]) => {
      const lines = pageText(await load());
      return routesOf(f).map((href) => ({ href, where: nameOf(href), lines }));
    })).then((d) => d.flat());
    read.then((d) => (docs = d), () => (read = undefined));
  });

  let timer: ReturnType<typeof setTimeout>;
  let asks = 0;
  $effect(() => {
    const s = q.trim();
    clearTimeout(timer);
    pressed = false;
    if (!s) { data = []; answered = ""; return; }
    const n = ++asks;
    const take = (r: Data[]) => {
      if (n !== asks) return;
      data = r;
      answered = s;
      if (pressed) enter();
    };
    timer = setTimeout(() => { invoke<Data[]>("search_data", { query: s }).then(take, () => take([])); }, 120);
    return () => clearTimeout(timer);
  });

  // The apps of this PC. Enter waits for them a moment, or "discord" would become a to-do.
  const desk = isTauri() && !onPhone();
  let appsWait = $state(desk && !apps);
  $effect(() => {
    if (!desk || (apps && Date.now() - appsAt < 6e5)) return;
    const go = () => { if (!appsWait) return; appsWait = false; if (pressed) tick().then(enter); }, late = setTimeout(go, 3000);
    invoke<Row[]>("apps_list").then((l) => { apps = l; appsAt = Date.now(); picked = undefined; }, () => {}).then(go); // without them the field is as before
    return () => clearTimeout(late);
  });

  // "add milk", "start 25 minutes", "tick read": what they can do stands above the pages. do.ts loads with the first of them.
  const verb = $derived(said(q));
  let known = $state.raw<Known<Line> | null>(null), reading = false;
  let busy = $state(false), problem = $state("");
  const now = $derived.by(() => (q ? new Date() : new Date())); // the moment of the last letter
  const maybe = $derived(verb ? { list: [], sure: false, needs: false } : guess<Line>(q, known, now, off));
  const waits = $derived((needs(verb) || maybe.needs) && !known && !problem);
  const looks = $derived(!!q.trim() && !known && !problem); // the files are read with the first letter, so what is sure waits for nothing
  $effect(() => {
    if (!looks || reading) return;
    reading = true;
    import("./do").then((d) => d.read()).then((k) => (known = k), (e) => { if (waits) problem = `Life OS cannot read your lists. ${e}`; }).then(() => { reading = false; if (pressed) enter(); });
  });
  const can = $derived(acts(verb, known, now, clock.running, off));
  async function act(a: Act<Line>) {
    if (a.kind === "find") { q = a.words; return; }
    if (a.kind === "open") { onclose(); goto(a.href); return; }
    if (a.kind === "make" && a.href === "/own") { onclose(); makeOne(); return; }
    if (a.kind === "make") { const [page, place] = a.href.split("#"); onclose(); goto(`${page}?new=${Date.now()}${place ? `#${place}` : ""}`); return; } // a new address each time, so asking twice opens the form again
    if (a.kind === "ask") return ask(a.words);
    if (busy) return;
    busy = true; problem = "";
    try { await (await import("./do")).run(a); window.dispatchEvent(new Event("focus")); // open pages read their file again
      const d = done(a, new Date());
      if (!box) return void (busy = false);
      if (!d) { busy = false; return leave(); }
      result = { ...d, words: q.trim() }; undo.held = undo.n; talking = past = false; q = ""; known = null; kept = ""; folded = false; }
    catch (e) { problem = String(e); if (!box) undo.problem = `Not done: ${q.trim()}. ${e}`; } // the words stay in the field, or in the bar when Search is shut
    busy = false;
  }

  // ---- A found to-do is ticked at its row, and the field stays as it is. The bar at the lower edge has the Undo.
  let here = $state.raw(new Set<string>()), writing = 0, ticks: Promise<unknown> = Promise.resolve();
  const wordsOf = (it: Line) => `${it.text}|${it.date}`;
  /** Reads the lists again without a moment in which nothing can be ticked. */
  const again = () => { if (known && !writing) import("./do").then((d) => d.read()).then((k) => { if (known && !writing) known = k; }, () => {}); };
  function tickOff(it: Line) {
    const done = !it.done;
    if (known) known = { ...known, todos: known.todos.map((t) => (t === it ? { ...t, done } : t)) };
    here = new Set([...here, wordsOf(it)]);
    problem = ""; writing++;
    if (!done && undo.verb === "Ticked" && undo.what === it.text) dismiss();
    ticks = ticks.then(async () => {
      const d = await import("./do");
      await (done ? d.run({ kind: "done", item: it, label: "", where: "", href: "/plan" }) : d.openAgain(it));
    }).catch((e) => { if (box) problem = String(e); else undo.problem = `Not saved: ${it.text}. ${e}`; }).then(() => { writing--; if (!writing) window.dispatchEvent(new Event("focus")); }); // open pages read their file again, and so does this one
  }

  // ---- What was done, and Jarvis ----
  let result = $state.raw<(NonNullable<ReturnType<typeof done>> & { words: string }) | null>(null);
  let took = $state(false); // the Undo was pressed: the words are back in the field
  $effect(() => { if (q && result) result = null; if (!result) undo.held = -1; }); // from here on the bar at the lower edge has the Undo
  $effect(() => () => { undo.held = -1; ran = talking && writes(); });
  async function back1() {
    const words = result?.words ?? "";
    result = null;
    await takeBack();
    q = words; took = true; known = null;
    field?.focus();
  }

  let talking = $state(untrack(() => ran || writes()));
  $effect(() => { if (talk) untrack(() => { talking = !!jarvis.chat || !!jarvis.offline || writes(); past = !talking; result = null; q = ""; }); }); // Ctrl+J
  let past = $state(false); // the list of earlier talks
  const turn = $derived(jarvis.chat?.turns.at(-1));
  let since = $state(0), online = $state(navigator.onLine);
  $effect(() => { if (!talking || !writes()) return; const count = () => { since = Date.now(); online = navigator.onLine; }; count(); const t = setInterval(count, 1000); return () => clearInterval(t); });
  const secs = (from: number) => Math.max(0, Math.round((since - from) / 1000));
  /** A question goes on in the talk that stands here, else it starts one. */
  async function ask(words: string) {
    if (talking && writes()) { problem = "Jarvis is still writing. Wait a moment, or press Stop."; return; }
    if (!talking || jarvis.offline) fresh();
    talking = true; past = false; q = ""; result = null;
    const mine = jarvis.draft; // what stands in the box of the Jarvis page stays there
    jarvis.draft = "";
    await send(words);
    const came = jarvis.draft;
    jarvis.draft = mine;
    if (!came || jarvis.offline) return;
    // it did not go out: the words are back in the field, with the reason under them
    const why = jarvis.error;
    jarvis.error = "";
    if (!box) { left = came; return; }
    talking = !!jarvis.chat;
    q = q || came;
    await tick();
    problem = why;
  }
  const pickTalk = (id: string) => { past = false; talking = true; openTalk(id); field?.focus(); };

  let stash = "";
  async function hears() {
    field?.focus();
    if (!mic.on) { stash = jarvis.draft; jarvis.draft = q; return listen(); }
    await quiet();
    q = jarvis.draft; jarvis.draft = stash;
  }
  function hush() { if (!mic.on) return; quiet(false); jarvis.draft = stash; }
  $effect(() => hush);
  $effect(() => { if (jarvis.error && !mic.on && !talking) problem = jarvis.error; });

  // ---- The list ----
  const JARVIS = [
    { label: "Jarvis, the whole talk", words: "jarvis chat talk ask", href: "/jarvis" },
    ...(desk ? [{ label: "Terminal", words: "terminal claude code opencode shell", href: "/jarvis?open=terminal" }] : []),
    { label: "What Jarvis remembers", words: "jarvis remembers memory", href: "/jarvis/settings#s-remembers" },
    { label: "Plan my day", words: "plan my day jarvis", href: "/jarvis?open=plan" },
    { label: "What now?", words: "what now jarvis", href: "/jarvis?open=now" },
  ];
  /** Each typed word starts a word of the name. */
  const begins = (name: string, s: string) => { const have = fold(name).split(/[^\p{L}\p{N}]+/u); return s.split(/\s+/).every((w) => have.some((h) => h.startsWith(w))); };
  const list = $derived.by((): { all: Item[]; ask: boolean } => {
    const words = q.trim(), s = fold(words), has = (l: string) => fold(l).includes(s);
    if (!s) return { all: [], ask: false };
    const name = (g: string, l: Item[]) => l.map((h, i) => (i ? h : { ...h, group: g }));
    const pages: Item[] = PAGES.filter((p) => !off(p.href) && (has(`${p.area} ${p.label}`) || (s.length > 2 && begins(p.words ?? "", s))))
      .map((p) => ({ href: p.href, label: p.label, where: p.area && p.area !== p.label ? p.area : "Page" }));
    for (const p of JARVIS) if (!off("/jarvis") && (p.label !== "Plan my day" && p.label !== "What now?" || !onPhone()) && s.length > 1 && begins(`${p.label} ${p.words}`, s)) pages.push({ href: p.href, label: p.label, where: p.href.includes("plan") || p.href.includes("now") ? "Goes to Claude" : "Jarvis" });
    if (s.length > 1) for (const n of news) if (fold(n.label).startsWith(s) || (s.length > 2 && begins(n.label, s))) pages.push({ href: n.href, label: n.label, where: "Opens the form", act: { kind: "make", label: n.label, where: "Opens the form", href: n.href } });
    // "make a section in PC for my installers", "hide Music": done here, so it works without Jarvis.
    const own: Item[] = [], make = wish(words, AREAS.filter((a) => HOMES.includes(a.label) || a.id.startsWith("own-")).map((a) => a.label)), hides = hideWish(words, menuNames());
    if (make) own.push({ href: "/own", label: make.name ? `Make the section ${make.name}` : "Make a section", where: make.under ? `In ${make.under}` : "In the menu", run: () => makeOne(make.under, make.name) });
    if (hides) own.push({ href: hides.what.startsWith("/") ? hides.what : (AREAS.find((a) => a.id === hides.what)?.subs[0].href ?? "/"), label: `${hides.off ? "Hide" : "Show"} ${hides.label}`, where: hides.off ? "Its data stays" : "Back in the menu", run: () => hideOrShow(hides) });
    const programs: Item[] = startable(apps ?? [], words).map((a) => ({ href: "/pc/apps", label: a.name, where: a.game ? "Starts the game" : a.tool ? "Opens in a terminal" : "Opens the app", app: a, run: () => invoke("app_open", { id: a.id }).catch((e) => (undo.problem = `${a.name} did not open. ${e}`)) }));
    const first = (h: Item) => (fold(h.label) === s ? 2 : fold(h.label).startsWith(s) ? 1 : 0);
    pages.sort((a, b) => first(b) - first(a));
    // search.rs finds the words in any order, with accents or without. Lines of the words before stay when they still fit.
    const fits = (l: string) => s.split(/\s+/).every((w) => fold(l).includes(w));
    const notes: Item[] = data.filter((d) => !off(d.route) && (answered === words || fits(d.text))).map((d, i, all) => { const it = d.file === "todo.md" && known ? todoOf(d.text, d.line, known.todos) : undefined, route = it ? d.route.replace(/tab=\w+/, `tab=${it.done ? "done" : "open"}`) : d.route; return { href: addressOf(route, d.file, d.text), todo: it && (!it.done || here.has(wordsOf(it))) ? it : undefined, label: around(readable(d.text), words), where: "", file: d.file, text: true, group: d.file !== all[i - 1]?.file ? nameFor(d.file, d.route) : undefined }; });
    // what comes under the user's own lines waits for them
    const text: Item[] = answered !== words ? [] : name("Words on the pages", docs.filter((d) => !off(d.href)).flatMap((d) => d.lines.filter(has).map((l) => ({ href: d.href, label: around(l, words), where: d.where, text: true }))).slice(0, 30));
    const rows = (l: Act<Line>[]): Item[] => l.map((a) => ({ href: a.href, label: a.label, where: "", act: a }));
    if (own.length) return { all: [...own, ...name("Found", pages), ...notes, ...text], ask: false };
    if (can.list.length) return { all: [...name(can.ask ? "Which one?" : "", rows(can.list)), ...name("Found", pages), ...notes, ...text], ask: can.ask };
    const sure = maybe.sure && ![...pages, ...programs.filter((h) => fold(h.label) === s)].some(first), adds = rows(maybe.list);
    if (sure) return { all: [...adds, ...name("Found", pages), ...notes, ...text], ask: false };
    // An app stands over what only has the words somewhere, and under a line or a page that fits better.
    const fit = programs.length ? first(programs[0]) : 0, best = programs.length ? notes.find((h) => first(h) > fit) : undefined, under = best ? notes.findLastIndex((h) => h.file === best.file) + 1 : 0;
    const top = [...pages.filter((h) => first(h) >= fit), ...(best ? [] : programs), ...pages.filter((h) => first(h) < fit), ...notes.slice(0, under), ...(best ? name("On this PC", programs) : []), ...notes.slice(under)];
    return { all: [...top.slice(0, 7), ...name(top.length || text.length ? "Or add it" : answered === words ? "Nothing found. Add it?" : "Add it?", adds), ...top.slice(7), ...text], ask: !top.length };
  });
  const hits = $derived(list.all);
  const at = $derived(Math.min(picked ?? (list.ask ? -1 : 0), hits.length - 1)); // -1: nobody said yet which one, so Enter picks first
  const matches = $derived(hits.filter((h) => h.text).length); // lines of text, not page names
  $effect(() => { q; picked = undefined; });
  $effect(() => { if (q) problem = ""; });

  let far = false; // the list is scrolled: only then the first line can be out of view
  $effect(() => { hits; if (at > 0 || far) listed?.querySelector(`#hit-${at}`)?.scrollIntoView({ block: "nearest" }); }); // the keys can go past the edge

  /** "Goals \u00b7 Run my first 10k": the page of a file, and its own name when the page has many. */
  function nameFor(file: string, route: string) {
    const [, , stem] = /^(.*)\/([^/]+)\.md$/i.exec(file) ?? [], page = PAGES.find((p) => p.href === nowAt(route.replace(/\/?\?.*/, "")))?.label;
    if (!page || (route === "/" && !/^(today\/|goals\.md$)/.test(file))) return file; // search.rs says "/" for a file it does not know
    if (!stem || file.startsWith("media/")) return page;
    return `${page} \u00b7 ${/^\d{4}-\d{2}-\d{2}$/.test(stem) ? fmtDate(new Date(`${stem}T12:00`), { day: "numeric", month: "short", year: "numeric" }) : stem}`;
  }
  const archived = (f: string) => /(^|\/)archive\//i.test(f);
  function open(h: Item | undefined) {
    if (!h) return;
    if (h.run) { onclose(); return void h.run(); }
    if (h.act) return void act(h.act);
    if (!h.text) { onclose(); return void goto(nowAt(h.href)); }
    const to = nowAt(h.href);
    kept = to.replace(/\/?([?#].*)?$/, "") || "/";
    folded = true;
    if (phone.current) (document.activeElement as HTMLElement | null)?.blur(); // the keyboard would cover the page
    goto(to, { keepFocus: !phone.current }).then(() => marks.set(q, true));
  }
  let folded = $state(false); // the list is out of the way of the page
  const marks = new Marks("find");
  $effect(() => () => marks.stop());
  $effect(() => { q; if (untrack(() => kept)) marks.set(q); }); // other words: other marks
  let box = $state<HTMLElement>();
  // From the middle to the lower edge and back up: one move of the whole bar.
  let top = 0, moved = false;
  $effect.pre(() => { folded; top = untrack(() => box)?.getBoundingClientRect().top ?? 0; });
  $effect(() => {
    folded;
    if (!moved) { moved = true; return; }
    const by = top - (box?.getBoundingClientRect().top ?? top);
    if (by) box?.animate([{ transform: `translateY(${by}px)` }, { transform: "none" }], { duration: 300, easing: "cubic-bezier(0.22, 1, 0.36, 1)" });
  });
  /** On the page again: the list goes, the bar stays. */
  const away = (e: PointerEvent) => { if (kept && !box?.contains(e.target as Node)) folded = true; };
  function key(e: KeyboardEvent) {
    if (folded && /^(Arrow|Page)(Up|Down)$/.test(e.key)) { folded = false; return e.preventDefault(); }
    const step = { ArrowDown: 1, ArrowUp: -1, PageDown: 8, PageUp: -8 }[e.key];
    if (step) { if (hits.length) picked = Math.max(0, Math.min(at + step, hits.length - 1)); }
    else if (e.key.toLowerCase() === "z" && e.ctrlKey && !q && result) back1();
    else if (e.key === "Enter" && e.ctrlKey && hits[at]?.todo) { if (!e.repeat) tickOff(hits[at].todo!); }
    else if (e.key !== "Enter") return;
    else enter();
    e.preventDefault();
  }
  function enter() {
    if (mic.on) return void hears();
    if (!q.trim()) return;
    const h = hits[Math.max(at, 0)], own = h?.act && !list.ask && at === 0; // what is sure needs no answer of the files it did not ask for
    pressed = waits || (appsWait && picked === undefined && !can.list.length && (!h || (!!h.act && (list.ask || h.act.kind === "todo")))) || !(own || (picked ?? 0) > 0 || answered === q.trim());
    if (pressed) return;
    if (list.ask && at < 0) picked = 0;
    else open(h);
  }
  // Escape gives the keys back to what had them: a text half written on the page, or the Search button.
  const from = document.activeElement as HTMLElement | null;
  function back(e: KeyboardEvent) {
    if (e.key !== "Escape") return;
    e.preventDefault(); e.stopPropagation();
    if (mic.on) return hush();
    if (past) return void (past = false);
    leave();
  }
  function leave() {
    onclose();
    (from && from !== document.body ? from : document.querySelector<HTMLElement>(".search-btn"))?.focus({ preventScroll: true });
  }
  const focus = (el: HTMLElement) => el.focus();
  const VIEW = { duration: 160 }; // what a press puts under the field comes in softly. The list does not: typing changes it at once
  let listed = $state<HTMLElement>(), field = $state<HTMLInputElement>();

  const ASKS: Record<string, string> = { calendar: "What is due this week?", money: "How much did I spend this week?", photos: "What did I do last weekend?", wellbeing: "What can I cook tonight?" };
  const tries = $derived([...(off("/wellbeing/meals") ? [] : ["Milk"]), ...(off("/calendar") ? [] : ["Lunch with Sam Friday 13:00"]), ...(off("/money") ? [] : ["Coffee £3.40"]), ...(off("/jarvis") ? [] : [ASKS[area] ?? "What is due this week?"])]);
  const fill = (words: string) => { q = words; field?.focus(); };
</script>

<svelte:window onpointerdown={away} onfocus={again} />

<!-- svelte-ignore a11y_no_noninteractive_element_interactions -->
<div class="search palette float" class:folded role="dialog" aria-label="Find, add or ask" tabindex="-1" onkeydown={back} bind:this={box} transition:comesFrom={button}>
  <div class="box-line">
    <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M10.5 4a6.5 6.5 0 1 0 0 13a6.5 6.5 0 1 0 0-13M15.5 15.5L20 20" /></svg>
    <input use:focus bind:this={field} bind:value={q} onkeydown={key} oninput={() => { folded = took = past = false; }} onpointerdown={() => (folded = false)} readonly={busy || mic.on} placeholder={mic.on ? "Listening" : mic.writes ? "Writing your words" : result || talking ? "And now?" : "Find, add or ask"} aria-label="Find, add or ask" role="combobox" aria-expanded={!folded && !!q.trim()} aria-controls="hits" aria-autocomplete="list" aria-activedescendant={hits[at] ? `hit-${at}` : undefined} />
    <span class="count" aria-live="polite">{#if took}Taken back{:else if q.trim() && matches}{matches} {matches === 1 ? "match" : "matches"}{/if}</span>
    {#if desk && !folded}
      {#if mic.on}<span class="ear" aria-hidden="true" in:fade={{ duration: 120 }}>{#each mic.bars as b, i (i)}<i style:transform="scaleY({0.14 + 0.86 * b})"></i>{/each}</span>{/if}
      <button class="round" class:hot={mic.on} aria-label={mic.on ? "Stop talking" : "Talk"} aria-pressed={mic.on} disabled={mic.writes} onmousedown={(e) => e.preventDefault()} onclick={hears}><svg viewBox="0 0 20 20" aria-hidden="true"><rect x="7.5" y="2.5" width="5" height="9" rx="2.5" /><path d="M4.5 9.5a5.5 5.5 0 0 0 11 0M10 15v2.5" /></svg></button>
    {/if}
    <button class="round" aria-label="Close" onclick={onclose}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 6l12 12M18 6L6 18" /></svg></button>
  </div>
  {#if problem}<div class="problem" role="alert" class:calm={calm(problem)}>{problem} <KeyLink {problem} /></div>{/if}
  {#if folded}<!-- the page has the room -->
  {:else if q.trim()}<ul id="hits" class="scrolls whole under" role="listbox" aria-label="Found" bind:this={listed} onscroll={() => (far = true)}>
    {#each whole ? hits : hits.slice(0, 10) as h, i (i)}
      {@const r = h.act && h.act.kind !== "make" ? row(h.act, now) : null}
      {#if h.group}<li class="group" role="presentation">{h.group}{#if h.file && archived(h.file)}<span>put away</span>{/if}{#if h.file === "todo.md" && !phone.current && hits.some((x) => x.todo)}<small>Ctrl+Enter ticks it off</small>{/if}</li>{/if}
      <li role="option" id="hit-{i}" aria-selected={i === at} class:todo={!!h.todo} class:done={h.todo?.done}><!-- the keys stay in the field -->
        <button class="hit" tabindex="-1" class:on={i === at} data-file={h.file} data-act={h.act?.kind} aria-label={r ? h.act!.label : undefined} onmousedown={(e) => e.preventDefault()} onclick={() => open(h)}>
          {#if h.app}<AppIcon id={h.app.id} name={h.app.name} icon={h.app.icon} tool={h.app.tool} px={24} />{:else if !h.text}<TabIcon of={h.act?.kind === "ask" ? "/jarvis" : h.href.split("?")[0]} on={i === at} />{/if}
          <span class="label">{#if r}{r.name}{:else}{#each split(h.label, q) as p}{#if p.hit}<mark>{p.t}</mark>{:else}{p.t}{/if}{/each}{/if}</span>
          {#if r || h.where}<span class="where" class:does={!!r}>{r?.does ?? h.where}{#if h.act?.kind === "ask"}<small>{navigator.onLine ? "Goes to Claude" : "Offline, so only your files answer"}</small>{/if}</span>{/if}
        </button>
        {#if h.todo}{@const it = h.todo}<button class="tick" tabindex="-1" role="checkbox" aria-checked={it.done} aria-label={it.done ? `${it.text}, done` : `Tick ${it.text}`} onmousedown={(e) => e.preventDefault()} onclick={() => { picked = i; tickOff(it); }}><i><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M3.5 8.5l3 3 6-7" /></svg></i></button>{/if}
      </li>
    {:else}
      {#if answered === q.trim()}<li class="none">Nothing matches "{q}".</li>{/if}
    {/each}
  </ul>
  {:else if past}<div class="under scrolls whole past" in:fade={VIEW}><Chats onpick={pickTalk} /></div>
  {:else if result}
    <div class="under said" role="status" in:fade={VIEW}>
      <h2 class="serif">{result.title}</h2>
      {#if result.say}<p>{result.say}</p>{/if}
      <div class="foot">
        {#if undo.key && undo.held === undo.n}<button class="btn pri" onclick={back1}>Undo</button>{/if}
        <button class="btn" onclick={() => { const to = result!.href; onclose(); goto(to); }}>{result.go}</button>
      </div>
    </div>
  {:else if talking}
    <div class="under said" in:fade={VIEW}>
      <p class="asked">{jarvis.offline || jarvis.asking || turn?.q}</p>
      <div class="talk nobar" aria-live="polite">
        {#if jarvis.offline}
          <p>You are offline, so Jarvis cannot answer. These lines in your files may help.</p><LocalFind question={jarvis.offline} />
        {:else if jarvis.asking || !turn}<p class="asked">{jarvis.error ? "" : "Thinks"}</p>
        {:else}{#key `${jarvis.chat?.id} ${jarvis.chat?.turns.length}`}<Answer {turn} doing={turn.cards.some((c) => c.id.startsWith("ask") && c.state === "asks") ? "Waits for your Yes" : jarvis.stopping ? "Stops" : waiting(turn.doing, secs(jarvis.since), secs(jarvis.heard), online)} onpress={press} onopen={(to) => { onclose(); goto(to); }} />{/key}{/if}
        {#if jarvis.error}<div class="problem flat" role="alert" class:calm={calm(jarvis.error)}>{jarvis.error} <KeyLink problem={jarvis.error} /></div>{/if}
      </div>
      <div class="foot">
        {#if writes()}<button class="btn" onclick={stop}>Stop</button>{/if}
        {#if jarvis.chat || jarvis.offline}<button class="btn" onclick={() => { onclose(); goto("/jarvis"); }}>Whole talk</button>{/if}
        {#if !writes()}<button class="btn" onclick={() => { fresh(); talking = false; field?.focus(); }}>New talk</button>{/if}
      </div>
    </div>
  {:else}
    <div class="under start" in:fade={VIEW}>
      {#each tries as t (t)}<button class="try" onclick={() => fill(t)}>{t}</button>{/each}
      <div class="foot"><button class="link" onclick={() => fill("new ")}>New habit, project or trip</button>{#if !off("/jarvis")}{#if onspeak}<button class="link" onclick={onspeak}>Speak with Jarvis</button>{/if}<button class="link" onclick={() => { past = true; field?.focus(); }}>Earlier talks</button>{/if}</div>
    </div>
  {/if}
</div>

<style>
  .search { width: min(780px, calc(100vw - 48px)); --tall: min(520px, calc(100vh - var(--from) - 116px)); border-radius: 26px; }
  .search.folded { top: auto; bottom: 24px; width: min(620px, calc(100vw - 48px)); } /* on the page of a hit: out of the way, at the lower edge */
  .box-line { display: flex; align-items: center; gap: 12px; min-height: 76px; padding: 6px 14px 6px 24px; }
  .folded .box-line { min-height: 60px; padding-left: 20px; }
  .box-line > svg { width: 28px; flex: none; fill: none; stroke: var(--accent); stroke-width: 1.8; stroke-linecap: round; }
  input { flex: 1; min-width: 0; border: 0; background: none; font-size: 27px; outline: none; }
  .folded input { font-size: 20px; }
  input:focus-visible { outline: none; }
  .under { margin: 0; max-height: var(--tall); border-top: 1px solid var(--card-line); }
  ul { list-style: none; padding: 10px 14px 14px; --edge: 14px; overflow-y: auto; }
  .hit {
    width: 100%; min-height: 44px; display: flex; align-items: center; gap: 12px; padding: 7px 14px; border-radius: 15px; font-size: 18px; text-align: left; --ic: 24px; --ic-m: 0;
    transition: background-color 120ms var(--ease-out);
  }
  .hit[data-act] { min-height: 52px; font-size: 20px; }
  .hit.on { background: var(--accent); color: var(--accent-ink); --ic-lit: var(--fill-label); }
  /* The tick lies over the start of the row, 44 px to press. */
  .todo { position: relative; }
  .todo .hit { padding-left: 50px; }
  .tick { position: absolute; left: 4px; top: 50%; width: 44px; height: 44px; margin-top: -22px; display: grid; place-items: center; color: var(--ink-soft); }
  .tick i { display: grid; place-items: center; width: 24px; height: 24px; border: 1.5px solid currentColor; border-radius: 50%; transition: transform 140ms var(--ease-out); }
  .tick:active i { transform: scale(0.88); }
  .tick svg { width: 14px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; opacity: 0; }
  .on + .tick { color: var(--accent-ink); }
  .done .tick svg { opacity: 1; }
  .done .label { text-decoration: line-through; font-weight: 500; }
  .group small { margin-left: auto; font-size: 13.5px; }
  .label { flex: 1; min-width: 0; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-weight: 700; }
  [data-act] .label { white-space: normal; overflow-wrap: anywhere; } /* what Enter does shows whole */
  .where { flex: none; font-size: 15.5px; color: var(--ink-soft); text-align: right; }
  .where small { display: block; font-size: 13.5px; }
  .on .where { color: inherit; }
  .does { white-space: nowrap; }
  .on .does { font-weight: 700; }
  .group { padding: 10px 14px 3px; font-size: 15px; color: var(--ink-soft); display: flex; gap: 8px; }
  .group span { padding: 0 6px; border-radius: 6px; background: var(--hover); }
  mark { background: var(--accent-tint); color: inherit; border-radius: 3px; box-shadow: 0 0 0 1px var(--accent-tint); }
  .on mark { background: color-mix(in oklab, var(--accent-ink) 22%, transparent); box-shadow: none; }
  .problem { margin: 0; padding: 0 24px 16px; font-size: 16px; color: var(--bad); }
  .problem.flat { padding: 8px 0 0; }
  .calm { color: var(--ink-soft); }
  .count { flex: none; font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .none { padding: 10px 14px; color: var(--ink-soft); }
  .round { flex: none; display: grid; place-items: center; width: 42px; height: 42px; border-radius: 999px; color: var(--ink-soft); }
  .round svg { width: 20px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; }
  .round.hot { background: var(--accent); color: var(--accent-ink); }
  .ear { flex: none; height: 40px; display: flex; align-items: center; gap: 3px; color: var(--accent); }
  .ear i { width: 3px; height: 22px; border-radius: 2px; background: currentColor; transition: transform 90ms linear; }
  .start { padding: 10px 14px 14px; }
  .try { display: block; width: 100%; min-height: 48px; padding: 8px 14px; border-radius: 15px; font-size: 18px; text-align: left; color: var(--ink-soft); }
  .start .foot { justify-content: space-between; margin: 6px 14px 0; }
  .link { min-height: 36px; padding: 0; font-size: 16px; color: var(--accent); }
  .past { overflow-y: auto; padding: 10px 14px 14px; }
  .past :global(.chats) { padding: 0; border: 0; background: none; box-shadow: none; }
  .past :global(.chats::before) { content: none; }
  .said { display: flex; flex-direction: column; padding: 20px 28px 22px; font-size: 18px; }
  .said p { margin: 0; overflow-wrap: anywhere; }
  .said h2 { margin: 0 0 8px; font-size: 44px; font-weight: 400; line-height: 1.1; overflow-wrap: anywhere; }
  .asked { color: var(--ink-soft); }
  .talk { min-height: 0; overflow-y: auto; padding: 12px 0 2px; }
  .foot { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 18px; }
  @media (hover: hover) and (pointer: fine) { .tick:hover i { transform: scale(1.1); } .round:not(.hot):hover, .hit:not(.on):hover, .try:hover { background: var(--hover); } .try:hover, .link:hover { color: var(--ink); } }
  /* Phone size: at the top of the window, so the keyboard does not cover it. */
  @media (max-width: 720px) {
    .search, .search.folded { width: auto; --tall: 52dvh; }
    .search.folded { top: var(--top); bottom: auto; }
    .box-line { min-height: 56px; padding: 4px 8px 4px 16px; gap: 8px; }
    .box-line > svg { width: 22px; }
    input { font-size: 19px; }
    .hit, .hit[data-act] { font-size: 17px; }
    .where:not(.does) { max-width: 42%; }
    .where { font-size: 14px; }
    .label { white-space: normal; overflow-wrap: anywhere; }
    .round { width: 44px; height: 44px; }
    .link, .foot .btn { min-height: 44px; }
    .said { padding: 16px 18px 18px; }
    .said h2 { font-size: 34px; }
  }
</style>

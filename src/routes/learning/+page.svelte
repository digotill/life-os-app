<!-- Learning: what do I read now? The next lesson leads, with what today needs when an exam comes; under it every course, by section.
     Study guides (JSON in 04_Learning) are only read. A course of your own (Markdown in learning\) is written here. Progress in learning.md. -->
<script lang="ts">
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import TabIcon from "$lib/icons/TabIcon.svelte";
  import Glide from "$lib/ui/Glide.svelte";
  import Art from "$lib/art/Art.svelte";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import { remember } from "$lib/remember";
  import { fade } from "svelte/transition";
  import { tick } from "svelte";
  import { goto } from "$app/navigation";
  import { page } from "$app/state";
  import { opensAt } from "$lib/shell/new.svelte";
  import Ring from "$lib/viz/Ring.svelte";
  import Strip from "$lib/viz/Strip.svelte";
  import Meter from "$lib/viz/Meter.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Blocks from "$lib/life/Blocks.svelte";
  import ProblemBox from "$lib/life/ProblemBox.svelte";
  import Row from "$lib/life/Course.svelte";
  import Trailer from "$lib/media/Trailer.svelte";
  import Quiz from "$lib/life/theory/Quiz.svelte";
  import { data, load as loadTheory } from "$lib/life/theory/store.svelte";
  import CourseSheet from "$lib/life/CourseSheet.svelte";
  import LessonSheet from "$lib/life/LessonSheet.svelte";
  import { Keeper } from "$lib/mind/keep.svelte";
  import { isNew, lessonText } from "$lib/mind/kinds";
  import { binned } from "$lib/undo.svelte";
  import { saving } from "$lib/run";
  import { afterSwap } from "$lib/motion";
  import { onBack } from "$lib/ui/back";
  import { phone } from "$lib/phone";
  import { openLink } from "$lib/home/home";
  import { addTime, index, lesson, mark, removeCourse, removeLesson, type Lesson, type Words } from "$lib/life/learning";
  import { courseOf, readCount, isAhead, resume, inSection, sectionsOf, setPlace, SECTIONS, type Course, type Progress } from "$lib/life/learning-logic";
  import { ENOUGH, leftIn as minutesIn, leftOf, learned, long } from "$lib/life/times";
  import { examOf, need, paceLine, type Exam } from "$lib/life/pace";
  import { entries } from "$lib/projects";
  import { days, kindOf } from "$lib/projects/logic";
  import { ymd } from "$lib/plan-logic";
  import { closes } from "$lib/shell/first.svelte";
  import { inBox } from "$lib/shell/keep.svelte";
  import { helper } from "$lib/mind/helper.svelte";

  const kept = remember("learning", () => ({ all, prog, exams }));
  let all: Course[] = $state.raw(kept.all ?? []);
  let exams: Exam[] = $state.raw(kept.exams ?? []);
  let today = $state(ymd(new Date()));
  let chosen = $state(localStorage.getItem("lo.study.kind") ?? "all"); // a section by its id
  const kinds = $derived(sectionsOf(all));
  const kind = $derived(kinds.some((s) => s.id === chosen) ? chosen : "all");
  const courses = $derived(kind === "all" ? all : inSection(all, kind));
  const pick = (k: string) => { chosen = k; try { localStorage.setItem("lo.study.kind", k); } catch {} };
  let problems = $state<string[]>([]);
  let prog: Progress = $state(kept.prog ?? { read: [], answers: [], last: {} });
  let problem = $state("");
  let lost = $state(""); // a mark that is not in the file: the next lesson does not hide it
  let loaded = $state(!!kept.all);
  let stands = $state(false); // the page has moved in: the courses further down are built then
  afterSwap().then(() => (stands = true));
  let courseId = $state(""); // the course that is folded open
  let key = $state(""); // the lesson that shows, "" for the list
  let near = $state(""); // the lesson that was open last
  let cur = $state<Lesson | null>(null);
  let open = $state<Record<number, boolean>>({});
  let slow = $state(false); // a lesson that takes a while to come
  let article = $state<HTMLElement>();

  async function load() {
    await text.ready;
    today = ymd(new Date());
    // The exams are the open "Exam:" tasks of Projects. Without them there is no pace, and the lessons still open.
    const tasks = Promise.all([entries("projects"), entries("work")]).then((l) => l.flat().flatMap((e) => e.items.filter((i) => !i.done && i.date && kindOf(i.text).kind === "Exam").map((i) => ({ text: `${e.title} ${i.text}`, date: i.date! }))), () => null);
    try {
      const r = await index(), ex = await tasks;
      all = r.courses; problems = r.problems; prog = r.progress; problem = lost = "";
      if (ex) exams = ex;
      dawn();
    } catch (e) { problem = String(e); }
    loaded = true;
  }
  // ---- Your own courses ----
  let words = $state<Words | null>(null); // the lesson that is open to write
  const text = new Keeper<Words>(lessonText, () => words!, (v) => { words = { ...v, asks: v.asks.map((a) => ({ ...a })) }; });
  let form = $state(""); // the course that is open to change, "new" for a new one
  let draft = $state({ name: "", section: "" });
  const mine = $derived(all.find((c) => c.id === form && c.own));
  const names = $derived([...new Set([...SECTIONS.map((s) => s.name), ...kinds.map((s) => s.name)])]);
  function newOne() { if (!draft.name && kind !== "all") draft.section = kinds.find((s) => s.id === kind)!.name; form = "new"; }
  async function made(id: string) {
    form = "";
    await load();
    const c = all.find((c) => c.id === id);
    if (c && !courses.includes(c)) pick("all");
    near = ""; courseId = id;
    await tick();
    document.querySelector(`[data-course="${CSS.escape(id)}"]`)?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }
  /** Opens a lesson to write. `my_algebra#` is a new one of that course. */
  async function write(k: string) {
    if ((await text.flush()) === false) return;
    try {
      const now = isNew(k) ? { v: { title: "", video: "", text: "", asks: [] }, mtime: 0 } : await lessonText.read(k);
      if (now) text.open(k, now); else problem = "That lesson is gone. Reload the page.";
    } catch (e) { problem = String(e); }
  }
  /** Closes it, once it is in its file. The page behind shows what was written. */
  async function shutLesson() {
    if ((await text.flush()) === false) return false;
    words = null;
    text.close();
    await load();
    if (key) try { cur = await lesson(key); } catch (e) { problem = String(e); }
  }
  async function deleteLesson() {
    if ((await text.flush()) === false || isNew(text.id)) return;
    const k = text.id!, name = words!.title || "Lesson";
    try { await saving(removeLesson(k).then(binned(name))); } catch (e) { text.problem = String(e); return; }
    words = null;
    text.close();
    if (key === k) await back();
    await load();
  }
  async function deleteCourse(c: Course) {
    try { await saving(removeCourse(c.id).then(binned(c.name))); form = ""; problem = ""; } catch (e) { form = ""; problem = String(e); return; }
    await load();
  }
  closes(() => form || words, async () => { if (words) await shutLesson(); else form = ""; });

  load();
  $effect(() => {
    const f = async () => {
      if (words && !isNew(text.id) && !(await text.look())) { words = null; text.close(); } // deleted elsewhere, and nothing typed in it
      if (!key) load(); // never swap a lesson under the reader
    };
    window.addEventListener("focus", f);
    return () => window.removeEventListener("focus", f);
  });

  // ---- How long it takes ----
  const pc = $derived(learned(all, prog));
  const about = $derived(new Map(all.map((c) => [c.id, minutesIn(c, pc.of(c.id), prog)])));
  // The time with a lesson counts while it shows and something was touched in the last five minutes, until it is marked read.
  let secs = 0, touched = 0;
  const touch = () => (touched = Date.now());
  /** Puts the time so far into the file. Under six seconds it was only a look. */
  function keepTime() {
    const k = key, min = Math.round(secs / 6) / 10;
    secs = 0;
    if (!k || min <= 0) return;
    prog.time = { ...prog.time, [k]: (prog.time?.[k] ?? 0) + min };
    addTime(k, min).catch((e) => (lost = `The time of this lesson is not saved: ${e}`));
  }
  $effect(() => {
    if (!key) return;
    touch();
    const t = setInterval(() => {
      if (document.visibilityState !== "visible" || !article?.checkVisibility()) { if (secs) keepTime(); return; }
      if (isRead(key) || Date.now() - touched > 300_000) return;
      if ((secs += 5) >= 120) keepTime();
    }, 5000);
    return () => clearInterval(t);
  });

  const course = $derived(all.find((c) => c.id === courseId));
  const at = $derived(course ? course.lessons.findIndex((l) => l.key === key) : -1);
  const total = $derived(courses.reduce((n, c) => n + c.lessons.length, 0));
  const done = $derived(courses.reduce((n, c) => n + readCount(c, prog), 0));
  const reads = $derived(new Set(prog.read));
  const isRead = (k: string) => reads.has(k);
  const cells = (c: Course) => ({ v: c.lessons.map((l) => (isRead(l.key) ? 1 : 0)), t: c.lessons.map((l) => `${l.id} ${l.en || l.title}: ${isRead(l.key) ? "read" : "not read"}`) });
  const tasksShown = $derived(cur ? cur.tasks.filter((_, j) => open[j] || prog.answers.includes(`${key}.${j}`)).length : 0);

  // What was left in each course when the day began, so that a lesson read today counts for today. Kept on this computer only.
  const DAY = "lo.study.day";
  const leftIn = (c: Course) => c.lessons.length - readCount(c, prog);
  let morning = $state.raw<{ day: string; left: Record<string, number> }>({ day: "", left: {} });
  function dawn() {
    let was = morning;
    if (was.day !== today) try { was = JSON.parse(localStorage.getItem(DAY) ?? "null") ?? was; } catch {}
    const old = was.day === today ? was.left ?? {} : {};
    morning = { day: today, left: Object.fromEntries(all.map((c) => [c.id, Math.max(old[c.id] ?? 0, leftIn(c))])) };
    try { localStorage.setItem(DAY, JSON.stringify(morning)); } catch {}
  }
  const paces = $derived(new Map(all.flatMap((c) => {
    const e = examOf(c, exams, today);
    if (!e) return [];
    const left = leftIn(c), first = morning.left[c.id] ?? left, n = days(today, e.date);
    return [[c.id, { date: e.date, today: need(left, first, n), line: paceLine(left, first, n) }] as const];
  })));

  // What leads: the course whose exam comes first and that needs a lesson today, else the one opened last, else one with something to read.
  const COURSE = "lo.study.course";
  let opened = $state(localStorage.getItem(COURSE) ?? "");
  const lead = $derived.by(() => {
    const some = all.filter((c) => c.lessons.length), due = some.filter((c) => paces.get(c.id)?.today).sort((a, b) => paces.get(a.id)!.date.localeCompare(paces.get(b.id)!.date));
    const c = due[0] ?? some.find((c) => c.id === opened && leftIn(c)) ?? some.find((c) => prog.last[c.id] && leftIn(c)) ?? some.find(leftIn) ?? some[0];
    const l = c && resume(c, prog);
    return c && l ? { c, l, at: c.lessons.indexOf(l) + 1, name: l.en || l.title || `Lesson ${c.lessons.indexOf(l) + 1}` } : null;
  });

  async function save(kind: "read" | "unread" | "answer" | "last", k: string) {
    if (kind === "read") keepTime();
    if (kind === "unread") prog.read = prog.read.filter((x) => x !== k);
    const list = kind === "read" ? prog.read : kind === "answer" ? prog.answers : null;
    if (list) { if (!list.includes(k)) list.push(k); } else if (kind === "last") prog.last[courseOf(k)] = k;
    try { await mark(kind, k); if (kind !== "last") lost = ""; }
    catch (e) {
      const l = all.flatMap((c) => c.lessons).find((x) => x.key === k);
      lost = l && kind !== "last" ? `The mark of "${l.en || l.title}" is not saved: ${e}` : String(e);
      if (kind === "read") prog.read = prog.read.filter((x) => x !== k); else if (kind === "unread") prog.read.push(k); // it shows what the file holds
    }
  }

  /** The open lesson is really read: from now on it is where to go on. */
  const goOn = () => { if (key && prog.last[courseOf(key)] !== key) save("last", key); };

  let asked = 0; // the lesson pressed last is the one that shows
  async function show(c: Course, k: string, done = false) {
    const mine = ++asked;
    const wait = setTimeout(() => mine === asked && (slow = true), 250);
    try {
      const l = await lesson(k); // what is on the page stays until the lesson is here
      if (mine !== asked) return;
      keepTime();
      if (done) keepPlace(true);
      courseId = opened = c.id; key = near = k; open = {}; cur = l; problem = "";
      try { localStorage.setItem(COURSE, c.id); } catch {}
    } catch (e) { if (mine === asked) problem = String(e); return; }
    finally { clearTimeout(wait); if (mine === asked) slow = false; }
    if (!isAhead(c, prog, k)) save("last", k);
    await tick();
    goTo(places()[k] ?? 0);
    article?.focus({ preventScroll: true }); // so the keys scroll the lesson, and a screen reader starts at its top
  }

  // Where the user stopped in a lesson, as the number of the part at the top of the window. Kept on this computer only.
  // A place counts after a rest there, and the top never does: one goes there to press a button.
  const PLACES = "lo.study.place";
  const places = (): Record<string, number> => { try { return JSON.parse(localStorage.getItem(PLACES) ?? "{}"); } catch { return {}; } };
  const parts = () => [...(article?.querySelectorAll<HTMLElement>(".blocks > *, .th, .prob") ?? [])];
  function keepPlace(done = false) {
    if (!key || !article?.isConnected) return;
    const top = article.closest("main")!.getBoundingClientRect().top + 90;
    const n = done ? 0 : parts().findIndex((e) => e.getBoundingClientRect().bottom > top);
    if (!done && n < 1) return;
    if (n * 2 >= parts().length) goOn();
    try { localStorage.setItem(PLACES, JSON.stringify(setPlace(places(), key, n))); } catch {}
  }
  function goTo(n: number) {
    const main = article?.closest("main"), e = n > 0 ? parts()[n] : undefined;
    main?.scrollTo({ top: e ? main.scrollTop + e.getBoundingClientRect().top - main.getBoundingClientRect().top - 80 : 0, behavior: "instant" });
  }
  inBox(() => (key ? article : undefined), (main) => {
    let t: ReturnType<typeof setTimeout>;
    const f = () => { clearTimeout(t); t = setTimeout(() => keepPlace(), 1000); };
    main?.addEventListener("scroll", f, { passive: true });
    return () => { clearTimeout(t); main?.removeEventListener("scroll", f); };
  });
  let from = $state(""); // the page that opened the lesson, and gets the reader back
  opensAt("lesson", async (k) => { from = page.url.searchParams.get("from") === "driving" ? "/learning/driving" : ""; await load(); const c = all.find((x) => x.lessons.some((l) => l.key === k)); if (c) show(c, k); });
  async function back(done = false) {
    keepTime();
    if (done) keepPlace(true);
    const was = key;
    if (!courses.includes(course!)) pick("all"); // its course is in another kind than the one that shows
    asked++; slow = false; key = from = ""; cur = null;
    await tick();
    document.querySelector(`[data-key="${was}"]`)?.scrollIntoView({ block: "center" }); // the list opens at the lesson that was open
  }
  /** Out of the lesson, to where it was opened. The list of the courses never flashes up on the way to another page. */
  async function out(done = false) {
    if (from) { keepTime(); if (done) keepPlace(true); await goto(from); }
    await back(done);
  }
  async function step(d: -1 | 1) {
    if (!course) return;
    const n = course.lessons[at + d];
    if (d === 1) { save("read", key); goOn(); }
    if (n) show(course, n.key, d === 1); else out(d === 1);
  }
  // Android's Back: from the lesson to the courses, then the open course folds.
  const inCourse = $derived(phone.current && !!courseId), inLesson = $derived(phone.current && !!key);
  $effect(() => (inCourse ? onBack(() => (courseId = "")) : undefined));
  $effect(() => (inLesson ? onBack(() => out()) : undefined));
  closes(() => key || courseId, async () => { if (key) await back(); courseId = ""; });

  // The questions of a lesson of the driving course: they start on a press, so the keys 1 to 4 do nothing while one reads.
  let asks = $state("");
  const checks = $derived(key.startsWith("driving#") ? data.questions.filter((q) => q.lesson === key.slice(8)) : []);
  $effect(() => { if (key.startsWith("driving#")) void loadTheory(); });
  // "Ask Jarvis" knows the lesson, and what stands on the screen when a question goes out.
  const inView = () => [...(article?.querySelectorAll<HTMLElement>(".lt, .blocks > *, .th, .prob, .quiz") ?? [])].filter((e) => { const r = e.getBoundingClientRect(), box = article!.closest("main")!.getBoundingClientRect(); return r.bottom > box.top + 80 && r.top < box.bottom; }).map((e) => e.innerText.replace(/\s+/g, " ").trim()).join("\n").slice(0, 2500);
  $effect(() => {
    helper.abouts["/learning"] = cur && key ? { name: cur.head.en || cur.head.title || "This lesson", lesson: key, page: () => `they read this part now:\n${inView()}`, asks: ["Explain this simply", "Give me an example", "Ask me a question"], note: "The lesson goes to Claude too." } : undefined;
    return () => (helper.abouts["/learning"] = undefined);
  });
  const go = (e: Event, url: string) => { e.preventDefault(); openLink(url).catch((x) => (problem = String(x))); };

  const reveal = (j: number) => { open[j] = true; save("answer", `${key}.${j}`); goOn(); };
</script>

<svelte:window onpointermove={touch} onwheel={touch} onpointerdown={touch} onkeydown={(e) => { touch(); if (e.key === "Escape" && key && !(e.target instanceof Element && e.target.closest("input, textarea, [contenteditable]"))) out(); }} />

{#if !cur}
  <header class="page-head"><div><h1 class="page-title rise">Learning</h1></div>{#if !loaded || all.length}<HeadArt name="empty/learning" />{/if}</header>
{/if}

<Problem text={problem || lost} />
{#if slow}<p class="soft" role="status">Opening the lesson</p>{/if}

{#if !cur}
  {#if !loaded}
    <div class="lead-to-come"></div>
    <Skeleton id="learning" lines={5} h={320} />
  {:else}
    {#if lead}
      {@const { c, l } = lead}
      {@const n = readCount(c, prog)}
      {@const p = paces.get(c.id)}
      <section class="lead fill pane" aria-label="The next lesson">
        <div class="what">
          <span class="of">{c.name || c.id}</span>
          <h2 class="serif-i" class:long={lead.name.length > 34} class:longer={lead.name.length > 90}>{lead.name}</h2>
          <p>Lesson {lead.at} of {c.lessons.length}{#if !isRead(l.key)}<span class="takes">About {long(leftOf(l, pc.of(c.id), prog))}</span>{/if}{#if p}<span class="pace">{p.line}</span>{/if}</p>
          <button class="btn go" onclick={() => show(c, l.key)}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.2v9.6L12.6 8z" /></svg>Read it now</button>
        </div>
        <Ring value={n / c.lessons.length} size={phone.current ? 84 : 148} width={phone.current ? 9 : 14} title="{n} of {c.lessons.length} lessons read"><span class="pc">{Math.round((n / c.lessons.length) * 100)}%</span></Ring>
      </section>
    {/if}
    {#if all.length}
      <section class="all pane bare">
        <header>
          <h2>All courses</h2><span class="soft">{done} of {total} lessons read</span>
          {#if kinds.length > 1}
            <div class="seg" role="radiogroup" aria-label="Study section">
              <Glide />
              <button role="radio" aria-checked={kind === "all"} class:on={kind === "all"} onclick={() => pick("all")}>All</button>
              {#each kinds as s (s.id)}<button role="radio" aria-checked={kind === s.id} class:on={kind === s.id} onclick={() => pick(s.id)}><TabIcon of={s.id.startsWith(":") ? "/learning" : `/learning#${s.id}`} on={kind === s.id} /><span>{s.name}</span></button>{/each}
            </div>
          {/if}
          <button class="btn new" onclick={newOne}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M8 3v10M3 8h10" /></svg>New course</button>
        </header>
        <p class="soft learns">{pc.from < ENOUGH ? "The times are a guess. They learn from every lesson you finish." : `The times are learned from the ${pc.from} lessons you finished.`}</p>
        <ul>
          {#each stands ? courses : courses.slice(0, 4) as c (c.id)}
            <Row {c} {prog} by={pc.of(c.id)} left={about.get(c.id) ?? 0} open={courseId === c.id} {near} pace={paces.get(c.id)?.today ? paces.get(c.id)!.line : ""} ontoggle={() => { near = ""; courseId = courseId === c.id ? "" : c.id; }} onlesson={(k) => show(c, k)} onnew={() => write(`${c.id}#`)} onedit={() => (form = c.id)} />
          {/each}
        </ul>
      </section>
    {:else if !problem}
      <div class="empty">
        <Art name="empty/learning" width={250} />
        <p>{problems.length ? "No course can be read now." : "No courses yet. Make the first one."}</p>
        <button class="btn pri" onclick={newOne}>New course</button>
      </div>
    {/if}
  {/if}
  {#each problems as p}
    {@const file = /^(.+?)\.(?:json|md): /.exec(p)?.[1]}
    <p class="soft pane bare words">{file ? `The lessons of "${file}" could not be read, so they are missing here.` : p}</p>
  {/each}
{:else}
  {#key key}
    <div class="lesson"><article class="pane bare" bind:this={article} tabindex="-1" in:fade={{ duration: 160 }}>
      <div class="bar">
        <button class="btn" onclick={() => out()}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>{from ? "Driving test" : "All courses"}</button>
        {#if cur.own}<button class="btn" onclick={() => write(key)}>Edit lesson</button>{/if}
      </div>
      {#if course}
        <div class="trail">{#if course.lessons.length <= 40}<Strip values={cells(course).v} titles={cells(course).t} today={at} label="Lesson {at + 1} of {course.lessons.length}" />{:else}<div class="line"><Meter value={(at + 1) / course.lessons.length} height={6} label="Lesson {at + 1} of {course.lessons.length}" /></div>{/if}<span class="meta">{course.name || course.id}, lesson {at + 1} of {course.lessons.length}{isRead(key) ? "" : `. About ${long(leftOf(cur.head, pc.of(course.id), prog))}`}</span></div>
      {/if}
      {#if !cur.own}<div class="meta">{cur.head.id}{cur.head.video ? ` · ${cur.head.video}` : ""}</div>{/if}
      <h1 class="lt serif-i" class:long={(cur.head.en || cur.head.title).length > 34} class:longer={(cur.head.en || cur.head.title).length > 90}>{cur.head.en || cur.head.title || `Lesson ${at + 1}`}</h1>
      {#if cur.head.en && cur.head.title && cur.head.title !== cur.head.en}<div class="meta">{cur.head.title}</div>{/if}
      {#if cur.own?.video}<div class="video"><Blocks blocks={[{ p: cur.own.video }]} own /></div>{/if}
      <Blocks blocks={cur.body} own={!!cur.own || !!cur.sources} />
      {#if cur.own && !cur.own.text && !cur.tasks.length}<p class="soft">Nothing written yet.</p>{/if}
      {#if cur.tasks.length}
        <h2 class="th">Think it through <span class="meta">· {tasksShown} of {cur.tasks.length} answers seen</span></h2>
        {#each cur.tasks as t, j}
          <div class="task">
            <div class="tq"><Blocks blocks={t.ask ?? [{ p: `${j + 1}. ${t.q}` }]} own={!!cur.own} /></div>
            {#if t.code !== undefined}<Blocks blocks={[{ code: t.code }]} />{/if}
            {#if open[j]}
              <div class="ans"><Blocks blocks={t.answer} own={!!cur.own || !!cur.sources} /></div>
            {:else}
              <button class="btn sm" onclick={() => reveal(j)}>Show answer</button>
            {/if}
          </div>
        {/each}
      {/if}
      {#if cur.problems?.length}
        <h2 class="th">Code it</h2>
        {#each cur.problems as p (p.id)}<ProblemBox {p} lesson={cur.head.en} />{/each}
      {/if}
      {#if checks.length}
        <h2 class="th">Check yourself</h2>
        {#if asks === key}<Quiz questions={checks} starts />{:else}<button class="btn pri ask" onclick={() => (asks = key)}>Start the {checks.length} questions</button>{/if}
      {/if}
      {#if cur.sources?.length}
        <h2 class="th">Sources</h2>
        <ul class="sources">{#each cur.sources as s}<li><a href={s.url} onclick={(e) => go(e, s.url)}>{s.name}</a></li>{/each}</ul>
        <p class="soft">Contains public sector information licensed under the Open Government Licence v3.0.</p>
      {/if}
      <div class="pager">
        <button class="btn" onclick={() => step(-1)} disabled={at <= 0}>Previous</button>
        <button class="btn" onclick={() => { if (isRead(key)) return void save("unread", key); save("read", key); goOn(); }}>{isRead(key) ? "Mark as not read" : "Mark read"}</button>
        <button class="btn pri" onclick={() => step(1)}>{at >= (course?.lessons.length ?? 0) - 1 ? "Done" : "Done, next lesson"}</button>
      </div>
    </article></div>
  {/key}
{/if}

<Trailer />
{#if form}
  {#key form}<CourseSheet c={mine} {draft} sections={names} onclose={() => (form = "")} onmade={made} onchange={load} ondelete={() => mine && deleteCourse(mine)} />{/key}
{/if}
{#if words}
  <LessonSheet bind:words {text} course={all.find((c) => c.id === courseOf(text.id ?? ""))?.name ?? ""} onclose={shutLesson} ondelete={deleteLesson} />
{/if}

<style>
  .soft, .meta { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .lead { display: flex; align-items: center; gap: 28px; padding: 30px 40px 32px 34px; border-radius: 26px; border: 1px solid var(--fill-edge); box-shadow: var(--shadow); }
  .lead-to-come { height: 252px; margin-bottom: 26px; border-radius: 26px; background: var(--hover); }
  .what { flex: 1; min-width: 0; }
  .of { font-size: 15px; font-weight: 700; color: var(--fill-label); overflow-wrap: anywhere; }
  .lead h2 { margin: 2px 0 0; font-size: 56px; font-weight: 400; line-height: 1.05; overflow-wrap: anywhere; text-wrap: balance; }
  .lead h2.long { font-size: 40px; }
  .lead h2.longer { font-size: 26px; line-height: 1.15; }
  .lead p { display: flex; flex-wrap: wrap; gap: 2px 18px; margin: 10px 0 18px; font-size: 16px; font-variant-numeric: tabular-nums; }
  .pace { font-weight: 700; }
  .go { min-height: 44px; padding: 8px 22px; border-color: transparent; background: var(--accent-ink); color: var(--accent); font-size: 16px; }
  .btn.go:not(.pri, .gold):hover { background: var(--accent-ink); }
  .go svg { fill: currentColor; stroke: none; }
  .pc { font-family: var(--serif); font-size-adjust: none; font-size: 40px; font-weight: 400; }

  .all { margin-top: 32px; }
  .all header { display: flex; align-items: center; flex-wrap: wrap; gap: 8px 14px; }
  .all h2 { margin: 0; font-size: 21px; font-weight: 700; letter-spacing: -0.01em; }
  .learns { margin: 4px 0 0; }
  .all ul { margin: 4px 0 0; padding: 0; list-style: none; }
  .seg { display: flex; flex-wrap: wrap; gap: 2px; margin-left: auto; padding: 4px; border-radius: 22px; background: var(--hover); }
  .seg button { min-height: 32px; padding: 4px 14px; border-radius: 999px; font-size: 14px; font-weight: 600; color: var(--ink-soft); transition: color 150ms var(--ease-out); }
  .seg span { min-width: 0; overflow-wrap: anywhere; }
  .all h2 ~ .new:nth-child(3) { margin-left: auto; }
  .seg .on { color: var(--ink); }
  @media (min-width: 721px) and (max-width: 1250px) { .all header .new { margin-left: auto; } .seg { order: 1; } } /* too narrow for one line: the sections go below, not the button */
  @media (min-width: 1251px) and (max-width: 1340px) { :global(.shell.side) .all header .new { margin-left: auto; } :global(.shell.side) .seg { order: 1; } } /* the menu at the side takes its width too */
  .empty { display: grid; justify-items: center; gap: 8px; padding: 26px 0 40px; text-align: center; }
  .empty p { margin: 0; font-size: 18px; color: var(--ink-soft); }
  .empty .btn { margin-top: 8px; }

  /* 60 to 80 letters on a line, by the font, and room between the lines, as a lesson can be very long. */
  .lesson { max-width: 660px; margin: 6px auto 30px; font-size: 16.5px; }
  article { user-select: text; } /* to mark what is not clear, for Jarvis */
  article:focus-visible { outline: none; } /* it has the focus only so the keys scroll it */
  .bar { display: flex; justify-content: space-between; gap: 10px; }
  .video { margin-top: -4px; font-size: 15px; }
  .trail { display: flex; align-items: center; justify-content: space-between; gap: 16px; margin: 20px 0 18px; }
  .trail :global(.strip), .line { flex: 1; max-width: 300px; }
  .trail .meta { min-width: 0; overflow-wrap: anywhere; }
  .line { min-width: 90px; }
  .trail :global(.strip span) { height: 10px; }
  .lt { margin: 2px 0 12px; font-size: 54px; font-weight: 400; line-height: 1.05; text-wrap: balance; overflow-wrap: anywhere; }
  .lt.long { font-size: 40px; }
  .lt.longer { font-size: 28px; line-height: 1.15; }
  .th { margin: 32px 0 10px; font-size: 20px; font-weight: 700; }
  .task { margin-bottom: 14px; }
  .tq { font-weight: 600; }
  .ans { padding: 6px 16px; border-radius: 14px; background: var(--accent-tint); }
  .ask { min-height: 44px; }
  .sources { margin: 0 0 10px; padding-left: 20px; font-size: 15px; line-height: 1.7; }
  .sources a { color: var(--accent); text-decoration: underline; text-underline-offset: 3px; }
  .pager { display: flex; flex-wrap: wrap; gap: 10px; margin-top: 28px; }
  .pager .pri { margin-left: auto; }
  @media (max-width: 720px) {
    .lead { align-items: flex-start; gap: 12px; padding: 20px 18px; border-radius: 22px; }
    .lead h2 { font-size: 38px; }
    .lead h2.long { font-size: 28px; }
    .lead h2.longer { font-size: 21px; }
    .lead-to-come { height: 220px; border-radius: 22px; }
    .pc { font-size: 22px; }
    .seg { width: 100%; margin: 0; }
    .all header .new { width: 100%; }
    .seg button { flex: 1 1 auto; min-height: 44px; padding: 4px 6px; white-space: nowrap; }
    .lesson { font-size: 16px; }
    .lt { font-size: 38px; }
    .lt.long { font-size: 30px; }
    .lt.longer { font-size: 23px; }
    .trail { gap: 10px; }
    .pager .btn { flex: 1; }
    .pager .pri { flex: 1 1 100%; order: -1; margin: 0; }
  }
</style>

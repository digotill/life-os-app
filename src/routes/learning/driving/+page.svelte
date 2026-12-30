<!-- Driving test: am I ready for the theory test, and what do I do next? The next lesson leads, then a mock test. The lessons open in Learning. -->
<script lang="ts">
  import { goto } from "$app/navigation";
  import HeadArt from "$lib/art/HeadArt.svelte";
  import Skeleton from "$lib/ui/Skeleton.svelte";
  import Problem from "$lib/ui/Problem.svelte";
  import Ring from "$lib/viz/Ring.svelte";
  import Meter from "$lib/viz/Meter.svelte";
  import { openLink } from "$lib/home/home";
  import { remember } from "$lib/remember";
  import { onBack } from "$lib/ui/back";
  import { isoDay } from "$lib/ui/date";
  import { phone } from "$lib/phone";
  import { closes } from "$lib/shell/first.svelte";
  import { index } from "$lib/life/learning";
  import { readCount, resume, type Course, type Progress } from "$lib/life/learning-logic";
  import Quiz from "$lib/life/theory/Quiz.svelte";
  import Mock from "$lib/life/theory/Mock.svelte";
  import Hazard from "$lib/life/theory/hazard/Hazard.svelte";
  import { data, load as answers, save, theory } from "$lib/life/theory/store.svelte";
  import { goesOn, knownOf, mistakes, passed, REAL, round, topicOf, when, type Q, type Sitting } from "$lib/life/theory/theory";
  import { helper } from "$lib/mind/helper.svelte";
  import NAMES from "$lib/life/theory/topics.json";

  const kept: { course?: Course; prog?: Progress } = remember("driving", () => ({ course, prog }));
  let course = $state.raw<Course | undefined>(kept.course);
  let prog = $state.raw<Progress>(kept.prog ?? { read: [], answers: [], last: {} });
  let problem = $state("");
  let open = $state(""); // the topic that is folded open
  let doing = $state<"" | "mock" | "hazard" | "round">("");
  let set = $state.raw<{ name: string; qs: Q[] }>({ name: "", qs: [] });
  let day = $state(isoDay(new Date()));
  let half = $state.raw<Sitting | null>(null); // a mock test that was left

  const again = () => { try { half = goesOn(localStorage.getItem("lo.theory.mock"), data.questions, data.cases); } catch { half = null; } };
  async function load() {
    day = isoDay(new Date());
    try {
      const [r] = await Promise.all([index(), answers()]);
      course = r.courses.find((c) => c.id === "driving");
      prog = r.progress;
      problem = "";
    } catch (e) { problem = `The course could not be read: ${e}`; }
    again();
  }
  load();
  $effect(() => { const f = () => { if (!doing) void load(); }; window.addEventListener("focus", f); return () => window.removeEventListener("focus", f); });

  const ready = $derived(!!course && !!data.state && data.questions.length > 0);
  const known = $derived(knownOf(data.questions, data.answers));
  const reads = $derived(new Set(prog.read));
  const read = $derived(course ? readCount(course, prog) : 0);
  const next = $derived(course && read < course.lessons.length ? resume(course, prog) : undefined);
  const wrongs = $derived(mistakes(data.questions, data.answers, data.again, day));
  const signs = $derived(data.questions.filter((q) => q.pic && ["signs", "signals"].includes(topicOf(q.lesson))));
  const idOf = (key: string) => key.split("#")[1];
  const topics = $derived([...new Set(course?.lessons.map((l) => topicOf(idOf(l.key))))].map((id) => {
    const lessons = course!.lessons.filter((l) => topicOf(idOf(l.key)) === id), qs = data.questions.filter((q) => topicOf(q.lesson) === id);
    return { id, name: NAMES[id as keyof typeof NAMES], lessons, qs, read: lessons.filter((l) => reads.has(l.key)).length, known: knownOf(qs, data.answers) };
  }));
  const tests = $derived((data.state?.tests ?? []).slice(-5).reverse());

  const lesson = (key: string) => goto(`/learning?lesson=${encodeURIComponent(key)}&from=driving`);
  function practise(name: string, qs: Q[]) { set = { name, qs: round(qs, data.answers) }; doing = "round"; top(); }
  function start(what: "mock" | "hazard") { doing = what; top(); }
  let page = $state<HTMLElement>();
  const top = () => page?.closest("main")?.scrollTo({ top: 0, behavior: "instant" });
  function shut() { doing = ""; void load(); again(); top(); }
  closes(() => doing, shut);
  $effect(() => (phone.current && doing ? onBack(shut) : undefined));

  // "Ask Jarvis" knows how the course goes. Not during a test: that one is alone.
  const goes = () => [
    `${read} of ${course!.lessons.length} lessons are read, ${known} of ${data.questions.length} practice questions were right the last time.`,
    next ? `The next lesson is "${next.title}" (driving#${idOf(next.key)}).` : "",
    `By topic, lessons read and questions known: ${topics.map((t) => `${t.name} ${t.read}/${t.lessons.length}, ${t.known}/${t.qs.length}`).join("; ")}.`,
    tests.length ? `The last tests, newest first: ${tests.map((t) => `${t.kind} ${t.points} of ${t.of}`).join("; ")}. The real one needs ${REAL.pass} of ${REAL.questions}.` : "No mock test was taken yet.",
    wrongs.qs.length ? `Questions they got wrong: ${wrongs.qs.slice(0, 8).map((q) => `"${q.q}" (lesson driving#${q.lesson})`).join("; ")}.` : "",
  ].filter(Boolean).join("\n");
  $effect(() => {
    helper.abouts["/learning/driving"] = ready && !doing ? { name: "Your driving test", lesson: "", page: goes, asks: ["What do I do next?", "Explain my mistakes", "Am I ready for the test?"], note: "Your results go to Claude too." } : undefined;
    return () => (helper.abouts["/learning/driving"] = undefined);
  });

  const TITLES = { mock: "Mock test", hazard: "Hazard practice" };
  // Seen on gov.uk on 2026-12-27.
  const STEPS = [
    { what: "Apply for a provisional licence", fact: "£34 online. You need it to book a test.", url: "https://www.gov.uk/apply-first-provisional-driving-licence" },
    { what: "Try the official mock test", fact: "Free, from DVSA.", url: "https://www.safedrivingforlife.info/free-practice-tests/practice-theory-test-for-car-drivers-1-of-2/" },
    { what: "Try the official hazard clips", fact: "Three clips, free, from DVSA.", url: "https://www.safedrivingforlife.info/free-practice-tests/hazard-perception-test/" },
    { what: "Book the theory test", fact: "£23, on GOV.UK.", url: "https://www.gov.uk/book-theory-test" },
    { what: "Bring your photocard licence", fact: "Be there 15 minutes early.", url: "https://www.gov.uk/theory-test/what-to-take" },
    { what: "Book the driving test", fact: "Your pass is good for 2 years.", url: "https://www.gov.uk/book-driving-test" },
  ];
</script>

<svelte:window onkeydown={(e) => e.key === "Escape" && doing && !e.defaultPrevented && shut()} />

<div bind:this={page}>
{#if !doing}<header class="page-head"><div><h1 class="page-title rise">Driving test</h1></div><HeadArt name="empty/driving" /></header>{/if}
<Problem text={problem || (doing ? "" : theory.problem)} />

{#if doing}
  <section class="doing pane bare" class:wide={doing === "hazard"}>
    <div class="bar"><button class="btn" onclick={shut}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M10 3.5L5.5 8l4.5 4.5" /></svg>Driving test</button><h1>{doing === "round" ? set.name : TITLES[doing]}</h1></div>
    {#if doing === "mock"}<Mock onclose={shut} />
    {:else if doing === "hazard"}<Hazard onend={(r) => void save([], { kind: "hazard", points: r.points, of: r.of, seconds: null })} onclose={shut} />
    {:else}<Quiz questions={set.qs} onclose={shut} starts />{/if}
  </section>
{:else if !ready}
  {#if !problem}<div class="lead-to-come"></div><Skeleton id="driving" lines={8} h={420} />{/if}
{:else}
  <section class="lead fill pane" aria-label="What comes next">
    <div class="what">
      <span class="of">{next ? next.id : "All lessons are read"}</span>
      <h2 class="serif-i">{next ? next.title : "Take a mock test"}</h2>
      <p>{read} of {course!.lessons.length} lessons read</p>
      <button class="btn go" onclick={() => (next ? lesson(next.key) : start("mock"))}><svg viewBox="0 0 16 16" aria-hidden="true"><path d="M5 3.2v9.6L12.6 8z" /></svg>{next ? "Read it now" : "Start the test"}</button>
    </div>
    <div class="score"><Ring value={known / data.questions.length} size={phone.current ? 84 : 148} width={phone.current ? 9 : 14} title="{known} of {data.questions.length} questions right the last time"><span class="pc">{Math.round((known / data.questions.length) * 100)}%</span></Ring><span>of questions known</span></div>
  </section>

  <div class="ways">
    <button class="card way" onclick={() => start("mock")}><b>{half ? "Go on with the mock test" : "Mock test"}</b><span>{half ? `${half.picks.filter((p) => p !== null).length} of ${half.ids.length} answered` : `${REAL.questions} questions, ${REAL.minutes} minutes`}</span></button>
    <button class="card way" onclick={() => start("hazard")}><b>Hazard practice</b><span>12 drawn clips</span></button>
    <button class="card way" onclick={() => practise("Road signs", signs)}><b>Road signs</b><span>{signs.length} pictures, 20 at a time</span></button>
    <button class="card way" disabled={!wrongs.qs.length} onclick={() => practise("My mistakes", wrongs.qs)}><b>My mistakes</b><span>{wrongs.says}</span></button>
  </div>

  <div class="cols">
    <section class="card">
      <h2>Topics</h2>
      <ul class="topics">
        {#each topics as t (t.id)}
          <li data-topic={t.id}>
            <button class="topic" aria-expanded={open === t.id} onclick={() => (open = open === t.id ? "" : t.id)}>
              <span class="info"><b>{t.name}</b><span class="soft">{t.read} of {t.lessons.length} lessons read</span></span>
              <span class="known"><Meter value={t.known / t.qs.length} label="{t.known} of {t.qs.length} questions known" /><span class="soft">{t.known} of {t.qs.length}</span></span>
              <svg class="chev" viewBox="0 0 16 16" aria-hidden="true"><path d="M4 6l4 4 4-4" /></svg>
            </button>
            {#if open === t.id}
              <div class="in">
                {#each t.lessons as l (l.key)}<button class="lrow" onclick={() => lesson(l.key)}><span class="tick" class:on={reads.has(l.key)}>{#if reads.has(l.key)}<svg viewBox="0 0 16 16" role="img" aria-label="Read"><path d="M3.6 8.4l2.8 2.8 6-6.2" /></svg>{/if}</span>{l.title}</button>{/each}
                <button class="btn" onclick={() => practise(t.name, t.qs)}>Practise {t.qs.length > 20 ? "20 questions" : `${t.qs.length} questions`}</button>
              </div>
            {/if}
          </li>
        {/each}
      </ul>
    </section>
    <div class="side">
      <section class="card">
        <h2>Last tests</h2>
        {#if tests.length}
          <ul class="tests">
            {#each tests as t, i (`${t.at} ${i}`)}<li><span><b>{t.points} of {t.of}</b><span class="soft">{t.kind === "mock" ? "Mock test" : "Hazard practice"}, {when(t.at)}</span></span><span class="tag" class:yes={passed(t)}>{passed(t) ? "Passed" : "Not passed"}</span></li>{/each}
          </ul>
          <p class="soft">The real test needs {REAL.pass} of {REAL.questions}, and 44 of 75 for hazards.</p>
        {:else}<p class="soft">No test yet. The real one needs {REAL.pass} of {REAL.questions}, and 44 of 75 for hazards.</p>{/if}
      </section>
      <section class="card">
        <h2>Steps to the test</h2>
        <ol class="steps">
          {#each STEPS as s (s.url)}<li><a href={s.url} onclick={(e) => { e.preventDefault(); void openLink(s.url); }}>{s.what}</a><span class="soft">{s.fact}</span></li>{/each}
        </ol>
      </section>
    </div>
  </div>
  <p class="soft credit pane bare words">The questions are written for this course, not taken from the official ones. Rules as of 27 December 2026. Contains public sector information licensed under the Open Government Licence v3.0.</p>
{/if}
</div>

<style>
  .soft { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .lead { display: flex; align-items: center; gap: 28px; padding: 30px 40px 32px 34px; border-radius: 26px; border: 1px solid var(--fill-edge); box-shadow: var(--shadow); }
  .lead-to-come { height: 252px; margin-bottom: 26px; border-radius: 26px; background: var(--hover); }
  .what { flex: 1; min-width: 0; }
  .of { font-size: 15px; font-weight: 700; color: var(--fill-label); }
  .lead h2 { margin: 2px 0 0; font-size: 46px; font-weight: 400; line-height: 1.05; overflow-wrap: anywhere; text-wrap: balance; }
  .lead p { margin: 10px 0 18px; font-size: 16px; font-variant-numeric: tabular-nums; }
  .go { min-height: 44px; padding: 8px 22px; border-color: transparent; background: var(--accent-ink); color: var(--accent); font-size: 16px; }
  .btn.go:not(.pri, .gold):hover { background: var(--accent-ink); }
  .go svg { fill: currentColor; stroke: none; }
  .score { display: grid; justify-items: center; gap: 6px; font-size: 14px; }
  .pc { font-family: var(--serif); font-size-adjust: none; font-size: 40px; font-weight: 400; }

  .ways { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 16px; margin-top: 16px; }
  .way { display: grid; align-content: start; gap: 2px; min-height: 84px; margin: 0; padding: 18px 20px; text-align: left; }
  .way b { font-size: 17px; }
  .way span { font-size: 14px; color: var(--ink-soft); font-variant-numeric: tabular-nums; }
  .way:disabled { opacity: 0.6; cursor: default; }

  .cols { display: grid; grid-template-columns: minmax(0, 1.7fr) minmax(0, 1fr); align-items: start; gap: 16px; margin-top: 16px; }
  .cols .card { margin: 0; padding: 20px 24px; }
  .side { display: grid; gap: 16px; }
  .card h2 { margin: 0 0 6px; font-size: 20px; font-weight: 700; }
  ul, ol { margin: 0; padding: 0; list-style: none; }
  .topics li:not(:last-child) { border-bottom: 1px solid var(--card-line); }
  .topic { display: flex; align-items: center; gap: 16px; width: 100%; min-height: 60px; padding: 8px 0; text-align: left; }
  .info { flex: 1; min-width: 0; display: grid; gap: 1px; }
  .info b { font-size: 16.5px; line-height: 1.25; }
  .known { flex: none; display: grid; gap: 5px; width: 150px; text-align: right; }
  .chev { flex: none; width: 18px; fill: none; stroke: currentColor; stroke-width: 1.7; stroke-linecap: round; stroke-linejoin: round; transition: transform 200ms var(--ease-out); }
  [aria-expanded="true"] .chev { transform: rotate(180deg); }
  .in { padding: 0 0 16px; }
  .in .btn { min-height: 40px; margin-top: 8px; }
  .lrow { display: flex; align-items: center; gap: 12px; width: calc(100% + 20px); min-height: 44px; margin: 0 -10px; padding: 6px 10px; border-radius: 12px; font-weight: 600; text-align: left; }
  .tick { flex: none; display: grid; place-items: center; width: 22px; height: 22px; border: 1.5px solid var(--ink-faint); border-radius: 50%; }
  .tick.on { border-color: var(--accent); background: var(--accent); color: var(--accent-ink); }
  .tick svg { width: 13px; fill: none; stroke: currentColor; stroke-width: 2; stroke-linecap: round; stroke-linejoin: round; }
  @media (hover: hover) and (pointer: fine) { .lrow:hover { background: var(--hover); } }
  .tests li { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 52px; border-bottom: 1px solid var(--card-line); }
  .tests li > span:first-child { display: grid; font-variant-numeric: tabular-nums; }
  .tests + p { margin: 10px 0 0; }
  .tag { flex: none; padding: 3px 11px; border-radius: 999px; background: var(--hover); font-size: 13px; font-weight: 600; }
  .tag.yes { background: color-mix(in srgb, var(--good) 20%, transparent); }
  .steps { counter-reset: n; display: grid; gap: 12px; margin-top: 8px; }
  .steps li { position: relative; display: grid; padding-left: 36px; counter-increment: n; }
  .steps li::before { content: counter(n); position: absolute; left: 0; top: 0; display: grid; place-items: center; width: 24px; height: 24px; border-radius: 50%; background: var(--hover); font-size: 13px; font-weight: 700; }
  .steps a { justify-self: start; color: inherit; font-weight: 600; text-decoration: underline; text-underline-offset: 3px; text-decoration-color: var(--ink-faint); }
  .credit { margin: 18px 230px 0 0; /* "Ask Jarvis" stands beside it */ font-size: 13px; }

  .doing { max-width: 760px; margin: 0 auto 30px; }
  .doing.wide { max-width: none; }
  .bar { display: flex; align-items: center; gap: 16px; margin-bottom: 22px; }
  .bar h1 { margin: 0; font-size: 19px; font-weight: 700; }
  @container half (max-width: 900px) { .cols { grid-template-columns: minmax(0, 1fr); } }
  @media (max-width: 1000px) { .cols { grid-template-columns: minmax(0, 1fr); } .ways { grid-template-columns: repeat(2, minmax(0, 1fr)); } }
  @media (max-width: 720px) {
    .credit { margin-right: 0; }
    .lead { align-items: flex-start; gap: 12px; padding: 20px 18px; border-radius: 22px; }
    .lead h2 { font-size: 30px; }
    .lead-to-come { height: 220px; border-radius: 22px; }
    .score { font-size: 12.5px; text-align: center; }
    .pc { font-size: 22px; }
    .ways { gap: 10px; }
    .way { padding: 12px 14px; }
    .cols .card { padding: 18px; }
    .known { width: 84px; }
    .in .btn, .bar .btn { min-height: 44px; }
    .steps a { display: inline-flex; align-items: center; min-height: 44px; }
    .steps li::before { top: 10px; }
  }
</style>

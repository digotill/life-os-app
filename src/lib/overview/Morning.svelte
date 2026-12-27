<!-- The morning page: the day on one calm page over Overview. Enter, Esc, Space or "Start the day" lets it go.
     Every part keeps its place from the first frame, so late answers settle in without moving anything. -->
<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { url } from "$lib/media/library";
  import { fade } from "svelte/transition";
  import { fmtDate } from "$lib/fmt";
  import { prefs } from "$lib/prefs.svelte";
  import { iso } from "$lib/today";
  import { DayFile } from "$lib/overview/day.svelte";
  import { addDays, greeting, mark, midnight, timesOn } from "$lib/calendar-time";
  import { clock } from "$lib/clock.svelte";
  import { summary, pageOn, shownCalendars } from "$lib/overview/overview";
  import { upcomingBirthdays } from "$lib/life/life-logic";
  import { comingUp, countdown, left } from "$lib/overview/brief";
  import { morning } from "$lib/overview/morning-state.svelte";
  import { onThisDay, sky } from "$lib/overview/morning-logic";
  import TopThree from "$lib/TopThree.svelte";

  type Ev = { calendar_id: string; title: string; start: string; end: string; all_day: boolean };
  type Photo = { name: string; game: string; mtime: number; path: string; key: string };

  const asked = "nav" in document.documentElement.dataset; // opened from Settings: it fades in. By itself it comes with the opening
  const now = new Date();
  const today = iso(now);
  const greet = $derived(greeting(clock().getHours()));
  // A new day: this page holds yesterday's Top 3 and date, so it lets go.
  $effect(() => { if (iso(clock()) !== today) close(); });

  // The first event: the saved week at once while the events are still at Google, then the answer.
  let events = $state.raw<Ev[] | null>(null);
  let shut = $state(""); // why no calendar can be read
  const range = { from: midnight(now).toISOString(), to: addDays(midnight(now), 1).toISOString() };
  let fresh = false;
  const cal = pageOn("/calendar");
  if (cal) invoke<[unknown, Ev[]] | null>("calendar_saved", range).then((s) => { if (s && !fresh) events = s[1].filter((e) => !prefs.calOff.includes(e.calendar_id)); }, () => {});
  if (cal) shownCalendars().then((calendars) => invoke<Ev[]>("calendar_events", { calendars, ...range })).then((e) => { fresh = true; events = e; }, (e) => (shut = String(e) === "offline" ? "No internet, so your calendar is not here yet." : /^not /.test(String(e)) ? "Your events are not in Life OS yet." : "Your calendar did not answer."));
  const first = $derived(events && comingUp(events, +clock())[0]);
  const until = $derived.by(() => {
    if (!first || first.all_day) return "";
    const ms = Date.parse(first.start) - +clock();
    return ms > 0 ? countdown(ms) : left(Date.parse(first.end) - +clock());
  });

  // Top 3, saved the same way as on Today. Nothing is written before the day is read.
  const day = new DayFile(); // its own: Overview under it may show another day
  day.load();

  type Weather = { temp: number; max: number; min: number; code: number; town?: string };
  let weather = $state<Weather | null>(null);
  if (prefs.town) invoke<Weather | null>("weather").then((w) => (weather = w), () => {});

  let births = $state<{ name: string; born: string }[]>([]);
  summary(today).then((s) => (births = s.births), () => {});
  const birthday = $derived(upcomingBirthdays(births, today, 7)[0]);

  let photo = $state<{ src: string; year: string } | null>(null);
  invoke<{ library: Photo[] } | null>("photos_cached").then(async (p) => {
    const hit = p && onThisDay(p.library, today);
    if (!hit) return;
    let path = hit.photo.path;
    if (/\.hei[cf]$/i.test(path)) path = (await invoke<{ path: string }>("photo_preview", { path, key: hit.photo.key, full: true })).path;
    photo = { src: url(path), year: hit.year };
  }).catch(() => {});

  let sheet = $state<HTMLElement>();
  $effect(() => sheet?.focus());
  function close() {
    if (!morning.open) return;
    morning.open = false;
    // Overview reads the day again once a tick or a new line is on disk.
    day.done().then(() => window.dispatchEvent(new Event("focus")));
  }
  // Start the day: the greeting moves to its place on Overview, the picture folds into it and the ground thins out.
  // The page under it is live from the first frame, so a click during the move is not lost.
  function intoOverview(node: HTMLElement) {
    node.style.pointerEvents = "none";
    const duration = 470; // about 660 ms at the Normal speed
    const move = { duration, easing: "cubic-bezier(0.32, 0.72, 0, 1)", fill: "forwards" as const };
    const h1 = node.querySelector("h1")!, from = h1.getBoundingClientRect();
    // Opened again from Settings, another page is under it: the greeting only fades then.
    const to = location.pathname === "/" ? document.querySelector<HTMLElement>("main.main h1") : null;
    const at = to?.getBoundingClientRect();
    if (to && at) {
      h1.animate({ transform: ["none", `translate(${at.left - from.left}px, ${at.top - from.top}px) scale(${at.height / from.height})`] }, move);
      to.animate([{ opacity: 0 }, { opacity: 0, offset: 0.99 }, { opacity: 1 }], duration);
    } else h1.animate({ opacity: [1, 0] }, move);
    const figure = node.querySelector("figure")!, f = figure.getBoundingClientRect(), goal = at ?? from;
    if (f.height)
      figure.animate(
        { transform: ["none", `translate(${goal.left - f.left}px, ${goal.top - f.top}px) scale(${goal.height / f.height})`], clipPath: ["inset(0% 0% round 20px)", "inset(30% 0% round 80px)"], opacity: [1, 0] },
        move,
      );
    for (const el of node.querySelectorAll(".words > :not(h1)")) el.animate({ opacity: [1, 0], transform: ["none", "translateY(-8px)"] }, { duration: 200, easing: "ease-out", fill: "forwards" });
    node.querySelector(".ground")!.animate({ opacity: [1, 0] }, { duration: 350, delay: 90, easing: "ease-in-out", fill: "forwards" });
    return { duration };
  }
  function keys(e: KeyboardEvent) {
    if (!morning.open || (e.key !== "Enter" && e.key !== "Escape" && e.key !== " ")) return; // leaving: the keys are Overview's again
    const at = e.target as Element;
    if (at.closest?.("input, textarea") || (e.key !== "Escape" && at.closest?.("button, a"))) return; // a field or a button has its own use for the key
    e.preventDefault();
    if (!e.repeat) close();
  }
</script>

<svelte:window onkeydown={keys} onfocus={day.load} />

<div class="morning nobar" role="dialog" aria-modal="true" aria-label="Morning page" tabindex="-1" bind:this={sheet} data-tauri-drag-region
  in:fade={{ duration: asked ? 180 : 0 }} out:intoOverview>
  <div class="ground" aria-hidden="true"></div>
  <div class="page">
    <div class="words">
      <h1>{greet}, <span class="serif-i">{prefs.name || "friend"}</span></h1>
      <p class="date serif-i rise">{fmtDate(now, { weekday: "long", day: "numeric", month: "long" })}</p>

      <p class="line weather rise" style="--d: 50ms">
        {#if weather}<span in:fade={{ duration: 200 }}>{sky(weather.code)}, {Math.round(weather.temp)}° now. {Math.round(weather.min)}° to {Math.round(weather.max)}° in {weather.town ?? prefs.town}.</span>
        {:else if !prefs.town && !prefs.saved.includes("weather_town")}<a href="/updates#town" onclick={close}>Name your town for the weather</a>{/if}
      </p>

      {#if cal}<div class="first rise" style="--d: 100ms">
        <span class="eyebrow">First today</span>
        {#if first}
          <span class="what" in:fade={{ duration: 200 }}>{mark(first.title).name}</span>
          <span class="soft">{first.all_day ? "All day" : timesOn(first, now).short}{until ? ` · ${until}` : ""}</span>
        {:else if events}<span class="what soft">Nothing in the calendar.</span>
        {:else if shut}<span class="what soft">{shut}</span>{/if}
      </div>{/if}

      <div class="top3 rise" style="--d: 150ms">
        {#if day.loaded}<TopThree bind:items={day.top} onsave={day.save} nextId={day.nextId} />{/if}
        {#if day.problem}<p class="problem" role="alert">{day.problem}</p>{/if}
      </div>

      <p class="line rise" style="--d: 200ms">
        {#if birthday}<span in:fade={{ duration: 200 }}>{birthday.name}'s birthday is {birthday.days === 0 ? "today" : birthday.days === 1 ? "tomorrow" : `in ${birthday.days} days`}.</span>{/if}
      </p>

      <button class="btn pri go rise" style="--d: 230ms" onclick={close}>Start the day</button>
    </div>

    <figure class="rise" style="--d: 120ms">
      {#if photo}
        <img src={photo.src} alt="From this day in {photo.year}" in:fade={{ duration: 300 }} onerror={() => (photo = null)} />
        <figcaption class="serif-i">This day in {photo.year}</figcaption>
      {:else}
        <span class="num serif-i" aria-hidden="true">{now.getDate()}</span>
      {/if}
    </figure>
  </div>
</div>

<style>
  .morning { position: fixed; inset: 0; z-index: 60; overflow: auto; display: grid; padding: 32px 44px; outline: none; }
  .ground { position: fixed; inset: 0; z-index: -1; background: var(--bg); box-shadow: var(--over) var(--bg); } /* its own layer, so it can thin out alone */
  h1, figure { transform-origin: 0 0; }
  .page { margin: auto; width: 100%; max-width: 1000px; display: grid; grid-template-columns: minmax(0, 6fr) minmax(0, 5fr); gap: 56px; align-items: center; }
  h1 { margin: 0; font-size: 44px; font-weight: 600; letter-spacing: -0.025em; line-height: 1.1; } /* as on Overview, so the move lands exactly */
  h1 .serif-i { font-size: 52px; color: var(--accent); letter-spacing: 0; }
  .date { margin: 4px 0 0; font-size: 28px; color: var(--ink-soft); }
  .line { margin: 0; min-height: 24px; color: var(--ink-soft); }
  .weather { margin-top: 6px; }
  .weather a { color: inherit; font-size: 13px; text-underline-offset: 3px; }
  .first { display: grid; align-content: start; min-height: 76px; margin: 14px 0; }
  .what { font-size: 17px; font-weight: 600; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .soft { color: var(--ink-soft); font-weight: 400; }
  .top3 { min-height: 248px; margin-bottom: 10px; }
  .weather + .top3 { margin-top: 18px; } /* Calendar is off: no "First today" between them */
  .problem { margin: 8px 0 0; color: var(--accent); font-size: 12px; }
  .go { margin-top: 14px; }
  figure { margin: 0; aspect-ratio: 4 / 5; max-height: calc(100vh - 120px); display: grid; place-content: center; justify-items: center; gap: 12px; }
  .num { font-size: 220px; line-height: 1; color: var(--accent); opacity: 0.16; }
  img { max-width: 100%; max-height: calc(100vh - 160px); border-radius: 20px; box-shadow: var(--shadow); } /* its own shape, never cut */
  figcaption { font-size: 18px; color: var(--ink-soft); }
  @media (max-width: 820px) { .page { grid-template-columns: minmax(0, 1fr); } figure { display: none; } }
</style>

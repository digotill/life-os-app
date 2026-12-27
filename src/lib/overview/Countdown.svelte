<!-- The countdown ticket: the next trip, or the event marked with "Count down". Nothing to count, nothing shown.
     On the day a trip starts its stub is torn off, as at a gate: once for each trip, at the first look. Then the ticket says which day of the trip it is. -->
<script lang="ts">
  import { fmtDate } from "$lib/fmt";
  import { mark } from "$lib/calendar-time";
  import { prefs } from "$lib/prefs.svelte";
  import { trips, type Trip } from "$lib/life/life";
  import { tripDays } from "$lib/life/life-logic";
  import { pageOn } from "$lib/overview/overview";
  import { ticketFor } from "$lib/overview/morning-logic";
  import { morning } from "$lib/overview/morning-state.svelte";
  import { remember } from "$lib/remember";
  import { iso } from "$lib/today";
  import Skeleton from "$lib/ui/Skeleton.svelte";

  const was = remember("countdown", () => ({ list }));
  let list: Trip[] = $state(was.list ?? []);
  let read = $state(!!was.list);
  const KEY = "countdown.shown", had = localStorage.getItem(KEY) !== null; // a ticket last time: its place is kept, so nothing below moves
  let today = $state(iso(new Date()));
  $effect(() => {
    const load = () => { today = iso(new Date()); (pageOn("/plan/travel") ? trips() : Promise.resolve([])).then((t) => (list = t), () => {}).finally(() => (read = true)); };
    load();
    window.addEventListener("focus", load);
    return () => window.removeEventListener("focus", load);
  });
  const t = $derived(ticketFor(list, prefs.countdown, today));
  $effect(() => { if (read) t ? localStorage.setItem(KEY, "1") : localStorage.removeItem(KEY); });
  const date = (d: string) => fmtDate(new Date(d + "T12:00"), { weekday: "short", day: "numeric", month: "short" });

  // The trip begins. `step`: 0 the whole ticket, 1 the number says Today, 2 the stub is pulled, 3 it falls. Each step is a move the
  // browser can turn round from where it is, so a trip that gets another day halfway puts its stub back.
  const TORN = "ticket.torn"; // the trip whose stub is off, kept on this computer
  const on = $derived(t?.kind === "Trip" && t.from <= today ? tripDays(t, today) : null);
  const id = $derived(on ? `${t!.name} ${t!.from}` : "");
  let step = $state(0);
  let fell = $state(""); // the trip whose stub fell while this page stands: its half keeps its width until the next visit
  const off = $derived(!!on && fell !== id && (on.day > 1 || localStorage.getItem(TORN) === id));
  const gone = $derived(!!on && (off || step === 3));
  let el = $state<HTMLElement>();
  $effect(() => {
    if (!id || off || !el || morning.open) { step = 0; return; }
    if (fell === id) return;
    const me = id, waits: ReturnType<typeof setTimeout>[] = [];
    // The first look: the ticket is in the window, and the window is in front.
    const eye = new IntersectionObserver(([e]) => {
      if (!e.isIntersecting || waits.length) return;
      for (const [n, ms] of [[1, 500], [2, 930], [3, 1160]]) waits.push(setTimeout(() => { step = n; if (n === 3) { fell = me; localStorage.setItem(TORN, me); } }, ms));
    }, { threshold: 0.9 });
    eye.observe(el);
    return () => { eye.disconnect(); waits.forEach(clearTimeout); };
  });

  // The ticket leans after the pointer, 2 degrees at most.
  let tilt = $state("");
  function lean(e: PointerEvent) {
    if (e.pointerType !== "mouse") return;
    const r = (e.currentTarget as Element).getBoundingClientRect();
    const x = (e.clientX - r.left) / r.width - 0.5, y = (e.clientY - r.top) / r.height - 0.5;
    tilt = `perspective(900px) rotateX(${(-y * 4).toFixed(2)}deg) rotateY(${(x * 4).toFixed(2)}deg)`;
  }
</script>

{#if t}
  <a class="ticket" bind:this={el} data-tell="The days left until your next trip or big event." href={t.kind === "Trip" ? "/plan/travel" : "/"} onpointermove={lean} onpointerleave={() => (tilt = "")} style:transform={tilt}>
    <span class="half main" class:gone>
      <span class="card face">
        <span class="two eyebrow"><span class="a" aria-hidden={gone}>{t.kind === "Trip" ? "Next trip" : "Counting down"}</span>{#if on}<span class="b" aria-hidden={!gone}>You are on it</span>{/if}</span>
        <span class="name serif-i">{mark(t.name).name}</span>
        <span class="two when">
          <span class="a" aria-hidden={gone}>{date(t.from)}{t.to && t.to !== t.from ? ` to ${date(t.to)}` : ""}</span>
          {#if on}<span class="b" aria-hidden={!gone}>Day {on.day} of {on.of} · {on.left ? `back ${date(t.to || t.from)}` : "home today"}</span>{/if}
        </span>
      </span>
    </span>
    {#if !off}
      <span class="half stub s{step}" aria-hidden={gone}>
        <span class="card face">
          {#if on}<span class="num was"><span class="n">1</span><span class="u">day</span></span><span class="num now"><span class="n word">Today</span></span>
          {:else if t.days > 1}<span class="num"><span class="n">{t.days}</span><span class="u">days</span></span>
          {:else}<span class="num"><span class="n word">{t.days ? "Tomorrow" : "Today"}</span></span>{/if}
        </span>
      </span>
    {/if}
  </a>
{:else if had && !read}
  <div class="ticket" data-tell="The days left until your next trip or big event."><div class="half main"><div class="card face"><Skeleton lines={2} h={60} /></div></div><span class="half stub"><span class="card face"></span></span></div>
{:else}<i hidden data-tell="The days left until your next trip will stand here."></i>{/if}

<style>
  .ticket {
    --stub: 150px; --cut: 11px;
    position: relative; z-index: 1; /* a falling stub passes in front of what stands under the ticket */
    display: flex; align-items: stretch; min-height: 118px;
    margin-top: var(--above, 16px); color: inherit; text-decoration: none;
    transition: transform 180ms var(--ease-out);
    break-inside: avoid;
  }
  /* The shadow sits on each half: the mask on its card would cut its own. */
  .half { display: flex; filter: drop-shadow(0 6px 14px rgb(0 0 0 / 0.08)); }
  .main { flex: 1; min-width: 0; }
  .stub { flex: none; width: var(--stub); transform-origin: 0 0; }
  .face { flex: 1; min-width: 0; padding: 0; box-shadow: none; }
  .face { mask: radial-gradient(circle var(--cut) at var(--at) 0, transparent 96%, #000) top / 100% 51% no-repeat, radial-gradient(circle var(--cut) at var(--at) 100%, transparent 96%, #000) bottom / 100% 50% no-repeat; }
  .main .face { --at: 100%; display: flex; flex-direction: column; justify-content: center; gap: 2px; padding: 16px 24px; border-right: 0; border-radius: 20px 0 0 20px; }
  .stub .face { --at: 0; display: grid; border-left: 2px dashed var(--card-line); border-radius: 0 20px 20px 0; }
  .num { grid-area: 1 / 1; display: flex; flex-direction: column; align-items: center; justify-content: center; min-width: 0; }
  .two { display: grid; }
  .two > * { grid-area: 1 / 1; min-width: 0; }
  .name { font-size: 32px; line-height: 1.15; color: var(--accent); display: -webkit-box; -webkit-box-orient: vertical; -webkit-line-clamp: 2; line-clamp: 2; overflow: hidden; overflow-wrap: anywhere; }
  .when { font-size: 12.5px; color: var(--ink-soft); }
  .n { font-family: var(--serif); font-size-adjust: none; font-size: 60px; line-height: 1; font-variant-numeric: tabular-nums; }
  .n.word { font-size: 34px; font-style: italic; }
  .u { font-size: 12px; font-weight: 600; color: var(--ink-soft); }

  /* The springs of the design notes, "The trip begins". */
  .ticket {
    --roll: 283ms linear(0, 0.027, 0.093, 0.181, 0.279, 0.377, 0.471, 0.557, 0.635, 0.702, 0.761, 0.81, 0.85, 0.884, 0.911, 0.933, 0.95, 0.964, 0.974, 0.982, 0.988, 0.992, 1);
    --tug: 817ms linear(0, 0.075, 0.248, 0.456, 0.657, 0.825, 0.951, 1.033, 1.078, 1.094, 1.091, 1.076, 1.057, 1.038, 1.021, 1.008, 0.999, 0.994, 0.991, 0.991, 0.992, 0.994, 1);
    --fall: 1142ms linear(0, 0.048, 0.154, 0.281, 0.406, 0.519, 0.617, 0.699, 0.766, 0.82, 0.862, 0.895, 0.921, 0.94, 0.955, 0.966, 0.975, 0.981, 0.986, 0.99, 0.992, 0.994, 1);
    --back: 392ms linear(0, 0.027, 0.094, 0.182, 0.28, 0.378, 0.473, 0.559, 0.636, 0.704, 0.762, 0.811, 0.852, 0.885, 0.912, 0.934, 0.951, 0.964, 0.975, 0.982, 0.988, 0.993, 1);
  }
  .stub { transition: transform var(--back), opacity var(--back); }
  .was, .now { transition: transform var(--roll), opacity 160ms var(--ease-out); }
  .now { transform: translateY(42px); opacity: 0; }
  .s1 .was, .s2 .was, .s3 .was { transform: translateY(-42px); opacity: 0; }
  .s1 .now, .s2 .now, .s3 .now { transform: none; opacity: 1; }
  .s2 { transform: rotate(11deg); transition: transform var(--tug); }
  .s3 { transform: translate(26px, 190px) rotate(34deg); opacity: 0; pointer-events: none; transition: transform var(--fall), opacity 900ms cubic-bezier(0.22, 0.6, 0.36, 1); }
  .a, .b { transition: transform 240ms var(--ease-out), opacity 200ms var(--ease-out); }
  .b { transform: translateX(-8px); opacity: 0; }
  .gone .a { transform: translateX(8px); opacity: 0; }
  .gone .b { transform: none; opacity: 1; transition-delay: 70ms; }

  @media (max-width: 720px) {
    .ticket { --stub: 92px; min-height: 96px; margin-top: var(--above, 10px); }
    .main .face { padding: 12px 14px; }
    .name { font-size: 24px; white-space: normal; overflow-wrap: anywhere; }
    .when { white-space: normal; }
    .n { font-size: 44px; }
    .n.word { font-size: 22px; }
  }
</style>

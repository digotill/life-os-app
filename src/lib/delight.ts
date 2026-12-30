// Small rewards and the feel of motion: a few Wood sounds, a pop on each tick, confetti, and one
// speed for every animation. Settings > Appearance has the speed and the sounds.
import { prefs } from "$lib/prefs.svelte";
import { rateOf } from "$lib/prefs-logic";
import { boxOf } from "$lib/shell/half-place";
import { invoke } from "@tauri-apps/api/core";

// Wood: short knocks of filtered noise, made on the spot. No sound files to ship.
let ac: AudioContext | undefined, rest: ReturnType<typeof setTimeout>;
/** The sound output: opened just after the start, asleep after 8 quiet seconds, so an idle window holds no audio device. */
function audio() {
  ac ??= new AudioContext();
  if (ac.state === "suspended") ac.resume().catch(() => {});
  clearTimeout(rest);
  rest = setTimeout(() => ac?.suspend(), 8000);
  return ac;
}
/** Opens the sound output while the window is idle. Opened by the first sound it held that click up, 400 ms once. */
export function wakeSound() {
  if (prefs.sounds) try { audio(); } catch {}
}
function knock(freq: number, at = 0, vol = 0.18) {
  const ac = audio();
  const n = Math.round(ac.sampleRate * 0.05), buf = ac.createBuffer(1, n, ac.sampleRate), d = buf.getChannelData(0);
  for (let i = 0; i < n; i++) d[i] = (Math.random() * 2 - 1) * (1 - i / n) ** 4;
  const src = ac.createBufferSource(), band = ac.createBiquadFilter(), g = ac.createGain();
  src.buffer = buf;
  band.type = "bandpass"; band.frequency.value = freq; band.Q.value = 8;
  g.gain.value = vol;
  src.connect(band).connect(g).connect(ac.destination);
  src.start(ac.currentTime + at);
}

export type Sound = "tick" | "timer" | "light" | "dark";
const PITCH = { tick: 1400, light: 1120, dark: 700 };
/** Only a few moments make a sound: a finished task or habit, the end of the focus timer, light and dark. */
export function sound(s: Sound) {
  if (!prefs.sounds) return;
  try {
    if (s === "timer") [900, 1200, 1600].forEach((f, i) => knock(f, i * 0.18, 0.24));
    else knock(PITCH[s]);
  } catch {}
}

/** The cat by the mouse is glad too (src-tauri/src/pet has the names). Without a cat nothing happens. */
export const pet = (act: "love" | "clap" | "stretch" | "dizzy") => void invoke("pet_do", { act }).catch(() => {});

/** The tick grows a little and settles. Skipped where the page pops it already. */
function pop(el: Element) {
  if (el.getAnimations().length) return;
  el.animate([{ transform: "scale(0.6)" }, { transform: "scale(1.3)" }, { transform: "scale(1)" }], { duration: 420, easing: "cubic-bezier(.3,1.4,.5,1)" });
}

/** A piece drawn over the page at a point, gone when its move ends. So it shows even when the row under it moves away. */
function bit(x: number, y: number, look: string, frames: Keyframe[], duration: number) {
  const b = document.createElement("i");
  b.setAttribute("aria-hidden", "true");
  b.dataset.delight = "";
  b.style.cssText = `position:fixed;left:${x}px;top:${y}px;pointer-events:none;z-index:9999;${look}`;
  document.body.append(b);
  b.animate(frames, { duration, easing: "cubic-bezier(.2,.7,.3,1)", fill: "forwards" }).onfinish = () => b.remove();
}

/** A ring that spreads from a tick. */
const ring = (x: number, y: number) =>
  bit(x, y, "width:28px;height:28px;border-radius:50%;border:3px solid var(--accent)", [{ transform: "translate(-50%,-50%) scale(0.6)", opacity: 1 }, { transform: "translate(-50%,-50%) scale(2.6)", opacity: 0 }], 600);

/** A burst of paper bits from a point of the window (`boxOf`): all of Top 3 done. */
export function confetti(x: number, y: number) {
  pet("love");
  const cs = getComputedStyle(document.documentElement);
  const colors = ["--accent", "--gold", "--ring-3", "--ring-4", "--ring-6"].map((v) => cs.getPropertyValue(v));
  for (let i = 0; i < 40; i++) {
    const a = Math.random() * Math.PI * 2, r = 70 + Math.random() * 120;
    bit(x, y, `width:11px;height:11px;border-radius:2px;background:${colors[i % colors.length]}`,
      [{ transform: "translate(-50%,-50%)", opacity: 1 }, { opacity: 1, offset: 0.6 }, { transform: `translate(${Math.cos(a) * r}px,${Math.sin(a) * r * 0.7 + 60}px) rotate(${Math.random() * 540}deg)`, opacity: 0 }],
      1100 + Math.random() * 400);
  }
}

/** Every animation at the chosen speed: CSS ones as they start, script ones as they are made, view transitions too. */
function speed() {
  const rate = () => rateOf(prefs.speed);
  const set = () => { const r = rate(); for (const a of document.getAnimations()) if (a.playbackRate !== r && a.timeline === document.timeline) a.updatePlaybackRate(r); }; // one that follows a scroll has no speed
  const animate = Element.prototype.animate;
  Element.prototype.animate = function (...args: Parameters<Element["animate"]>) {
    const a = animate.apply(this, args);
    if (rate() !== 1) a.updatePlaybackRate(rate());
    return a;
  };
  let done = false; // once a frame: a new page starts a hundred at the same time, and each look goes over all of them
  const seen = () => {
    if (done || rate() === 1) return;
    done = true;
    set();
    requestAnimationFrame(() => (done = false));
  };
  for (const e of ["animationstart", "transitionrun"]) document.addEventListener(e, seen, true);
  const start = document.startViewTransition?.bind(document);
  if (start) document.startViewTransition = ((cb: ViewTransitionUpdateCallback) => {
    const t = start(cb);
    t.ready.then(() => rate() !== 1 && set(), () => {});
    return t;
  }) as typeof document.startViewTransition;
}

/** Call once from the layout. */
export function initDelight() {
  speed();
  // A tick anywhere: the Wood knock, a ring from its place, and a pop when the page has none of its own. `data-own`: it moves by itself.
  // Read before the page handles the click: a ticked row can move away at once.
  document.addEventListener("click", (e) => {
    const b = (e.target as Element | null)?.closest?.('[role="checkbox"], button.tick[aria-pressed]');
    if (!b || b.getAttribute("aria-checked") === "true" || b.getAttribute("aria-pressed") === "true") return; // it gets unticked
    if (b.hasAttribute("data-own")) return sound("tick");
    const box = b.matches(".tick") ? b : (b.querySelector(".tick") ?? b);
    const r = boxOf(box);
    ring(r.x + r.width / 2, r.y + r.height / 2);
    requestAnimationFrame(() => pop(box));
    sound("tick");
  }, true);
}

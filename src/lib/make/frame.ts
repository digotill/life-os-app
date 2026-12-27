// The app's side of a tool in its locked frame: the colours go in, "keep this" and "what did I keep" come out, and a tool that
// answers no more, or that never stops talking, is ended. It works on the outer frame; the tool runs in the frame inside that.
import { flood, MOST, size, word, type Word } from "./door";

export type Theme = { dark: boolean; colours: Record<string, string>; fonts: [string, string, string][] };
type On = {
  /** The tool stands there in the colours of the app. */
  ready?: () => void;
  keep: (text: string) => Promise<boolean>;
  kept: () => Promise<string>;
  wrong?: (text: string, line: number) => void;
  /** It has not answered for a while (true), or it answers again. */
  quiet?: (yes: boolean) => void;
  /** The frame was taken away, because the tool sent far too much or did not answer for long. */
  over?: (why: "much" | "quiet") => void;
  look?: (w: Extract<Word, { tool: "step" | "looked" }>) => void;
};

/** Every `BEAT` ms the tool is asked for a sign of life. After `PATIENCE` ms without one the page says so and can end it, and after
    `ENOUGH` ms it ends by itself: a tool that runs in circles stops nothing here, but it can fill the memory of the laptop. */
export const BEAT = 1500, PATIENCE = 5000, ENOUGH = 20_000;
/** A beat that comes this late comes after a sleep: the computer was off, not the tool. The count starts anew. */
const SLEPT = 3 * BEAT;

/** The frame of a tool, made here and nowhere else: it may run scripts, and nothing more (tests/make.test.mjs). */
export function shell(src: string, title: string) {
  const el = document.createElement("iframe");
  el.setAttribute("sandbox", "allow-scripts");
  el.allow = "";
  el.referrerPolicy = "no-referrer";
  el.ariaLabel = title; // no title: a frame shows it as a tooltip
  el.src = src;
  return el;
}

export function lock(el: HTMLIFrameElement, theme: () => Theme, on: On) {
  /** The window of the tool. A page around it that is not there yet, or not any more, holds none, and the engine throws at the question. */
  const inner = () => { try { return el.contentWindow?.[0] as Window | undefined; } catch { return undefined; } };
  const say = (m: object) => inner()?.postMessage(m, "*"); // a locked page has no address of its own, so none can be named here
  const much = flood();
  let n = 0, heard = performance.now(), last = heard, shown = false, silent = false, over = false;
  let waits: { n: number; done: () => void }[] = [];

  const alive = () => { heard = performance.now(); if (silent) { silent = false; on.quiet?.(false); } };
  async function hear(e: MessageEvent) {
    // First who, then what: only the window of this very tool, and nothing of its message is looked at before.
    if (over || !e.source || e.source !== inner() || e.origin !== "null") return;
    if (much()) return away("much");
    const w = word(e.data);
    if (!w) return;
    alive();
    if (w.tool === "ready") { shown = false; say({ tool: "theme", ...theme() }); say({ tool: "ping", n: ++n }); }
    else if (w.tool === "pong") {
      if (!shown) { shown = true; on.ready?.(); }
      waits = waits.filter((x) => w.n < x.n || x.done());
    }
    else if (w.tool === "keep") say({ tool: "answer", id: w.id, value: size(w.text) <= MOST && (await on.keep(w.text).catch(() => false)) });
    else if (w.tool === "kept") say({ tool: "answer", id: w.id, value: await on.kept().catch(() => "") });
    else if (w.tool === "wrong") on.wrong?.(w.text, w.line);
    else on.look?.(w);
  }
  function beat() {
    const now = performance.now();
    if (now - last > SLEPT) heard = now;
    last = now;
    if (document.hidden) { heard = performance.now(); return; } // a window that is put away sleeps, and so does the tool
    say({ tool: "ping", n: ++n });
    const quiet = now - heard;
    if (!silent && quiet > PATIENCE) { silent = true; on.quiet?.(true); }
    if (quiet > ENOUGH) away("quiet");
  }
  function away(why: "much" | "quiet") { end(); el.remove(); on.over?.(why); }
  window.addEventListener("message", hear);
  const timer = setInterval(beat, BEAT);
  function end() { if (over) return; over = true; clearInterval(timer); window.removeEventListener("message", hear); }
  /** Done once the tool has said all that it said until now, such as its last "keep this". A tool that does not answer gets 400 ms. */
  const heardAll = () => new Promise<void>((done) => {
    if (over || !shown) return done();
    say({ tool: "ping", n: ++n });
    waits.push({ n, done });
    setTimeout(done, 400);
  });
  return { theme: () => say({ tool: "theme", ...theme() }), begin: () => say({ tool: "begin" }), heardAll, end };
}

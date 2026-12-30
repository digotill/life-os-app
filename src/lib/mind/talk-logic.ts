// The talk with Jarvis, without Svelte or Tauri, so `npm test` runs it: when a question is over, when somebody speaks into his answer, and
// which of his words are said next. All loudness is on one scale, 0 to 1 for -50 to -10 dB (`level` in dictation/mic.rs).

/** A pause this long ends a question, and with no word for WAIT nobody has one. LONGEST: the microphone itself stops at 300 s. All in ms. */
export const PAUSE = 1200, WAIT = 8000, LONGEST = 60_000;
/** So much louder than the room is a voice. */
const OVER = 0.15;

/** Hears when a question is over: "end" after the pause that follows speech, "none" when nobody spoke. */
export class Ear {
  from = 0;
  /** of the last three seconds, for the quietest moment: the noise of the room */
  past: [number, number][] = [];
  smooth = 0;
  quiet = 0; // when the voice was last heard
  spoke = false;
  feed(level: number, now: number): "" | "end" | "none" {
    if (!this.from) { this.from = this.quiet = now; }
    // A microphone that just opened gives plain zeros. They are no silence of the room.
    if (level <= 0 && !this.past.length) return now - this.from > WAIT ? "none" : "";
    this.smooth = this.past.length ? this.smooth + (level - this.smooth) * 0.45 : level;
    this.past.push([now, this.smooth]);
    while (this.past[0][0] < now - 3000) this.past.shift();
    // Counted anew each time: who speaks at once shows only with the first pause how quiet the room is.
    const floor = Math.min(0.45, ...this.past.map((p) => p[1]));
    let loud = 0, run = 0, before = 0;
    for (const [at, l] of this.past) {
      run = l > floor + OVER ? run + (before ? Math.min(200, at - before) : 0) : 0;
      if (l > floor + OVER) this.quiet = at;
      loud = Math.max(loud, run);
      before = at;
    }
    this.spoke ||= loud >= 250; // less is a knock
    if (now - this.from > LONGEST) return "end";
    if (this.spoke) return now - this.quiet > PAUSE ? "end" : "";
    return now - this.from > WAIT ? "none" : "";
  }
}

/** Hears somebody speak into the answer. The microphone hears the loudspeaker too: how much of it arrives is learned while he speaks. */
export class Cut {
  played: [number, number][] = [];
  gap: number[] = []; // microphone minus loudspeaker, the newest last
  much = 0; // ms of another voice, less what was quiet since
  start = 0;
  last = 0;
  says(level: number, now: number) { this.start ||= now; this.played.push([now, level]); while (this.played[0][0] < now - 450) this.played.shift(); }
  hears(level: number, now: number): boolean {
    if (!this.start) return false;
    const out = Math.max(0, ...this.played.map((p) => p[1]));
    // With headphones nothing arrives: then the gap is large and below, and only the plain limit counts.
    const usual = this.gap.length ? [...this.gap].sort((a, b) => a - b)[Math.floor(this.gap.length * 0.9)] : 0;
    const over = level > Math.max(0.35, out > 0.05 ? out + Math.min(0.1, usual) + 0.15 : 0);
    const step = Math.min(100, now - this.last);
    this.last = now;
    if (!over) {
      this.much = Math.max(0, this.much - step / 2); // between two syllables it is quiet too
      if (out > 0.2) { this.gap.push(level - out); if (this.gap.length > 90) this.gap.shift(); }
      return false;
    }
    // The first moments teach it how loud he arrives here. Nobody cuts in that soon.
    if (now - this.start < 500) { this.gap.push(level - out); return false; }
    this.much += step;
    return this.much >= 230;
  }
}

const portuguese = (t: string) => /[ãõç]| (você|não|é|uma|está) /i.test(t);
const EN: [RegExp, string][] = [
  [/£\s?(\d[\d,]*)\.(\d\d)\b/g, "$1 pounds $2"], [/£\s?(\d[\d,]*)/g, "$1 pounds"], [/€\s?(\d[\d,]*)\.(\d\d)\b/g, "$1 euros $2"], [/€\s?(\d[\d,]*)/g, "$1 euros"], [/\$\s?(\d[\d,]*)\.(\d\d)\b/g, "$1 dollars $2"], [/\$\s?(\d[\d,]*)/g, "$1 dollars"],
  [/\b(\d\d?):00\b/g, "$1 o'clock"], [/\b(\d\d?):0(\d)\b/g, "$1 oh $2"], [/\b(\d\d?):(\d\d)\b/g, "$1 $2"],
  [/\s?mph\b/g, " miles an hour"], [/\s?km\/h\b/g, " kilometres an hour"], [/(\d)\s?%/g, "$1 percent"], [/(\d)\s?km\b/g, "$1 kilometres"], [/(\d)\s?cm\b/g, "$1 centimetres"], [/(\d)\s?mm\b/g, "$1 millimetres"], [/(\d)\s?m\b/g, "$1 metres"], [/(\d)\s?ft\b/g, "$1 feet"], [/(\d)\s?kg\b/g, "$1 kilos"],
  [/\be\.g\.,?/g, "for example"], [/\bi\.e\.,?/g, "that is"], [/\s&\s/g, " and "], [/\s(→|->)\s/g, " to "], [/\s=\s/g, " is "], [/(\d)\s?[×x]\s?(\d)/g, "$1 times $2"],
];
const PT: [RegExp, string][] = [[/(\d)\s?%/g, "$1 por cento"], [/€\s?(\d[\d.,]*)/g, "$1 euros"], [/(\d)\s?€/g, "$1 euros"], [/\s?km\/h\b/g, " quilómetros por hora"], [/\s&\s/g, " e "]];

/** What is said for a piece of the answer: no marks, no addresses, and signs as words, which the voice reads badly. */
export function plain(t: string): string {
  const s = ` ${t} `.replace(/\[([^\]]+)\]\([^)]*\)/g, "$1").replace(/https?:\/\/\S+/g, "").replace(/^\s*([-*•]|#{1,6}|\d+\.)\s+/gm, "").replace(/[*_`#]+/g, "");
  return (portuguese(s) ? PT : EN).reduce((x, [from, to]) => x.replace(from, to), s).replace(/\s+/g, " ").trim();
}

/** The sentences of `text` after `from` that are whole by now, and how far that goes. With `done` the rest is whole too. */
export function sentences(text: string, from: number, done: boolean): { said: string[]; to: number } {
  const said: string[] = [];
  let to = from;
  const add = (end: number) => {
    const s = text.slice(to, end);
    to = end;
    if (!/^\s*```/.test(s) && /[\p{L}\p{N}]/u.test(plain(s))) said.push(plain(s));
  };
  for (;;) {
    const rest = text.slice(to), code = /^\s*```/.exec(rest);
    if (code) { // a block of code is not read out
      const end = rest.indexOf("```", code[0].length);
      if (end < 0) { if (done) to = text.length; break; }
      to += end + 3;
      continue;
    }
    let m: RegExpExecArray | null = null;
    for (const x of rest.matchAll(/[.!?…]+["')\]*]*(?=\s)|\n/g)) {
      const before = rest.slice(0, x.index);
      if (!before.trim() || /(\b(e\.g|i\.e|Mr|Mrs|Dr|St|vs|etc|approx)|(^|\n)\s*\d+)$/.test(before)) continue;
      m = x;
      break;
    }
    if (!m) break;
    add(to + m.index + m[0].length);
  }
  if (done && to < text.length) add(text.length);
  return { said, to };
}

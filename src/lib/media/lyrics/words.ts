// The words of a song as the stage of Music > Lyrics takes them: when each one is sung, which ones do what they say, and which lines come
// back. No DOM and no imports, so `npm test` runs it.

/** From `music_lyrics` (src-tauri/src/music/lyrics.rs). Times in seconds. `words` is empty when only the line has a time. */
export type Given = { at: number; end: number; text: string; words: { at: number; text: string }[] };
export type Lyrics = { id: number; found: boolean; quiet: boolean; plain: string; lines: Given[] };

export type Meaning = "shake" | "fall" | "fly" | "fire" | "cold" | "slow" | "loud" | "whisper" | "break" | "heart" | "shine" | "spin" | "water";
/** `small`: a word that only joins others, such as "the". `last`: until when it is the one that is sung. */
export type Word = { text: string; at: number; last: number; mean?: Meaning; small: boolean };
/** `from` to `to`: the time it has the stage. `bright`: it comes back in the song, so the ground turns over. `pace`: words in a second. */
export type Line = { from: number; to: number; words: Word[]; bright: boolean; pace: number; /** not sung: the name of the song */ name?: true };

const SAYS: Record<Meaning, string> = {
  shake: "shake shakes shaking shaken shook tremble trembles trembling shiver shivers shivering quake earthquake rattle rattles rattling tremer treme",
  fall: "fall falls falling fallen fell drop drops dropping dropped tumble tumbling collapse collapsing sink sinking cair caindo cai",
  fly: "fly flies flying flew fly' flown wings wing bird birds soar soaring float floating floats feather sky voar voando",
  fire: "fire fires burn burns burning burned burnt flame flames ablaze blaze blazing inferno fogo queimar fuego",
  cold: "cold colder coldest ice icy freeze freezing froze frozen snow snowing winter frost frio neve gelo",
  slow: "slow slowly slower wait waits waiting waited forever lento devagar",
  loud: "loud louder loudest scream screams screaming screamed shout shouts shouting shouted boom bang thunder roar roaring explode exploding gritar",
  whisper: "whisper whispers whispering whispered quiet quietly hush silence silent secret secrets softly sussurro",
  break: "break breaks breaking broke broken shatter shatters shattered crack cracks cracked cracking smash torn quebrar",
  heart: "heart hearts heartbeat heartbeats beat beats beating pulse love loved lover coração amor corazón",
  shine: "shine shines shining shone light lights star stars gold golden glitter glow glowing diamond diamonds sparkle bright brighter luz brilhar",
  spin: "spin spins spinning turn turns turning turned round around dance dancing dances danced dancin twist twisting whirl roll rolling dançar",
  water: "water waters rain rains raining river rivers ocean oceans sea wave waves drown drowning drowned swim swimming tears flood mar chuva",
};
const MEANS = new Map(Object.entries(SAYS).flatMap(([m, all]) => all.split(" ").map((w) => [w, m as Meaning])));
const SMALL = new Set("a an the and or but of to in on at by for from with as if is am are was were be been it its it's i i'm i'll i've me my you your you're we us our he she him her his they them their this that these those so do does did not no can can't don't will would just than then there what who when o a e de do da em um uma que na no eu te se la el un una y".split(" "));

const bare = (w: string) => w.toLowerCase().replace(/[’`]/g, "'").replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{N}]+$/gu, "");
export const meaningOf = (w: string) => { const b = bare(w); return MEANS.get(b) ?? MEANS.get(b.replace(/in$/, "ing")) ?? MEANS.get(b.replace(/'s$/, "")); };
const isSmall = (w: string) => SMALL.has(bare(w));

/** A language with no room between its words is cut where a reader would. */
function cut(text: string): string[] {
  const parts = text.split(/\s+/).filter(Boolean);
  if (!/[\u3040-\u30ff\u4e00-\u9fff\u0e00-\u0e7f]/.test(text) || typeof Intl.Segmenter === "undefined") return parts;
  return parts.flatMap((p) => { const out: string[] = []; for (const s of new Intl.Segmenter(undefined, { granularity: "word" }).segment(p)) if (s.isWordLike || !out.length) out.push(s.segment); else out[out.length - 1] += s.segment; return out; });
}

/** When each word is sung. Most songs have a time for each line only: then a long word gets more of it than a short one, and the voice rests at the end. */
export function timed(l: Given, next: number): { at: number; text: string }[] {
  const own = l.words.map((w) => ({ at: w.at, text: w.text.trim() })).filter((w) => w.text);
  if (own.length) return own;
  const words = cut(l.text), weight = words.map((w) => 2 + Math.min(10, bare(w).length));
  const all = weight.reduce((n, w) => n + w, 0), span = Math.min((Math.min(next, l.end || next) - l.at) * 0.82, all * 0.085);
  let gone = 0;
  return words.map((text, i) => { const at = l.at + (span * gone) / all; gone += weight[i]; return { at, text }; });
}

/** A long line is shown in two or three parts, cut after a comma or in its middle, or its letters would be small. */
function parts<T extends { text: string }>(words: T[]): T[][] {
  const letters = (v: T[]) => v.reduce((n, w) => n + w.text.length + 1, 0);
  if (words.length <= 7 && letters(words) <= 36) return [words];
  const all = letters(words);
  let best = 1, low = Infinity;
  for (let i = 2; i <= words.length - 2; i++) {
    const cost = Math.abs(letters(words.slice(0, i)) / all - 0.5) - (/[,;:.!?)]$/.test(words[i - 1].text) ? 0.22 : 0) + (isSmall(words[i - 1].text) ? 0.12 : 0);
    if (cost < low) [low, best] = [cost, i];
  }
  return low === Infinity ? [words] : [...parts(words.slice(0, best)), ...parts(words.slice(best))];
}

/** How long before its first word a line gets the stage, and how long after its last word it leaves when nothing follows. */
export const LEAD = 0.28, REST = 2.6;
/** A pause this long shows the name of the song. */
const PAUSE = 11;

/** The name of the song, for when nobody sings. */
export const nameLine = (title: string, from: number, to: number): Line => ({
  from, to, name: true, bright: false, pace: 1.5,
  words: cut(title).slice(0, 9).map((text, i) => ({ text, small: isSmall(text), at: from + LEAD + i * 0.16, last: from + LEAD + i * 0.16 + 0.16, mean: undefined })),
});

export function linesOf(given: Given[], song: { title: string }): Line[] {
  const sung = given.filter((l) => l.text.trim()), key = (l: Given) => cut(l.text).map(bare).join(" ");
  const times = new Map<string, number>();
  for (const l of sung) times.set(key(l), (times.get(key(l)) ?? 0) + 1);
  // What comes back is the chorus, when at least two lines in a row do. One word that is sung again is not.
  // In a song where nearly all comes back, it is what comes back most.
  let least = 2;
  const often = (n: number) => sung.filter((l) => times.get(key(l))! >= n).length;
  while (least < 9 && often(least) > sung.length * 0.6 && often(least + 1) > 1) least++;
  const back = sung.map((l) => times.get(key(l))! >= least), chorus = back.map((b, i) => b && (back[i - 1] || back[i + 1] || false));
  const out: Line[] = [];
  sung.forEach((l, i) => {
    const after = given[given.indexOf(l) + 1]?.at ?? l.at + 6, next = sung[i + 1]?.at ?? Infinity; // an empty line says when the voice stops
    const all = timed(l, Math.max(l.at + 0.4, after));
    // A short slow line: now and then each word has the stage alone, with the small ones before it.
    const alone = all.length > 1 && all.length <= 5 && chance(key(l), 7) < 0.3 && all.every((w, j) => isSmall(w.text) || (all[j + 1]?.at ?? next) - w.at > 0.42);
    const chunks = alone ? all.reduce<(typeof all)[]>((v, w, j) => { if (j && !isSmall(all[j - 1].text)) v.push([]); v.at(-1)!.push(w); return v; }, [[]]) : parts(all);
    chunks.forEach((c, k) => {
      const follows = chunks[k + 1]?.[0].at ?? next, stop = Math.max(l.end, after < next ? after : 0);
      const words = c.map((w, j): Word => {
        const last = c[j + 1]?.at ?? Math.min(follows, k < chunks.length - 1 ? follows : Math.max(w.at + 0.7, Math.min(stop || Infinity, w.at + 1.6)));
        return { text: w.text, at: w.at, last: Math.max(w.at + 0.08, last), mean: meaningOf(w.text), small: isSmall(w.text) };
      });
      const first = words[0].at, end = words.at(-1)!.last;
      out.push({ from: first - LEAD, to: Math.min(follows - LEAD, end + REST), words, bright: chorus[i], pace: words.length / Math.max(0.5, end - first) });
    });
  });
  // The name of the song stands before the first line and in a long pause.
  const full: Line[] = [];
  let at = 0;
  for (const l of out) {
    if (l.from - at > (at ? PAUSE : 2.2)) full.push(nameLine(song.title, at ? at + 0.8 : 0, l.from));
    full.push(l);
    at = l.to;
  }
  // The ground turns over for a while, never for one short line: that would flicker.
  for (let i = 0; i < full.length; ) {
    let j = i;
    while (j < full.length && full[j].bright === full[i].bright) j++;
    if (full[i].bright && full[j - 1].to - full[i].from < 5) for (let k = i; k < j; k++) full[k].bright = false;
    i = j;
  }
  return full;
}

/** The line that has the stage at `t`, or the last one before it. -1 before the first. */
export function lineAt(lines: Line[], t: number): number {
  let a = 0, b = lines.length;
  while (a < b) { const m = (a + b) >> 1; if (lines[m].from <= t) a = m + 1; else b = m; }
  return a - 1;
}

/** A number from 0 to 1 that is always the same for the same words: a line moves the same way each time it is seen. */
export function chance(text: string, n = 0): number {
  let h = 2166136261 ^ (n * 7919);
  for (let i = 0; i < text.length; i++) h = Math.imul(h ^ text.charCodeAt(i), 16777619);
  h ^= h >>> 15; h = Math.imul(h, 2246822507); h ^= h >>> 13;
  return (h >>> 0) / 4294967296;
}

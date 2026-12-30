// Pure helpers for the Learning page: the inline text renderer and list maths. No imports, so node tests run it.
export type Part = { k: "t" | "c"; s: string } | { k: "b"; kids: Part[] } | { k: "a"; s: string; href: string };

const code = (s: string): Part[] => s.split(/(`[^`]+`)/).flatMap((x): Part[] => !x ? [] : /^`[^`]+`$/.test(x) ? [{ k: "c", s: x.slice(1, -1) }] : [{ k: "t", s: x }]);

/** `code` and **bold** (bold may hold code). Everything else is plain text: the page never injects HTML. */
export function inline(s: string): Part[] {
  // One pass, leftmost match wins, so `**` inside a code span stays code.
  return s.split(/(`[^`]+`|\*\*[^*]+\*\*)/).flatMap((x): Part[] => !x ? [] : x.startsWith("**") && x.endsWith("**") && x.length > 4 ? [{ k: "b", kids: code(x.slice(2, -2)) }] : code(x));
}

/** A link with its own words, `[the page](https://…)`, or an address alone. An address may hold one pair of brackets. */
const LINK = /\[([^\]]+)\]\((https?:\/\/(?:[^\s()]|\([^\s()]*\))+)\)|https?:\/\/(?:[^\s()<>]|\([^\s()]*\))*(?:[^\s()<>.,;:!?'"*]|\([^\s()]*\))/g;
/** The same with links, for the lessons a person writes. */
export function linked(s: string): Part[] {
  const out: Part[] = [];
  // Code first: an address in it stays code.
  for (const x of s.split(/(`[^`]+`)/)) {
    if (/^`[^`]+`$/.test(x)) { out.push(...inline(x)); continue; }
    let at = 0;
    for (const m of x.matchAll(LINK)) { out.push(...inline(x.slice(at, m.index)), { k: "a", s: m[1] ?? m[0], href: m[2] ?? m[0] }); at = m.index + m[0].length; }
    out.push(...inline(x.slice(at)));
  }
  return out;
}

export type Head = { key: string; id: string; title: string; en: string; video: string; tasks: number; /** how long it is: words, and exercises in code */ words?: number; code?: number };
/** One of SECTIONS, or a name that a person typed. */
export type Section = string;
export type Course = { id: string; name: string; section: Section; lessons: Head[]; /** written in the app, so it can be changed there */ own?: boolean };

export const SECTIONS: { id: Section; name: string }[] = [{ id: "coding", name: "Coding" }, { id: "work", name: "Work" }, { id: "uni", name: "Uni" }];
export type Progress = { read: string[]; answers: string[]; last: Record<string, string>; /** minutes with each lesson, before it was read */ time?: Record<string, number> };

/** Its name on the page: "work" is Work, any other is as it was typed. */
export const sectionName = (s: Section) => SECTIONS.find((x) => x.id === s)?.name ?? s;
/** What the choice of a section is kept as: ":music" for a typed one, so that one called "All" is not all of them. */
const idOf = (s: Section) => (!s || SECTIONS.some((x) => x.id === s) ? s : `:${s.toLowerCase()}`);
/** The sections that have a course: Coding, Work and Uni first, then the typed ones in the order they come. "Music" and "music" are one. */
export function sectionsOf(cs: Course[]): { id: string; name: string }[] {
  const typed = new Map(cs.filter((c) => idOf(c.section).startsWith(":")).reverse().map((c) => [idOf(c.section), c.section]));
  return [...SECTIONS.filter((s) => cs.some((c) => c.section === s.id)), ...[...typed].reverse().map(([id, name]) => ({ id, name }))];
}
export const inSection = (cs: Course[], id: string) => cs.filter((c) => idOf(c.section) === id);
/** The course of a lesson: `client-1-01#3` is in `client`, `my_algebra#t8x2k1` in `my_algebra`. */
export const courseOf = (key: string) => key.split(/[-#]/)[0];

export function readCount(c: Course, p: Progress): number {
  const read = new Set(p.read); // a course can have hundreds of lessons
  return c.lessons.filter((l) => read.has(l.key)).length;
}

/** The lesson to continue: the saved last one, or the next unread after it when it is read, else the first unread, else the first. */
export function resume(c: Course, p: Progress): Head | undefined {
  const read = new Set(p.read), at = c.lessons.findIndex((l) => l.key === p.last[c.id]);
  return c.lessons.find((l, i) => i >= at && at >= 0 && !read.has(l.key)) ?? c.lessons.find((l) => !read.has(l.key)) ?? c.lessons[at] ?? c.lessons[0];
}

/** A lesson past the one to go on with. A look at it is no reading: it counts as the last one once half of it is read, or an answer is opened. */
export const isAhead = (c: Course, p: Progress, key: string) => c.lessons.findIndex((l) => l.key === key) > c.lessons.indexOf(resume(c, p)!);

/** The reading place in each lesson: the last 60 opened, none for one at its top or read to its end. */
export function setPlace(all: Record<string, number>, key: string, part: number): Record<string, number> {
  const rest = Object.entries(all).filter(([k]) => k !== key);
  return Object.fromEntries(part > 0 ? [...rest, [key, part] as const].slice(-60) : rest);
}

/** Without accents and capitals, so "amelie" finds "Amélie". */
const plain = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
export const filterLessons = (ls: Head[], q: string) => {
  const t = plain(q.trim());
  return t ? ls.filter((l) => plain(`${l.id} ${l.en} ${l.title}`).includes(t)) : ls;
};

export type OutLine = { kind: "pass" | "fail" | "plain"; text: string };

/** One panel line per output line. FAIL, ERROR and COMPILE ERROR count as fail. */
export const outputLines = (out: string): OutLine[] =>
  out.replace(/\s+$/, "").split(/\r?\n/).filter((_, i, a) => a.length > 1 || a[0] !== "").map((text) => ({ kind: /^PASS\b/.test(text) ? "pass" : /^(FAIL|ERROR|COMPILE ERROR)\b/.test(text) ? "fail" : "plain", text }));

type Blk = { p?: string; h?: string; ul?: string[]; ol?: string[]; start?: number; code?: string };

/** The review's markdown as lesson blocks: headings, bullets, numbered lists, fenced code, paragraphs. A list that goes on after
    a code or a paragraph keeps its number in `start`. `breaks` keeps the line breaks a person typed. */
export function mdBlocks(md: string, breaks = false): Blk[] {
  const out: Blk[] = [];
  let para: string[] = [];
  const flush = () => { if (para.length) out.push({ p: para.join(breaks ? "\n" : " ") }); para = []; };
  const lines = md.replace(/\r/g, "").split("\n");
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i];
    let m: RegExpMatchArray | null;
    if (/^\s*```/.test(l)) {
      flush();
      const code: string[] = [];
      while (++i < lines.length && !/^\s*```/.test(lines[i])) code.push(lines[i]);
      out.push({ code: code.join("\n") });
    } else if ((m = l.match(/^#{1,6}\s+(.*)$/))) { flush(); out.push({ h: m[1].trim() }); }
    else if ((m = l.match(/^\s*[-*]\s+(.*)$/))) { flush(); const last = out[out.length - 1]; if (last?.ul) last.ul.push(m[1]); else out.push({ ul: [m[1]] }); }
    else if ((m = l.match(/^\s*(\d+)[.)]\s+(.*)$/))) { flush(); const last = out[out.length - 1]; if (last?.ol) last.ol.push(m[2]); else out.push(+m[1] > 1 ? { ol: [m[2]], start: +m[1] } : { ol: [m[2]] }); }
    else if (!l.trim()) flush();
    else para.push(l.trim());
  }
  flush();
  return out;
}

/** A question somebody typed, with its number in front. */
export function numbered(q: string, n: number): Blk[] {
  const [first, ...rest] = mdBlocks(q, true);
  return first?.p !== undefined ? [{ p: `${n}. ${first.p}` }, ...rest] : [{ p: `${n}.` }, ...(first ? [first, ...rest] : [])];
}

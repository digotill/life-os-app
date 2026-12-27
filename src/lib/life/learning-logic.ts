// Pure helpers for the Learning page: the inline text renderer and list maths. No imports, so node tests run it.
export type Part = { k: "t" | "c"; s: string } | { k: "b"; kids: Part[] };

const code = (s: string): Part[] => s.split(/(`[^`]+`)/).flatMap((x): Part[] => !x ? [] : /^`[^`]+`$/.test(x) ? [{ k: "c", s: x.slice(1, -1) }] : [{ k: "t", s: x }]);

/** `code` and **bold** (bold may hold code). Everything else is plain text: the page never injects HTML. */
export function inline(s: string): Part[] {
  // One pass, leftmost match wins, so `**` inside a code span stays code.
  return s.split(/(`[^`]+`|\*\*[^*]+\*\*)/).flatMap((x): Part[] => !x ? [] : x.startsWith("**") && x.endsWith("**") && x.length > 4 ? [{ k: "b", kids: code(x.slice(2, -2)) }] : code(x));
}

export type Head = { key: string; id: string; title: string; en: string; video: string; tasks: number };
export type Section = "coding" | "work" | "uni";
export type Course = { id: string; name: string; section: Section; lessons: Head[] };

export const SECTIONS: { id: Section; name: string }[] = [{ id: "coding", name: "Coding" }, { id: "work", name: "Work" }, { id: "uni", name: "Uni" }];
export type Progress = { read: string[]; answers: string[]; last: Record<string, string> };

export const inSection = (cs: Course[], s: Section) => cs.filter((c) => c.section === s);

export function readCount(c: Course, p: Progress): number {
  const read = new Set(p.read); // a course can have hundreds of lessons
  return c.lessons.filter((l) => read.has(l.key)).length;
}

/** The lesson to continue: the saved last one, or the next unread after it when it is read, else the first unread, else the first. */
export function resume(c: Course, p: Progress): Head | undefined {
  const read = new Set(p.read), at = c.lessons.findIndex((l) => l.key === p.last[c.id]);
  return c.lessons.find((l, i) => i >= at && at >= 0 && !read.has(l.key)) ?? c.lessons.find((l) => !read.has(l.key)) ?? c.lessons[at] ?? c.lessons[0];
}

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
    a code or a paragraph keeps its number in `start`. */
export function mdBlocks(md: string): Blk[] {
  const out: Blk[] = [];
  let para: string[] = [];
  const flush = () => { if (para.length) out.push({ p: para.join(" ") }); para = []; };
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

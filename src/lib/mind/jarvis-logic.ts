// Pure helpers for Jarvis (no Tauri or $lib imports, so `npm test` runs it).
/** Plain words, `code`, **bold**, or a link to the web. */
export type Part = { k: "t" | "c"; s: string } | { k: "b"; kids: Part[] } | { k: "a"; s: string; url: string };
/** `code`: a whole block, letter by letter as it was written. */
export type Line = { dot: boolean; head: boolean; parts: Part[]; code?: string };

const PIECE = /(`[^`]+`)|\*\*([^*]+)\*\*|\[([^\]]+)\]\((https?:\/\/[^\s()]+(?:\([^\s()]*\)[^\s()]*)*)(?:\s+"[^"]*")?\)|\[([^\]]+)\]\([^)]*(?:\)|$)|(https?:\/\/[^\s<>`]+)/gi;
/** One line in its parts. A link to a file is its words: the pages it read are listed under the answer. */
function inline(s: string): Part[] {
  const out: Part[] = [];
  const text = (t: string) => { const last = out.at(-1); if (!t) return; if (last?.k === "t") last.s += t; else out.push({ k: "t", s: t }); };
  let at = 0;
  for (const m of s.matchAll(PIECE)) {
    text(s.slice(at, m.index));
    at = m.index + m[0].length;
    const [, code, bold, name, url, file, bare] = m, plain = (t: string) => t.replace(/[*`]/g, "");
    if (code) out.push({ k: "c", s: code.slice(1, -1) });
    else if (bold) out.push({ k: "b", kids: inline(bold) });
    else if (url) out.push({ k: "a", s: plain(name), url });
    else if (file) text(plain(file));
    else { // the full stop after an address, or the bracket around it, is no part of it
      const end = bare.includes("(") ? /[.,;:!?'"*\]]+$/ : /[.,;:!?'"*\])]+$/, clean = bare.replace(end, "");
      out.push({ k: "a", s: clean, url: clean });
      text(bare.slice(clean.length));
    }
  }
  text(s.slice(at));
  return out;
}
/** The site of an address, as it stands beside a link: its words can say anything. */
export const siteOf = (url: string) => { try { return new URL(url).host.replace(/^www\./, ""); } catch { return url; } };

/** An answer as lines to show: bullets, headings, **bold**, `code`, blocks of code and links. Everything else is plain text, never HTML. */
export function lines(answer: string): Line[] {
  const out: Line[] = [];
  let fence: { mark: string; indent: number; rows: string[] } | null = null;
  const shut = () => { if (fence?.rows.length) out.push({ dot: false, head: false, parts: [], code: fence.rows.join("\n") }); fence = null; };
  for (const row of answer.replace(/\r/g, "").split("\n")) {
    const mark = /^(\s*)(`{3,}|~{3,})([^`]*)$/.exec(row);
    if (fence) {
      if (mark && mark[2].startsWith(fence.mark) && !mark[3].trim()) shut();
      else fence.rows.push(row.replace(new RegExp(`^\\s{0,${fence.indent}}`), ""));
      continue;
    }
    if (mark) { fence = { mark: mark[2], indent: mark[1].length, rows: [] }; continue; }
    const l = row.trim();
    if (!l || /^-{3,}$/.test(l)) continue;
    const dot = /^[-*•]\s+/.exec(l), head = /^#{1,6}\s+/.exec(l);
    out.push({ dot: !!dot, head: !!head, parts: inline(l.slice((dot ?? head)?.[0].length ?? 0)) });
  }
  shut(); // one that is still being written
  return out;
}

/** The words of an answer for another program: what the page shows, without the marks around it. */
export function wordsOf(answer: string): string {
  const say = (p: Part): string => (p.k === "b" ? p.kids.map(say).join("") : p.k === "a" && p.s !== p.url ? `${p.s} (${p.url})` : p.s);
  return lines(answer).map((l) => l.code ?? (l.dot ? "- " : "") + l.parts.map(say).join("")).join("\n");
}

/** `n` counts the words of an answer, -1 is the room between two. A `code`, a block and a link are one word. */
export type Word = { s: string; n: number };
export type Bit = { k: Part["k"]; words: Word[]; kids: Bit[]; url?: string };
/** The lines with a number on each word: a word keeps its number while more is written, so it comes in only once. */
export function numbered(all: Line[]) {
  let n = 0;
  const cut = (s: string): Word[] => s.split(/(\s+)/).filter(Boolean).map((w) => ({ s: w, n: w.trim() ? n++ : -1 }));
  const bit = (p: Part): Bit => p.k === "b" ? { k: p.k, words: [], kids: p.kids.map(bit) } : { k: p.k, words: p.k === "t" ? cut(p.s) : [{ s: p.s, n: n++ }], kids: [], ...(p.k === "a" && { url: p.url }) };
  const out = all.map((l) => { const first = n; if (l.code !== undefined) n++; return { dot: l.dot, head: l.head, code: l.code, first, bits: l.parts.map(bit) }; });
  return { lines: out, count: n };
}

/** An added line as a person reads it: no list mark, tick box or heading mark. */
const PAST: Record<string, string> = { Change: "Changed", Move: "Moved", Take: "Took", Put: "Put", Add: "Added", Remember: "Remembers" };
/** The title of a card that asked, said as done once it is. */
export const headOf = (title: string, state: string) => (state === "asks" ? title : title.replace(/\?$/, "").replace(/^\w+/, (w) => (state === "done" && PAST[w]) || w));
export const neat = (added: string) => added.split("\n").map((l) => l.replace(/^\s*(#{1,6}\s+|- (\[[ xX]\] )?)/, "").replace(/ \[[\p{L} &+-]+\]$/u, "")).join("\n");

/** The name of a file a person would use. */
export const fileName = (file: string) => file.split("/").pop()!.replace(/\.md$/, "");

/** What jarvis.rs says of a chat that was deleted, here or on the other screen. */
export const GONE = "That chat is gone";

/** One change to a turn, as the app sends it. */
export type Heard<T> = { id: string; n: number; turn: T };
type Talk<T> = { id: string; turns: T[] };

/** Puts it in the chat. One that was on its way when the answer ended does not open that answer again. */
export function take<T extends { done: boolean }>(chat: Talk<T>, { n, turn }: Heard<T>) {
  if (n > chat.turns.length || (chat.turns[n]?.done && !turn.done)) return;
  chat.turns[n] = turn;
}

/** A chat that was just read, brought up to an event that came before it. Only the answer still being written can be behind. */
export function catchUp<T extends { done: boolean }>(chat: Talk<T>, last: Heard<T>) {
  if (last.id === chat.id && last.n === chat.turns.length - 1 && !chat.turns[last.n].done) take(chat, last);
}

/** What the line under a question says while there is no answer: after a while also for how long, and what helps. */
export function waiting(doing: string, seconds: number, quiet: number, online: boolean): string {
  if (!online) return "No internet now. It goes on when you are back online.";
  const w = doing || "Writes";
  if (quiet >= 45) return `${w}. No sign of life for ${quiet} s: wait, or press Stop.`;
  return seconds >= 10 && doing ? `${w}, ${seconds} s` : w;
}

/** When the `more` new words of an answer come in: one after the other, never before the word in front of them, and the last a third of a second from now. */
export function comings(now: number, last = -1e6, more = 0): number[] {
  const from = Math.max(now, last), step = Math.max(0, Math.min(24, (now + 330 - from) / more));
  return Array.from({ length: Math.max(0, more) }, (_, i) => from + step * (i + 1));
}

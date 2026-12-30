// Two changes of one text put together: what was typed here, and what came into its file from elsewhere (another window, the phone,
// Jarvis, OneDrive). No letter of either is dropped. No app calls, so tests/merge.test.mjs reads it.

/** `[from, to)` of the old lines became `[from, to)` of the new ones. */
type Change = [number, number, number, number];

/** Above this many pairs of lines the whole middle counts as one change: it stays quick, and still nothing is lost. */
const MOST = 1_000_000;

function changes(a: string[], b: string[]): Change[] {
  let s = 0, e = 0;
  while (s < a.length && s < b.length && a[s] === b[s]) s++;
  while (e < a.length - s && e < b.length - s && a[a.length - 1 - e] === b[b.length - 1 - e]) e++;
  const n = a.length - s - e, m = b.length - s - e;
  if (!n && !m) return [];
  if (!n || !m || n * m > MOST) return [[s, s + n, s, s + m]];
  // The longest run of lines both have, from the end, so it is walked from the start.
  const w = m + 1, len = new Uint32Array((n + 1) * w);
  for (let i = n - 1; i >= 0; i--) for (let j = m - 1; j >= 0; j--) len[i * w + j] = a[s + i] === b[s + j] ? len[(i + 1) * w + j + 1] + 1 : Math.max(len[(i + 1) * w + j], len[i * w + j + 1]);
  const out: Change[] = [];
  let i = 0, j = 0;
  while (i < n || j < m) {
    if (i < n && j < m && a[s + i] === b[s + j]) { i++; j++; continue; }
    const [i0, j0] = [i, j];
    while ((i < n || j < m) && !(i < n && j < m && a[s + i] === b[s + j])) (j >= m || (i < n && len[(i + 1) * w + j] >= len[i * w + j + 1])) ? i++ : j++;
    out.push([s + i0, s + i, s + j0, s + j]);
  }
  return out;
}

/** True when both changes are about the same old lines. Two new lines at one place are not: they stand one after the other. */
const meet = (a: Change, b: Change) => a[0] < b[1] && b[0] < a[1];

/** `clash` gets the old lines both changed, and what each made of them. */
function weave(base: string[], mine: string[], theirs: string[], clash: (base: string[], mine: string[], theirs: string[]) => string[] | undefined): string[] | undefined {
  const M = changes(base, mine), T = changes(base, theirs), out: string[] = [];
  let at = 0, m = 0, t = 0;
  while (m < M.length || t < T.length) {
    const a = M[m], b = T[t];
    if (!a || !b || !meet(a, b)) {
      // The one that comes first in the old text. At the same place, what came from elsewhere stands before what was typed here.
      const own = !b || (!!a && (a[0] < b[0] || (a[0] === b[0] && a[1] < b[1])));
      const c = own ? a : b;
      out.push(...base.slice(at, c[0]), ...(own ? mine : theirs).slice(c[2], c[3]));
      at = c[1];
      own ? m++ : t++;
      continue;
    }
    // Everything that hangs together: the old lines of all changes that meet, one after the other.
    let from = Math.min(a[0], b[0]), to = Math.max(a[1], b[1]);
    const m0 = m, t0 = t;
    m++; t++;
    for (let more = true; more; ) {
      more = false;
      while (M[m] && M[m][0] < to) { to = Math.max(to, M[m++][1]); more = true; }
      while (T[t] && T[t][0] < to) { to = Math.max(to, T[t++][1]); more = true; }
    }
    const part = (c: Change[], i0: number, i1: number, text: string[]) => text.slice(c[i0][2] - (c[i0][0] - from), c[i1 - 1][3] + (to - c[i1 - 1][1]));
    const got = clash(base.slice(from, to), part(M, m0, m, mine), part(T, t0, t, theirs));
    if (!got) return;
    out.push(...base.slice(at, from), ...got);
    at = to;
  }
  return [...out, ...base.slice(at)];
}

const lines = (s: string) => s.replace(/\r\n/g, "\n").split("\n");
const words = (s: string) => s.split(/(\s+)/).filter(Boolean);

/** True when all words of `part` stand in `all`, one after the other. "tea" is not held by "teapot". */
export function holds(all: string, part: string): boolean {
  if (!part) return true;
  const letter = (c: string | undefined) => !!c && /[\p{L}\p{M}\p{N}]/u.test(c), A = [...all], P = [...part];
  const cut = (a: string | undefined, b: string | undefined) => letter(a) && letter(b);
  for (let i = 0; i + P.length <= A.length; i++) if (P.every((c, k) => A[i + k] === c) && !cut(A[i - 1], P[0]) && !cut(P.at(-1), A[i + P.length])) return true;
  return false;
}

/** `both`: the same passage was changed in both, so both versions of it stand in the text now. */
export function merge3(base: string, mine: string, theirs: string): { text: string; both: boolean } {
  if (mine === theirs || theirs === base) return { text: mine, both: false };
  if (mine === base) return { text: theirs, both: false };
  // A space or a new line just typed at the end is in no file, but the next word needs it: it stays behind the last typed word.
  const end = mine.trimEnd();
  if (end !== mine && mine.length) {
    const m = merge3(base.trimEnd(), end, theirs.trimEnd()), at = end ? caretAfter(end, m.text, end.length) : m.text.length;
    return { text: m.text.slice(0, at) + mine.slice(end.length) + m.text.slice(at), both: m.both };
  }
  let both = false;
  const text = weave(lines(base), lines(mine), lines(theirs), (b, m, t) => {
    const [B, M, T] = [b, m, t].map((x) => x.join("\n"));
    if (holds(M, T)) return m; // it holds the other one already
    if (holds(T, M)) return t;
    // One long line, changed at two places: put together by words.
    const fine = B.trim() ? weave(words(B), words(M), words(T), () => undefined) : undefined;
    // Two changes with no word between them would run together: "tea" and "milk" are never "teamilk".
    const at = changes(words(B), words(T));
    if (fine && !changes(words(B), words(M)).some((a) => at.some((b) => a[0] <= b[1] && b[0] <= a[1]))) return [fine.join("")];
    both = true;
    return [...t, ...m];
  })!;
  return { text: text.join("\n"), both };
}

/** One short field: the side that changed it. Both did: both stay, unless one holds the other. */
export function merge1(base: string, mine: string, theirs: string): string {
  if (theirs === base || holds(mine, theirs)) return mine;
  if (mine === base || holds(theirs, mine)) return theirs;
  return `${theirs}, ${mine}`;
}

/** Where the cursor stands after `was` turned into `now`, so typing goes on in the same place. */
export function caretAfter(was: string, now: string, at: number): number {
  if (now.startsWith(was.slice(0, at))) return at;
  let from = at && was.lastIndexOf("\n", at - 1) + 1;
  while (from && !was.slice(from, at).trim()) from = from > 1 ? was.lastIndexOf("\n", from - 2) + 1 : 0; // an empty line: the words above it
  const near = was.slice(Math.max(from, at - 40), at), end = now.length - (was.length - at);
  if (now.endsWith(was.slice(at)) && now.slice(0, end).endsWith(near)) return end;
  const i = near ? now.indexOf(near) : -1;
  return i < 0 ? Math.max(0, Math.min(end, now.length)) : i + near.length;
}

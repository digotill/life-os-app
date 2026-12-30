// The part over the hours of Week. The names of the periods and the bars over several days share lines; what a day has for itself begins
// right under them, so one full day does not push the others down.
type Span = { s: number; e: number }; // the days it covers, `e` not included

/** On which line each bar stands, on which line each day's own things begin, and how many lines are shared. Names keep their `row`. */
export function linesOver(names: (Span & { row: number })[], bars: Span[], n: number): { rows: number[]; from: number[]; lines: number } {
  const from = Array.from({ length: n }, () => 0);
  const put = ({ s, e }: Span, row: number) => { for (let i = s; i < e; i++) from[i] = Math.max(from[i], row + 1); };
  for (const b of names) put(b, b.row);
  const rows = bars.map((b) => { const row = Math.max(0, ...from.slice(b.s, b.e)); put(b, row); return row; });
  return { rows, from, lines: Math.max(0, ...from) };
}

/** The bars that find a line, and how many are left out over each day. A day with ten of them would leave no room for its hours. */
export function fitted<B extends Span>(names: (Span & { row: number })[], bars: B[], n: number, most: number): { bars: B[]; out: number[] } {
  const { rows } = linesOver(names, bars, n), kept = bars.filter((_, k) => rows[k] < Math.max(3, most)), out = Array.from({ length: n }, () => 0);
  bars.forEach((b, k) => { if (rows[k] >= Math.max(3, most)) for (let i = b.s; i < b.e; i++) out[i]++; });
  return { bars: kept, out };
}

/** How many own things a day shows there, `most` lines being the room. Four, or two in a week where most days have one or none; the rest is "N more". */
export function roomOver(counts: number[], from: number[], most: number): number[] {
  const calm = counts.filter((c) => c < 2).length * 2 > counts.length;
  return from.map((f) => Math.max(1, Math.min(calm ? 2 : 4, most - f)));
}

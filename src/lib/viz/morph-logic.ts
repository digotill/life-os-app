// Pure half of morph.svelte.ts, so `npm test` runs it.

/** The old shape on `n` points: the same values when the count matches, else read off the old line at even steps. */
export function fit(a: number[], n: number): number[] {
  if (a.length === n) return a.slice();
  if (!a.length) return Array(n).fill(0);
  return Array.from({ length: n }, (_, i) => {
    const x = n > 1 ? (i * (a.length - 1)) / (n - 1) : 0, l = Math.floor(x);
    return a[l] + (a[Math.min(l + 1, a.length - 1)] - a[l]) * (x - l);
  });
}

export const sameShape = (a: number[] | undefined, b: number[]) => !!a && a.length === b.length && a.every((v, i) => v === b[i]);

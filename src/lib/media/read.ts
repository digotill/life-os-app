// Where the page stands is read once in a frame, by all parts that ask, before one of them changes anything. When two parts read in
// frames of their own, the first one draws its answer in between, and the second one has the whole page laid out for its read alone.

const asked = new Set<() => void>();
let frame = 0;

/** Runs `read` in the next frame, together with the others. Asked for twice it runs once. Returns what takes it back. */
export function read(what: () => void) {
  asked.add(what);
  frame ||= requestAnimationFrame(() => { frame = 0; const all = [...asked]; asked.clear(); for (const f of all) f(); });
  return () => { asked.delete(what); };
}

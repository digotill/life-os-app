// The statements of the shelf: the list, and what each new one says, read once. Then the balance of every account is there without typing it.
import * as api from "./money";
import type { Tx } from "./money-logic";
import { BAD, factOf, type Fact, type Paper } from "./papers";

let reading = false;
/** Reads the files that nobody read yet, one after the other, and gives the whole list each time one is known. */
export async function shelf(have: Tx[], give: (l: Paper[]) => void) {
  let list = await api.papers();
  give(list);
  const fresh = list.filter((p) => !p.fact);
  if (!fresh.length || reading) return;
  reading = true;
  try {
    const { readFile, unpack } = await import("./file"), facts: Record<string, Fact> = {};
    for (const p of fresh) {
      const data = await api.readPaper(p.id).catch(() => null);
      if (data === null) continue; // OneDrive has not brought it yet: the next look reads it
      const fact = await readFile(p.name, unpack(data)).then((got) => factOf(got, have), () => BAD);
      facts[p.id] = fact;
      list = list.map((x) => (x.id === p.id ? { ...x, fact } : x));
    }
    if (Object.keys(facts).length) { await api.tellPapers(facts); give(list); }
  } finally { reading = false; }
}

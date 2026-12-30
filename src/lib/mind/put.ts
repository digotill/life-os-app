// One text into its file, whatever happened to that file in the meantime, and a copy of what is typed until it is there.
// No app calls: a kind of text (kinds.ts) brings its own, so tests/put.test.mjs runs this with a made-up disk.

export type Found<V> = { v: V; mtime: number };
export type Kind<V> = {
  name: string;
  /** Undefined: the file is gone. */
  read: (id: string) => Promise<Found<V> | undefined>;
  /** Refused with "Changed on disk" when the file is newer than `since`. */
  write: (id: string, v: V, since: number) => Promise<{ id: string; mtime: number }>;
  /** `both`: the same words were changed in both, and both versions are in `v`. */
  merge: (base: V, mine: V, theirs: V) => { v: V; both: boolean };
  /** As the file will hold it. */
  clean: (v: V) => V;
  /** The time of the file alone. Set for a text whose page follows its file while it shows. */
  peek?: (id: string) => Promise<number>;
  /** Set when an empty id makes a new file; true for a text that is worth none. */
  blank?: (v: V) => boolean;
};
/** `base` is what the file held when it was last read or written, `key` names the copy of what is typed.
    `sent` holds the saves nobody answered, such as on a phone that lost the laptop: each may be in the file all the same. */
export type Doc<V> = { id: string; key: string; base: V; since: number; sent?: V[]; get: () => V; set: (v: V) => void };

export const same = (a: unknown, b: unknown) => JSON.stringify(a) === JSON.stringify(b);

/** What the typed text grew from. A file that holds a save nobody answered was not changed elsewhere: with the older text as its base the words would stand there twice. */
export const root = <V>(kind: Kind<V>, doc: { base: V; sent?: V[] }, now: V): V => doc.sent?.find((v) => same(v, kind.clean(now))) ?? doc.base;

/** Puts what the file holds now together with what was typed. True when both versions of a passage are kept. */
export function take<V>(kind: Kind<V>, doc: Doc<V>, now: Found<V>): boolean {
  const m = kind.merge(root(kind, doc, now.v), doc.get(), now.v);
  doc.base = kind.clean(now.v);
  doc.since = now.mtime;
  doc.sent = undefined;
  doc.set(m.v);
  return m.both;
}

/** Writes the text. A file that changed elsewhere is read, put together with the typed text and written again. */
export async function put<V>(kind: Kind<V>, doc: Doc<V>): Promise<boolean> {
  let both = false;
  for (let tries = 0; ; tries++) {
    const v = kind.clean(doc.get());
    if (doc.id ? same(v, doc.base) : kind.blank?.(v)) return both; // nothing typed; an untouched new one makes no file
    try {
      const got = await kind.write(doc.id, v, doc.since);
      doc.id = got.id;
      doc.since = got.mtime;
      doc.base = v;
      doc.sent = undefined;
      return both;
    } catch (e) {
      if (tries > 4 || !/^Changed on disk|is gone/.test(String(e))) {
        if ((doc.sent ??= []).length < 20) doc.sent.push(v); // the first ones: the answer is lost as the laptop goes, and later ones find nobody
        throw e;
      }
      const now = await kind.read(doc.id);
      if (now) both = take(kind, doc, now) || both;
      else if (kind.blank) doc.id = ""; // put away or deleted elsewhere: what was typed becomes a new one
      else throw e;
    }
  }
}

// ---- What is typed is also kept in the window until it is in its file: a window that is closed, or a phone without the laptop, loses nothing. ----

type Left<V> = { id: string; v: V; base: V; since: number; sent?: V[] };
const place = (kind: { name: string }, key: string) => `draft.${kind.name}.${key}`;

export function keepDraft<V>(kind: Kind<V>, doc: Doc<V>) {
  try { localStorage.setItem(place(kind, doc.key), JSON.stringify({ id: doc.id, v: doc.get(), base: doc.base, since: doc.since, sent: doc.sent } satisfies Left<V>)); } catch {} // full: the save itself still runs
}
export function dropDraft(kind: { name: string }, key: string) { try { localStorage.removeItem(place(kind, key)); } catch {} }
export function draftOf<V>(kind: Kind<V>, key: string): Left<V> | undefined {
  try { return JSON.parse(localStorage.getItem(place(kind, key)) ?? "null") ?? undefined; } catch { return undefined; }
}

/** Saves what an earlier window left behind. `live` are the ones this window has on a page now. What cannot be saved yet stays for the next time. */
export async function rescue<V>(kind: Kind<V>, live: (key: string) => boolean) {
  let keys: string[] = [];
  try { keys = Object.keys(localStorage).filter((k) => k.startsWith(place(kind, ""))).map((k) => k.slice(place(kind, "").length)); } catch {}
  for (const key of keys) {
    const left = draftOf(kind, key);
    if (live(key)) continue;
    if (!left) { dropDraft(kind, key); continue; }
    let v = left.v;
    const doc: Doc<V> = { id: left.id, key, base: left.base, since: left.since, sent: left.sent, get: () => v, set: (x) => { v = x; } };
    try {
      const now = left.id ? await kind.read(left.id) : undefined;
      if (now && !same(kind.clean(v), kind.clean(now.v))) { if (now.mtime !== left.since) take(kind, doc, now); await put(kind, doc); }
      else if (!now) await put(kind, doc);
      dropDraft(kind, key);
    } catch {}
  }
}

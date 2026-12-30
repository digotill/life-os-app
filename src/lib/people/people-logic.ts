// Who stands on the People page: the lines of people.md and the faces of the photos, put together by the name. No imports, so node can test it.

/** Somebody in the photos. `name` is empty for a stranger. `face` names the face that shows best. */
export type Who = { id: number; name: string; photos: number; face: string };
export type FacePage = { people: Who[]; strangers: Who[]; ask: [Who, Who][]; hidden: Who[] };
/** `step`: get (the face finder is downloaded), look, wait or done. */
export type FaceState = { on: boolean; step: "" | "get" | "look" | "wait" | "done"; done: number; all: number; left: number; problem: string; /** why it waits (turns.rs) */ why?: string };
/** Somebody in one photo: a stranger has no name. */
export type Here = { id: number; name: string; face: string };

const low = (s: string) => s.trim().toLowerCase();

export type One<P> = { name: string; person: P; who?: Who };
/** Everyone in people.md with their face, most photos first, then by name. A name that only the faces know, because its line was deleted by
    hand, is a stranger again and brings the name along. */
export function together<P extends { name: string }>(people: P[], faces: FacePage): { all: One<P>[]; strangers: Who[] } {
  const by = new Map(faces.people.map((w) => [low(w.name), w]));
  const all = people.map((person) => ({ name: person.name, person, who: by.get(low(person.name)) }));
  const known = new Set(people.map((p) => low(p.name)));
  all.sort((a, b) => (b.who?.photos ?? 0) - (a.who?.photos ?? 0) || a.name.localeCompare(b.name));
  return { all, strangers: [...faces.people.filter((w) => !known.has(low(w.name))), ...faces.strangers] };
}

/** Everyone by their tag, the largest group first and those without one last. With one tag in use, or none, it is one group without a heading. */
export function byTag<T extends { person: { relation: string } }>(all: T[]): { tag: string; all: T[] }[] {
  const m = new Map<string, { tag: string; all: T[] }>();
  for (const o of all) { const k = low(o.person.relation); m.get(k)?.all.push(o) ?? m.set(k, { tag: o.person.relation.trim(), all: [o] }); }
  if (m.size < 2) return all.length ? [{ tag: "", all }] : [];
  return [...m.values()].sort((a, b) => +!a.tag - +!b.tag || b.all.length - a.all.length || a.tag.localeCompare(b.tag)).map((g) => ({ ...g, tag: g.tag || "Others" }));
}

const num = (n: number) => n.toLocaleString("en-GB");
export const photosSay = (n: number) => `${num(n)} photo${n === 1 ? "" : "s"}`;

/** What the search for faces is doing, in one line, for the page People. Double photos says it with its own words. The line in the bell is media/scan-logic.ts. */
export function stateSays(s: FaceState, [get, look] = ["Getting the face finder", "Looking for faces"]): string {
  if (s.problem) return s.problem;
  const far = s.all ? `${num(s.done)} of ${num(s.all)} photos` : "";
  if (!s.on) return far && s.done < s.all ? `Paused at ${far}.` : "";
  if (s.step === "get") return `${get}, ${s.done}%.`;
  if (s.step === "look") return `${look}: ${far}${leftSays(s.left)}.`;
  if (s.step === "wait") return `${WAITS[s.why ?? ""] ?? "Waiting for a quiet moment"}${far ? `, at ${far}` : ""}.`;
  return s.step === "done" ? "" : "Starting…";
}
const WAITS: Record<string, string> = { battery: "Waiting for the charger", game: "Waiting until your game or film ends", busy: "Waiting while other programs need the laptop", words: "Waiting until the search for things is done" };
const leftSays = (min: number) => (min < 2 ? "" : min < 90 ? `, about ${min} minutes left` : `, about ${Math.round(min / 60)} hours left`);

/** "Today", "Tomorrow", "In 5 days": only for a birthday that is near. */
export const soonSays = (days: number) => (days === 0 ? "Birthday today" : days === 1 ? "Birthday tomorrow" : `Birthday in ${days} days`);

/** The first letter of a name, which can be several characters: É, 👩‍👧. */
export const letterOf = (name: string) => [...new Intl.Segmenter().segment(name.trim())][0]?.segment.toUpperCase() ?? "";

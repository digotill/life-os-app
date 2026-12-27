// What the calm sound of Focus can be. Pure, so `npm test` runs it.

/** A beat that is saved with the data, your own songs, a kept station, or the player that is open already. */
export type Kind = "beat" | "songs" | "radio" | "now";
export type Sound = { kind: Kind; /** the beat, the album ("" is all songs) or the address of the station */ id: string };
/** What this device has. A list that was not read yet is not there. */
export type There = { beats?: string[]; songs?: string[]; stations?: string[]; now: boolean };

/** The choice is kept as one word: a beat by its name alone, "songs:…", "radio:…" or "now". */
export const kept = (kind: Kind, id = "") => (kind === "beat" ? id : kind === "now" ? "now" : `${kind}:${id}`);
const read = (choice: string): Sound =>
  choice === "now" ? { kind: "now", id: "" } : choice.startsWith("songs:") ? { kind: "songs", id: choice.slice(6) } : choice.startsWith("radio:") ? { kind: "radio", id: choice.slice(6) } : { kind: "beat", id: choice };

/** What plays for a choice. One that is gone becomes the first beat, without a word. Nothing: there is no beat either, or it is not known yet. */
export function soundOf(choice: string, there: There): Sound | undefined {
  const s = read(choice);
  if (s.kind === "now" && there.now) return s;
  if (s.kind === "songs" && (!there.songs || (s.id ? there.songs.includes(s.id) : there.songs.length))) return s;
  if (s.kind === "radio" && (!there.stations || there.stations.includes(s.id))) return s;
  if (s.kind === "beat" && (!there.beats || there.beats.includes(s.id))) return s.id ? s : undefined;
  return there.beats?.length ? { kind: "beat", id: there.beats[0] } : undefined;
}

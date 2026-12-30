// A playlist holds songs by their names, and here they find their files among your own songs. Pure, so `npm test` runs it.

export type Track = { title: string; artist: string; album: string; link: string };
export type Item = Track & { line: number; raw: string };
export type Playlist = { id: string; name: string; from: string; songs: Item[] };
/** One of your own songs, with what its album knows. */
export type Own = { path: string; title: string; /** its own title, when it has another name here: playlists hold it by that one */ was?: string; artist: string; album: string; cover: string };
type Shelved = { name: string; by: string; cover: string; songs: { path: string; title: string; was?: string; artist: string }[] };

const flat = (s: string) => s.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
const bare = (s: string) => flat(s).replace(/&/g, "and").replace(/[^\p{L}\p{N}]/gu, "") || flat(s).trim();
/** What services write behind a title and what does not make it another song. "Live" and "Remix" do, so they stay. */
const SAID = /\b(feat|ft|with|official|video|audio|lyrics?|visuali[sz]er|remaster(ed)?|explicit|clean|hd|hq|4k|prod)\b/i;
export const titleKey = (title: string) =>
  bare(title.replace(/[([][^()[\]]*[)\]]/g, (m) => (SAID.test(m) ? " " : m)).replace(/\s[-–]\s[^-–]*\bremaster.*$/i, "").replace(/\s(feat|ft)\.?\s.*$/i, "")) || bare(title);
const people = (artist: string) => new Set(artist.split(/,|;|&|\/|\band\b|\bfeat\b\.?|\bft\b\.?|\s[xX]\s/).map((a) => bare(a.trim().replace(/^the\s/i, ""))).filter(Boolean));
/** Is one of the names in both? Nobody named fits with anybody. */
export function sameArtist(a: string, b: string) {
  const [x, y] = [people(a), people(b)];
  return !x.size || !y.size || [...x].some((n) => y.has(n));
}

export type Index = { all: Own[]; by: Map<string, Own[]> };
/** All your own songs by the name of their title. A file without tags is often called "Ana Lima - Low Tide", so it stands under both readings. */
export function indexOf(albums: Shelved[]): Index {
  const all = albums.flatMap((a) => a.songs.map((s): Own => ({ ...s, artist: s.artist || (/^(Many artists)?$/.test(a.by) ? "" : a.by), album: a.name, cover: a.cover })));
  const by = new Map<string, Own[]>(), put = (k: string, s: Own) => { const l = by.get(k); if (l) l.push(s); else by.set(k, [s]); };
  for (const s of all) {
    put(titleKey(s.title), s);
    if (s.was && titleKey(s.was) !== titleKey(s.title)) put(titleKey(s.was), s);
    const [artist, title] = s.artist ? [] : s.title.split(/ [-–] (.+)/);
    if (title) put(titleKey(title), { ...s, title, artist });
  }
  return { all, by };
}
/** The file of a song: of the same album first, then with the very same title. */
export function fileOf(t: Track, own: Index): Own | undefined {
  const fit = (own.by.get(titleKey(t.title)) ?? []).filter((s) => sameArtist(t.artist, s.artist));
  return (t.album && fit.find((s) => bare(s.album) === bare(t.album))) || fit.find((s) => [s.title, s.was ?? ""].some((x) => x && bare(x) === bare(t.title))) || fit[0];
}
export const trackOf = (s: Own): Track => ({ title: s.was || s.title, artist: s.artist, album: s.album, link: "" });
/** The first covers of a list, each once: four make a picture, else one does. */
export function coversOf(files: (Own | undefined)[]): string[] {
  const c = [...new Set(files.map((f) => f?.cover).filter((x): x is string => !!x))];
  return c.length >= 4 ? c.slice(0, 4) : c.slice(0, 1);
}
/** Is every typed word somewhere in these names? */
export function hasWords(words: string, ...names: string[]): boolean { const t = flat(names.join(" ")); return flat(words).split(/\s+/).every((w) => t.includes(w)); }
/** The playlist of the heart. It is one like the others, so its name says which it is. */
export const LIKED = "Liked songs";
export const isLiked = (l: { name: string }) => flat(l.name).trim() === flat(LIKED);
/** The lines of a playlist that are this song. */
export const linesOf = <T extends Track>(songs: T[], t: Track): T[] => songs.filter((s) => titleKey(s.title) === titleKey(t.title) && sameArtist(s.artist, t.artist));
/** Your songs that have every word, those whose title begins with them first. */
export function findOwn(all: Own[], words: string, most = 8): Own[] {
  const q = flat(words).split(/\s+/).filter(Boolean);
  if (!q.length) return [];
  const fits = all.filter((s) => hasWords(words, s.title, s.artist, s.album));
  return fits.sort((a, b) => +flat(b.title).startsWith(q[0]) - +flat(a.title).startsWith(q[0])).slice(0, most);
}

/** What a pasted link is. Only the list of a YouTube playlist can be read: Spotify keeps its lists for its own app. */
export function linkKind(text: string): "" | "youtube" | "spotify" | "other" {
  const t = text.trim();
  if (/^spotify:/.test(t)) return "spotify";
  let u: URL;
  try { u = new URL(t); } catch { return ""; }
  if (!/^https?:$/.test(u.protocol)) return "";
  const host = u.host.replace(/^(www|m)\./, "");
  if (host === "open.spotify.com") return "spotify";
  if (/^(music\.)?youtube\.com$/.test(host) && u.searchParams.get("list") && u.pathname === "/playlist") return "youtube";
  return "other";
}

/** Where a missing song can be heard or bought. Each opens in the browser. */
export function placesFor(t: Track): { label: string; url: string }[] {
  const q = encodeURIComponent([t.artist, t.title].filter(Boolean).join(" "));
  return [
    { label: `Listen on ${/spotify/.test(t.link) ? "Spotify" : "YouTube Music"}`, url: t.link || `https://music.youtube.com/search?q=${q}` },
    { label: "Buy on Bandcamp", url: `https://bandcamp.com/search?item_type=t&q=${q}` },
    { label: "Buy on Qobuz", url: `https://www.qobuz.com/gb-en/search/tracks/${q}` },
    { label: "Buy on Amazon", url: `https://www.amazon.co.uk/s?i=digital-music&k=${q}` },
  ];
}

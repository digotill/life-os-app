// Pure helpers for "Watch on …": which of the user's services opens a title, what the line beside it says, and what is asked after.
// services.json is the fixed list, the same one services.rs reads. A link to any other address is never opened.
import list from "./services.json" with { type: "json" };

export type Country = "gb" | "br";
export type Kind = "movie" | "series" | "anime" | "manga";
export type Service = { id: string; name: string; for: "watch" | "read"; in: string[]; free: boolean; note?: string; hosts: string[]; home: string; search?: string; /** the countries its search is for, when not all */ search_in?: string[]; as: string[] };
export const SERVICES = list as Service[];

/** What services.rs answers for one title. */
export type Found = {
  id: string; title: string; kind: string; name: string; state: "" | "none" | "key" | /** in a search: who has it was not told */ "late"; year: number; count: number; ended: boolean;
  seasons: { n: number; episodes: number }[];
  links: { service: string; url: string; how: string; country: string; lang: string; note: string }[];
  others: { name: string; how: string; country: string }[];
  episodes: { n: number; service: string; url: string }[];
  page: string; art: string; at: number;
};
/** The last episode watched or chapter read. `season` is 0 for a title that has none. */
export type Place = { title: string; kind: string; season: number; number: number; service: string; date: string };
export type At = { season: number; number: number };

// ---- Kinds and countries ----

/** The kind a service is looked for by; "" for one that none of them has (a comic, a game, a YouTube download). */
export function kindOf(kind: string): Kind | "" {
  if (kind === "show") return "series";
  return kind === "movie" || kind === "series" || kind === "anime" || kind === "manga" ? kind : "";
}
export const pageOf = (kind: string): "watch" | "read" => (kind === "manga" ? "read" : "watch");
/** Who tells it. */
export const source = (kind: string) => (kind === "anime" || kind === "manga" ? "AniList" : "TMDB");

const BRAZIL = /^(Brazil\/.+|America\/(Sao_Paulo|Araguaina|Bahia|Belem|Boa_Vista|Campo_Grande|Cuiaba|Eirunepe|Fortaleza|Maceio|Manaus|Noronha|Porto_Acre|Porto_Velho|Recife|Rio_Branco|Santarem))$/;
/** The picked country, else the one of the clock: Brazil for its time zones, the UK for every other. */
export const countryOf = (picked: string, zone: string): Country => (picked === "gb" || picked === "br" ? picked : BRAZIL.test(zone) ? "br" : "gb");
export const inCountry = (c: Country) => (c === "br" ? "in Brazil" : "in the UK");

/** The services one can tick in this country, the free ones first. */
export const offered = (page: "watch" | "read", country: Country) => {
  const all = SERVICES.filter((s) => s.for === page && s.in.includes(country));
  return [...all.filter((s) => s.free), ...all.filter((s) => !s.free)];
};

// ---- Links ----

const safe = (url: unknown): URL | undefined => {
  if (typeof url !== "string" || url.length > 700 || /\s/.test(url)) return;
  let u: URL;
  try { u = new URL(url); } catch { return; }
  return u.protocol === "https:" && !u.username && !u.password && !u.port ? u : undefined;
};
/** The service a link leads to: https and an address on the list, or nothing. */
export function serviceOf(url: unknown): Service | undefined {
  const u = safe(url);
  return u && SERVICES.find((s) => s.hosts.some((h) => (h.includes("/") ? (u.host + u.pathname).startsWith(h) : u.host === h)));
}
/** The page about a title at the place the answer came from. It plays nothing. */
export const isInfo = (url: unknown) => ["anilist.co", "www.themoviedb.org"].includes(safe(url)?.host ?? "");

// ---- Which service ----

/** One way to a title. `to` says how near it gets: the episode, the title, a search for it, or only the front page. */
export type Way = { id: string; name: string; url: string; to: "episode" | "title" | "search" | "front"; how: string; note: string; /** named with a link for another country */ far?: boolean };
/** `mine` are the ticked services, the best first. `rest` have it too. `names` are sites this app does not open. `pay` is true when all it can do is rent or buy. */
export type Ways = { mine: Way[]; rest: Way[]; names: string[]; pay: boolean };

const NEAR = ["episode", "title", "search", "front"], paid = (how: string) => how === "rent" || how === "buy";
const once = <T>(v: T[]) => [...new Set(v)];

export function waysTo(f: Found, o: { country: Country; ticked: string[]; /** the service used last for it */ last?: string; next?: At | null }): Ways {
  const here = (x: { country?: string }) => !x.country || x.country === o.country;
  const links = f.links.filter((l) => here(l) && (l.lang !== "pt" || o.country === "br"));
  const way = (s: Service): Way | undefined => {
    // AniList does not say the country, so there the service itself must be in it
    const all = links.filter((l) => l.service === s.id && (l.country || s.in.includes(o.country)));
    if (!all.length) return;
    const l = all.find((x) => !paid(x.how) && x.url) ?? all.find((x) => !paid(x.how)) ?? all[0];
    const mine = (url: string) => !!url && serviceOf(url)?.id === s.id;
    const part = !f.seasons.length && o.next ? f.episodes.find((e) => e.n === o.next!.number && e.service === s.id && mine(e.url)) : undefined;
    const far = !l.country && !l.url, said = all.every((x) => x.note === l.note) ? l.note : ""; // "Dub" on one link and "Sub" on the other: it has both
    const base = { id: s.id, name: s.name, how: l.how, note: far ? `Maybe not ${inCountry(o.country)}` : said || (l.how === "rent" ? "To rent" : l.how === "buy" ? "To buy" : ""), far };
    if (part) return { ...base, url: part.url, to: "episode" };
    if (mine(l.url)) return { ...base, url: l.url, to: "title" };
    if (s.search && (s.search_in ?? [o.country]).includes(o.country)) return { ...base, url: s.search + encodeURIComponent(f.name || f.title), to: "search" };
    return { ...base, url: s.home, to: "front" };
  };
  let all = SERVICES.filter((s) => s.for === pageOf(f.kind)).map(way).filter((w): w is Way => !!w);
  let others = f.others.filter(here);
  // who only sells it counts when nobody streams it
  const streams = all.some((w) => !paid(w.how)) || others.some((x) => !paid(x.how));
  if (streams) { all = all.filter((w) => !paid(w.how)); others = others.filter((x) => !paid(x.how)); }
  // the one used last, then the nearest link, then no ads, then the order of the list
  const ads = (w: Way) => Number(w.how === "ads" || w.how === "free" || (!w.how && !!SERVICES.find((s) => s.id === w.id)?.free));
  all.sort((a, b) => Number(b.id === o.last) - Number(a.id === o.last) || NEAR.indexOf(a.to) - NEAR.indexOf(b.to) || ads(a) - ads(b));
  return { mine: all.filter((w) => o.ticked.includes(w.id)), rest: all.filter((w) => !o.ticked.includes(w.id)), names: once(others.map((x) => x.name)), pay: !streams && all.length + others.length > 0 };
}

/** The line for a title that none of the ticked services opens: words, then who has it, then an end. `who` is pressable when it is a Way. */
export type Line = { text: string; who: (Way | string)[]; end: string };
export function lineOf(f: Found, w: Ways, o: { country: Country; ticked: string[] }): Line {
  // AniList names Hulu too, and never says the country: such a name counts only when no service here surely has the title
  const sure = source(f.kind) === "TMDB" ? [...w.rest, ...w.names] : w.rest.filter((x) => !x.far), maybe = sure.length ? "" : `, maybe not ${inCountry(o.country)}`;
  const verb = f.kind === "manga" ? "read" : "watch", who = (sure.length ? sure : [...w.rest, ...w.names]).slice(0, 5), only = (text: string): Line => ({ text, who: [], end: "" });
  if (f.state === "none") return only(`${source(f.kind)} does not know this title.`);
  if (f.state === "key") return only("Films and series need a free TMDB key.");
  if (f.state === "late") return only("TMDB gave no answer for it. Search again later.");
  if (w.mine.length) return only("");
  if (!who.length) return only(f.kind === "anime" || f.kind === "manga" ? "AniList names no service for it." : `No service has it ${inCountry(o.country)} now.`);
  if (w.pay) return { text: `Nobody streams it ${inCountry(o.country)}. You can rent or buy it on`, who, end: "." };
  const any = SERVICES.some((s) => o.ticked.includes(s.id) && s.for === pageOf(f.kind) && s.in.includes(o.country));
  return any ? { text: "None of your services has it.", who, end: `${who.length > 1 ? " do" : " does"}${maybe}.` } : { text: `You can ${verb} it on`, who, end: `${maybe}.` };
}
/** What stands before name `i` of `n`: "A", ", B", " and C". */
export const joint = (i: number, n: number) => (!i ? "" : i === n - 1 ? " and " : ", ");

// ---- How far the user is ----

/** What comes after `p`: episode 1 at the start, null when all there is was seen. A film has none. */
export function nextOf(f: Pick<Found, "kind" | "count" | "seasons">, p?: At): At | null {
  if (f.kind === "movie") return null;
  const seasons = f.kind === "series" ? f.seasons.filter((s) => s.episodes > 0) : [];
  if (!p?.number) return { season: f.kind === "series" ? (seasons[0]?.n ?? 1) : 0, number: 1 };
  if (f.kind === "series") {
    const now = seasons.find((s) => s.n === p.season);
    if (!now || p.number < now.episodes) return seasons.length && !now ? null : { season: p.season || 1, number: p.number + 1 };
    const then = seasons.find((s) => s.n > p.season);
    return then ? { season: then.n, number: 1 } : null;
  }
  return f.count && p.number >= f.count ? null : { season: 0, number: p.number + 1 };
}
/** For a line under a cover. While nobody knows how many there are, it says where he is and never names one that may not exist. */
export function nextLine(kind: string, p: Place, f?: Found): string {
  if (!f) return p.number ? `${kind === "manga" ? "Read" : "Seen"}: ${atWords(kind, p)}` : "";
  const n = nextOf(f, p);
  return n ? `Next: ${atWords(kind, n)}` : "";
}
/** What comes before `a`, for the minus button. 0 is "none yet". */
export function before(f: Pick<Found, "kind" | "seasons">, a: At): At {
  if (a.number > 1) return { ...a, number: a.number - 1 };
  const old = f.kind === "series" ? f.seasons.filter((s) => s.n < a.season && s.episodes > 0).at(-1) : undefined;
  return old ? { season: old.n, number: old.episodes } : { ...a, number: 0 };
}
/** "episode 5", "season 2 episode 4", "chapter 12". */
export const atWords = (kind: string, a: At) => (kind === "manga" ? `chapter ${a.number}` : a.season > 0 ? `season ${a.season} episode ${a.number}` : `episode ${a.number}`);

// ---- The question after coming back ----

export type Asked = { title: string; kind: string; season: number; number: number; service: string; /** when it was opened, ms */ at: number; /** nothing comes after it */ last: boolean };
const MIN = 60_000, DAY = 24 * 60 * MIN;
/** Away long enough to have seen it, and not so long that it is forgotten. */
export function isDue(a: Asked | undefined, now: number): boolean {
  if (!a) return false;
  const away = now - a.at;
  return away >= (a.kind === "movie" ? 40 : a.kind === "manga" ? 3 : 5) * MIN && away < DAY;
}
export const question = (a: Asked) => (a.kind === "movie" ? `Watched ${a.title}?` : `${a.kind === "manga" ? "Read" : "Watched"} ${atWords(a.kind, a)}?`);
/** The saved question, or nothing when it is broken or a day old. */
export function askedFrom(text: string | null, now: number): Asked | undefined {
  let a: Asked;
  try { a = JSON.parse(text ?? "null"); } catch { return; }
  const n = (x: unknown) => typeof x === "number" && Number.isInteger(x) && x >= 0;
  if (!a || typeof a !== "object" || typeof a.title !== "string" || !a.title || !kindOf(a.kind) || typeof a.service !== "string" || !n(a.season) || !n(a.number) || !n(a.at)) return;
  if (a.kind !== "movie" && !a.number) return;
  return now - a.at < DAY && a.at <= now + MIN ? { ...a, last: a.last === true } : undefined;
}

// ---- Words ----

const plain = (s: string) => s.toLowerCase().normalize("NFKD").replace(/[^\p{L}\p{N}]/gu, "");
/** The source's own name and year, when the title in the list is not quite that: "Dune" may be the wrong Dune. */
export const alsoCalled = (f: Found) => (f.name && plain(f.name) !== plain(f.title.replace(/\s*\(\d{4}\)$/, "")) ? `${f.name}${f.year ? ` (${f.year})` : ""}` : "");
/** The place of a title, whatever its case or signs. */
export const placeOf = (all: Place[], title: string, kind: string) => all.find((p) => p.kind === kind && plain(p.title) === plain(title));
/** The small line of a search result: "2023 · Anime · 28 episodes". */
export function about(f: Found): string {
  const n = f.count, unit = f.kind === "manga" ? "chapter" : "episode";
  return [f.year || "", { movie: "Film", series: "Series", anime: "Anime", manga: "Manga" }[f.kind] ?? "", n ? `${n} ${unit}${n === 1 ? "" : "s"}` : ""].filter(Boolean).join(" · ");
}

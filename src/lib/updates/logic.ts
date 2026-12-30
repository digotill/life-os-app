// Pure rules of the page Updates. No Tauri or $lib imports, so node can test it (tests/updates-logic.test.mjs).
import type { Air, FeedLine, Find } from "./types";
import type { AiStory, CityWeather, Day, Edition, Hour, Photo, Story } from "./types";
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { partsOf, topic, TOPICS } from "./topics.ts";
// @ts-expect-error the same
import { COUNTRIES, FIRST_COUNTRIES, labelOf, landOf, partOf } from "./countries.ts";

const pad = (n: number) => String(n).padStart(2, "0");
const ymd = (d: Date) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}`;
const noon = (date: string) => new Date(`${date}T12:00:00`);
const say = (d: Date, o: Intl.DateTimeFormatOptions) => d.toLocaleDateString("en-GB", o);

// ---- The day ----

/** The day whose page is due: a new one starts at 05:00 on the clock, as in the engine, so a late night still reads the page of the
    day before. By the clock and not by hours that went by: in the night the clock changes those are not the same. */
export const pageDay = (now: Date) => ymd(new Date(now.getFullYear(), now.getMonth(), now.getDate() - (now.getHours() < 5 ? 1 : 0)));

/** "Wednesday 23 December". A date that cannot be read shows as it is. */
export const longDay = (date: string) => (isNaN(+noon(date)) ? date : say(noon(date), { weekday: "long", day: "numeric", month: "long" }));

/** Whether a page that comes in waits behind a button: only a newer one, and only while the user reads. When no source answered,
    the engine goes back to the page of the day before, and that one is shown at once. */
export const waitsFor = (shown: Edition | null | undefined, got: Edition, reading: boolean) => !!shown && got.date > shown.date && reading;

/** Whether today's page must be asked for: there is none yet, or it was cut off halfway, as when the window closed. The engine makes
    only what is missing, and nothing while it is still at it. `on` are the topics that are on: one that was turned on since is missing too. */
export function notDone(page: Edition | null | undefined, next: Edition | null, day: string, on: string[], countries?: string[]): boolean {
  const e = next ?? page;
  return !e || e.date < day || !!e.waiting?.length || !!lacks(e, on, countries).length;
}

/** What a page had before there were topics: such a file does not say which parts it made. */
const BEFORE = ["one", "world", "brazil", "uk", "ai"];
/** The parts of these topics that this page was never asked for. */
export const lacks = (e: Edition, on: string[], countries?: string[]): string[] => partsOf(on, countries).filter((p: string) => !(e.made ?? BEFORE).includes(p) && !has(e.waiting, p as PartId));

/** How an older page is named: "yesterday", or its day. */
export function oldName(date: string, now: Date): string {
  const days = Math.round((+noon(pageDay(now)) - +noon(date)) / 864e5);
  return days === 1 ? "yesterday" : longDay(date);
}

/** "08:05" from "08:05", "2026-12-22T08:05" or a full time with its own zone, which is shown in `zone`. "" for no time. */
export function clockOf(text: string, zone?: string): string {
  if (/T.*(Z|[+-]\d\d:?\d\d)$/.test(text) && !isNaN(Date.parse(text))) return timeIn(zone, new Date(text));
  const m = /(?:^|T| )(\d\d?):(\d\d)/.exec(text);
  return m ? `${pad(+m[1])}:${m[2]}` : "";
}

/** The time in a zone, "14:05"; "" for a zone that nobody knows. */
export function timeIn(zone: string | undefined, now: Date): string {
  try { return now.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit", timeZone: zone || undefined }); } catch { return ""; }
}

/** The state of the page in a few words, "" when there is nothing to say. */
export function stands(o: { on: boolean; page: Edition | null | undefined; day: string; now: Date; late: boolean; making: boolean; all: boolean }): string {
  if (!o.on) return "No topic is on.";
  if (o.page === undefined) return "";
  if (!o.page) return o.late ? "It comes when there is internet." : "Your first page is being made. It takes a few minutes.";
  if (o.page.date < o.day) return `From ${oldName(o.page.date, o.now)}. Today's page ${o.late ? "comes when there is internet" : "is being made"}.`;
  return o.making ? "More is being made." : o.all ? "That is all for today." : "";
}

// ---- The parts ----

export type PartId = "warning" | "one" | "weather" | "world" | "ai" | HomeId;
/** The part of a country: "brazil", "uk", else its two letters. */
export type HomeId = string & {};
/** The most a part shows. The engine keeps to it too. */
export const MOST = { world: 4, home: 5, ai: 5, topic: 5 } as const;
/** The stories of one of these lists. */
export const storiesOf = (e: Edition, id: string): Story[] => (id === "world" ? e.world : id === "brazil" ? e.brazil : id === "uk" ? e.uk : e.home?.find((h) => h.id === id)?.stories) ?? [];
const HOMES: string[] = COUNTRIES.map((c: { id: string }) => partOf(c.id));
const NAMES: Record<string, string> = {
  warning: "official warnings", one: "the one thing", weather: "the weather", world: "world news", ...Object.fromEntries(COUNTRIES.map((c: { id: string }) => [partOf(c.id), `news from ${landOf(c.id)}`])),
  ai: "AI news",
};
const has = (list: string[] | undefined, id: PartId) => !!list?.some((n) => n.toLowerCase() === id);

/** The page as it shows: no story of a topic the user wants less of, nothing twice, and never more than the limits.
    Only the chosen countries are there, in their order. When the big story is one of those, or the world had none, the next one of the news takes its place. */
export function trim(e: Edition, less: string[] = [], countries: string[] = FIRST_COUNTRIES): Edition {
  const seen = new Set<string>(), off = less.map((t) => t.toLowerCase());
  const first = (x: { id: string }) => !seen.has(x.id) && !!seen.add(x.id);
  const ok = (s: Story | undefined) => !!s && !(s.topic && off.includes(s.topic.toLowerCase())) && first(s);
  const some = <S extends Story>(l: S[] | undefined, n: number) => (l ?? []).filter(ok).slice(0, n);
  let one = ok(e.one) ? e.one : undefined; // first, so the big story does not stand in a list again
  const world = some(e.world, MOST.world + 1), home = countries.map((c) => ({ id: partOf(c) as string, stories: some(storiesOf(e, partOf(c)), MOST.home) }));
  if (!one && !has(e.waiting, "one")) one = world.shift() ?? home.find((h) => h.stories.length)?.stories.shift();
  const of = (id: string) => home.find((h) => h.id === id)?.stories ?? [];
  return { ...e, one, world: world.slice(0, MOST.world), brazil: of("brazil"), uk: of("uk"), home: home.filter((h) => h.id !== "brazil" && h.id !== "uk"), ai: some(e.ai, MOST.ai),
    topics: (e.topics ?? []).filter(first).map((t) => ({ id: t.id, stories: some(t.stories, MOST.topic) })) };
}

/** A part stands on the page when it has something, or while it is still being made. An empty one is not there. */
export function stateOf(e: Edition, id: PartId): "" | "wait" | "full" {
  const v = id === "weather" ? undefined : HOMES.includes(id) ? storiesOf(e, id) : e[id as keyof Edition];
  if (Array.isArray(v) ? v.length : v) return "full";
  return has(e.waiting, id) ? "wait" : "";
}

/** A topic of its own: "quiet" when it was looked at and nothing new was there. `coming`: it was turned on now, and the page is made for it. */
export function topicState(e: Edition, id: string, coming = false): "" | "wait" | "full" | "quiet" {
  const t = e.topics?.find((x) => x.id === id);
  return t ? (t.stories.length ? "full" : "quiet") : has(e.waiting, id as PartId) || coming ? "wait" : "";
}
const and = (n: string[]) => (n.length > 1 ? `${n.slice(0, -1).join(", ")} and ${n.at(-1)}` : n[0]);
/** "Not here today: AI news and world news. No answer from Sample Herald." "" when all came.
    `failed` has the names of parts, and after them the sources that did not answer. */
export function missing(e: Edition, countries: string[] = FIRST_COUNTRIES): string {
  const ids = Object.keys(NAMES) as PartId[], own = TOPICS.filter((t: { own?: true }) => t.own).map((t: { id: string }) => t.id);
  const parts = [...ids.filter((id) => has(e.failed, id) && (!HOMES.includes(id) || countries.map(partOf).includes(id)) && stateOf(e, id) !== "full").map((id) => NAMES[id]), ...own.filter((id: string) => has(e.failed, id as PartId) && !topicState(e, id)).map((id: string) => topic(id)!.name)];
  const sources = (e.failed ?? []).filter((n) => ![...ids, ...own].includes(n.toLowerCase()));
  return [parts.length ? `Not here today: ${and(parts)}.` : "", sources.length ? `No answer from ${and(sources)}.` : ""].filter(Boolean).join(" ");
}

/** A story and the words over it: the country, "World", "AI" or the topic. */
export type Pick = { s: Story | AiStory; by: string };
/** One card of the page: a topic with all its stories, the biggest first. */
export type Group = { id: string; name: string; picks: Pick[] };
/** A card for each topic, in his order. The news are the one thing and the world, and after them each country has a card of its own. `e` went through `trim`. */
export function groups(e: Edition, on: string[], countries: string[] = FIRST_COUNTRIES): Group[] {
  const card = (id: string, name: string, l: (Story | AiStory)[]): Group => ({ id, name, picks: l.map((s) => ({ s, by: s === e.one ? "The one thing today" : name })) });
  return on.flatMap((id) => {
    const name = topic(id)?.name ?? id;
    return id === "news" ? [card(id, name, [...(e.one ? [e.one] : []), ...e.world]), ...countries.map((c) => card(partOf(c), labelOf(c), storiesOf(e, partOf(c))))]
      : [card(id, name, id === "ai" ? e.ai : e.topics?.find((x) => x.id === id)?.stories ?? [])];
  });
}
/** The story on the card of a topic: the biggest one he did not read. All read: the first again. */
export const lead = (g: Group, read: string[]): Pick | undefined => g.picks.find((p) => !read.includes(p.s.id) && opens(p.s)) ?? g.picks[0];
/** "7 stories", "3 more", "All read". */
export function leftIn(g: Group, read: string[]): string {
  const all = g.picks.filter((p) => opens(p.s)), left = all.filter((p) => !read.includes(p.s.id)).length;
  return !all.length ? "" : !left ? "All read" : left === all.length ? `${left} ${left === 1 ? "story" : "stories"}` : `${left} more`;
}
/** The first of each list, then the second of each. */
const turns = <T>(lists: T[][]): T[] => Array.from({ length: Math.max(0, ...lists.map((l) => l.length)) }, (_, i) => lists.flatMap((l) => l.slice(i, i + 1))).flat();

/** The drawn view of a story whose picture is not there: the same one each time. */
export const spare = (id: string) => `/wall/scene-${["aurora", "hills", "waves"][[...id].reduce((n, c) => n + c.charCodeAt(0), 0) % 3]}.jpg`;
/** What stands under a photo that is not of the story: what it shows, and who made it. */
export const credit = (p: Photo) => `Photo: ${p.what}${p.by ? `, by ${p.by}` : ""}${p.licence ? ` (${p.licence})` : ""}`;

/** The page before anything of it is made: every card at once. */
export const blank = (date: string, on = ["news", "ai"], countries?: string[]): Edition => ({ date, madeAt: "", minutes: 0, world: [], brazil: [], uk: [], ai: [], topics: [], waiting: partsOf(on, countries), failed: [] });

/** A line of the app itself ("Nothing big happened") has no source and no topic: there is nothing more to open. */
export const opens = (s: Story) => !!(s.url || s.topic);

/** What is new in a story, as a mark and a sentence. The engine says "New since Monday: they agree to a pause"; the mark also stands on the closed line. */
export function newIn(isNew: string): { mark: string; text: string } {
  const m = /^(New since [^:.]{1,40}):\s*(.+)$/is.exec(isNew.trim());
  return m ? { mark: m[1], text: m[2][0].toUpperCase() + m[2].slice(1) } : { mark: "New since you read it", text: isNew.trim() };
}

/** The size step of the big sentence: a long one is set smaller. */
export const sizeOf = (line: string) => (line.length <= 80 ? "xl" : line.length <= 150 ? "l" : "m");

// ---- All that AI Search told about ----

/** The kinds that are there, for the switch over the list: pictures and video first. */
export const KINDS: [Find["kind"], string][] = [["art", "Pictures and video"], ["sound", "Voice and music"], ["space", "3D and worlds"], ["model", "Models"], ["more", "More"]];
/** The finds of a page, while the topic AI is on, without the ones that stand in its card. */
export function findsOf(e: Edition, on: string[]): Find[] {
  const there = new Set(e.ai.map((a) => a.url));
  return on.includes("ai") ? (e.finds ?? []).filter((f) => f.name && !there.has(f.url)) : [];
}
/** What a list that is not opened shows: the first of each kind in turn, so that no kind is hidden behind twenty others. */
export const someOf = (l: Find[], n: number): Find[] => turns(KINDS.map(([k]) => l.filter((f) => f.kind === k))).slice(0, n);

// ---- What airs, and his own feeds ----

/** The lines of his websites, while he follows one. */
export const linesOf = (e: Edition, feeds: string[]): FeedLine[] => (feeds.length ? e.feeds ?? [] : []);
/** "Episode 5 at 16:30", "Episodes 1 to 7 at 09:00", and "Episode 5, out since 16:30" once it is there. */
export function airs(a: Air, now: Date, zone?: string): string {
  const what = `Episode${/ to /.test(a.episode) ? "s" : ""} ${a.episode}`, at = clockOf(a.at, zone);
  return at ? (Date.parse(a.at) <= +now ? `${what}, out since ${at}` : `${what} at ${at}`) : what;
}
/** "20 min ago", "3 h ago", "yesterday", "Sunday 20 December". */
export function ago(at: string, now: Date): string {
  const min = Math.round((+now - Date.parse(at)) / 6e4), d = new Date(at);
  if (isNaN(min)) return "";
  if (min < 60) return min < 2 ? "now" : `${min} min ago`;
  const days = Math.round((+noon(ymd(now)) - +noon(ymd(d))) / 864e5);
  return min < 12 * 60 || days < 1 ? `${Math.round(min / 60)} h ago` : days === 1 ? "yesterday" : longDay(ymd(d));
}
/** The same under a cover, where there is little room: "16:30, ep. 5", "Out, ep. 5". */
export function airsShort(a: Air, now: Date, zone?: string): string {
  const at = clockOf(a.at, zone);
  return `${!at ? "" : Date.parse(a.at) <= +now ? "Out, " : `${at}, `}ep. ${a.episode}`;
}
export const siteOf = (url: string): string => { try { return new URL(url).host.replace(/^www\./, ""); } catch { return url; } };
const MOST_FEEDS = 20;
/** An address as he typed it, made whole, or what is wrong with it. The engine takes the same ones (rows.rs). */
export function feedOf(text: string, have: string[]): { url: string; wrong: string } {
  const bad = (wrong: string) => ({ url: "", wrong }), t = text.trim().replace(/^feed:(\/\/)?/i, "").replace(/^http:\/\//i, "https://");
  let u: URL;
  try { u = new URL(/^[a-z][a-z0-9+.-]*:/i.test(t) ? t : `https://${t}`); } catch { return bad("That is not an address. It looks like theverge.com"); }
  if (u.protocol !== "https:" || !u.host.includes(".") || u.port || u.username) return bad("That is not an address. It looks like theverge.com");
  if (have.includes(u.href)) return bad("That one is here already.");
  return have.length >= MOST_FEEDS ? bad(`${MOST_FEEDS} are the most. Remove one first.`) : { url: u.href, wrong: "" };
}

// ---- Things to press ----

/** Whether a model runs on the PC, in words, and how much of the card it takes. It never says "runs": nobody tried it there. */
export function fit(a: AiStory): { text: string; share?: number; ok: boolean } | undefined {
  if (a.cloud) return { text: "In the cloud, not on your PC", ok: false };
  if (a.sizeGb) {
    const card = a.cardGb ?? 16; // an older edition was made for 16 GB
    const n = Math.round(a.sizeGb * 10) / 10, ok = a.fits ?? n < card;
    return { text: ok ? `${n} of ${card} GB, should fit` : n > card ? `${n} GB, too big for ${card} GB` : `${n} of ${card} GB, not for your card`, share: Math.min(1, n / card), ok };
  }
  return a.fits === undefined ? undefined : { text: a.fits ? "Should fit on your PC" : "Not for your PC", ok: a.fits };
}

// ---- Weather ----

export type Sky = "sun" | "moon" | "part" | "late" | "cloud" | "rain" | "snow" | "storm" | "fog" | "wind";
/** The drawing for the engine's word or weather code. An unknown one is a cloud. */
export function skyOf(icon: string): Sky {
  const s = String(icon).toLowerCase(), n = /^\d+$/.test(s) ? +s : -1;
  if (n >= 0) return n === 0 ? "sun" : n <= 2 ? "part" : n === 3 ? "cloud" : n <= 48 ? "fog" : n <= 67 || (n >= 80 && n <= 82) ? "rain" : n <= 86 ? "snow" : "storm";
  if (/storm|thunder/.test(s)) return "storm";
  if (/snow|sleet|ice/.test(s)) return "snow";
  if (/rain|drizzle|shower/.test(s)) return "rain";
  if (/fog|mist|haz/.test(s)) return "fog";
  if (/part|few|some/.test(s)) return /night/.test(s) ? "late" : "part";
  if (/moon|night/.test(s)) return "moon";
  if (/sun|clear/.test(s)) return "sun";
  return /wind/.test(s) ? "wind" : "cloud";
}

/** The next 12 hours from now on. A saved answer that is old loses the hours that are over. */
export function hoursLeft(w: CityWeather, now: Date): Hour[] {
  let from = "";
  try { from = now.toLocaleString("sv-SE", { timeZone: w.zone || undefined }).slice(0, 13).replace(" ", "T"); } catch { /* an unknown zone: every hour counts */ }
  const dated = (h: Hour) => /^\d{4}-\d\d-\d\dT\d\d/.test(h.at) && !/(Z|[+-]\d\d:?\d\d)$/.test(h.at);
  const over = (h: Hour) => (dated(h) ? !!from && h.at.slice(0, 13) < from : /T/.test(h.at) && Date.parse(h.at) < now.getTime() - 36e5);
  return (w.hours ?? []).filter((h) => !over(h)).slice(0, 12);
}

/** From this chance on, an hour is marked as rain. */
export const WET = 50;
/** The hours with rain as runs: `[first, last]`. */
export function wetRuns(hours: Hour[]): [number, number][] {
  const out: [number, number][] = [];
  hours.forEach((h, i) => { if (h.rain < WET) return; const l = out.at(-1); if (l && l[1] === i - 1) l[1] = i; else out.push([i, i]); });
  return out;
}

/** The points of the temperature line in a `w` by `h` box. A day that hardly changes stays flat: the scale spans 6 degrees at least. */
export function points(hours: Hour[], w: number, h: number): [number, number][] {
  const t = hours.map((x) => x.t), lo = Math.min(...t), hi = Math.max(...t), span = Math.max(6, hi - lo), base = (lo + hi - span) / 2;
  return t.map((v, i) => [t.length > 1 ? (i / (t.length - 1)) * w : w / 2, h - ((v - base) / span) * h]);
}

/** A soft line through every point that never goes over the highest or under the lowest one beside it. */
export function curve(p: [number, number][]): string {
  if (!p.length) return "";
  const f = (n: number) => Math.round(n * 10) / 10;
  const d = p.slice(1).map(([x, y], i) => (y - p[i][1]) / (x - p[i][0])); // the slope of each piece
  const m = p.map((_, i) => (i === 0 ? d[0] ?? 0 : i === p.length - 1 ? d[i - 1] : d[i - 1] * d[i] <= 0 ? 0 : (2 * d[i - 1] * d[i]) / (d[i - 1] + d[i])));
  return `M${f(p[0][0])} ${f(p[0][1])}` + p.slice(1).map(([x, y], i) => {
    const [a, b] = p[i], k = (x - a) / 3;
    return `C${f(a + k)} ${f(b + m[i] * k)} ${f(x - k)} ${f(y - m[i + 1] * k)} ${f(x)} ${f(y)}`;
  }).join("");
}

/** The chart in words, for who cannot see it. */
export function chartSays(hours: Hour[]): string {
  if (!hours.length) return "";
  const t = hours.map((h) => Math.round(h.t)), wet = wetRuns(hours).map(([a, b]) => (a === b ? `at ${clockOf(hours[a].at)}` : `from ${clockOf(hours[a].at)} to ${clockOf(hours[b].at)}`));
  return `The next ${hours.length} hours: ${Math.min(...t)} to ${Math.max(...t)} degrees, ${wet.length ? `rain ${wet.join(" and ")}` : "no rain"}.`;
}

/** "Today 3° to 9°, tomorrow 1° to 7°." from the days that are not over. */
export function daysLine(w: CityWeather, now: Date): string {
  const today = todayIn(w.zone, now), left = daysLeft(w, now, 2), deg = (n: number) => `${Math.round(n)}°`;
  const text = left.map((d) => `${d.date === today ? "today" : +noon(d.date) - +noon(today) < 1.5 * 864e5 ? "tomorrow" : say(noon(d.date), { weekday: "long" })} ${deg(d.min)} to ${deg(d.max)}`).join(", ");
  return text && `${text[0].toUpperCase()}${text.slice(1)}`;
}

/** The day it is in a zone; this computer's day for a zone that nobody knows. */
export function todayIn(zone: string | undefined, now: Date): string {
  try { return now.toLocaleDateString("sv-SE", { timeZone: zone || undefined }); } catch { return ymd(now); }
}
/** The days that are not over, today first. */
export const daysLeft = (w: CityWeather, now: Date, most = 7): Day[] => (w.days ?? []).filter((d) => d.date >= todayIn(w.zone, now)).slice(0, most);
/** Each day as a bar from its lowest to its highest degree, on one scale for all: `top` and `size` in parts of the height. */
export function ranges(days: Day[]): { top: number; size: number }[] {
  const hi = Math.max(...days.map((d) => d.max)), lo = Math.min(...days.map((d) => d.min)), span = Math.max(6, hi - lo);
  return days.map((d) => { const size = Math.min(1, Math.max(0.08, (d.max - d.min) / span)); return { top: Math.min(1 - size, (hi - d.max) / span), size }; });
}
/** One day in words, for who cannot see the bars. */
export const daySays = (d: Day) => `${say(noon(d.date), { weekday: "long" })}: ${skyWord(d.icon)}, ${Math.round(d.min)} to ${Math.round(d.max)} degrees${d.rain == null ? "" : `, chance of rain ${Math.round(d.rain)}%`}`;
const skyWord = (icon: string) => ({ sun: "sun", moon: "clear", part: "some clouds", late: "some clouds", cloud: "clouds", rain: "rain", snow: "snow", storm: "storm", fog: "fog", wind: "wind" })[skyOf(icon)];

/** "Mon", for the row of the next days. */
export const dayName = (date: string) => say(noon(date), { weekday: "short" });

/** Two names for one city: "são paulo" and "São Paulo". */
export const sameCity = (a: string, b: string) => a.trim().toLowerCase() === b.trim().toLowerCase();

/** Whether "I am here now" can move this city to the front. The engine takes the first city in Windows' time zone, and a UK one before Lisbon,
    so only a city with the very same zone as the first one can take its place. */
export const canBeHere = (w: CityWeather, first?: CityWeather) => !w.here && !!first?.here && first.zone === w.zone;

/** What stands in place of the sentence when the saved weather is old: "Dry until 16:00" was said for another hour. "" while it is new. */
export function oldSky(w: CityWeather, now: Date): string {
  const at = Date.parse(w.at);
  if (isNaN(at) || now.getTime() - at < 4 * 36e5) return "";
  const day = Math.round((+noon(ymd(now)) - +noon(ymd(new Date(at)))) / 864e5);
  return `This is from ${day === 0 ? "" : day === 1 ? "yesterday, " : `${longDay(ymd(new Date(at)))}, `}${timeIn("", new Date(at))}.`;
}
/** The temperature to show: the saved one, or for an old answer what it said about this hour. */
export const nowDegrees = (w: CityWeather, now: Date): number => Math.round((oldSky(w, now) ? hoursLeft(w, now)[0]?.t : undefined) ?? w.now);

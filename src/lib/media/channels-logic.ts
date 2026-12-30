// Pure helpers for the YouTube channels and playlists on Watch. No Tauri or $lib imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { bytes, clock, ytLink, type Prog } from "./lib-logic.ts";

export type Mark = "" | "short" | "live" | "stream" | "long" | "kept";
export type Vid = {
  id: string; title: string; /** `2026-12-20 15:00` in UTC, or empty */ at: string; secs: number; mark: Mark;
  /** its key in progress.md */ rel: string; art: string;
  /** on this computer */ state: "wait" | "here" | "failed" | "gone"; why: string; path: string; size: number;
  /** when it goes to the bin, in seconds since 1970; 0 for one that stays */ leaves: number;
};
export type Source = { id: string; /** `others`: videos of channels he follows no more */ kind: "channel" | "playlist" | "others"; name: string; first: number; most: number; why: string; videos: Vid[] };
export type View = { sources: Source[]; others: Vid[]; here: boolean; checked: number; note: string; used: number; room: number };
export type Look = { id: string; kind: "channel" | "playlist"; name: string; count: number; size: number; room: number; had: boolean };
/** What comes now: `id` is empty when nothing does. */
export type Going = { note: string; id: string; link: boolean; title: string; pct: number; speed: string; eta: string; stamp: number };
type Seen = Record<string, Prog>;

/** What a pasted link is, or what is wrong with it. `both` is a video that is open in a playlist. The app checks it again. */
export function linkKind(pasted: string): { kind: "video" | "channel" | "playlist" | "both" | ""; list: string; problem: string } {
  const problem = ytLink(pasted);
  if (problem) return { kind: "", list: "", problem };
  const u = new URL(pasted.trim()), first = u.pathname.split("/")[1] ?? "", id = u.searchParams.get("list") ?? "";
  const list = /^(PL|UU|FL|OLAK5uy_)[\w-]+$/.test(id) ? `https://www.youtube.com/playlist?list=${id}` : "";
  if (first === "playlist") return { kind: "playlist", list: pasted.trim(), problem: "" };
  if (first.startsWith("@") || ["channel", "c", "user"].includes(first)) return { kind: "channel", list: "", problem: "" };
  return { kind: list && (first === "watch" || u.hostname === "youtu.be") ? "both" : "video", list, problem: "" };
}

/** The link the window "Add a video" or "Add a channel or playlist" works with, or why the pasted one belongs to the other window. */
export function linkFor(pasted: string, what: "video" | "channel"): { link: string; problem: string } {
  const k = linkKind(pasted), link = pasted.trim();
  if (k.problem) return { link: "", problem: k.problem };
  if (what === "video") return k.kind === "video" || k.kind === "both" ? { link, problem: "" } : { link: "", problem: "This is the link of a channel or playlist. One video at a time, please." };
  return k.kind === "video" ? { link: "", problem: "This is the link of one video. Press Add, then Video." } : { link: k.kind === "both" ? k.list : link, problem: "" };
}

const day = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
const between = (a: Date, b: Date) => Math.round((day(b) - day(a)) / 864e5);
/** `2026-12-20 15:00` in UTC as a time here. The shape is checked: a browser makes the year 2000 out of an empty one. */
const atOf = (at: string) => new Date(/^\d{4}-\d\d-\d\d \d\d:\d\d$/.test(at) ? `${at.replace(" ", "T")}:00Z` : NaN);

/** `Today`, `Yesterday`, `4 days ago`, `20 Dec` or `20 Dec 2024`; empty without a date. */
export function ago(at: string, now = new Date()) {
  const d = atOf(at);
  if (isNaN(d.getTime())) return "";
  const n = between(d, now);
  if (n <= 0) return "Today";
  if (n === 1) return "Yesterday";
  if (n < 7) return `${n} days ago`;
  return d.toLocaleDateString("en-GB", { day: "numeric", month: "short", ...(d.getFullYear() === now.getFullYear() ? {} : { year: "numeric" }) });
}

/** When a watched video goes by itself. */
export function leaving(at: number, now = new Date()) {
  if (!at) return "";
  const n = between(now, new Date(at * 1000));
  return n <= 0 ? "Goes today" : n === 1 ? "Goes tomorrow" : `Goes in ${n} days`;
}

const KINDS: Record<Mark, string> = { "": "", kept: "", short: "Short", live: "Live, or not started yet", stream: "Recording of a live stream", long: "Longer than 3 hours" };

/** The date and what is special about a video. Its length is on the picture. */
export const facts = (v: Vid, now = new Date()) => [ago(v.at, now), KINDS[v.mark]].filter(Boolean).join(" · ");

/** Where a video stands, for its line. `live` is what comes now. */
export function standing(v: Vid, seen: Seen, live: Going | undefined, now = new Date()) {
  const p = seen[v.rel];
  if (live?.id === v.id && !live.link) return live.pct > 0 ? `Downloading · ${Math.floor(live.pct)}%${live.eta ? ` · ${live.eta} left` : ""}` : "Downloading";
  if (v.state === "wait") return "Waiting to download";
  if (v.state === "failed") return v.why || "It did not come.";
  const said = p?.done ? "Watched" : p && p.pos >= 5 ? `Stopped at ${clock(p.pos)}` : "";
  return [said, v.state === "here" ? leaving(v.leaves, now) || (v.mark === "kept" ? "Kept" : "") : ""].filter(Boolean).join(" · ");
}

/** The tiles: what he follows, and one for the videos that are left of channels he follows no more. */
export const tilesOf = (view: View): Source[] => view.others.length ? [...view.sources, { id: "others", kind: "others", name: "Other videos", first: 0, most: 0, why: "", videos: view.others }] : view.sources;

/** What is new of one channel: here or on its way, and not watched.
    A computer that downloads nothing has no such videos, so there it is the newest few. */
export function newOf(s: Source, seen: Seen, here: boolean) {
  const left = s.videos.filter((v) => !seen[v.rel]?.done);
  const mine = left.filter((v) => v.state === "here" || (v.state === "wait" && v.mark === ""));
  return mine.length || here ? mine : left.filter((v) => v.mark === "" || v.mark === "kept").slice(0, Math.max(1, s.first));
}

export type New = Vid & { of: string; from: string };
/** "New from your channels", newest first. */
export function fresh(view: View, seen: Seen, most = 60): New[] {
  const out = new Map<string, New>();
  for (const s of view.sources.filter((s) => s.kind === "channel")) {
    for (const v of newOf(s, seen, view.here)) if (!out.has(v.id)) out.set(v.id, { ...v, of: s.id, from: s.name });
  }
  return [...out.values()].sort((a, b) => b.at.localeCompare(a.at)).slice(0, most);
}

export const many = (n: number, one: string) => `${n} ${one}${n === 1 ? "" : "s"}`;
export const watchedOf = (s: Source, seen: Seen) => s.videos.filter((v) => seen[v.rel]?.done).length;
/** The line under the name of a channel or playlist. */
export function tileNote(s: Source, seen: Seen, here: boolean) {
  if (s.why) return s.why;
  if (!s.videos.length) return s.kind === "channel" ? "Not checked yet" : "No videos";
  if (s.kind === "playlist") return `${watchedOf(s, seen)} of ${s.videos.length} watched`;
  if (s.kind === "others") return many(s.videos.length, "video");
  const n = newOf(s, seen, here).length;
  return n ? `${n} to watch` : "Nothing new";
}

/** What a playlist would bring, before he says yes. */
export function offerOf(l: Look) {
  const size = `${many(l.count, "video")}, about ${bytes(l.size)}`;
  return l.size > l.room ? { size, warn: l.room > 0 ? `Only about ${bytes(l.room)} fits. The first ones come, until it is full.` : "There is no room for more videos now." } : { size, warn: "" };
}

/** The last check, as a time today and a day before that. */
export function checkedAt(at: number, now = new Date()) {
  if (!at) return "Not checked yet";
  const d = new Date(at * 1000);
  const time = d.toLocaleTimeString("en-GB", { hour: "2-digit", minute: "2-digit" });
  return `Last check ${between(d, now) <= 0 ? time : `${ago(d.toISOString().slice(0, 16).replace("T", " "), now).toLowerCase()}, ${time}`}`;
}

const asFile = (v: Vid) => ({ name: v.title, sub: "", rel: v.rel, path: v.path, size: v.size, mtime: 0, kind: "mp4", bad: "", art: v.art });
/** Every video of a channel or playlist that is on this computer, once, the newest first. */
export function hereOf(view: View | undefined) {
  const all = new Map([...(view?.sources ?? []).flatMap((s) => s.videos), ...(view?.others ?? [])].filter((v) => v.state === "here").map((v) => [v.id, v]));
  return [...all.values()].sort((a, b) => b.at.localeCompare(a.at)).map(asFile);
}

/** What the player gets. */
export const playable = (v: Vid, sub = "") => ({ name: v.title, sub, path: v.path, rel: v.rel });
/** Begun and not finished videos for the banner: one by one for a channel, the whole list for a playlist. */
export function begun(view: View | undefined, seen: Seen) {
  const has = (v: Vid) => !seen[v.rel]?.done && (seen[v.rel]?.pos ?? 0) >= 5 && v.state === "here";
  return (view?.sources ?? []).flatMap((s) => {
    if (s.kind === "channel") return s.videos.filter(has).map((v) => ({ name: v.title, items: [asFile(v)], kind: "" }));
    return s.videos.some(has) ? [{ name: s.name, items: s.videos.filter((v) => v.state === "here").map(asFile), kind: "" }] : [];
  });
}

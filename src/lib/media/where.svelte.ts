// What the app knows of a title on a service: who has it, how far the user is, and what it opened last. services.rs asks the web and saves it.
// Every part reads the same store, so a title that is known once stands at once everywhere.
import { invoke } from "@tauri-apps/api/core";
import { prefs } from "$lib/prefs.svelte";
import { ymd } from "$lib/plan-logic";
import { offerBack } from "$lib/undo.svelte";
import { onPhone } from "$lib/phone";
import { slug } from "./cover-logic";
import { coverSave, has } from "./covers.svelte";
import { list, add, done } from "./api";
import { add as toHistory } from "./history-api";
import { planAs } from "./foryou-logic";
import { askedFrom, atWords, countryOf, kindOf, nextLine, nextOf, placeOf, serviceOf, isInfo, type Asked, type At, type Found, type Place, type Way } from "./where-logic";

export type Hits = { rows: Found[]; key: boolean; problem: string };

export const country = () => countryOf(prefs.country, Intl.DateTimeFormat().resolvedOptions().timeZone);

// ---- Who has a title ----

type Known = { found?: Found; problem: string; busy: boolean };
const known = $state<Record<string, Known>>({});
const keyOf = (title: string, kind: string) => `${kind} ${title.toLowerCase()}`;
/** What is known now; nothing while the saved answer is still read. */
export const knownOf = (title: string, kind: string): Known | undefined => known[keyOf(title, kind)];

/** Reads the saved answer, then asks for a newer one. services.rs goes to the web only when the saved one is old. */
export async function look(title: string, kind: string, id?: string) {
  const k = keyOf(title, kind);
  if (known[k]?.busy) return;
  known[k] = { found: known[k]?.found, problem: "", busy: true };
  const mine = known[k];
  if (!mine.found) mine.found = (await invoke<Found | null>("services_saved", { title, kind }).catch(() => null)) ?? undefined;
  try { mine.found = await invoke<Found>("services_find", { title, kind, id: id ?? null }); }
  catch (e) { mine.problem = String(e); }
  mine.busy = false;
}
/** After a new key: everything is asked again. */
export const forget = () => { for (const k of Object.keys(known)) delete known[k]; };

/** The title shown in its own panel (TitlePage.svelte); `link` is where to look it up, or its trailer. */
export const titlePage = $state<{ open: { title: string; kind: string; link: string } | null }>({ open: null });

export const search = (text: string, page: "watch" | "read") => invoke<Hits>("services_search", { text, page });
export const picture = (id: string) => invoke<string>("services_picture", { id });

// ---- How far the user is ----

export const places = $state<{ all: Place[]; ready: boolean }>({ all: [], ready: false });
export async function loadPlaces() {
  try { places.all = await invoke<Place[]>("services_places"); places.ready = true; } catch { return; /* the page works without it */ }
  // How many episodes each has, from the saved answers only: "Next" needs it. An answer that is asked for now is newer.
  for (const p of places.all) if (!knownOf(p.title, p.kind)) {
    const found = await invoke<Found | null>("services_saved", { title: p.title, kind: p.kind }).catch(() => null), k = keyOf(p.title, p.kind);
    if (found && !known[k]) known[k] = { found, problem: "", busy: false };
  }
}
/** Saves the last episode or chapter the user has seen. Throws what went wrong. */
export async function setPlace(title: string, kind: string, at: At, service: string) {
  await invoke("services_place_set", { title, kind, season: at.season, number: at.number, service, date: ymd(new Date()) });
  await loadPlaces();
}
/** For a line under a cover: "Next: episode 5", "Seen: episode 4" while the number of episodes is not known, or nothing. */
export function nextWords(title: string, kind: string): string {
  const k = kindOf(kind), p = k && placeOf(places.all, title, k);
  return p ? nextLine(k, p, (knownOf(title, k) ?? knownOf(p.title, k))?.found) : "";
}

// ---- Opening, and the question after it ----

const ASKED = "watchon.asked";
export const after = $state<{ asked: Asked | undefined }>({ asked: askedFrom(localStorage.getItem(ASKED), Date.now()) });
function keep(a: Asked | undefined) {
  after.asked = a;
  if (a) localStorage.setItem(ASKED, JSON.stringify(a)); else localStorage.removeItem(ASKED);
}
export const drop = () => keep(undefined);

/** Opens a service in the browser, or in its app on the phone. The list is asked once more right before. */
export async function openWay(w: Way, f: Found, next: At | null) {
  if (serviceOf(w.url)?.id !== w.id) throw "This link is not on the list of services.";
  await invoke("open_link", { url: w.url }); // straight from the press: a phone opens nothing later than that
  const kind = kindOf(f.kind);
  if (!kind || (kind !== "movie" && !next)) return;
  keep({ title: f.title, kind, season: next?.season ?? 0, number: next?.number ?? 0, service: w.id, at: Date.now(), last: kind === "movie" || (f.ended && !!next && !nextOf(f, next)) });
}
export async function openInfo(url: string) { if (isInfo(url)) await invoke("open_link", { url }); }

/** "Yes": the place is saved. The last episode, or a film, also goes to what was watched or read. */
export async function yes(a: Asked) {
  const old = placeOf(places.all, a.title, a.kind);
  if (a.kind !== "movie") await setPlace(a.title, a.kind, a, a.service);
  if (a.last) {
    const { file } = planAs(a.kind), s = slug(a.title), today = ymd(new Date());
    const mine = (await list(file)).find((e) => slug(e.title) === s && ["To watch", "To read"].includes(e.section));
    if (mine) await done(file, mine, today);
    else await toHistory(file === "watch" ? "watched" : "read", { title: a.title, tag: a.kind, rating: 0, date: today, note: "" });
  }
  drop();
  window.dispatchEvent(new Event("focus")); // the lists on the page read their files again
  if (!a.last) offerBack(a.kind === "manga" ? "Read" : "Watched", atWords(a.kind, a), () => setPlace(a.title, a.kind, old ?? { season: 0, number: 0 }, old?.service ?? ""));
}

/** Puts a found title on the plan, with its own picture; `show` is the one already on screen. Its id is noted, so a "Dune" stays the right "Dune". */
export async function plan(f: Found, show = "") {
  const { file, tag } = planAs(f.kind);
  await add(file, f.name, tag);
  look(f.name, f.kind, f.id);
  if (f.art && !onPhone() && !has(f.name, false)) coverSave(f.name, false, f.art, "", show);
  window.dispatchEvent(new Event("focus")); // the plan reads its file again
}

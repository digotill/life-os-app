// What the page Updates knows, kept while the window is open: a second visit is full at once.
// Every command answers from a saved file, so nothing here waits for the internet. The engine says "updates-changed" when a part is ready.
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { onPhone } from "$lib/phone";
import { loadPrefs, prefs, setPref } from "$lib/prefs.svelte";
import { offerBack } from "$lib/undo.svelte";
import { newest } from "$lib/newest";
import { lacks, notDone, pageDay, sameCity, waitsFor } from "./logic";
import { flip } from "./topics";
import { flipCountry } from "./countries";
import type { CityWeather, Edition } from "./types";

const READ = "updates.read";
function seen(): string[] { try { return JSON.parse(localStorage.getItem(READ) ?? "[]"); } catch { return []; } }

export const up = $state({
  day: pageDay(new Date()), // the day whose page is due: the window can stay open for days
  /** `undefined` until the file is read, `null` when no page was ever made. */
  page: undefined as Edition | null | undefined,
  next: null as Edition | null, // today's page, made while an older one is being read
  more: {} as Record<string, string[]>, // the four more lines of a story, not there until they are read
  read: seen(), // the stories he opened
  kept: {} as Record<string, string>, // the notes made of stories: their files, "" while one is written
  less: [] as string[], // topics hidden here, before the engine's next page leaves them out
  weather: undefined as CityWeather[] | undefined,
  cities: [] as string[],
  late: false, // today's page does not come: most of the time there is no internet
  looking: false, // the weather of a city is on its way
  asked: false, // "Try again" was pressed: once is enough, the engine asks a silent source once an hour at most
  problem: "",
});

/** On a paired phone the page is read: the laptop makes it and keeps the cities, and its door says no to those two (link/table.rs). */
export const canMake = () => !onPhone();
const fail = (e: unknown) => { up.problem = String(e); };
const fresh = (e: Edition | null | undefined) => !!e && e.date >= up.day;

// ---- The page of the day ----

let asked = 0; // when today's page was asked for
let reading = () => false; // the page says whether the user is in the middle of it

/** An older page stays while a story of it is open; today's comes when that is shut. */
function take(e: Edition | null) {
  const now = up.page;
  if (!e) { up.page ??= null; return; }
  if (JSON.stringify(e) === JSON.stringify(now)) return;
  if (waitsFor(now, e, reading())) up.next = e;
  else { up.page = e; up.next = null; }
  if (fresh(e)) up.late = false;
}
const asks = newest(); // the parts come fast one after the other: an older answer must not take the newest part off the page
let unread = ""; // why the page could not be read: it goes when a later look reads it
const read = () => {
  const last = asks();
  return invoke<Edition | null>("updates_today", { opened: true }).then((e) => { if (!last()) return; if (unread && up.problem === unread) up.problem = ""; unread = ""; take(e); }, (e) => { up.page ??= null; fail(e); unread = up.problem; });
};

/** Starts today's page behind the scenes. */
export async function make() {
  asked = Date.now(); // a phone only looks for it: the laptop makes it
  if (!canMake()) return;
  up.late = !navigator.onLine;
  try { await invoke("updates_make"); } catch { up.late = !fresh(up.page); } // no internet is no error: the last page stays
}
export function tryAgain() { up.asked = true; make(); }

// ---- The topics ----

/** The parts that were turned on and that this page never had: they are made now, and their places wait. */
export const coming = () => (up.page && fresh(up.page) && !up.late && canMake() ? lacks(up.page, prefs.topics, prefs.newsCountries) : []);
/** Saves the topics that are on, in their order. The page has them at once, or a second press would not know of the first; one that is new is made now, without the rest. */
export async function setTopics(on: string[]) {
  up.problem = "";
  const more = on.some((t) => !prefs.topics.includes(t));
  try { await Promise.all([setPref("likes", prefs.likes), setPref("topics", on)]); } catch (e) { return fail(e); }
  if (more && notDone(up.page, up.next, up.day, prefs.topics, prefs.newsCountries)) make();
}
export const follow = (id: string) => setTopics(flip(prefs.topics, id));
/** Puts a country's news on the page or takes it off. A new one is made now, without the rest. */
export async function followCountry(id: string) {
  const on = flipCountry(prefs.newsCountries, id);
  if (on === prefs.newsCountries) return;
  up.problem = "";
  try { await setPref("newsCountries", on); } catch (e) { return fail(e); }
  if (on.includes(id) && notDone(up.page, up.next, up.day, prefs.topics, prefs.newsCountries)) make();
}
/** Saves his feeds. Their lines come onto the page of today at once. */
export async function setFeeds(on: string[]) { await setPref("feeds", on); if (on.length) await make(); }
export function showNext() {
  if (!up.next) return;
  Object.assign(up, { page: up.next, next: null });
}

// ---- Weather and cities ----

const looks = newest();
const sky = () => {
  const last = looks();
  return invoke<CityWeather[]>("updates_weather").then((w) => { if (last()) up.weather = w ?? []; }, () => { up.weather ??= []; }).then(seek);
};
const towns = () => invoke<string[]>("updates_cities").then((c) => { up.cities = c ?? []; }, () => {});
let seeking: ReturnType<typeof setTimeout> | undefined;
/** The weather of a new city comes a moment later, with the event. Its place waits for it 20 seconds, then it says that there is none: at once without internet. */
function seek() {
  const missing = up.cities.some((c) => !up.weather?.some((w) => sameCity(w.name, c)));
  if (!missing) { clearTimeout(seeking); seeking = undefined; up.looking = false; }
  else if (!navigator.onLine) up.looking = false;
  else if (!seeking) { up.looking = true; seeking = setTimeout(() => { up.looking = false; }, 20_000); }
}
/** Saves the cities, the first is where the user is. Gives back what the engine kept. */
export async function setCities(names: string[]): Promise<string[]> {
  const old = up.cities;
  up.problem = "";
  up.cities = names; // at once
  clearTimeout(seeking); seeking = undefined;
  try { await invoke("updates_set_cities", { names, was: old }); } catch (e) { up.cities = old; throw e; }
  await Promise.all([towns(), loadPrefs()]); // the first one is the town of the whole app
  await sky();
  return up.cities;
}
export const cityFirst = (name: string) => setCities([name, ...up.cities.filter((c) => !sameCity(c, name))]).catch(fail);
export async function cityAway(name: string) {
  const old = [...up.cities];
  await setCities(old.filter((c) => !sameCity(c, name))).then(() => offerBack("Removed", name, () => setCities(old)), fail);
}

/** Reads all, asks for today's page when there is none, and listens until the returned function is called. */
export function watch(busy: () => boolean): () => void {
  reading = busy;
  up.problem = ""; // of another visit
  let gone = false;
  read().then(() => { if (!gone && notDone(up.page, up.next, up.day, prefs.topics, prefs.newsCountries)) make(); });
  towns().then(sky);
  // The events, and a look now and then while something is being made: a phone does not hear every event.
  const waits = () => !!up.page?.waiting?.length || !!up.next?.waiting?.length || !!coming().length || (!fresh(up.page) && !up.next);
  const turn = () => { // a new morning while the window is open
    const day = pageDay(new Date());
    if (day === up.day) return;
    up.day = day; up.asked = false;
    if (!fresh(up.page) && !up.next) make();
  };
  turn();
  const timer = setInterval(() => {
    turn();
    if (document.hidden || !waits() || Date.now() - asked > 15 * 6e4) return;
    if (asked && !fresh(up.page) && Date.now() - asked > 5 * 6e4) up.late = true;
    read();
  }, 5000);
  const again = () => { turn(); read(); sky(); };
  const back = () => { again(); if (!fresh(up.page) && !up.next) make(); }; // the internet is there again
  window.addEventListener("focus", again);
  window.addEventListener("online", back);
  const win = getCurrentWindow(), off = [win.listen("updates-changed", read), win.listen("updates-weather", sky)];
  return () => { gone = true; reading = () => false; clearInterval(timer); window.removeEventListener("focus", again); window.removeEventListener("online", back); off.forEach((o) => o.then((f) => f(), () => {})); };
}

// ---- One story ----

/** The four more lines of a story. */
async function moreOf(id: string) {
  if (up.more[id]?.length) return;
  try { up.more[id] = (await invoke<string[]>("updates_more", { id })) ?? []; } catch { up.more[id] = []; }
}
/** A story is opened: its lines are read, and it has its tick. */
export function openStory(id: string) {
  moreOf(id);
  if (up.read.includes(id)) return;
  up.read = [...up.read, id].slice(-120);
  try { localStorage.setItem(READ, JSON.stringify(up.read)); } catch { /* the tick is gone with the window */ }
}
/** After a restart nothing is known of it here: the same story gives its old note again (`keep` in updates/mod.rs). */
export async function keep(id: string) {
  if (id in up.kept) return;
  up.problem = "";
  up.kept[id] = "";
  try { up.kept[id] = await invoke<string>("updates_keep", { id }); } catch (e) { delete up.kept[id]; fail(e); }
}

/** Hides a topic for 30 days. Undo shows it again. */
export function lessOf(topic: string) {
  if (up.less.includes(topic)) return;
  up.problem = "";
  up.less.push(topic);
  const back = () => { up.less = up.less.filter((t) => t !== topic); };
  const sent = invoke("updates_less", { topic }).catch((e) => { back(); fail(e); });
  offerBack("Less about", topic, async () => {
    await sent;
    await invoke("updates_less", { topic, back: true });
    back();
    await read();
  });
}

// ---- Links ----

export const openLink = (url: string) => { up.problem = ""; if (/^https?:\/\//i.test(url)) invoke("open_link", { url }).catch(fail); };

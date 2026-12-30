// Settings that shape the app itself: hidden pages, Today cards, your name, the look and feel. They live in settings.json
// (the file Settings already shows) and are cached here so the first paint is right.
import { invoke } from "@tauri-apps/api/core";
import { townOf, strings, textSize, speedOf, menuOf, blurOf, hexMap, flags, withPending } from "$lib/prefs-logic";
import { everyOf, minutesOf, outOf } from "$lib/idle/idle-logic";
import { fontOf } from "$lib/look/font-logic";
import { backgroundOf, clearOf, edgesOf, glassOf, tunesOf } from "$lib/look/wall-logic";
import { modelOf, voiceOf } from "$lib/mind/more-logic";
import { hiddenNow } from "$lib/moved";
import { saving } from "$lib/run";
import { SWITCHES } from "$lib/nav";
import { cardsOf } from "$lib/ui/cards-logic";
import { countriesOf } from "$lib/updates/countries";
import { onPhone } from "$lib/phone";
import { likesOf, topicsOf, withGithub } from "$lib/updates/topics";
import type { Marked } from "$lib/overview/morning-logic";

type Raw = Record<string, unknown>;
const KEY = "prefs";
const markedOf = (v: unknown) => { const m = v as Marked | null | undefined; return m && typeof m.title === "string" && typeof m.date === "string" ? m : null; };

function parse(s: Raw) {
  return { hidden: hiddenNow(strings(s.hidden_pages), SWITCHES), away: hiddenNow(strings(s.pages_away), SWITCHES), cards: cardsOf(s), calOff: strings(s.calendars_hidden), noPlace: strings(s.map_no_place), kindsOff: strings(s.calendar_kinds_hidden), calColors: hexMap(s.calendar_colors), name: typeof s.user_name === "string" ? s.user_name.trim() : "", glass: s.glass === true, size: textSize(s.text_size),
    background: backgroundOf(s.background), menu: menuOf(s.menu), speed: speedOf(s.anim_speed), sounds: s.sounds !== false, musicLately: s.music_lately !== false, calScroll: s.calendar_scroll !== false, eveningAt: typeof s.evening_at === "string" ? s.evening_at : "22:30", eveningDone: Number(s.evening_done) || 0, phonePhotos: s.phone_photos === true, alarmLoud: s.alarm_loud !== false, alarmAwake: s.alarm_awake !== false, autocorrect: s.autocorrect !== false, claude: s.dictation_claude === true, live: s.dictation_live === true, slash: s.dictation_commands !== false, jarvis: s.jarvis_claude === true, model: modelOf(s), voice: voiceOf(s.jarvis_voice), picks: s.foryou_claude !== false, topics: topicsOf(s.updates_topics), likes: likesOf(s.news_likes), newsCountries: countriesOf(s.news_countries), feeds: strings(s.rss_feeds), backupDir: typeof s.backup_dir === "string" ? s.backup_dir : "", makeFolders: strings(s.make_folders), updatesAuto: s.updates_auto === true, playtime: s.playtime === true, town: townOf(s), countdown: markedOf(s.countdown), says: flags(s.pill_says), pillBlur: blurOf(s.pill_blur), idle: s.idle !== false, idleMinutes: minutesOf(s.idle_minutes), idleEvery: everyOf(s.idle_every), idleOut: outOf(s.idle_out), font: fontOf(s.font), wordGlow: s.word_glow !== false, glassKind: glassOf(s.glass_kind), glassClear: clearOf(s.glass_clear), wallEdges: edgesOf(s.wall_edges), wallTune: tunesOf(s.wall_tune), wallOwn: typeof s.wall_own === "string" ? s.wall_own : "", services: strings(s.services), mediaOff: strings(s.media_off), country: typeof s.services_country === "string" ? s.services_country : "auto", jarvisCalendar: s.jarvis_calendar === true, jarvisPicture: s.jarvis_picture === true, jarvisMemory: s.jarvis_memory === true, jarvisNow: s.jarvis_now === true, jarvisPlan: s.jarvis_plan === true, position: s.position === true, leave: s.say_leave !== false, brainShut: strings(s.brain_shut), brainFolders: strings(s.brain_folders), shopClaude: s.shopping_claude !== false, saved: Object.keys(s) };
}

export const prefs = $state(parse((() => { try { return JSON.parse(localStorage.getItem(KEY) ?? "{}") ?? {}; } catch { return {}; } })()));

const FILE: Record<keyof typeof prefs, string> = { hidden: "hidden_pages", away: "pages_away", cards: "cards", calOff: "calendars_hidden", noPlace: "map_no_place", kindsOff: "calendar_kinds_hidden", calColors: "calendar_colors", name: "user_name", glass: "glass", size: "text_size", background: "background", menu: "menu", speed: "anim_speed", sounds: "sounds", musicLately: "music_lately", calScroll: "calendar_scroll", eveningAt: "evening_at", eveningDone: "evening_done", phonePhotos: "phone_photos", alarmLoud: "alarm_loud", alarmAwake: "alarm_awake", autocorrect: "autocorrect", claude: "dictation_claude", live: "dictation_live", slash: "dictation_commands", jarvis: "jarvis_claude", model: "jarvis_model", voice: "jarvis_voice", picks: "foryou_claude", topics: "updates_topics", likes: "news_likes", newsCountries: "news_countries", feeds: "rss_feeds", backupDir: "backup_dir", makeFolders: "make_folders", updatesAuto: "updates_auto", playtime: "playtime", town: "weather_town", countdown: "countdown", says: "pill_says", pillBlur: "pill_blur", idle: "idle", idleMinutes: "idle_minutes", idleEvery: "idle_every", idleOut: "idle_out", font: "font", wordGlow: "word_glow", glassKind: "glass_kind", glassClear: "glass_clear", wallEdges: "wall_edges", wallTune: "wall_tune", wallOwn: "wall_own", services: "services", mediaOff: "media_off", country: "services_country", jarvisCalendar: "jarvis_calendar", jarvisPicture: "jarvis_picture", jarvisMemory: "jarvis_memory", jarvisNow: "jarvis_now", jarvisPlan: "jarvis_plan", position: "position", leave: "say_leave", brainShut: "brain_shut", brainFolders: "brain_folders", shopClaude: "shopping_claude", saved: "" };

// Changes on their way to the file, by its own key. They go one after the other, so the last one of a kind is what stays.
const pending = new Map<string, { v: unknown }>();
let line: Promise<unknown> = Promise.resolve();
let turn = 0;
/** The file as it was read or saved last, or its copy from the last start. A list goes out with what it was, so that settings.rs keeps what came in since. */
let seen: Raw = (() => { try { return JSON.parse(localStorage.getItem(KEY) ?? "{}") ?? {}; } catch { return {}; } })();
const LISTS = ["calColors", "says", "cards", "wallTune"];

function apply(file: Raw) {
  seen = file;
  const s = withPending(file, pending);
  Object.assign(prefs, parse(s));
  localStorage.setItem(KEY, JSON.stringify(s));
}

/** Reads settings.json again, so a hand edit shows up. */
export async function loadPrefs() {
  try {
    const at = turn;
    const s = await invoke<Raw>("settings_get");
    if (at !== turn) return; // a change since then brings the whole file along
    apply(s);
    if (typeof s.anim_speed === "number") await setPref("speed", prefs.speed); // an old file: write the name once
    // topics chosen before there was GitHub: it comes on once, and the words of `likes` say that it did
    if (Array.isArray(s.updates_topics) && s.news_likes === undefined && !onPhone()) { await setPref("likes", prefs.likes); await setPref("topics", withGithub(prefs.topics)); }
  } catch {
    // Keep the cached values: the window works without the file.
  }
}

/** Saves one setting, and shows it at once. Throws the file error so the page can say it. */
export async function setPref<K extends Exclude<keyof typeof prefs, "saved">>(k: K, v: (typeof prefs)[K]) {
  const key = FILE[k], mine = { v }, list = Array.isArray(v);
  const was = list || LISTS.includes(k) ? (pending.get(key)?.v ?? seen[key] ?? (list ? [] : {})) : undefined;
  turn++;
  pending.set(key, mine);
  prefs[k] = v;
  const sent = saving(line.then(() => invoke<Raw>("settings_set", { key, value: v, was })));
  line = sent.catch(() => {});
  const newest = () => pending.get(key) === mine && pending.delete(key);
  try {
    const s = await sent;
    newest();
    apply(s);
  } catch (e) {
    if (newest()) prefs[k] = parse(withPending(seen, pending))[k]; // what the file has: the one before may not be saved either
    throw e;
  }
}

loadPrefs();
window.addEventListener("focus", loadPrefs);

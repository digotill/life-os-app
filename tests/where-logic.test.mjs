import { test } from "node:test";
import assert from "node:assert/strict";
import { SERVICES, kindOf, countryOf, offered, serviceOf, isInfo, waysTo, lineOf, joint, nextLine, nextOf, before, atWords, isDue, question, askedFrom, alsoCalled, placeOf, about } from "../src/lib/media/where-logic.ts";
import { COUNTRIES, isCountry } from "../src/lib/updates/countries.ts";

const l = (service, url = "", more = {}) => ({ service, url, how: "", country: "", lang: "", note: "", ...more });
const f = (more = {}) => ({ id: "anilist:901", title: "The Lantern Road", kind: "anime", name: "The Lantern Road", state: "", year: 2023, count: 12, ended: true, seasons: [], links: [], others: [], episodes: [], page: "", art: "", at: 1, ...more });
const CR = "https://www.crunchyroll.com/the-lantern-road", NF = "https://www.netflix.com/title/901";
const gb = (ticked = [], more = {}) => ({ country: "gb", ticked, ...more });
const ids = (w) => w.map((x) => x.id);

test("the list holds only https addresses that lead back to their own service", () => {
  assert.equal(new Set(SERVICES.map((s) => s.id)).size, SERVICES.length);
  for (const s of SERVICES) for (const u of [s.home, s.search && s.search + "a%20b"].filter(Boolean)) assert.equal(serviceOf(u)?.id, s.id, u);
  for (const s of SERVICES) assert.ok(s.in.length && s.in.every(isCountry) && s.hosts.every((h) => /^[a-z0-9.-]+(\/[a-z/]+\/)?$/.test(h)), s.id);
});

test("a link off the list is never opened", () => {
  for (const u of ["http://www.netflix.com/title/1", "https://www.netflix.com.evil.example/", "https://evil.example/?www.netflix.com", "https://www.netflix.com@evil.example/", "https://me:x@www.netflix.com/", "https://www.netflix.com:8443/",
    "javascript:alert(1)", "file:///C:/x.exe", "//www.netflix.com/", "https://www.amazon.co.uk/dp/B0", "https://www.amazon.co.uk/gp/video/../../dp/B0", "https://www.bbc.co.uk/news", "https://www.youtube.com/watch?v=x", "", null, undefined, 4, {}, `https://www.netflix.com/${"a".repeat(900)}`])
    assert.equal(serviceOf(u), undefined, String(u));
  assert.ok(isInfo("https://anilist.co/anime/1") && isInfo("https://www.themoviedb.org/tv/1/watch") && !isInfo("http://anilist.co/anime/1") && !isInfo("https://anilist.co.evil.example/") && !isInfo(undefined));
});

test("the clock says the country until one is picked", () => {
  assert.deepEqual(["America/Sao_Paulo", "America/Manaus", "Brazil/East", "Europe/London", "America/New_York", "Europe/Lisbon", "Asia/Tokyo", ""].map((z) => countryOf("auto", z)), ["br", "br", "br", "gb", "us", "pt", "gb", "gb"]);
  assert.deepEqual([countryOf("de", "Europe/London"), countryOf("xx", "Europe/Dublin")], ["de", "ie"]);
  assert.equal(countryOf("gb", "America/Sao_Paulo"), "gb");
  assert.equal(countryOf("br", "Europe/London"), "br");
});

test("Settings offers what is in the country, the free ones first", () => {
  for (const { id: c } of COUNTRIES) for (const p of ["watch", "read"]) {
    const free = offered(p, c).map((s) => s.free);
    assert.deepEqual(free, [...free].sort((a, b) => b - a), `${p} ${c}`);
  }
  assert.ok(ids(offered("watch", "gb")).includes("iplayer") && !ids(offered("watch", "br")).includes("iplayer") && ids(offered("watch", "br")).includes("globoplay"));
  assert.deepEqual(COUNTRIES.filter((c) => ids(offered("watch", c.id)).includes("joyn")).map((c) => c.id), ["de"], "a service of one country");
  assert.ok(ids(offered("read", "gb")).includes("mangaplus") && !ids(offered("read", "gb")).includes("netflix"));
});

test("a ticked service comes first, the others behind it", () => {
  const t = f({ links: [l("netflix", NF), l("crunchyroll", CR)] });
  const w = waysTo(t, gb(["netflix"]));
  assert.deepEqual([ids(w.mine), ids(w.rest)], [["netflix"], ["crunchyroll"]]);
  assert.deepEqual(ids(waysTo(t, gb(["netflix", "crunchyroll"])).mine), ["crunchyroll", "netflix"], "the order of the list");
  assert.deepEqual(ids(waysTo(t, gb(["netflix", "crunchyroll"], { last: "netflix" })).mine), ["netflix", "crunchyroll"], "the one used last");
  assert.deepEqual(ids(waysTo(t, gb(["disney"])).mine), []);
});

test("the nearest link wins: the episode, the title, a search, the front page", () => {
  const t = f({ links: [l("disney"), l("netflix"), l("hidive", "https://www.hidive.com/tv/x"), l("crunchyroll", CR)], episodes: [{ n: 5, service: "crunchyroll", url: `${CR}/5` }, { n: 6, service: "crunchyroll", url: "https://pirate.example/6" }] });
  const all = ["disney", "netflix", "hidive", "crunchyroll"];
  assert.deepEqual(waysTo(t, gb(all, { next: { season: 0, number: 5 } })).mine.map((w) => [w.id, w.to]), [["crunchyroll", "episode"], ["hidive", "title"], ["netflix", "search"], ["disney", "front"]]);
  assert.equal(waysTo(t, gb(all, { next: { season: 0, number: 5 } })).mine[0].url, `${CR}/5`);
  assert.equal(waysTo(t, gb(["crunchyroll"], { next: { season: 0, number: 6 } })).mine[0].url, CR, "a bad episode link gives the title");
  assert.equal(waysTo(t, gb(["netflix"])).mine[0].url, "https://www.netflix.com/search?q=The%20Lantern%20Road");
  assert.equal(waysTo(f({ links: [l("netflix", "https://evil.example/")] }), gb(["netflix"])).mine[0].to, "search", "a link to another place is not used");
  for (const w of waysTo(f({ name: "A&b=c #1/../", links: all.map((s) => l(s)) }), gb(all)).mine) assert.equal(serviceOf(w.url)?.id, w.id, w.url);
});

test("the country decides who counts", () => {
  const t = f({ kind: "series", links: [l("netflix", "", { how: "sub", country: "gb" }), l("globoplay", "", { how: "sub", country: "br" })], others: [{ name: "Sky Go", how: "sub", country: "gb" }] });
  assert.deepEqual(ids(waysTo(t, gb()).rest), ["netflix"]);
  assert.deepEqual([ids(waysTo(t, { country: "br", ticked: [] }).rest), waysTo(t, { country: "br", ticked: [] }).names], [["globoplay"], []]);
  const m = f({ kind: "manga", links: [l("viz", "https://www.viz.com/x"), l("mangaplus", "https://mangaplus.shueisha.co.jp/titles/2", { lang: "pt" })] });
  assert.deepEqual([ids(waysTo(m, gb()).rest), ids(waysTo(m, { country: "br", ticked: [] }).rest)], [["viz"], ["mangaplus"]]);
});

test("no ads comes before ads, and a shop counts only when nobody streams it", () => {
  const s = (service, how) => l(service, "", { how, country: "gb" });
  const t = f({ kind: "movie", links: [s("pluto", "ads"), s("mubi", "sub"), s("apple", "buy"), s("apple", "rent")] });
  assert.deepEqual(ids(waysTo(t, gb(["pluto", "mubi", "apple"])).mine), ["mubi", "pluto"]);
  const shop = waysTo(f({ kind: "movie", links: [s("apple", "rent")], others: [{ name: "Sky Store", how: "buy", country: "gb" }] }), gb(["apple"]));
  assert.deepEqual([ids(shop.mine), shop.mine[0].note, shop.pay, shop.names], [["apple"], "To rent", true, ["Sky Store"]]);
});

test("the line names who has it when the ticked services do not", () => {
  const say = (t, o) => { const x = lineOf(t, waysTo(t, o), o), n = x.who.map((w) => w.name ?? w); return `${x.text}${n.length ? " " : ""}${n.map((w, i) => joint(i, n.length) + w).join("")}${x.end}`; };
  const t = f({ links: [l("netflix", NF), l("crunchyroll", CR)], others: [{ name: "Bilibili TV", how: "", country: "" }] });
  assert.equal(say(t, gb(["disney"])), "None of your services has it. Crunchyroll and Netflix do.", "a name from another country only counts when it is all there is");
  const hulu = { name: "Hulu", how: "", country: "" };
  assert.equal(say(f({ others: [hulu] }), gb(["disney"])), "None of your services has it. Hulu does, maybe not in the UK.");
  assert.equal(say(f({ others: [hulu, { ...hulu, name: "iQ" }] }), { country: "br", ticked: [] }), "You can watch it on Hulu and iQ, maybe not in Brazil.");
  assert.equal(say(f({ kind: "movie", links: [l("netflix", "", { country: "gb", how: "sub" })], others: [{ name: "Sky Go", how: "sub", country: "gb" }] }), gb(["disney"])), "None of your services has it. Netflix and Sky Go do.");
  assert.equal(say(f({ links: [l("netflix", NF), l("hbo")] }), gb(["disney"])), "None of your services has it. Netflix does.");
  assert.equal(waysTo(f({ links: [l("hbo", "", { note: "Dub" })] }), gb(["hbo"])).mine[0].note, "Maybe not in the UK", "named with a link for another country");
  const dub = (...n) => waysTo(f({ links: n.map((note) => l("netflix", NF, { note })) }), gb(["netflix"])).mine[0].note;
  assert.deepEqual([dub("Dub"), dub("Dub", "Sub")], ["Dub", ""], "a note counts when it is true for all of it");
  assert.equal(say(f({ links: [l("netflix", NF)] }), gb(["disney"])), "None of your services has it. Netflix does.");
  assert.equal(say(t, gb([])), "You can watch it on Crunchyroll and Netflix.");
  assert.equal(say(t, gb(["mangaplus"])), "You can watch it on Crunchyroll and Netflix.", "a reading service is none for a film");
  assert.equal(say(t, gb(["netflix"])), "");
  assert.equal(say(f(), gb(["netflix"])), "AniList names no service for it.");
  assert.equal(say(f({ kind: "movie" }), { country: "br", ticked: [] }), "No service has it in Brazil now.");
  assert.equal(say(f({ kind: "movie", others: [{ name: "Sky Store", how: "rent", country: "gb" }] }), gb([])), "Nobody streams it in the UK. You can rent or buy it on Sky Store.");
  assert.equal(say(f({ state: "none" }), gb([])), "AniList does not know this title.");
  assert.equal(say(f({ state: "key", kind: "movie" }), gb([])), "Films and series need a free TMDB key.");
  assert.equal(say(f({ state: "late", kind: "movie" }), gb(["netflix"])), "TMDB gave no answer for it. Search again later.", "never that no service has it");
});

test("the next episode goes over to the next season and stops at the end", () => {
  const s = f({ kind: "series", seasons: [{ n: 1, episodes: 8 }, { n: 2, episodes: 6 }, { n: 3, episodes: 0 }] }), at = (season, number) => ({ season, number });
  assert.deepEqual(nextOf(s), at(1, 1));
  assert.deepEqual([nextOf(s, at(1, 7)), nextOf(s, at(1, 8)), nextOf(s, at(2, 6)), nextOf(s, at(9, 1))], [at(1, 8), at(2, 1), null, null]);
  assert.deepEqual(nextOf(f({ kind: "series" }), at(4, 9)), at(4, 10), "no seasons known: just one more");
  assert.deepEqual([nextOf(f()), nextOf(f(), at(0, 11)), nextOf(f(), at(0, 12)), nextOf(f({ count: 0 }), at(0, 400))], [at(0, 1), at(0, 12), null, at(0, 401)]);
  assert.equal(nextOf(f({ kind: "movie" })), null);
  assert.deepEqual([before(s, at(2, 1)), before(s, at(1, 1)), before(f(), at(0, 5))], [at(1, 8), at(1, 0), at(0, 4)]);
  assert.deepEqual([atWords("series", at(2, 4)), atWords("anime", at(0, 5)), atWords("manga", at(0, 12))], ["season 2 episode 4", "episode 5", "chapter 12"]);
});

test("the question waits until it can have been seen, and is gone after a day", () => {
  const min = 60_000, a = { title: "The Lantern Road", kind: "anime", season: 0, number: 5, service: "crunchyroll", at: 1_000_000, last: false };
  assert.deepEqual([4, 5, 60, 24 * 60].map((m) => isDue(a, a.at + m * min)), [false, true, true, false]);
  assert.deepEqual([isDue({ ...a, kind: "movie" }, a.at + 20 * min), isDue({ ...a, kind: "manga" }, a.at + 3 * min), isDue(undefined, 1)], [false, true, false]);
  assert.deepEqual([question(a), question({ ...a, kind: "manga", number: 12 }), question({ ...a, kind: "series", season: 2 }), question({ ...a, kind: "movie", title: "Dune" })], ["Watched episode 5?", "Read chapter 12?", "Watched season 2 episode 5?", "Watched Dune?"]);
  assert.deepEqual(askedFrom(JSON.stringify(a), a.at + min), a);
  for (const bad of [null, "", "{", "4", "[]", "null", JSON.stringify({ ...a, title: "" }), JSON.stringify({ ...a, kind: "game" }), JSON.stringify({ ...a, number: 0 }), JSON.stringify({ ...a, number: "5" }), JSON.stringify({ ...a, at: 9e15 })]) assert.equal(askedFrom(bad, a.at + min), undefined, String(bad));
  assert.equal(askedFrom(JSON.stringify(a), a.at + 25 * 60 * min), undefined);
});

test("small words: kinds, other names, places", () => {
  assert.deepEqual(["show", "series", "movie", "anime", "manga", "comic", "book", "", "game"].map(kindOf), ["series", "series", "movie", "anime", "manga", "", "", "", ""]);
  assert.equal(alsoCalled(f({ title: "Lantern road", name: "The Lantern Road" })), "The Lantern Road (2023)");
  assert.equal(alsoCalled(f({ title: "the lantern-road (2023)" })), "");
  assert.equal(placeOf([{ title: "THE LANTERN ROAD!", kind: "anime", number: 4 }], "The Lantern Road", "anime")?.number, 4);
  assert.equal(placeOf([{ title: "The Lantern Road", kind: "manga", number: 4 }], "The Lantern Road", "anime"), undefined);
  assert.deepEqual([about(f()), about(f({ kind: "movie", count: 0 })), about(f({ kind: "manga", count: 1, year: 0 }))], ["2023 · Anime · 12 episodes", "2023 · Film", "Manga · 1 chapter"]);
});

test("the line under a cover never names an episode that may not exist", () => {
  const p = { title: "Tiny Show", kind: "series", season: 1, number: 8, service: "", date: "" };
  assert.equal(nextLine("series", p), "Seen: season 1 episode 8");
  assert.equal(nextLine("series", p, { kind: "series", count: 8, seasons: [{ n: 1, episodes: 8 }] }), "");
  assert.equal(nextLine("series", p, { kind: "series", count: 9, seasons: [{ n: 1, episodes: 9 }] }), "Next: season 1 episode 9");
  assert.equal(nextLine("manga", { ...p, kind: "manga", season: 0 }), "Read: chapter 8");
});

// Playlists: a song by its name finds its file, and a pasted link is what it is. Run: npm test.
import { test } from "node:test";
import assert from "node:assert/strict";
import { coversOf, fileOf, findOwn, indexOf, linkKind, placesFor, sameArtist, titleKey, trackOf, hasWords, isLiked, linesOf } from "../src/lib/media/playlist-logic.ts";

const song = (title, artist = "") => ({ path: `${artist}/${title}.mp3`, title, artist });
const own = indexOf([
  { name: "Harbour", by: "Ana Maré", cover: "h.jpg", songs: [song("Low Tide"), song("Two Boats", "Ana Maré, Bo")] },
  { name: "Harbour Live", by: "Ana Maré", cover: "l.jpg", songs: [song("Low Tide"), song("Low Tide (Live)")] },
  { name: "Other songs", by: "", cover: "", songs: [song("The Small Hours - Orbit"), song("99")] },
]);
const t = (title, artist = "", album = "") => ({ title, artist, album, link: "" });
const path = (...a) => fileOf(t(...a), own);

test("a song finds its file whatever a service wrote behind its title", () => {
  for (const title of ["Low Tide", "low tide (Official Video)", "Low Tide [Remastered 2011]", "Low Tide - 2011 Remaster", "Low Tide feat. Bo", "LOW TIDE (feat. Bo)"]) assert.equal(path(title, "Ana Mare")?.album, "Harbour", title);
  assert.equal(path("Low Tide (Live)", "Ana Maré")?.title, "Low Tide (Live)", "live is another song");
  assert.equal(path("Low Tide (Remix)", "Ana Maré"), undefined);
  assert.equal(path("Low Tide", "Somebody Else"), undefined, "the same name by another is another song");
  assert.equal(path("Low Tide", "Ana Maré", "Harbour Live")?.album, "Harbour Live");
  assert.equal(path("Two Boats", "Bo & Ana Maré")?.title, "Two Boats");
  assert.equal(path("Orbit", "Small Hours")?.path, "/The Small Hours - Orbit.mp3", "a file without tags has both in its name");
  assert.equal(path("99")?.title, "99");
  assert.equal(path("(Official)")?.title, undefined);
});

test("titles in other letters are not all the same", () => {
  assert.notEqual(titleKey("夜に駆ける"), titleKey("怪物"));
  assert.notEqual(titleKey("!!!"), titleKey("???"));
  assert.equal(sameArtist("", "Ana"), true);
});

test("each of your songs finds itself again", () => {
  for (const s of own.all) assert.equal(fileOf(trackOf(s), own)?.path, s.path, s.title);
});

test("a picture has four covers or one, and the search takes every word", () => {
  const c = (...l) => l.map((cover) => cover && { cover });
  assert.deepEqual([coversOf(c("a", "b", undefined, "a", "c", "d", "e")), coversOf(c("a", "b")), coversOf(c("", undefined))], [["a", "b", "c", "d"], ["a"], []]);
  assert.deepEqual(findOwn(own.all, "mare boats").map((s) => s.title), ["Two Boats"]);
  assert.deepEqual([findOwn(own.all, " ").length, findOwn(own.all, "low", 1).length], [0, 1]);
});

test("the heart finds its playlist and its song, whatever a service wrote behind the title", () => {
  assert.deepEqual([isLiked({ name: "liked songs " }), isLiked({ name: "Liked" })], [true, false]);
  const songs = [{ title: "Low Tide (Official Video)", artist: "Ana Lima" }, { title: "Low Tide", artist: "Kilo" }];
  assert.deepEqual(linesOf(songs, { title: "Low Tide", artist: "Ana Lima" }), [songs[0]]);
  assert.ok(hasWords("tide LIMA", "Low Tide", "Ana Líma") && !hasWords("tide kilo", "Low Tide"));
});

test("only a YouTube playlist can be read", () => {
  assert.deepEqual(["https://music.youtube.com/playlist?list=PL1&si=x", "https://www.youtube.com/playlist?list=PL1", "https://open.spotify.com/playlist/1", "spotify:playlist:1", "https://music.youtube.com/watch?v=a&list=PL1", "https://youtube.com.evil.example/playlist?list=1", "Morning run", ""].map(linkKind),
    ["youtube", "youtube", "spotify", "spotify", "other", "other", "", ""]);
  assert.ok(placesFor(t("A & B", "C")).every((p) => p.url.startsWith("https://") && p.url.includes("C%20A%20%26%20B")));
  assert.equal(placesFor({ ...t("A"), link: "https://open.spotify.com/track/1" })[0].label, "Listen on Spotify");
});

test("a song with another name is found under both, and playlists keep its own", () => {
  const own = indexOf([{ name: "Harbour", by: "Ana Lima", cover: "", songs: [{ path: "1", title: "Night one", was: "Track 1", artist: "Ana Lima" }, { path: "2", title: "Track 2", artist: "Ana Lima" }] }]);
  for (const title of ["Night one", "Track 1"]) assert.equal(fileOf({ title, artist: "Ana Lima", album: "", link: "" }, own)?.path, "1");
  assert.equal(trackOf(own.all[0]).title, "Track 1");
  assert.equal(fileOf(trackOf(own.all[0]), own).path, "1");
});

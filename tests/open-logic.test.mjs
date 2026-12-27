import { test } from "node:test";
import assert from "node:assert/strict";
import { videoId, searchLink } from "../src/lib/media/foryou-logic.ts";

test("only a YouTube video link gives a video to play in the app", () => {
  assert.equal(videoId("https://www.youtube.com/watch?v=p15JWZsi3Ao"), "p15JWZsi3Ao");
  assert.equal(videoId("https://youtu.be/p15JWZsi3Ao?t=3"), "p15JWZsi3Ao");
  for (const link of ["https://www.youtube.com/results?search_query=x", "https://anilist.co/anime/1", "https://www.youtube.com/watch?v=p15JWZsi3Aoxx", ""]) assert.equal(videoId(link), "", link);
});

test("a title with no link of its own is looked for where its kind lives", () => {
  assert.equal(searchLink("Tom & Jerry", "movie"), "https://www.youtube.com/results?search_query=Tom+%26+Jerry+film+trailer");
  assert.equal(searchLink("Hades", "game"), "https://store.steampowered.com/search/?term=Hades");
  assert.equal(searchLink("Berserk", "manga"), "https://anilist.co/search/manga?search=Berserk");
  assert.equal(searchLink("Berserk", "read"), "https://anilist.co/search/manga?search=Berserk");
  assert.equal(searchLink("Saga", "comic"), "https://en.wikipedia.org/w/index.php?search=Saga+comic");
  // a search of the whole web would show copies nobody paid for
  for (const kind of ["movie", "show", "anime", "manga", "comic", "read", "watch", "game"]) assert.doesNotMatch(searchLink("X", kind), /google|bing|duckduckgo/, kind);
});

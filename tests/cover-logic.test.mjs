import { test } from "node:test";
import assert from "node:assert/strict";
import { slug, clean, query, inOrder, misfit, restFor, keptAs, keptBefore, lies, placeIn } from "../src/lib/media/cover-logic.ts";

test("a title becomes one slug wherever it is shown", () => {
  assert.equal(slug("Cyberpunk: Edgerunners"), "cyberpunk-edgerunners");
  assert.equal(slug("  Dune — Part Two "), "dune-part-two");
  assert.equal(slug("Pokémon"), "pokémon");
  assert.equal(slug("進撃の巨人"), "進撃の巨人");
  assert.equal(slug("../etc/passwd"), "etc-passwd");
  assert.equal(slug("!!!"), "");
  assert.ok([...slug("a ".repeat(60))].length <= 80 && !slug("a ".repeat(60)).endsWith("-"));
});

test("a file name is searched as its title", () => {
  assert.equal(clean("Heat.1995.1080p.BluRay.x264-GRP"), "Heat 1995");
  assert.equal(clean("[Group] Psycho-Pass (BD 1080p) [ABCD]"), "Psycho-Pass");
  assert.equal(clean("Mr. Robot"), "Mr. Robot");
  assert.equal(clean("4K"), "4K");
  assert.equal(clean("Dune: Part Two (2024)"), "Dune: Part Two (2024)");
});

test("search words name the kind and the shape", () => {
  assert.equal(query("Cyberpunk Edgerunners", "anime", true), "Cyberpunk Edgerunners anime 16:9 wallpaper");
  assert.equal(query("Roblox", "game", true), "Roblox game 16:9 wallpaper");
  assert.equal(query("Dune", "movie", false), "Dune movie poster");
  assert.equal(query("Berserk", "manga", false), "Berserk manga poster");
  assert.equal(query("Hades", "", false), "Hades poster");
  assert.equal(query("Hades", "", true), "Hades 16:9 wallpaper");
});

test("the title itself comes first, then the web as it gave them; with typed words the web comes first", () => {
  const hit = (full, w, h, sure = false) => ({ full, w, h, sure });
  const open = [hit("poster", 600, 900, true), hit("wide", 616, 353, true), hit("cover", 0, 0, true), hit("other", 600, 900)];
  const web = [hit("square", 800, 800), hit("tall", 1000, 1500), hit("poster", 600, 900)];
  const names = (wide, typed) => inOrder(open, web, wide, typed).map((h) => h.full).join(" ");
  assert.equal(names(false, false), "poster cover square tall wide other");
  assert.equal(names(true, false), "wide square tall poster cover other");
  assert.equal(names(false, true), "square tall poster wide cover other");
  assert.deepEqual(inOrder([], [], true, false), []);
});

test("pictures closest to the shape come first", () => {
  assert.equal(misfit(1920, 1080, true), 0);
  assert.ok(misfit(1000, 1500, false) < misfit(1920, 1080, false));
  assert.ok(misfit(1280, 720, true) < misfit(800, 800, true));
  assert.equal(misfit(0, 0, true), 9);
});

test("a title is asked again after a source's rest, and not in circles", () => {
  const rest = "AniList needs a short rest. Try again in a minute. You can paste a picture or a link with Ctrl+V.";
  assert.ok(restFor(rest, 1) > 60_000 && restFor(new Error(rest), 4) > 60_000);
  assert.equal(restFor(rest, 5), 0);
  assert.equal(restFor("No answer from AniList. Look at your internet.", 1), 0);
});

test("the place is found in the name of a trip, and nothing else leaves", () => {
  for (const [name, place] of [["Lisbon", "Lisbon"], ["Lisbon long weekend", "Lisbon"], ["Kyoto in spring", "Kyoto"], ["Trip to New York with Sam", "New York"], ["Weekend in Porto", "Porto"], ["Mum's birthday in Rio de Janeiro", "Rio de Janeiro"],
    ["Mexico City 2027", "Mexico City"], ["Isle of Wight", "Isle of Wight"], ["São Paulo, Christmas", "São Paulo"], ["The Lake District road trip", "Lake District"], ["New Year in Edinburgh", "Edinburgh"], ["Big Sur", "Big Sur"], ["Palm Springs", "Palm Springs"],
    ["Rome city break for two", "Rome"], ["Summer holiday", ""], ["Weekend at Jo's", "Jo's"], ["", ""],
    ["Two weeks in Japan", "Japan"], ["Girls trip to Porto", "Porto"], ["Ski week in the Alps", "Alps"], ["Lisbon weekend in the sun", "Lisbon"], ["Kyoto in spring", "Kyoto"]]) assert.equal(placeIn(name), place, name);
});

test("a trip and a recipe keep their picture under their file, a wide one", () => {
  assert.equal(slug(keptAs("place", "trips/Lisbon long weekend.md")), "lisbon-long-weekend-my-trip");
  assert.equal(slug(keptBefore("trips/Lisbon long weekend.md")), "lisbon-long-weekend-trip", "the one from before v17 is still found");
  assert.equal(slug(keptAs("recipe", "Pancakes")), "pancakes-recipe");
  assert.ok(lies("place") && lies("recipe") && !lies("movie") && !lies(""));
  assert.equal(query("Lisbon long weekend", "place", true), "Lisbon travel photo");
  assert.equal(query("Pancakes", "recipe", true), "Pancakes food photo");
});

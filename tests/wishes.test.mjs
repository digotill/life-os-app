import assert from "node:assert/strict";
import { existsSync } from "node:fs";
import test from "node:test";
import { study, wish } from "../src/lib/art/names.ts";

test("a wish without a photo gets the drawing its name says, and none when it says nothing", () => {
  for (const [name, kind] of [["Headphones for calls", "headphones"], ["New iPhone 17", "phone"], ["Mechanical keyboard with quiet keys", "laptop"], ["Smart watch", "watch"], ["Silver hoops", "jewel"], ["Coffee mug", "mug"], ["Desk lamp", "lamp"], ["Tech", "laptop"], ["Books", "book"], ["Gifts", "gift"], ["Gym", "dumbbell"], ["Games", "pad"]]) {
    assert.equal(wish(name), `shop-${kind}`, name);
    assert.ok(existsSync(new URL(`../src/lib/art/covers/shop-${kind}.svg`, import.meta.url)), kind);
  }
  for (const name of ["Umbrella", "Phone stand", "Laptop sleeve", "Book shelf", "Lampshade", ""]) assert.equal(wish(name), "", name);
});

test("a course gets the drawing of its name, then of its section, else a book", () => {
  for (const [name, section, kind] of [["Lua", "coding", "course-code"], ["Client", "coding", "course-code"], ["Server", "work", "course-work"], ["Driving theory", "Driving", "course-car"], ["Guitar", "Music", "course-music"], ["Spanish", "uni", "course-talk"], ["Topic 101", "uni", "course-uni"], ["Pottery", "", "shop-book"]]) {
    assert.equal(study(name, section), kind, name);
    assert.ok(existsSync(new URL(`../src/lib/art/covers/${kind}.svg`, import.meta.url)), kind);
  }
});

// The rooms of cut paper in the banners of Media (lib/art/scenes) follow the palette: a colour of their own would stay when the look changes.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";

const read = (f) => fs.readFileSync(new URL("../src/lib/" + f, import.meta.url), "utf8");

test("each page of Media has its room, in the colours of the palette", () => {
  const known = new Set([...read("art/art.css").matchAll(/(--art-\w+):/g)].map((m) => m[1]));
  for (const name of ["music", "watch", "read", "games"]) {
    const svg = read(`art/scenes/${name}.svg`), used = [...svg.matchAll(/(?:fill|stroke)="([^"]+)"/g)].map((m) => m[1]).filter((c) => c !== "none");
    assert.ok(used.length > 40, name);
    for (const c of used) assert.ok(known.has(c.match(/^var\((--art-\w+),/)?.[1]), `${name}: ${c}`);
    assert.ok(svg.length < 25_000, `${name} is ${svg.length} letters long`);
  }
});

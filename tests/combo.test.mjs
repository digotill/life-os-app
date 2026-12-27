import test from "node:test";
import assert from "node:assert/strict";
import { comboMatches } from "../src/lib/ui/combo.ts";

test("comboMatches: all for nothing typed, starts before holds, a new value lists nothing", () => {
  const games = ["Elden Ring", "Valheim", "Ring of Pain"];
  assert.deepEqual(comboMatches(games, ""), games);
  assert.deepEqual(comboMatches(games, "ring"), ["Ring of Pain", "Elden Ring"]);
  assert.deepEqual(comboMatches(games, "Halo"), []);
  assert.deepEqual(comboMatches(["Pokémon", "Tetris"], "poke"), ["Pokémon"], "accents do not count");
});

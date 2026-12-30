// The exercises of the library: what a search finds, which one a name of the user's means, and the muscles of a week.
import test from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import { find, gearOf, GROUPS, isTimed, matcher, open, pairs, sharesOf, words, trains, weekOf } from "../src/lib/gym/library.ts";

const raw = JSON.parse(fs.readFileSync(new URL("../src/lib/gym/exercises.json", import.meta.url), "utf8")), all = open(raw), of = matcher(all);

test("a plain name means the plain exercise, and an unknown one none", () => {
  for (const [name, is] of [
    ["Bench press", "Barbell Bench Press"], ["bench", "Barbell Bench Press"], ["Squat", "Barbell Squat"], ["Squats", "Barbell Squat"], ["Deadlift", "Barbell Deadlift"], ["Overhead press", "Barbell Overhead Press"], ["OHP", "Barbell Overhead Press"],
    ["Pull-ups", "Pull Ups"], ["pullups", "Pull Ups"], ["Chin-up", "Chin Ups"], ["Rows", "Barbell Bent Over Row"], ["Face pull", "Cable Rope Face Pulls"], ["Tricep pushdown", "Cable Bar Pushdown"], ["Triceps pushdowns", "Cable Bar Pushdown"], ["Rope pushdown", "Cable Rope Pushdown"], ["Hack squat", "Machine Hack Squat"], ["TRX row", "Suspension Row"], ["Leg press", "Machine Leg Press"],
    ["Hip thrust", "Barbell Hip Thrust"], ["RDL", "Barbell Romanian Deadlift"], ["Lateral raises", "Dumbbell Lateral Raise"], ["Hammer curls", "Dumbbell Hammer Curl"], ["Lat pull-down", "Lat Pulldown"], ["Dips", "Parallel Bar Dips"], ["Plank", "Front Plank on Elbows"], ["Incline bench press", "Barbell Incline Bench Press"], ["Leg extensions", "Machine Leg Extension"], ["Push-ups", "Push Up"], ["Lunges", "Forward Lunge"], ["Shrugs", "Barbell Shrug"], ["Bulgarian split squats", "Bulgarian Split Squat"],
  ]) assert.equal(of(name)?.name, is, name);
  for (const name of ["E2E row", "My own thing", "", "Press Leo"]) assert.equal(of(name), undefined, name);
});

test("the search finds by name, short form, gear and muscle", () => {
  assert.equal(find(all, "bench press")[0].name, "Barbell Bench Press");
  assert.equal(find(all, "db curl")[0].words.includes("dumbbell"), true);
  assert.equal(find(all, "pulldo")[0].name, "Lat Pulldown");
  assert.ok(find(all, "calves").length > 5);
  assert.deepEqual(find(all, "xyzzy"), []);
  assert.equal(find(all, "").length, 680);
  assert.ok(find(all, "", "Chest", "Dumbbell").length > 5 && find(all, "", "Chest", "Dumbbell").every((m) => gearOf(m).includes("Dumbbell") && trains(m).get("Chest") === 1));
  assert.ok(find(all, "", "Cardio").every((m) => isTimed(m)) && !isTimed(of("Squat")) && isTimed(of("Plank")));
  assert.equal(sharesOf(raw, "bodyweight-squat").length, 4);
});

test("the week counts hard sets for each muscle and names what was left out", () => {
  const w = weekOf([{ exercises: [{ name: "Bench press", sets: [{ kind: "warm" }, {}, {}] }, { name: "My own thing", sets: [{}] }] }], of);
  assert.equal(w.sets.find((g) => g.group === "Chest").n, 2);
  assert.ok(w.sets.find((g) => g.group === "Triceps").n > 0);
  assert.deepEqual([w.none.includes("Back"), w.none.includes("Chest"), w.other, w.sets.length], [true, false, ["My own thing"], GROUPS.length]);
});

test("no two of Demo's exercises get the same name, and a close one is only asked", () => {
  const got = pairs([{ name: "Squats", n: 2 }, { name: "Squat", n: 9 }, { name: "Barbell Curl", n: 1 }, { name: "bench", n: 5 }, { name: "Barbell bench press", n: 1 }, { name: "Cable shrug", n: 3 }, { name: "My own thing", n: 1 }, { name: "Reverse EZ-bar curls", n: 1 }], all);
  const to = Object.fromEntries(got.map((p) => [p.name, [p.to, p.on]]));
  assert.deepEqual(to, { Squat: ["Barbell Squat", true], Squats: ["", false], bench: ["", false], "Cable shrug": ["Cable 30 Degree Shrug", false], "My own thing": ["", false], "Reverse EZ-bar curls": ["Reverse Grip Barbell Curl", false] });
  assert.deepEqual(got.map((p) => p.on), [true, false, false, false, false, false]);
  const names = new Set(all.map((m) => m.name)); // every short name leads to an exercise that is there
  const src = fs.readFileSync(new URL("../src/lib/gym/library.ts", import.meta.url), "utf8");
  for (const part of ["ALIAS", "NEAR"]) for (const [, key, n] of src.split(`const ${part}`)[1].split("\n};")[0].matchAll(/"?([a-z][a-z ]*)"?: "([^"]*)"/g)) { assert.ok(!n || names.has(n), n); if (part === "ALIAS") assert.equal(words(key).join(" "), key, "the search never makes this key"); }
});

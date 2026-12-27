import { test } from "node:test";
import assert from "node:assert/strict";
import { READS, WAITS, checked, keyOf, narrow, enqueue, rebase, patch, describe } from "../src/lib/link/queue.ts";
import { ecc, qr } from "../src/lib/link/qr.ts";
import { sure } from "../src/lib/link/sure.ts";

const day = (text) => ({ cmd: "write_day", args: { date: "2026-07-14", day: { top: [{ text, done: false }], goals: [] } } });

test("only reads are kept and only adds and ticks wait", () => {
  for (const c of WAITS) assert.ok(!READS.has(c), c);
  for (const c of ["plan_item_remove", "journal_save", "notes_save", "bin_empty", "private_list"]) assert.ok(!WAITS.has(c) && !READS.has(c), c);
});

test("a newer day takes the place of one never sent, and keeps what it was checked against", () => {
  const first = { id: "1", ...day("a"), expect: { ...checked("write_day", day("a").args), value: { top: [], goals: [] } } };
  const second = { id: "2", ...day("b") };
  const list = enqueue([first], second);
  assert.equal(list.length, 1);
  assert.equal(list[0].id, "1");
  assert.equal(list[0].args.day.top[0].text, "b");
  assert.deepEqual(list[0].expect.value, { top: [], goals: [] });
  assert.equal(enqueue([{ ...first, sent: true }], second).length, 2, "one that may have arrived is not rewritten");
  assert.equal(enqueue([{ id: "3", cmd: "append_inbox", args: { text: "x" } }], { id: "4", cmd: "append_inbox", args: { text: "x" } }).length, 2);
  const after = rebase([{ id: "5", ...day("c"), expect: first.expect }], first, day("a").args.day);
  assert.equal(after[0].expect.value.top[0].text, "a");
});

test("the gym is compared by date, without the worked-out records", () => {
  const all = [{ date: "2026-07-13", n: 0, routine: "A", exercises: [] }, { date: "2026-07-14", n: 0, routine: "B", exercises: [{ name: "Row", sets: [{ kg: 60, reps: 5, pr: true }] }] }];
  const read = checked("gym_save_session", { session: all[1] });
  assert.deepEqual(narrow(read, all), [{ date: "2026-07-14", routine: "B", exercises: [{ name: "Row", sets: [{ kg: 60, reps: 5 }] }] }]);
  assert.equal(keyOf("gym_sessions", read.args), keyOf("gym_sessions"));
  const changed = { ...all[1], exercises: [] };
  assert.deepEqual(patch({ cmd: "gym_save_session", args: { session: changed } }, { cmd: "gym_sessions", args: {} }, all), [all[0], changed]);
});

test("two workouts of one day are kept apart while the laptop is away", () => {
  const date = "2026-07-14", list = { cmd: "gym_sessions", args: {} };
  const save = (id, lift, more) => { const args = { session: { date, routine: "Push", exercises: [{ name: lift, sets: [] }], ...more } }; return { id, cmd: "gym_save_session", args, expect: { ...checked("gym_save_session", args), value: [] } }; };
  const lifts = (all) => all.map((s) => [s.n, s.exercises[0].name]);
  // A new one stands beside the first, also with the same name. An edit changes its own.
  const one = patch(save("1", "Bench"), list, []);
  const two = patch(save("2", "Dips"), list, one);
  assert.deepEqual(lifts(two), [[0, "Bench"], [1, "Dips"]]);
  assert.deepEqual(lifts(patch(save("3", "Squat", { n: 0 }), list, two)), [[0, "Squat"], [1, "Dips"]]);
  // In the queue only an edit takes the place of an older edit of the same workout.
  const wait = [save("1", "Bench"), save("2", "Dips"), save("3", "Squat", { n: 0 }), save("4", "Row", { n: 0 }), save("5", "Curl", { n: 1 })].reduce(enqueue, []);
  assert.deepEqual(wait.map((c) => [c.id, c.args.session.exercises[0].name]), [["1", "Bench"], ["2", "Dips"], ["3", "Row"], ["5", "Curl"]]);
  // After the first went through, all others of that day are checked against what the laptop holds then.
  assert.deepEqual(rebase(wait.slice(1), wait[0], one).map((c) => c.expect.value), Array(3).fill([{ date, routine: "Push", exercises: [{ name: "Bench", sets: [] }] }]));
  assert.equal(describe(save("1", "Bench", { n: 0 })), `${date}, Push, Bench`);
});

test("a waiting add or tick shows in the kept answer", () => {
  const todos = patch({ cmd: "plan_item_add", args: { file: "todo.md", text: "milk", date: "" } }, { cmd: "plan_todos", args: {} }, []);
  assert.deepEqual(todos, [{ line: -1, raw: "", done: false, date: null, text: "milk" }]);
  const goals = patch({ cmd: "plan_item_add", args: { file: "goals/Run.md", text: "shoes", date: "" } }, { cmd: "plan_goals", args: {} }, [{ file: "goals/Run.md", steps: [] }, { file: "goals/Sea.md", steps: [] }]);
  assert.deepEqual(goals.map((g) => g.steps.map((s) => s.text)), [["shoes"], []]);
  const list = [{ file: "projects/Hall.md", items: [{ line: 4, raw: "- [ ] paint", text: "paint", done: false, date: null }] }, { file: "work/UX.md", items: [] }];
  const group = { cmd: "proj_list", args: { folder: "projects", archived: false } };
  assert.deepEqual(patch({ cmd: "plan_item_add", args: { file: "work/UX.md", text: "Exam: Final", date: "2026-12-22" } }, group, list)[1].items.map((i) => [i.text, i.date]), [["Exam: Final", "2026-12-22"]]);
  assert.deepEqual(patch({ cmd: "plan_item_done", args: { file: "projects/Hall.md", line: 4, raw: "- [ ] paint", done: true } }, group, list).map((e) => e.items.map((i) => i.done)), [[true], []]);
  const habit = { cmd: "plan_habit_set", args: { date: "2026-07-14", name: "Read", done: true } };
  const read = { cmd: "plan_habit_ticks", args: { from: "2026-07-01", to: "2026-07-31" } };
  assert.deepEqual(patch(habit, read, {}), { "2026-07-14": ["Read"] });
  assert.equal(patch(habit, { ...read, args: { from: "2026-06-01", to: "2026-06-30" } }, {}), undefined);
  assert.equal(patch(habit, { cmd: "plan_todos", args: {} }, []), undefined);
  assert.equal(describe({ cmd: "plan_item_add", args: { file: "todo.md", text: "milk", date: "" } }), "todo.md, milk");
  assert.equal(describe(day("call mum")), "Your day 2026-07-14. Top 3: call mum");
});

test("the QR picture holds the address, read back by the standard's own steps", () => {
  // Both from the standard's worked example: HELLO WORLD, version 1, level M.
  assert.deepEqual(ecc([32, 91, 11, 120, 209, 114, 220, 77, 67, 64, 236, 17, 236, 17, 236, 17], 10), [196, 35, 39, 119, 235, 215, 231, 226, 93, 23]);
  for (const text of ["a", "https://laptop.tail12ab34.ts.net/", `https://${"x".repeat(50)}.tail12ab34.ts.net/`, "y".repeat(106)]) {
    const m = qr(text), n = m.length, v = (n - 17) / 4;
    const row = (r, from, to) => m[r].slice(from, to).map((x) => (x ? "#" : ".")).join("");
    for (const [r, c] of [[0, 0], [0, n - 7], [n - 7, 0]]) assert.deepEqual([0, 1, 2, 3, 6].map((i) => row(r + i, c, c + 7)), ["#######", "#.....#", "#.###.#", "#.###.#", "#######"]);
    assert.equal([0, 1, 2, 3, 4, 5, 7, 8].map((c) => +m[8][c]).join("") + [7, 5, 4, 3, 2, 1, 0].map((r) => +m[r][8]).join(""), "101010000010010");
    // Which squares are fixed, worked out apart from the maker.
    const fixed = (r, c) => r === 6 || c === 6 || (r < 9 && c < 9) || (r < 9 && c >= n - 8) || (r >= n - 8 && c < 9) || (v > 1 && Math.abs(r - (n - 7)) < 3 && Math.abs(c - (n - 7)) < 3);
    const bits = [];
    for (let right = n - 1, k = 0; right > 0; right -= 2, k++) {
      if (right === 6) right--;
      for (let i = 0; i < n; i++) for (const c of [right, right - 1]) { const r = k % 2 ? i : n - 1 - i; if (!fixed(r, c)) bits.push(m[r][c] !== ((r + c) % 2 === 0) ? 1 : 0); }
    }
    const words = Array.from({ length: bits.length >> 3 }, (_, i) => parseInt(bits.slice(i * 8, i * 8 + 8).join(""), 2));
    assert.equal(words.length, [26, 44, 70, 100, 134, 172][v - 1], "every byte has its place");
    const [blocks, per] = [[1, 16], [1, 28], [1, 44], [2, 32], [2, 43], [4, 27]][v - 1];
    const data = Array.from({ length: blocks }, (_, b) => Array.from({ length: per }, (_, i) => words[i * blocks + b])).flat();
    const half = data.flatMap((b) => [b >> 4, b & 15]);
    assert.equal(half[0], 4);
    const long = half[1] * 16 + half[2];
    assert.equal(Buffer.from(Array.from({ length: long }, (_, i) => half[3 + 2 * i] * 16 + half[4 + 2 * i])).toString(), text);
  }
  assert.equal(qr("z".repeat(107)), null);
});

test("a thing for Shopping waits on the phone, and shows in its album or above them", () => {
  assert.ok(WAITS.has("shopping_add") && READS.has("shopping") && !WAITS.has("shopping_got"));
  const read = { cmd: "shopping", args: {} }, now = { loose: [], albums: [{ name: "Tech", role: "", things: [{ name: "Lamp" }], open: 0 }], wait: [1, 7, 30], note: "" };
  const put = (album, thing) => patch({ cmd: "shopping_add", args: { album, thing } }, read, now);
  assert.deepEqual(put("Tech", { name: "Headphones" }).albums[0].things.map((t) => [t.name, t.line]), [["Headphones", -1], ["Lamp", undefined]]);
  assert.deepEqual(put("", { link: "www.shop.example/x" }).loose.map((t) => [t.name, t.link, t.unnamed]), [["shop.example", "https://www.shop.example/x", true]]);
});

test("an answer that was lost is asked for again, and an error is not", async () => {
  const say = (answers) => { let n = 0; return { ask: async () => answers[Math.min(n++, answers.length - 1)], times: () => n }; };
  const lost = say([null, null, { ok: { copied: 1 } }]);
  assert.deepEqual(await sure(lost.ask, 0), { copied: 1 }); // the file was there, only its answer was not
  assert.equal(lost.times(), 3);
  const wrong = say([{ err: "This file is too large." }]);
  await assert.rejects(sure(wrong.ask, 0), (e) => e === "This file is too large.");
  assert.equal(wrong.times(), 1);
  const away = say([null]);
  await assert.rejects(sure(away.ask, 0), (e) => /^The laptop went away/.test(e));
  assert.equal(away.times(), 6);
});

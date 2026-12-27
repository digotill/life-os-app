// `npm run try`: the made-up data moves to this week, and no file is lost on the way.
import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { test } from "node:test";
import { later, move } from "../scripts/dev/try.mjs";

test("dates move, and what only looks like one stays", () => {
  assert.equal(later("due 2026-12-19, 2026-12-31", 1), "due 2026-12-20, 2027-01-01");
  assert.equal(later("2026-13-45 and 12026-12-19", 1), "2026-13-45 and 12026-12-19");
});

test("files named by a day keep their own words when each takes the name of the next", () => {
  for (const by of [1, -1]) {
    const d = fs.mkdtempSync(path.join(os.tmpdir(), "try-"));
    for (const n of [1, 2, 3]) fs.writeFileSync(path.join(d, `2026-12-0${n}.md`), `day ${n}`);
    move(d, by);
    assert.deepEqual(fs.readdirSync(d).map((f) => [f, fs.readFileSync(path.join(d, f), "utf8")]), [1, 2, 3].map((n) => [later(`2026-12-0${n}.md`, by), `day ${n}`]));
    fs.rmSync(d, { recursive: true });
  }
});

import { test } from "node:test";
import assert from "node:assert/strict";
import { bare, daysOf, moveOf } from "../src/lib/life/here-logic.ts";
import { plus } from "../src/lib/plan-logic.ts";
import { blocks, inside, under } from "../src/lib/mind/brain-logic.ts";

test("another country asks for a plan, unless the trip or home says it", () => {
  assert.equal(moveOf({ code: "BR" }, "BR", "GB"), "known");
  assert.equal(moveOf({ code: "BR" }, "", "GB"), "trip");
  assert.equal(moveOf({ code: "AR" }, "BR", "GB"), "trip");
  assert.equal(moveOf({ code: "GB" }, "BR", "GB"), "home");
  assert.equal(moveOf({ code: "GB" }, "GB", "GB"), "home"); // a trip inside the country of home ends nothing
  assert.equal(bare("the United Kingdom"), "United Kingdom");
});

test("an idea can go on the days that are left", () => {
  assert.deepEqual(daysOf("2026-12-26", "2026-12-30", "2026-12-28", plus), ["2026-12-28", "2026-12-29", "2026-12-30"]);
  assert.equal(daysOf("", "", "2026-12-28", plus).length, 7);
  assert.equal(daysOf("2027-01-01", "2027-03-01", "2026-12-28", plus).length, 14);
  assert.deepEqual(daysOf("2026-12-01", "2026-12-10", "2026-12-28", plus), []);
});

test("a note becomes headings, lines and links", () => {
  const b = blocks("---\ntags: x\n---\n# One\n\nSee [[Setup and Workflow|the setup]] and **this**.\n- [ ] a\n  - b\n```\n# no\n```\n");
  assert.deepEqual(b.map((x) => x.kind), ["h", "p", "li", "li", "code"]);
  assert.deepEqual(b[1].parts, [{ t: "See " }, { t: "the setup", to: "Setup and Workflow" }, { t: " and " }, { t: "this", b: true }, { t: "." }]);
  assert.deepEqual([b[2].n, b[3].n, b[4].parts[0].t], [0, 1, "# no"]);
  assert.equal(blocks("---\nno end").length, 2);
});

test("the folders of the second brain, one level at a time", () => {
  const p = (file, shut = false) => ({ file, name: file.split("/").at(-1), folder: file.split("/").slice(0, -1).join("/"), at: 1, shut });
  const all = [p("Notes/Index.md"), p("Notes/Private/rules/git.md"), p("Notes/Private/people/Sam.md", true), p("Claude/log.md")];
  const root = inside(all, "Notes");
  assert.deepEqual([root.folders, root.pages.map((x) => x.name)], [[{ path: "Notes/Private", name: "Private", n: 2 }], ["Index.md"]]);
  assert.ok(under("Notes/Private/people", ["Notes/Private"]) && !under("Notes/_docs2", ["Notes/Private"]));
});

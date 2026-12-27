import { test } from "node:test";
import assert from "node:assert/strict";
import { sameFiles } from "../src/lib/media/lib-logic.ts";

test("a list is read once for the pages that show it, and an early read that still runs is the first one", async () => {
  globalThis.window = new EventTarget();
  const { early, earlyList, firstRead, listsChanged, onLists } = await import("../src/lib/media/lists.ts");
  let reads = 0, end;
  const slow = () => { reads++; return new Promise((r) => (end = r)); };
  early("library", slow);
  early("library", slow);
  assert.equal(reads, 1);
  assert.equal(earlyList("library"), undefined);
  const first = firstRead("library", slow);
  assert.equal(reads, 1, "the page takes the read that runs");
  end(["a"]);
  assert.deepEqual(await first, ["a"]);
  await new Promise((r) => setTimeout(r));
  assert.deepEqual(earlyList("library"), ["a"]);
  firstRead("library", slow);
  assert.equal(reads, 2, "later it looks again");
  early("broken", () => Promise.reject(new Error("no disk")));
  await new Promise((r) => setTimeout(r));
  assert.equal(earlyList("broken"), undefined);

  const said = [];
  const free = onLists(() => said.push("lists"), () => said.push("all"));
  listsChanged();
  window.dispatchEvent(new Event("focus"));
  free();
  listsChanged();
  assert.deepEqual(said, ["lists", "all"], "a changed list does not look through the folders");
});

test("a list of photos that says the same is not drawn again", () => {
  const one = (path, key = "1") => ({ path, key, thumb: "", cloud: false });
  assert.ok(sameFiles([one("a"), one("b")], [one("a"), one("b")]));
  assert.ok(!sameFiles([one("a")], [one("a"), one("b")]));
  assert.ok(!sameFiles([one("a")], [one("a", "2")]), "the file was changed");
  assert.ok(!sameFiles([one("a")], [{ ...one("a"), thumb: "t.jpg" }]), "its picture is made now");
});

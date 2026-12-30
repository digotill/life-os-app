import { test } from "node:test";
import assert from "node:assert/strict";
import { grown, nextDay, thoughts, TIMES } from "../src/lib/mind/evening-logic.ts";

test("each line is a thought, and a long spoken one is cut at its sentences", () => {
  assert.deepEqual(thoughts("- Call mum\n\n2) Water. The plants.\n ... \n"), ["Call mum", "Water. The plants."]);
  assert.deepEqual(thoughts("I have to send the form before Friday. Then the shoes cost 3.50 less online! And is the door shut?"), ["I have to send the form before Friday.", "Then the shoes cost 3.50 less online!", "And is the door shut?"]);
});
test("after midnight tomorrow is the morning that comes", () => {
  assert.equal(nextDay(new Date(2026, 11, 28, 23, 10)), "2026-12-29");
  assert.equal(nextDay(new Date(2026, 11, 29, 0, 40)), "2026-12-29");
});
test("the times go over midnight and end with never", () => {
  assert.deepEqual([TIMES[0], TIMES[7], TIMES[10], TIMES[13], TIMES.at(-1)], ["19:00", "22:30", "00:00", "01:30", ""]);
});
test("the line that a new to-do became is found, also when the same one stood there", () => {
  const l = (...raws) => raws.map((raw) => ({ raw }));
  assert.equal(grown(l("- [ ] milk", "- [ ] call"), l("- [ ] milk", "- [ ] call", "- [ ] book")), "- [ ] book");
  assert.equal(grown(l("- [ ] milk"), l("- [ ] milk", "- [ ] milk")), "- [ ] milk");
  assert.equal(grown(l("- [ ] milk"), l("- [ ] milk")), "");
});

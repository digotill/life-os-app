import { test } from "node:test";
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import { shows } from "../src/lib/ui/frame.ts";

const key = (key, more = {}) => ({ type: "keydown", key, ...more }), press = { type: "pointerdown" };
const after = (...events) => events.reduce(shows, false);

test("a press with the mouse and then any key shows no frame", () => {
  for (const k of ["Alt", " ", "Control", "Shift", "Enter", "a", "ArrowDown", "F10"]) assert.equal(after(press, key(k)), false, k);
  assert.equal(after(press, key("Tab", { altKey: true })), false, "Alt+Tab goes to another window");
  assert.equal(after(press, key("Tab", { ctrlKey: true })), false);
});

test("a frame shows from Tab until the next press", () => {
  assert.equal(after(press, key("Tab")), true);
  assert.equal(after(key("Tab", { shiftKey: true })), true);
  assert.equal(after(key("Tab"), key(" "), key("Alt")), true, "he still moves with the keys");
  assert.equal(after(key("Tab"), press), false);
  assert.equal(after(key("Tab"), press, key("Alt")), false);
});

test("one rule in app.css draws the frame, and no other file", () => {
  const css = fs.readFileSync("src/app.css", "utf8");
  assert.match(css, /:where\(:focus-visible\) \{ outline: none; \}/, "the browser's own frame never shows");
  assert.match(css, /:where\(html\[data-tab\]\) :focus-visible \{ outline: 2px solid var\(--focus\)/);
  assert.match(css, /--focus: var\(--accent\);/);
  const files = fs.readdirSync("src", { recursive: true }).map(String).filter((f) => /\.(svelte|css)$/.test(f));
  const drawn = files.flatMap((f) => [...fs.readFileSync(path.join("src", f), "utf8").matchAll(/([^{};]*:focus-visible[^{}]*)\{([^{}]*)\}/g)]
    .filter(([, on, does]) => /outline(-color|-style)?:(?!\s*(none|0))/.test(does) && !/input|textarea|contenteditable|\.ti:/.test(on)).map(([, on]) => `${f}: ${on.trim()}`));
  assert.deepEqual(drawn, ["app.css: :where(html[data-tab]) :focus-visible"]); // a text field keeps its soft ring
});

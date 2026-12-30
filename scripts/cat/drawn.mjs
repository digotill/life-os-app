// What the films of the cat are made from, as one number: the files that draw and move it, without their tests and their line ends.
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = new URL("../../", import.meta.url);
export const OUT = fileURLToPath(new URL("static/cat", root));
const FILES = ["body", "draw", "film", "life", "picture", "props", "rope", "toys", "wear"];
export function drawn() {
  const h = createHash("sha256");
  for (const f of FILES) h.update(readFileSync(new URL(`src-tauri/src/pet/${f}.rs`, root), "utf8").replace(/\r/g, "").split("#[cfg(test)]\nmod tests")[0]);
  return h.digest("hex").slice(0, 16);
}

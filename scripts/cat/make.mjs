// Records the small films of PC > Cat ahead, into static/cat, so the page never draws one: `node scripts/cat/make.mjs`.
// Small videos you can see through (VP9). Needs cargo and ffmpeg. Run it when tests/cat-films.test.mjs says that the cat is drawn in another way than in its films.
import { execFileSync } from "node:child_process";
import { mkdtempSync, mkdirSync, readdirSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { drawn, OUT } from "./drawn.mjs";

const here = fileURLToPath(new URL(".", import.meta.url)), work = mkdtempSync(join(tmpdir(), "cat-films-"));
const run = (exe, args, env = {}) => execFileSync(exe, args, { stdio: "inherit", env: { ...process.env, ...env } });
try {
  const target = process.env.CARGO_TARGET_DIR ?? join(tmpdir(), "cat-films-target"), raw = join(work, "raw");
  mkdirSync(raw);
  run("cargo", ["run", "--release", "--quiet", "--manifest-path", join(here, "Cargo.toml"), "--", raw, "320"], { CARGO_TARGET_DIR: target });
  rmSync(OUT, { recursive: true, force: true });
  mkdirSync(OUT, { recursive: true });
  for (const f of readdirSync(raw)) run("ffmpeg", ["-v", "error", "-f", "apng", "-i", join(raw, f), "-c:v", "libvpx-vp9", "-pix_fmt", "yuva420p", "-crf", "39", "-b:v", "0", "-deadline", "good", "-cpu-used", "2", "-row-mt", "1", "-auto-alt-ref", "0", "-an", join(OUT, f.replace(".png", ".webm"))]);
  writeFileSync(join(OUT, "made.json"), JSON.stringify({ drawn: drawn(), films: readdirSync(OUT).filter((f) => f.endsWith(".webm")).map((f) => f.slice(0, -5)).sort() }, null, 1) + "\n");
} finally { rmSync(work, { recursive: true, force: true }); }

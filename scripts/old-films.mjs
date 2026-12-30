// Old films (.avi, .3gp and the like) as .mp4 that Photos can show, with their sound and the day they were taken.
//   node scripts/old-films.mjs <folder with the films> <new folder for the copies>
// The films are only read. A copy that is there already is left alone, so it can be stopped and started again.
// The day comes from the camera (in the film), else from Google's .json beside it. Without either the copy has no day of its own, and the last lines name it.
import { spawnSync } from "node:child_process";
import fs from "node:fs";
import path from "node:path";

const OLD = /\.(avi|3gp|3g2|mpe?g|wmv|mts|mod|asf|divx)$/i;
const pad = (n) => String(n).padStart(2, "0");
const local = (d) => `${d.getFullYear()}-${pad(d.getMonth() + 1)}-${pad(d.getDate())}T${pad(d.getHours())}:${pad(d.getMinutes())}:${pad(d.getSeconds())}`;
const likely = (t) => (t && +t.slice(0, 4) >= 2000 && t <= local(new Date()) ? t : ""); // a camera with an empty battery says 1980

const run = (exe, args) => spawnSync(exe, args, { encoding: "utf8", windowsHide: true, maxBuffer: 1 << 26 });
/** What ffprobe knows: seconds, whether it has a sound, and the time in it. An .avi holds the time of the place, a .3gp world time with a Z. */
function look(file) {
  const r = run("ffprobe", ["-v", "error", "-show_entries", "format=duration:format_tags=creation_time:stream=codec_type", "-of", "json", file]);
  if (r.error) throw new Error("ffprobe was not found");
  const v = r.status === 0 ? JSON.parse(r.stdout) : {}, at = v.format?.tags?.creation_time ?? "", kinds = (v.streams ?? []).map((s) => s.codec_type);
  const day = /Z$/.test(at) ? local(new Date(at)) : /^\d{4}-\d\d-\d\d[ T]\d\d:\d\d:\d\d/.test(at) ? at.slice(0, 19).replace(" ", "T") : "";
  return { secs: +(v.format?.duration ?? 0), film: kinds.includes("video"), sound: kinds.includes("audio"), day: likely(day) };
}
function google(file) {
  const base = path.basename(file), dir = path.dirname(file), side = fs.readdirSync(dir).find((n) => n.startsWith(`${base}.`) && n.endsWith(".json"));
  try { return likely(local(new Date(JSON.parse(fs.readFileSync(path.join(dir, side), "utf8")).photoTakenTime.timestamp * 1000))); } catch { return ""; }
}

const [from, to] = process.argv.slice(2).map((p) => path.resolve(p));
if (!from || !to || from === to) { console.error("node scripts/old-films.mjs <folder with the films> <new folder>"); process.exit(1); }
fs.mkdirSync(to, { recursive: true });
const films = fs.readdirSync(from, { recursive: true }).map((n) => path.join(from, n)).filter((f) => OLD.test(f) && !f.startsWith(to + path.sep) && fs.statSync(f).isFile()).sort();
const undated = [], failed = [], taken = new Set();
let made = 0, there = 0;
for (const [i, f] of films.entries()) {
  // Two films of one name from two folders get a number, the same one at each run.
  const stem = path.parse(f).name; let name = stem;
  for (let n = 2; taken.has(name.toLowerCase()); n++) name = `${stem} (${n})`;
  taken.add(name.toLowerCase());
  const out = path.join(to, `${name}.mp4`), part = `${out}.part`, was = look(f), day = was.day || google(f), rel = path.relative(from, f);
  if (!was.film) { failed.push(`${rel}: no film in it`); continue; }
  if (!day) undated.push(rel);
  if (fs.existsSync(out)) { there++; continue; }
  const r = run("ffmpeg", ["-nostdin", "-v", "error", "-y", "-i", f, "-map", "0:v:0", "-map", "0:a:0?", "-map_metadata", "-1", "-c:v", "libx264", "-crf", "18", "-preset", "medium",
    "-vf", "scale=trunc(iw/2)*2:trunc(ih/2)*2", "-pix_fmt", "yuv420p", "-c:a", "aac", "-b:a", "160k", "-ar", "44100", "-movflags", "+faststart+use_metadata_tags", ...(day ? ["-metadata", `com.apple.quicktime.creationdate=${day}`] : []), "-f", "mp4", part]);
  const now = r.status === 0 ? look(part) : undefined;
  if (!now?.film || now.sound !== was.sound || Math.abs(now.secs - was.secs) > Math.max(1, was.secs * 0.02)) {
    fs.rmSync(part, { force: true });
    failed.push(`${rel}: ${now ? `${was.secs} s became ${now.secs} s${now.sound === was.sound ? "" : ", the sound is lost"}` : (r.stderr || String(r.error)).trim().split("\n").at(-1)}`);
    continue;
  }
  if (day) fs.utimesSync(part, new Date(day), new Date(day));
  fs.renameSync(part, out);
  made++;
  console.log(`${i + 1} of ${films.length}  ${rel}  ${day.replace("T", " ") || "no day"}`);
}
console.log(`${films.length} films: ${made} made, ${there} were there, ${failed.length} failed, ${undated.length} without a day.`);
for (const f of failed) console.log(`FAILED  ${f}`);
for (const f of undated) console.log(`NO DAY  ${f}`);
process.exitCode = failed.length ? 1 : 0;

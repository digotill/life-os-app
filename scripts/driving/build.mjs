// Puts the driving theory course together: node scripts/driving/build.mjs <folder with the topic files> <folder with the pictures>
// Topic files are JSON with lessons, questions and cases, where a picture is an address of GOV.UK. This writes lessons.json, questions.json
// and static/theory. A picture gets a name that says nothing, or a question about a sign would hold its own answer.
// Only pictures under the Open Government Licence. The questions are our own: the official ones are not free.
import fs from "node:fs";
import path from "node:path";
import { createHash } from "node:crypto";
import { createRequire } from "node:module";

const [from, pics] = process.argv.slice(2);
const ROOT = path.join(import.meta.dirname, "../.."), OUT = path.join(ROOT, "src/lib/life/theory"), PICS = path.join(ROOT, "static/theory");
/** The order of the course. `start4`, the last week, comes at its end. */
const ORDER = ["start", "alertness", "attitude", "documents", "vehicle", "loading", "margins", "handling", "awareness", "vulnerable", "vehicles", "rules", "signs", "signals", "motorway", "incidents", "perception"];
const NAMES = JSON.parse(fs.readFileSync(path.join(OUT, "topics.json"), "utf8"));
const MOST = 60_000, WIDE = 900;

const files = fs.readdirSync(from).filter((f) => f.endsWith(".json")).map((f) => JSON.parse(fs.readFileSync(path.join(from, f), "utf8")));
const lessons = files.flatMap((f) => f.lessons), rank = (l) => (l.id === "start4" ? 1e6 : ORDER.indexOf(l.topic) * 100 + +l.id.match(/\d+$/)[0]);
lessons.sort((a, b) => rank(a) - rank(b));
for (const l of lessons) if (!NAMES[l.topic]) throw new Error(`${l.id}: topic "${l.topic}" has no name in topics.json`);

const used = new Map(); // address -> name in static/theory
const pic = (url) => {
  if (!used.has(url)) {
    const [id, file] = url.split("/").slice(-2), at = path.join(pics, `${id.slice(-6)}-${file}`);
    if (!fs.existsSync(at)) throw new Error(`no picture ${at} for ${url}`);
    const svg = file.endsWith(".svg") && fs.statSync(at).size <= MOST;
    used.set(url, { at, name: `${createHash("sha1").update(url).digest("hex").slice(0, 8)}.${svg ? "svg" : "webp"}` });
  }
  return used.get(url).name;
};
const blocks = (bs) => bs.map((b) => (b.pics ? { pics: b.pics.map((p) => ({ ...p, src: pic(p.src) })) } : b));
const question = (q) => ({ ...q, ...(q.pic ? { pic: pic(q.pic) } : {}) });
const outLessons = lessons.map((l) => ({ id: l.id, topic: NAMES[l.topic], title: l.title, body: blocks(l.body), tasks: l.tasks.map((t) => ({ q: t.q, answer: blocks(t.answer) })), sources: l.sources }));
const questions = files.flatMap((f) => f.questions).map(question).sort((a, b) => (a.id < b.id ? -1 : 1));
const cases = files.flatMap((f) => f.cases).map((c) => ({ ...c, questions: c.questions.map(question) }));
const lines = (list) => `[\n${list.map((x) => JSON.stringify(x)).join(",\n")}\n]`; // one a line, so a change can be read
fs.writeFileSync(path.join(OUT, "lessons.json"), `${lines(outLessons)}\n`);
fs.writeFileSync(path.join(OUT, "questions.json"), `{ "questions": ${lines(questions)},\n"cases": ${lines(cases)} }\n`);

fs.mkdirSync(PICS, { recursive: true });
const names = new Set([...used.values()].map((u) => u.name));
for (const f of fs.readdirSync(PICS)) if (!names.has(f)) fs.rmSync(path.join(PICS, f));
const big = [];
for (const { at, name } of used.values()) {
  const to = path.join(PICS, name);
  if (fs.existsSync(to)) continue;
  if (name.endsWith(".svg")) fs.writeFileSync(to, fs.readFileSync(at, "utf8").replace(/<!--[\s\S]*?-->|<(script|metadata|title|desc)\b[\s\S]*?<\/\1>/g, "").replace(/>\s+</g, "><").trim());
  else big.push([at, to]);
}
if (big.length) {
  const { chromium } = createRequire(import.meta.url)("playwright");
  const b = await chromium.launch(), p = await b.newPage();
  for (const [at, to] of big) {
    const type = at.endsWith(".svg") ? "svg+xml" : at.endsWith(".png") ? "png" : "jpeg";
    const url = await p.evaluate(async ([src, most, svg]) => {
      const i = new Image(); i.src = src; await i.decode();
      const w = svg ? most : Math.min(most, i.naturalWidth), c = document.createElement("canvas");
      c.width = w; c.height = Math.round((w * i.naturalHeight) / i.naturalWidth);
      c.getContext("2d").drawImage(i, 0, 0, c.width, c.height);
      return c.toDataURL("image/webp", 0.8);
    }, [`data:image/${type};base64,${fs.readFileSync(at).toString("base64")}`, WIDE, type === "svg+xml"]);
    fs.writeFileSync(to, Buffer.from(url.split(",")[1], "base64"));
  }
  await b.close();
}
const size = [...names].reduce((n, f) => n + fs.statSync(path.join(PICS, f)).size, 0);
console.log(`${outLessons.length} lessons, ${questions.length} questions, ${cases.length} cases, ${names.size} pictures, ${(size / 1e6).toFixed(1)} MB`);

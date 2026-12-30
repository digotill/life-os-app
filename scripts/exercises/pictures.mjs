// One still of each exercise for the lists: static/gym/p/<id>.webp, and <id>-f.webp for the other body. After pack.mjs, with the page server on:
//   node scripts/exercises/pictures.mjs 1501 [part of an id]
import fs from "node:fs";
import path from "node:path";
import { createRequire } from "node:module";
const { chromium } = createRequire("/")("playwright");
const [port, part = ""] = process.argv.slice(2), root = path.resolve(import.meta.dirname, "../.."), to = path.join(root, "static/gym/p");
const all = JSON.parse(fs.readFileSync(path.join(root, "src/lib/gym/exercises.json"), "utf8")).all.filter((e) => e[0].includes(part));
fs.mkdirSync(to, { recursive: true });
const browser = await chromium.launch({ args: ["--use-angle=swiftshader", "--enable-unsafe-swiftshader"] });
let at = 0, bytes = 0;
await Promise.all(Array.from({ length: 4 }, async () => {
  const page = await browser.newPage({ viewport: { width: 500, height: 500 } });
  await page.goto(`http://127.0.0.1:${port}/favicon.png`);
  await page.evaluate(async (port) => {
    document.body.innerHTML = `<canvas id="c" style="width:480px;height:480px"></canvas>`;
    const { ExercisePlayer } = await import(`http://127.0.0.1:${port}/src/lib/gym/body/player.ts`);
    const p = (window.p = new ExercisePlayer(document.getElementById("c"), { data: "/gym" }));
    p.pause(); p.wake = () => {};
  }, port);
  while (at < all.length) {
    const [id, , m] = all[at++];
    for (const sex of ["male", "female"]) {
      const url = await page.evaluate(async ([id, sex, shares]) => {
        await p.load(id, sex, shares);
        const depth = p.loaded.skin.depth; // the place furthest from the start tells the most
        let best = 0;
        depth.forEach((d, i) => { if (Math.abs(d - depth[0]) > Math.abs(depth[best] - depth[0]) + 0.001) best = i; });
        p.seek(best);
        p.renderer.render(p.scene, p.camera);
        // Cut to what is there, so the body is large in a small picture.
        const c = new OffscreenCanvas(480, 480).getContext("2d", { willReadFrequently: true });
        c.drawImage(p.canvas, 0, 0, 480, 480);
        const px = c.getImageData(0, 0, 480, 480).data, b = [480, 480, 0, 0];
        for (let i = 3, k = 0; i < px.length; i += 4, k++) if (px[i] > 60) { const x = k % 480, y = Math.floor(k / 480); b[0] = Math.min(b[0], x); b[1] = Math.min(b[1], y); b[2] = Math.max(b[2], x); b[3] = Math.max(b[3], y); }
        const side = Math.min(480, Math.max(b[2] - b[0], b[3] - b[1]) * 1.06), out = Object.assign(document.createElement("canvas"), { width: 240, height: 240 }), o = out.getContext("2d");
        o.imageSmoothingQuality = "high";
        o.drawImage(p.canvas, (b[0] + b[2] - side) / 2, (b[1] + b[3] - side) / 2, side, side, 0, 0, 240, 240);
        return out.toDataURL("image/webp", 0.8);
      }, [id, sex, m.filter((_, i) => i % 2)]);
      const b = Buffer.from(url.split(",")[1], "base64");
      bytes += b.length;
      fs.writeFileSync(path.join(to, `${id}${sex === "female" ? "-f" : ""}.webp`), b);
    }
  }
}));
await browser.close();
console.log(`${all.length} exercises, ${(bytes / 1e6).toFixed(1)} MB`);

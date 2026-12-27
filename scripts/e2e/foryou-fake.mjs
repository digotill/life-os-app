// The answers the For you check gets in place of the web and Claude (foryou.rs reads them in the test window). Dates follow today.
import fs from "node:fs";
import path from "node:path";

const day = (n) => { const d = new Date(); d.setDate(d.getDate() + n); return `${d.getDate()} ${d.toLocaleString("en-GB", { month: "short" }).slice(0, 3)}, ${d.getFullYear()}`; };
const row = (id, name, date, desc = "") => `<a href="x" data-ds-appid="${id}" data-ds-tagids="[19]" data-ds-descids="[${desc}]"><span class="title">${name}</span><div class="search_released responsive_secondrow">${date}</div><span data-tooltip-html="Very Positive&lt;br&gt;90%"></span></a>`;
const steam = (rows) => JSON.stringify({ success: 1, results_html: rows.join("") });

export function write(dir) {
  fs.mkdirSync(dir, { recursive: true });
  const put = (n, t) => fs.writeFileSync(path.join(dir, n), t);
  // Balatro is planned and Celeste played in the sample; 19 is adult only
  put("steam-new.json", steam([row(9, "Balatro", day(-1)), row(19, "E2E Adult", day(-1), "3"), ...Array.from({ length: 7 }, (_, i) => row(100 + i, `E2E New ${i + 1}`, day(-1)))]));
  put("steam-soon.json", steam(Array.from({ length: 7 }, (_, i) => row(200 + i, `E2E Soon ${i + 1}`, day(40 + i)))));
  put("steam-find.json", steam([row(8, "Celeste", day(-900)), ...Array.from({ length: 8 }, (_, i) => row(300 + i, `E2E Pick ${i + 1}`, day(-900)))]));
  // one title nobody sells, one he has played, and markup
  const picks = ["E2E Made Up", "CELESTE!", ...Array.from({ length: 8 }, (_, i) => `E2E Pick ${i + 1}`)].map((title) => ({ title, kind: "game", why: "<b>Short</b> and sad", date: "" }));
  // Steam's pictures for the first game of each list, and the picture every download gives
  put("steam-items.json", JSON.stringify({ response: { store_items: [100, 200, 300].map((appid) => ({ appid, assets: { asset_url_format: "steam/apps/x/${FILENAME}", library_capsule_2x: "c.jpg" } })) } }));
  put("picture.jpg", Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0, 16, 74, 70, 73, 70]));
  put("claude.json", "Here are the lists:\n```json\n" + JSON.stringify({ lists: [{ page: "games", title: "If you liked E2E", picks }] }) + "\n```");
}
if (process.argv[1]?.endsWith("foryou-fake.mjs") && process.argv[2]) write(process.argv[2]);

// The answers the For you check gets in place of the web and Claude (foryou.rs reads them in the test window). Dates follow today.
import fs from "node:fs";
import path from "node:path";

const day = (n) => { const d = new Date(); d.setHours(12, 0, 0, 0); d.setDate(d.getDate() + n); return Math.round(d.getTime() / 1000); };
const row = (id, name, date, desc = []) => ({ appid: id, name, tagids: [19], content_descriptorids: desc, is_coming_soon: date > Date.now() / 1000, release: { steam_release_date: date, coming_soon_display: "date_full" }, reviews: { summary_filtered: { review_score_label: "Very Positive" } } });
const steam = (rows) => JSON.stringify({ response: { store_items: rows } });

export function write(dir) {
  fs.mkdirSync(dir, { recursive: true });
  const put = (n, t) => fs.writeFileSync(path.join(dir, n), t);
  // Balatro is planned and Celeste played in the sample; 19 is adult only
  put("steam-new.json", steam([row(9, "Balatro", day(-1)), row(19, "E2E Adult", day(-1), [3]), ...Array.from({ length: 7 }, (_, i) => row(100 + i, `E2E New ${i + 1}`, day(-1)))]));
  put("steam-soon.json", steam(Array.from({ length: 7 }, (_, i) => row(200 + i, `E2E Soon ${i + 1}`, day(40 + i)))));
  put("steam-find.json", steam([row(8, "Celeste", day(-900)), ...Array.from({ length: 8 }, (_, i) => row(300 + i, `E2E Pick ${i + 1}`, day(-900)))]));
  // one title nobody sells, one he has played, and markup
  const picks = ["E2E Made Up", "CELESTE!", ...Array.from({ length: 8 }, (_, i) => `E2E Pick ${i + 1}`)].map((title) => ({ title, kind: "game", why: "<b>Short</b> and sad", date: "" }));
  // Steam's pictures for the first game of each list, and the picture every download gives
  put("steam-items.json", JSON.stringify({ response: { store_items: [100, 200, 300].map((appid) => ({ appid, assets: { asset_url_format: "steam/apps/x/${FILENAME}", library_capsule_2x: "c.jpg" } })) } }));
  put("picture.jpg", Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0, 16, 74, 70, 73, 70]));
  put("claude.json", "Here are the lists:\n```json\n" + JSON.stringify({ lists: [{ page: "games", title: "If you liked E2E", picks }] }) + "\n```");
}
/** The same for the rows without an end and the page of cards (endless.rs): 14 kinds of 14 series, and "E2E Piece" with 14 names. */
export function writeEndless(dir) {
  fs.mkdirSync(dir, { recursive: true });
  const put = (n, v) => fs.writeFileSync(path.join(dir, n), JSON.stringify(v)), art = "https://static.tvmaze.com/a.jpg", word = (i) => String.fromCharCode(97 + (i % 26)).repeat(3 + Math.floor(i / 26));
  const genres = ["Action", "Adventure", "Comedy", "Crime", "Drama", "Fantasy", "History", "Horror", "Medical", "Mystery", "Romance", "Science-Fiction", "Supernatural", "Thriller"];
  put("endless-tvmaze.json", genres.flatMap((g, k) => Array.from({ length: 14 }, (_, i) => ({ id: k * 100 + i + 1, name: `E2E ${g} ${word(i)}`, type: "Scripted", genres: [g], weight: 90, premiered: "2015-01-01", rating: { average: 8 }, image: { medium: art } }))));
  const media = (id, name) => ({ id, isAdult: false, title: { english: name, romaji: name }, synonyms: [], genres: ["Drama"], startDate: { year: 2015 }, coverImage: { extraLarge: "https://s4.anilist.co/a.jpg" } });
  put("endless-find.json", { data: { Page: { media: Array.from({ length: 14 }, (_, i) => ({ ...media(9000 + i, i ? `E2E Piece ${word(i)}` : "E2E Piece"), recommendations: { nodes: i ? [] : Array.from({ length: 9 }, (_, n) => ({ mediaRecommendation: media(9100 + n, `E2E Like ${word(n)}`) })) } })) } } });
  put("endless-anilist.json", { data: {} });
  put("endless-tvmaze-find.json", []);
  fs.writeFileSync(path.join(dir, "picture.jpg"), Buffer.from([0xff, 0xd8, 0xff, 0xe0, 0, 16, 74, 70, 73, 70]));
}
if (process.argv[1]?.endsWith("foryou-fake.mjs") && process.argv[2]) write(process.argv[2]);

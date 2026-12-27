// Run: npm test. What clips, screenshots and photos are called on screen.
import { test } from "node:test";
import assert from "node:assert/strict";
import { clipName, dayShort, stampOf, whenSays, photoName, photoTitle, fileSays, gameNames } from "../src/lib/media/names.ts";

const at = (...a) => new Date(...a).getTime();
const is = (game, name, want, path) => assert.equal(clipName({ game, name, path }), want, `${game} / ${name}`);

test("a clip is called by its game, with the date in words", () => {
  is("R.E.P.O.", "R.E.P.O. 2025-03-14 22-06-56", "R.E.P.O.");
  is("Apex Legends", "MedalTVApexLegends20250314220656123", "Apex Legends");
  is("Apex Legends", "MedalTVScreenRecording20250314220656123", "Apex Legends");
  is("Siege", "Untitled_video_3 (2)", "Siege");
  is("Minecraft", "Minecraft_ 1.20.1 17_09_2023 12_10_05 (1)", "Minecraft");
  is("Rocket League", "Rocket League (64-bit, DX11, Cooked) 2025-03-14 22-06-56", "Rocket League");
  is("Helldivers", "HELLDIVERS™ 2 2025-03-14 22-06-56", "Helldivers");
  is("Finals", "TH\u200b\u200b\ufeffE\u200b FI\u200bNALS 2025-03-14 22-06-56", "Finals");
  is("Portal 2", "20250314220656_1", "Portal 2");
  is("Hypixel", "Minecraft 1.21.11 - Multiplayer (3rd-party Server) 2025-03-14 22-06-56", "Hypixel");
  is("Grounded 2", "MedalTVGrounded220250314220656123", "Grounded 2");
  assert.equal(whenSays(at(2025, 2, 14, 22, 6, 56)), "14 March 2025, 22:06");
  assert.equal(whenSays(at(2025, 2, 14, 22, 6, 56), "short"), "14 Mar 2025, 22:06"); // a small tile
  assert.equal(dayShort(at(2025, 2, 14, 22, 6, 56)), "14 Mar 2025"); // the phone
});
test("a title of his own, and a name nobody knows, stay", () => {
  is("R.E.P.O.", "R.E.P.O. 2025-03-14 22-06-56 the big robot", "the big robot");
  is("Apex Legends", "last squad 2025-03-14 22-06-56", "last squad");
  is("Grounded", "Grounded boss fight", "Grounded boss fight");
  is("Tiny Game", "shot one", "shot one");
  is("Desktop", "(16) YouTube - Google Chrome 2025-03-14 22-06-56", "YouTube - Google Chrome");
  is("原神", "原神 2025-03-14 22-06-56", "原神");
  is("Other", "2025-03-14 22-06-56", "Clip", "2025-03-14 22-06-56.mkv");
  is("Other", "2025-03-14 22-06-56", "Screenshot", "2025-03-14 22-06-56.png");
});
test("the date of each recorder", () => {
  const t = at(2025, 2, 14, 22, 6, 56);
  for (const n of ["G 2025-03-14 22-06-56", "G 2025.03.14 - 22.06.56.03.DVR", "G 2025-03-14 220656", "MedalTVG20250314220656123", "20250314220656_1", "IMG_20250314_220656", "G 14_03_2025 22_06_56", "G 3_14_2025 10_06_56 PM"]) assert.equal(stampOf(n), t, n);
  for (const n of ["shot one", "G 2025-13-40 10-00-00", "1234567890123456789", "Minecraft_ 1.20.1"]) assert.equal(stampOf(n), undefined, n);
});
test("camera numbers show the date, a real name stays, and no file ending", () => {
  const mtime = at(2024, 2, 9, 8, 5);
  for (const name of ["IMG_1234", "20240309_080500", "DSC01234(2)", "IMG-20240309-WA0012", "00000IMG_00000_BURST20240309080500123_COVER", "dji_mimo_20240309_080500_12_1710000000000_photo", "3f2a9c1e77b04d15", "Snapchat-1234567"])
    assert.equal(photoName({ name, mtime }), "9 March 2024, 08:05", name);
  assert.equal(photoTitle("Beach day 3"), "Beach day 3");
  assert.equal(photoTitle("Screenshot_20240309-080500_Instagram"), "Screenshot Instagram");
});
test("a file known only by its path", () => {
  assert.equal(fileSays("03_Gaming/Clips/R.E.P.O/R.E.P.O 2025-03-14 22-06-56.mp4"), "R.E.P.O · 14 March 2025, 22:06");
  assert.equal(fileSays("C:\\x\\03_Gaming\\Screenshots\\Tiny Game 2025-03-14 22-06-56.png"), "Tiny Game · 14 March 2025, 22:06");
  assert.equal(fileSays("03_Gaming/Screenshots/Tiny Game/shot one.png"), "shot one");
  assert.equal(fileSays("02_Files/Pictures/Screenshots/2026-09/Screenshot 2026-09-14 220656.png"), "Screenshot · 14 September 2026, 22:06");
  assert.equal(fileSays("C:\\x\\Pictures\\Photos\\2024\\2024-03\\IMG_0001.jpg"), "Photo from March 2024");
  assert.equal(fileSays("02_Files/Media/YouTube/Lo-fi mix.mp4"), "Lo-fi mix");
  assert.equal(fileSays("01_Personal/notes.md"), "notes.md");
});

test("a short folder name has the full name of its game, and its own", () => {
  assert.deepEqual(gameNames("Siege"), ["Tom Clancy's Rainbow Six Siege", "Tom Clancy's Rainbow Six Siege X", "Siege"]);
  assert.deepEqual(gameNames("Destiny"), ["Destiny 2", "Destiny"]);
  assert.equal(gameNames("R.E.P.O.")[0], "R.E.P.O.");
  assert.equal(gameNames("repo")[0], "R.E.P.O.");
  assert.deepEqual(gameNames("Rocket League"), ["Rocket League"]);
});

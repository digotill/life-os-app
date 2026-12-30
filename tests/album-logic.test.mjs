import assert from "node:assert/strict";
import { test } from "node:test";
import { albumPhotos, countSays, filesOf, joinLive, kindOfFile, learnFolders, monthOf, pressed, relOf, showOf, stills, together } from "../src/lib/media/album-logic.ts";

const c = (path, cloud = false) => ({ path, cloud });
const lib = [c("C:/P/2024/2024-03/b.jpg"), c("C:/P/2024/2024-03/clip.mp4"), c("C:/P/2023/2023-12/a.heic"), c("C:/P/2023/2023-12/on-line.jpg", true)];

test("an album shows its photos in library order and skips what is gone", () => {
  assert.equal(relOf(lib[0].path, "C:/P"), "2024/2024-03/b.jpg");
  const got = albumPhotos(lib, "C:/P", ["2023/2023-12/a.heic", "2024/2024-03/b.jpg", "2020/2020-01/gone.jpg", "_private/2024/x.jpg"]);
  assert.deepEqual(got, [lib[0], lib[2]]);
  assert.deepEqual(albumPhotos(lib, "C:/P", []), []);
});

test("the photo frame takes still pictures that are on the PC", () => {
  assert.deepEqual(stills(lib), [lib[0], lib[2]]);
});

const O = "C:/O/02_Files/Pictures/Photos", G = "C:/O/03_Gaming";
const day = (path, d) => ({ path, game: /Photos\/(\d{4}-\d\d|\d{4}\/)/.test(path) ? path.match(/\d{4}-\d\d/)[0] : "Halo", name: path.split("/").at(-1).replace(/\.\w+$/, ""), mtime: Date.parse(d) });
const photo = day(`${O}/2026/2026-07/a.jpg`, "2026-07-03"), old = day(`${O}/2024/2024-03/b.jpg`, "2024-03-02");
const clip = day(`${G}/Clips/Halo/win.mp4`, "2026-07-20"), shot = day(`${G}/Screenshots/Halo/map.png`, "2025-01-02");

test("a clip and a screenshot have their own kind of line, and the same one when they are hidden", () => {
  assert.deepEqual([photo, clip, shot].map((c) => kindOfFile(c.path)), ["photos", "clips", "shots"]);
  assert.deepEqual([photo, clip, shot].map((c) => relOf(c.path, O)), ["2026/2026-07/a.jpg", "clips/Halo/win.mp4", "shots/Halo/map.png"]);
  const hidden = [`${O}/_private/2026/2026-07/a.jpg`, `${O}/_private/clips/Halo/win.mp4`, `${O}/_private/shots/Halo/map.png`];
  assert.deepEqual(hidden.map(kindOfFile), ["photos", "clips", "shots"]);
  assert.deepEqual(hidden.map((p) => relOf(p, O)), ["2026/2026-07/a.jpg", "clips/Halo/win.mp4", "shots/Halo/map.png"]);
});

test("a folder of Windows or Clipchamp has names of its own in an album", () => {
  const film = "C:/O/02_Files/Videos/Clipchamp/Trip/Exports/a.mp4", snip = "C:/O/02_Files/Pictures/Screenshots/2026-09/Screenshot 1.png";
  learnFolders([{ path: film, named: "clips/~Clipchamp/Trip/Exports/a.mp4" }, { path: snip, named: "shots/~Windows/2026-09/Screenshot 1.png" }, clip]);
  assert.deepEqual([film, snip, clip.path, photo.path].map(kindOfFile), ["clips", "shots", "clips", "photos"]);
  assert.equal(relOf(film, O), "clips/~Clipchamp/Trip/Exports/a.mp4");
  assert.equal(relOf("C:/O/02_Files/Pictures/Screenshots/new.png", O), "shots/~Windows/new.png", "also one that no scan has shown yet");
  assert.equal(relOf(`${O}/_private/clips/~Clipchamp/Trip/Exports/a.mp4`, O), "clips/~Clipchamp/Trip/Exports/a.mp4");
});

test("an album stands by month, newest first, whatever it holds", () => {
  assert.deepEqual(together([photo, old], [shot, clip]), [photo, clip, shot, old]);
  const photos = [old, photo];
  assert.equal(together(photos, []), photos); // photos alone keep the order they came in
});

test("an album says what it holds by kind", () => {
  assert.equal(countSays([photo, old, clip]), "2 photos, 1 clip");
  assert.equal(countSays([shot]), "1 screenshot");
  assert.equal(countSays([]), "0 photos");
});

test("a live photo is one thing with its film", () => {
  const f = (path, size = 1e6) => ({ path, size }), heic = f("P/2024/2024-03/IMG_1.HEIC"), mov = f("P/2024/2024-03/img_1.MOV"), own = f("P/2024/2024-03/IMG_2.mov"), jpg = f("P/2024/2024-03/IMG_3.jpg");
  const long = f("P/2024/2024-03/IMG_3.mp4", 9e7), other = f("P/2023/2023-01/IMG_1.jpg");
  const got = joinLive([heic, mov, own, jpg, long, other]);
  assert.deepEqual(got, [{ ...heic, live: mov }, own, jpg, long, other]); // another month, and a long film with the same name, are their own
  assert.deepEqual(got.map(showOf), ["live", "video", "photo", "video", "photo"]);
  assert.deepEqual(filesOf(got.slice(0, 2)), [got[0], mov, own]);
  assert.equal(joinLive([f("P/2024/2024-03/IMG_1.jpg"), heic, mov])[1].live, mov); // the picture beside it as JPEG is a copy
  assert.equal(joinLive([f("P/2024/2024-03/IMG_1.HEIC"), f("P/2024/2024-03/IMG_1.HEIC.MOV")]).length, 1);
  const plain = [heic, own]; assert.equal(joinLive(plain), plain);
  assert.deepEqual(albumPhotos(got, "P", ["2024/2024-03/img_1.MOV"]), [got[0]]); // only its film stood in the album
});

test("any mix of kinds shows, and never none", () => {
  assert.deepEqual(pressed(["photo", "video", "live"], "video"), ["photo", "live"]);
  assert.deepEqual(pressed(["live"], "photo"), ["photo", "live"]);
  assert.deepEqual(pressed(["live"], "live"), ["photo", "video", "live"]);
});

test("a photo in a folder that is no month stands under the month of its date", () => {
  const at = new Date(2024, 4, 9).getTime();
  assert.equal(monthOf({ path: "C:\\Photos\\2023\\2023-08\\a.jpg", game: "2023-08", mtime: at }), "2023-08");
  for (const game of ["Camera", "", "2024"]) assert.equal(monthOf({ path: "C:\\Photos\\x\\a.jpg", game, mtime: at }), "2024-05", game);
});

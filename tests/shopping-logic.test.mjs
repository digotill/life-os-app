import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { place } from "../src/lib/shopping/place.ts";
import { Told } from "../src/lib/shopping/told.ts";
import { OFF, Rows, albumSays, amountOf, badPrice, bareLink, kindFor, moved, past, shared, since, sumOf, tileSays } from "../src/lib/shopping/shop-logic.ts";

const album = (name, role = "", things = []) => ({ name, role, things, open: 0 });
let line = 0;
const thing = (name, more = {}) => ({ line: ++line, raw: `- [ ] ${name}`, name, price: "", link: "", photo: "", added: "", state: "", on: "", why: "", kind: "", more: [], unnamed: false, days: null, ...more });

test("a name finds its album, by the same list as in Rust", () => {
  const all = [album("Things to wear", "clothes"), album("Accessories"), album("Gadgets"), album("Books"), album("Food", "groceries")];
  for (const [name, to] of JSON.parse(readFileSync(new URL("./fixtures/shopping-places.json", import.meta.url), "utf8"))) {
    assert.deepEqual(place(name, all), to === "groceries" ? { groceries: true } : { groceries: false, album: to }, name);
  }
  assert.deepEqual(place("headphones", []), { groceries: false, album: "" });
});

test("a price is read as Rust writes it, and a size is none", () => {
  assert.deepEqual(["£80", "£1234.50", "R$120", "80 CHF", "M", "", "42"].map((p) => amountOf(p)?.n ?? null), [80, 1234.5, 120, 80, null, null, null]);
  assert.equal(amountOf("R$120").cur, "R$");
});

test("a price is refused before it is saved, by the same list as in Rust", () => {
  for (const [typed, is] of JSON.parse(readFileSync(new URL("./fixtures/shopping-prices.json", import.meta.url), "utf8"))) assert.equal(badPrice(typed) === "", is !== "", typed);
  assert.equal(badPrice(""), "", "an empty price is none");
  assert.match(badPrice("450 kr"), /SEK/);
  assert.deepEqual(["https://", "http:", "www.", "https://a.example", "www.a.example/b", "Lamp"].map(bareLink), [true, true, true, false, false, false]);
});

test("a sum keeps each kind of money apart and counts what has no price", () => {
  assert.deepEqual(sumOf([{ price: "£80" }, { price: "£19.50" }, { price: "R$100" }, { price: "" }]), { all: "£99.50 and R$100", without: 1 });
  assert.deepEqual(sumOf([]), { all: "", without: 0 });
  const a = album("Tech", "", [thing("Mouse", { price: "£25" }), thing("Cable"), thing("Old one", { state: "got", price: "£900" })]);
  assert.equal(tileSays(a), "2 things, £25");
  assert.equal(albumSays(a), "2 things, £25, and 1 without a price");
  assert.equal(tileSays(album("Books")), "Nothing yet");
  assert.deepEqual([tileSays({ ...album("Food", "groceries"), open: 5 }), tileSays(album("Food", "groceries"))], ["5 to buy", "Nothing to buy"]);
});

test("the row says how long it is on the list, and nothing it does not know", () => {
  assert.deepEqual([null, 0, 1, 40].map((days) => since(thing("a", { days }))), ["", "Since today", "1 day on the list", "40 days on the list"]);
});

test("the last one bought or let go stands first", () => {
  const a = album("x", "", [thing("a", { state: "got", on: "2026-01-01" }), thing("b"), thing("c", { state: "let", on: "2026-03-01" }), thing("d", { state: "got", on: "2026-01-01" })]);
  assert.deepEqual(past(a).map((t) => t.name), ["c", "a", "d"]);
});

test("a piece of clothes gets its kind from its name, and the owner's own kind wins", () => {
  const kinds = ["Tops", "Bottoms", "Outerwear", "Shoes", "Accessories"];
  const of = (name, kind = "", all = kinds) => kindFor({ name, kind }, all);
  assert.deepEqual([of("White sneakers"), of("Rain jacket"), of("Linen dress"), of("Linen dress", "", [...kinds, "Dresses"]), of("Scarf"), of("Scarf", "tops"), of("Scarf", "Winter")],
    ["Shoes", "Outerwear", "Tops", "Dresses", "Accessories", "Tops", "Winter"]);
});

test("a row keeps its name while its line changes, also when two read the same", () => {
  const rows = new Rows(), read = (...names) => rows.read({ loose: [], albums: [album("x", "", names.map((n) => thing(n)))], note: "" }).albums[0].things.map((t) => t.id);
  const one = read("a", "b", "b");
  assert.equal(new Set(one).size, 3);
  rows.wrote(one[1], "- [ ] c");
  assert.equal(rows.at(one[1]).raw, "- [ ] c");
  const id = rows.fresh();
  rows.wrote(id, "- [ ] a"); // a new one that reads as an old one, and stands above it
  assert.deepEqual(read("a", "a", "c", "b"), [id, one[0], one[1], one[2]]);
  assert.equal(new Set(read("z", "a", "c")).size, 3);
});

test("a row moves to another place and never out of the list", () => {
  assert.deepEqual([moved(["a", "b", "c"], 0, 2), moved(["a", "b", "c"], 2, 0), moved(["a", "b"], 0, 9)], [["b", "c", "a"], ["c", "a", "b"], ["b", "a"]]);
});

test("what another app shares is a name, a link or both", () => {
  assert.deepEqual(shared("Blue headphones | The Shop https://shop.example/x?a=1"), { link: "https://shop.example/x?a=1", name: "Blue headphones" });
  assert.deepEqual(shared("https://shop.example/x"), { link: "https://shop.example/x" });
  assert.deepEqual(shared("a desk lamp"), { name: "a desk lamp" });
  assert.deepEqual(shared(`${"look at this ".repeat(9)} https://shop.example/x`), { link: "https://shop.example/x" });
  assert.deepEqual(shared(""), {});
});

test("one question is asked once, and one without an answer again", async () => {
  const told = new Told();
  let asked = 0;
  const call = async () => ({ say: `answer ${++asked}`, note: "" });
  const [a, b] = await Promise.all([told.ask("x", call), told.ask("x", call)]);
  assert.deepEqual([a.say, b.say, (await told.ask("x", call)).say, (await told.ask("y", call)).say], ["answer 1", "answer 1", "answer 1", "answer 2"]);
  assert.equal((await told.ask("x", call, true)).say, "answer 3", "with a picture it is another question");
  const none = async () => { asked++; return { note: "No internet" }; };
  await told.ask("z", none); await told.ask("z", none);
  await assert.rejects(told.ask("z", async () => { throw "gone"; }));
  assert.equal((await told.ask("z", call)).say, "answer 6");
});

test("the switch is known everywhere, and a phone cannot say yes to what leaves", () => {
  const read = (f) => readFileSync(new URL(`../${f}`, import.meta.url), "utf8");
  const prefs = read("src/lib/prefs.svelte.ts"), merge = read("src-tauri/src/settings.rs"), phone = read("src-tauri/src/link/routes.rs");
  assert.ok(read("src-tauri/src/shopping/advice.rs").includes(`OFF: &str = "${OFF}"`));
  assert.ok(prefs.includes("shopClaude: s.shopping_claude !== false") && prefs.includes('shopClaude: "shopping_claude"'));
  assert.ok(merge.includes('"shopping_claude"') && !phone.includes("shopping_claude"));
});

test("a price of thousands reads like the sums beside it", async () => {
  const { priced } = await import("../src/lib/shopping/shop-logic.ts");
  for (const [file, page] of [["£1299.90", "£1,299.90"], ["£80", "£80"], ["R$1200", "R$1,200"], ["1250 SEK", "1,250 SEK"], ["ask", "ask"], ["", ""]]) assert.equal(priced(file), page);
  assert.equal((await import("../src/lib/shopping/shop-logic.ts")).sumOf([{ price: "80 CHF" }, { price: "1200.50 CHF" }]).all, "1,280.50 CHF");
});

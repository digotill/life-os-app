import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { count } from "../scripts/dev/look/count.mjs";
import { read, serve } from "../scripts/dev/look/serve.mjs";

test("the page for marking wrong faces: it saves, it answers for its folder only, and the numbers name nobody", async () => {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), "look-"));
  fs.mkdirSync(path.join(dir, "faces"));
  fs.writeFileSync(path.join(dir, "faces", "1.jpg"), "x");
  fs.writeFileSync(path.join(dir, "faces.json"), JSON.stringify({ kind: "faces", groups: [{ id: "4", title: "Mum", photos: [{ id: "1", file: "faces/1.jpg" }, { id: "2", file: "faces/2.jpg" }] }, { id: "5", title: "Dad", photos: [{ id: "3", file: "faces/3.jpg" }] }], pairs: [{ id: "4-5", a: [], b: [] }] }));
  const { server, url } = await serve(dir);
  try {
    assert.equal((await fetch(url)).status, 200);
    assert.equal((await (await fetch(`${url}groups`)).json()).sets[0].groups.length, 2);
    assert.equal((await fetch(`${url}pic/faces/1.jpg`)).status, 200);
    for (const bad of ["pic/..%2f..%2fetc%2fpasswd", "pic/faces.json", "marks.json"]) assert.equal((await fetch(url + bad)).status, 404, bad);
    assert.equal((await fetch(`${url}groups`, { headers: { origin: "http://other.example" } })).status, 403);
    await fetch(`${url}marks`, { method: "POST", body: JSON.stringify({ faces: { 4: { seen: true, wrong: ["2", "2", "9"] }, pairs: { "4-5": "same" } } }) });
    const says = count(read(dir), JSON.parse(fs.readFileSync(path.join(dir, "marks.json"), "utf8")));
    assert.deepEqual(says, ["faces: 1 of 2 groups seen, wrong 1 of 2 (50%), groups with a wrong one 1 of 1 (100%)", "  group 1: wrong 1 of 2 (50%)", "  the same person in two groups: 1 of 1 (100%) pairs, 0 not answered"]);
  } finally { server.close(); fs.rmSync(dir, { recursive: true }); }
});

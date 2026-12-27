// Lists every card of the pages: line, class, the conditions around it, its first words. tests/tutorial.test.mjs says which one has no sentence.
// node scripts/dev/cards.mjs src/routes/+page.svelte ...
import fs from "node:fs"; import { parse } from "svelte/compiler";
const files = process.argv.slice(2);
const kids = (n) => Object.entries(n).filter(([k]) => !["metadata", "expression", "start", "end", "type", "name", "attributes", "css", "options"].includes(k)).flatMap(([, v]) => (Array.isArray(v) ? v : v && typeof v === "object" ? [v] : []));
for (const f of files) {
  const src = fs.readFileSync(f, "utf8"), ast = parse(src, { modern: true }), ln = (p) => src.slice(0, p).split("\n").length; console.log("\n# " + f);
  const cls = (n) => { const a = n.attributes?.find((x) => x.type === "Attribute" && x.name === "class"); return a ? [a.value].flat().map((v) => v.data ?? "§").join("") : ""; };
  const text = (n, m = 90) => src.slice(n.start, n.end).replace(/<svg[\s\S]*?<\/svg>/g, "").replace(/<[^>]*>/g, " ").replace(/\s+/g, " ").trim().slice(0, m);
  const walk = (n, path, inside) => { if (!n || typeof n !== "object") return;
    let p = path;
    if (n.type === "IfBlock") { walk(n.consequent, [...path, "if " + src.slice(n.test.start, n.test.end).slice(0, 60)], inside); if (n.alternate) walk(n.alternate, [...path, "else"], inside); return; }
    if (n.type === "EachBlock") p = [...path, "each " + src.slice(n.expression.start, n.expression.end).slice(0, 40)];
    if (n.type === "SnippetBlock") p = [...path, "snippet " + n.expression.name];
    if (n.type === "Component" && /^[A-Z]/.test(n.name) && !/^(Glide|Ring|Icon|Select|Columns|Bars|Sure|Line|Spark|Donut|Row|DateField|Segmented|Flip)$/.test(n.name)) console.log(`  ${ln(n.start)} <${n.name}> [${p.join(" > ")}]`);
    const c = cls(n).split(/\s+/); const card = c.some((x) => ["card", "stat", "panel"].includes(x));
    if (n.type === "RegularElement" && card) { console.log(`  ${inside ? "  ." : ""}${ln(n.start)} ${n.name}.${c.join(".")} [${p.join(" > ")}] ${text(n)}`); inside = true; }
    for (const k of kids(n)) walk(k, p, inside); };
  walk(ast.fragment, [], false);
}

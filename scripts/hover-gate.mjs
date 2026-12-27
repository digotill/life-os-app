// A touch screen keeps :hover on a thing after a tap, until the next tap somewhere else. This step of the CSS build puts
// every :hover selector behind the mouse query, so no page has to remember it. The others in the same rule stay as they are.
const MOUSE = "(hover: hover) and (pointer: fine)";
const hovers = (/** @type {string} */ selector) => selector.replace(/:not\([^)]*\)/g, "").includes(":hover"); // :not(:hover) holds on touch too

/** @type {import("postcss").Plugin} */
export default {
  postcssPlugin: "hover-gate",
  Rule(rule, { AtRule }) {
    if (!rule.selector.includes(":hover")) return;
    for (let p = /** @type {any} */ (rule.parent); p; p = p.parent) if (p.type === "atrule" && /hover\s*:\s*hover/.test(p.params)) return;
    const mouse = rule.selectors.filter(hovers), rest = rule.selectors.filter((s) => !hovers(s));
    if (!mouse.length) return;
    const gate = new AtRule({ name: "media", params: MOUSE });
    gate.append(rule.clone({ selectors: mouse }));
    if (rest.length) { rule.selectors = rest; rule.after(gate); } else rule.replaceWith(gate);
  },
};

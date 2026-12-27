// To its page a half is what the window is to one page (split.css). Rules that measure by the window (vw, vh) get a twin that measures by
// the half. It is done in the browser when a second page opens, so one page costs nothing. What is said
// for a window a little narrower than usual gets one too (halfQuery).
import { byWindow, halfQuery, halfSizes } from "./split-logic";

const done = new WeakSet<CSSStyleSheet>();

function twin(at: CSSStyleSheet | CSSGroupingRule) {
  for (let i = at.cssRules.length - 1; i >= 0; i--) {
    const r = at.cssRules[i];
    // Right after the first one, so what stood over it before still does.
    if (r instanceof CSSStyleRule) { if (byWindow(r.cssText)) at.insertRule(`@container half (min-width: 0px) { ${halfSizes(r.cssText)} }`, i + 1); }
    else if (r instanceof CSSMediaRule) {
      const q = halfQuery(r.media.mediaText), all = q && halfSizes([...r.cssRules].map((x) => x.cssText).join(" "));
      twin(r);
      if (q) at.insertRule(`@container half ${q} { ${all} }`, i + 1);
    } else if (r instanceof CSSContainerRule || r instanceof CSSSupportsRule || r instanceof CSSLayerBlockRule) twin(r);
  }
}

/** For all rules that are there now. Call it again when the code of a new page has come. */
export function halfCss() {
  for (const sheet of document.styleSheets) {
    if (done.has(sheet)) continue;
    let some = false;
    try { some = !!sheet.cssRules.length; } catch { continue; } // of another site
    if (some) { done.add(sheet); twin(sheet); }
  }
}

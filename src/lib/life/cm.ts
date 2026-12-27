// CodeMirror 6 for the study problems. Loaded only when a lesson has a problem (dynamic import in ProblemBox).
import { EditorState } from "@codemirror/state";
import { EditorView, keymap, lineNumbers, highlightActiveLine } from "@codemirror/view";
import { defaultKeymap, history, historyKeymap, indentWithTab } from "@codemirror/commands";
import { HighlightStyle, StreamLanguage, syntaxHighlighting, indentOnInput, bracketMatching } from "@codemirror/language";
import { tags as t } from "@lezer/highlight";
import { cpp } from "@codemirror/lang-cpp";
import { lua } from "@codemirror/legacy-modes/mode/lua";
import { python } from "@codemirror/legacy-modes/mode/python";

// Colours are CSS variables, so the editor follows the Life OS theme and its light and dark switch.
const look = EditorView.theme({
  "&": { color: "var(--ink)", backgroundColor: "var(--card-2)", borderRadius: "10px", fontSize: "13px" },
  "&.cm-focused": { outline: "2px solid var(--focus)", outlineOffset: "1px" },
  ".cm-content": { fontFamily: "ui-monospace, Consolas, monospace", caretColor: "var(--accent)", padding: "8px 0" },
  ".cm-cursor": { borderLeftColor: "var(--accent)" },
  ".cm-gutters": { backgroundColor: "transparent", color: "var(--ink-faint)", border: "none" },
  ".cm-activeLine, .cm-activeLineGutter": { backgroundColor: "var(--hover)" },
  "&.cm-focused .cm-selectionBackground, .cm-selectionBackground": { backgroundColor: "var(--accent-tint)" },
  ".cm-scroller": { fontFamily: "ui-monospace, Consolas, monospace", lineHeight: "1.5", maxHeight: "420px" },
});

const colours = HighlightStyle.define([
  { tag: [t.keyword, t.controlKeyword, t.definitionKeyword, t.modifier], color: "var(--accent)", fontWeight: "600" },
  { tag: [t.string, t.special(t.string)], color: "var(--good)" },
  { tag: [t.number, t.bool, t.null], color: "var(--warn)" },
  { tag: [t.comment, t.lineComment, t.blockComment], color: "var(--ink-faint)", fontStyle: "italic" },
  { tag: [t.typeName, t.className, t.definition(t.variableName), t.function(t.variableName)], color: "var(--gold)" },
  { tag: [t.meta, t.processingInstruction], color: "var(--ink-soft)" },
]);

export function makeEditor(parent: HTMLElement, doc: string, lang: "cpp" | "lua" | "python", onchange: (text: string) => void, onrun: () => void): EditorView {
  return new EditorView({
    parent,
    state: EditorState.create({
      doc,
      extensions: [
        lineNumbers(), highlightActiveLine(), history(), indentOnInput(), bracketMatching(), EditorView.lineWrapping,
        keymap.of([{ key: "Mod-Enter", run: () => (onrun(), true) }, indentWithTab, ...defaultKeymap, ...historyKeymap]),
        lang === "cpp" ? cpp() : StreamLanguage.define(lang === "python" ? python : lua),
        look, syntaxHighlighting(colours),
        EditorView.updateListener.of((u) => u.docChanged && onchange(u.state.doc.toString())),
      ],
    }),
  });
}

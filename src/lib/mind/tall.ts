// About how high a card of Notes or Lists is, before it is drawn: the wall puts each card in its shortest column by it. The words are measured
// with a canvas in the font of the app. The numbers are the sizes in Tile, NoteTile and ListTile.
import { peek } from "./notes-logic";

let pen: CanvasRenderingContext2D | null | undefined;
/** The lines that `text` takes in `room` pixels. */
function lines(text: string, size: number, room: number, bold = false): number {
  pen ??= document.createElement("canvas").getContext("2d");
  if (!pen) return text.split("\n").length;
  pen.font = `${bold ? 700 : 400} ${size}px ${font}`;
  return text.split("\n").reduce((n, line) => n + Math.max(1, Math.ceil((pen!.measureText(line).width * 1.04) / room)), 0); // 1.04: a word goes whole to the next line
}
let font = "sans-serif";

const PAD = 35, SIDES = 40, TOOLS = 62;
const head = (title: string, room: number) => { font = getComputedStyle(document.body).fontFamily; return PAD + lines(title, 17, room - SIDES - TOOLS, true) * 22; };

export const noteTall = (n: { title: string; body: string }, open: boolean, room: number) => {
  const top = head(n.title, room) + 8;
  return top + (n.body ? Math.min(open ? Infinity : 5, lines(open ? n.body : peek(n.body, []), 14.5, room - SIDES)) : 1) * 21.75;
};
export const listTall = (l: { name: string; items: { text: string }[] }, open: boolean, room: number) => {
  const top = head(l.name, room) + 6, shown = open ? l.items : l.items.slice(0, 5);
  return shown.reduce((h, it) => h + 12 + lines(it.text, 14.5, room - SIDES - 33) * 21, top) + (shown.length < l.items.length || !l.items.length ? 20 : 0);
};

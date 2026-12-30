// What the line in Photos says about new photos on their way in: from a Google Takeout or the old Camera Roll into the months of Photos.
// The files are the work of src-tauri/src/review. No Svelte or Tauri imports, so `npm test` runs it.
// @ts-ignore node strips types, so the test needs the .ts extension
import { fmtNum } from "../fmt.ts";

/** What the zips and the waiting folder hold (review_state in Rust). */
export type State = {
  /** the old Camera Roll: not looked at yet, and those only in the cloud */ roll: number; cloud: number; /** nothing of it was looked at yet */ roll_new: boolean;
  zips: number; bytes: number; spent: number; freed: number; /** unpacked and not in Photos yet */ waiting: number; have: number; twice: number; bad: number;
  /** on the way into Photos, or back */ moving: boolean; moved: number; to_move: number; /** some came this way before */ came: boolean; /** why some stayed */ stayed: string;
  broken: string[]; others: number; kinds: string[]; going: boolean; zip: number; of: number; done: number; all: number; why: string;
};

const count = (n: number, one: string, many = `${one}s`) => `${fmtNum(n)} ${n === 1 ? one : many}`;
/** The old Camera Roll of OneDrive, which is read like a zip. */
export const rollSays = (s: State) => `${count(s.roll, "photo or film", "photos and films")} from your phone ${s.roll === 1 ? "is" : "are"} in the folder Camera Roll.`;
/** Beside the switch: what it does, and what there is to bring now. */
export const phoneSays = (on: boolean, roll: number) => (on ? "New ones in Camera Roll come in by themselves." : roll ? `${count(roll, "waits", "wait")} in Camera Roll. Turn this on and they come in, new ones too.` : "Turn this on and new ones in Camera Roll come in by themselves.");
export const cloudSays = (s: State) => (s.cloud ? `${fmtNum(s.cloud)} of them ${s.cloud === 1 ? "is" : "are"} only online and ${s.cloud === 1 ? "is" : "are"} downloaded first.` : "");
export const zipsSays = (s: State) => `${count(s.zips, "file")} from Google ${s.zips === 1 ? "is" : "are"} here.`;
/** How far the reading is. Before the first photo it looks through the lists of all files. */
export const goingSays = (s: State) => (!s.of ? "Looking at the files" : !s.all ? `Looking through file ${fmtNum(s.zip)} of ${fmtNum(s.of)}` : `File ${fmtNum(s.zip)} of ${fmtNum(s.of)}. ${fmtNum(s.done)} of ${count(s.all, "photo and film", "photos and films")} looked at.`);
/** What is unpacked and not in Photos. */
export const waitSays = (n: number) => `${count(n, "photo or film waits", "photos and films wait")} on this computer and ${n === 1 ? "is" : "are"} not in Photos yet.`;
export const movingSays = (s: State) => (s.to_move ? `Moving photos: ${fmtNum(s.moved)} of ${fmtNum(s.to_move)}.` : "Looking at what is there.");
export const brokenSays = (names: string[]) => (names.length ? `${names.length === 1 ? `${names[0]} is` : `${fmtNum(names.length)} files are`} broken. Download ${names.length === 1 ? "it" : "them"} from Google again${names.length === 1 ? "" : `: ${names.join(", ")}`}.` : "");

/** What the faces say of the photos that have somebody on them, and nobody with a name. */
export type Strangers = { on: boolean; /** photos that were looked at */ looked: number; /** people with a name */ named: number; keys: string[] };
/** Why the list of strangers is empty or not whole yet, "" when it is. `all`: photos in the library. */
export const strangersSay = (s: Strangers, all: number) =>
  !s.looked && !s.on ? "No faces were looked for yet. Open People and press Find people." : !s.named ? "Nobody has a name yet. Name your family and friends in People first." : s.looked < all * 0.98 ? `${fmtNum(s.looked)} of ${fmtNum(all)} photos were looked at so far${s.on ? "" : ". Open People to go on"}.` : "";

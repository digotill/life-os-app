<!-- Edit one photo or screenshot, over the big view: crop and turn, light, looks, drawing, text, hiding, a frame and the size. What is
     changed is a recipe (edit-logic.ts), so every step can be taken back. Save makes a new picture beside the original, which is only read. -->
<script lang="ts">
  import { flushSync, tick, untrack } from "svelte";
  import { onBack } from "$lib/ui/back";
  import { Sure } from "$lib/sure.svelte";
  import Segmented from "$lib/settings/Segmented.svelte";
  import Switch from "$lib/settings/Switch.svelte";
  import { pull, WHOLE, type Grip } from "../crop-logic";
  import Dial from "./Dial.svelte";
  import { drawMarks, drawMount, BACKS, finish, fontOf, fontsReady, INKS, roundOf, wideOf } from "./draw";
  import { at, auto, back, boxOf, cut, grips, hits, mirrored, mounted, moved, nextStep, noLight, NONE, plain, pulled, pullShaped, ratioOf, shaped, shapeOf, Steps, times, turned, wholeWay, zoomOf, type Edit, type Font, type Hide, type Kind, type Light, type Mark, type Mat, type Mount, type Point } from "./edit-logic";
  import { LOOKS, Shade } from "./shade";

  let { src, lossless, onsave, onclose }: { src: string; /** a picture without loss stays one */ lossless: boolean; onsave: (pic: Blob) => Promise<unknown>; onclose: () => void } = $props();

  type Tool = "crop" | "light" | "looks" | "draw" | "text" | "hide" | "mount" | "size";
  const TOOLS: [Tool, string, string][] = [
    ["crop", "Crop", "M7 2.8v11.4A2.8 2.8 0 0 0 9.8 17h11.4M2.8 7h11.4A2.8 2.8 0 0 1 17 9.800v11.4"],
    ["light", "Light", "M12 8.200a3.8 3.8 0 1 1 0 7.6 3.8 3.8 0 0 1 0-7.600zM12 2.800v2M12 19.200v2M2.8 12h2M19.2 12h2M5.5 5.500l1.4 1.400M17.1 17.100l1.4 1.400M5.5 18.500l1.4-1.400M17.1 6.900l1.4-1.4"],
    ["looks", "Looks", "M9.2 4.200a5.2 5.2 0 1 1 0 10.4 5.2 5.2 0 0 1 0-10.400zM14.8 9.400a5.2 5.2 0 1 1 0 10.4 5.2 5.2 0 0 1 0-10.400z"],
    ["draw", "Draw", "M4.2 19.800l1-4.600L16.4 4a2.2 2.2 0 0 1 3.1 0l.5.5a2.2 2.2 0 0 1 0 3.100L8.8 18.800zM14 6.400l3.6 3.6"],
    ["text", "Text", "M5 7V4.800h14V7M12 4.800v14.400M9 19.200h6"],
    ["hide", "Hide", "M4 4h5v5H4zM15 4h5v5h-5zM9.5 9.500h5v5h-5zM4 15h5v5H4zM15 15h5v5h-5z"],
    ["mount", "Frame", "M5.5 3.500h13a2 2 0 0 1 2 2v13a2 2 0 0 1-2 2h-13a2 2 0 0 1-2-2v-13a2 2 0 0 1 2-2zM8 8h8v8H8z"],
    ["size", "Size", "M14 4h6v6M20 4l-6.5 6.500M10 20H4v-6M4 20l6.5-6.5"],
  ];
  const KEPT = "lifeos.editor"; // the tool, the colour and the sizes from last time
  const was = (() => { try { return JSON.parse(localStorage.getItem(KEPT) ?? "{}") ?? {}; } catch { return {}; } })();

  let tool = $state<Tool>(TOOLS.some(([t]) => t === was.tool) ? was.tool : "crop");
  let e = $state.raw<Edit>(NONE);
  const steps = new Steps();
  let canBack = $state(false), canNext = $state(false);
  let before = $state(false); // shows the picture as it was
  let pic = $state({ w: 0, h: 0 }); // the size of the picture itself
  let room = $state({ w: 0, h: 0 }), dpr = $state(devicePixelRatio);
  let box = $state<HTMLElement>(), img = $state<HTMLImageElement>(), stage = $state<HTMLElement>();
  let glass = $state<HTMLCanvasElement>(), over = $state<HTMLCanvasElement>(), under = $state<HTMLCanvasElement>();
  let busy = $state(""), problem = $state(""), said = $state("");
  const sure = new Sure();

  function change(next: Edit, what = "") {
    if (busy) return;
    steps.note(e, what, performance.now());
    e = next; before = false; problem = said = "";
    canBack = true; canNext = false;
  }
  const set = (part: Partial<Edit>, what = "") => change({ ...e, ...part }, what);
  function go(to: "past" | "next") {
    typed();
    e = steps.go(e, to);
    canBack = !!steps.past.length; canNext = !!steps.next.length; before = false;
    if (!e.marks.some((k) => k.id === chosen)) chosen = 0;
  }

  // ---- The picture: a copy of 3,000 px at most to work on, all of it to save ----
  let shade: Shade | undefined, tiny = $state.raw<HTMLCanvasElement>();
  const NEAR = 3000;
  const bitmap = (i: HTMLImageElement, most: number) => { const k = Math.min(1, most / Math.max(i.naturalWidth, i.naturalHeight)); return createImageBitmap(i, { premultiplyAlpha: "none", ...(k < 1 ? { resizeWidth: Math.round(i.naturalWidth * k), resizeHeight: Math.round(i.naturalHeight * k), resizeQuality: "high" as const } : {}) }); };
  let gone = false;
  $effect(() => () => { gone = true; shade?.end(); cancelAnimationFrame(frame); clearTimeout(quiet); });
  async function there(i: HTMLImageElement) {
    try {
      const [b] = await Promise.all([bitmap(i, NEAR), fontsReady()]);
      if (gone) return;
      shade = new Shade(glass);
      glass!.addEventListener("webglcontextlost", () => { if (!gone) problem = "The graphics card stopped. Close the editor and open it again."; });
      shade.hold(b, i.naturalWidth, i.naturalHeight);
      const k = 160 / Math.max(b.width, b.height);
      tiny = document.createElement("canvas");
      tiny.width = Math.max(1, Math.round(b.width * k)); tiny.height = Math.max(1, Math.round(b.height * k));
      const g = tiny.getContext("2d")!;
      g.imageSmoothingQuality = "high"; g.drawImage(b, 0, 0, tiny.width, tiny.height);
      b.close();
      pic = { w: i.naturalWidth, h: i.naturalHeight };
      await tick();
      paint();
      if (gone || leaves) return;
      stands = true;
      flushSync();
      fly(false);
    } catch (x) { stands = true; problem = typeof x === "string" ? x : "This picture could not be opened here."; }
  }

  // ---- What stands on the screen ----
  let z = $state(1), pan = $state({ x: 0, y: 0 });
  const whole = $derived(tool === "crop");
  const shape = $derived(shapeOf(pic.w, pic.h, e.turn));
  const cutting = $derived(pic.w ? cut(pic.w, pic.h, e) : { w: 1, h: 1, way: [1, 0, 0, 1, 0, 0] as Mat });
  const face = $derived(whole ? { w: shape.w, h: shape.h } : { w: cutting.w, h: cutting.h }); // the picture as it shows, in its own px
  const mount = $derived<Mount>(whole || before ? NONE.mount : e.mount);
  const all = $derived(mounted(face.w, face.h, mount));
  const fit = $derived(pic.w ? Math.min(room.w / all.w, room.h / all.h, 4) * (whole ? 1 : z) : 0); // a tiny one is shown larger, or nobody can hold its corners
  const way = $derived<Mat>(whole ? (pic.w ? wholeWay(pic.w, pic.h, e) : [1, 0, 0, 1, 0, 0]) : cutting.way);
  const fine = $derived(Math.min(1, fit * dpr, 5000 / Math.max(face.w, face.h))); // px of the canvas for one of the picture

  let frame = 0, lit = "";
  $effect(() => { void [e, way, face, fine, all, fit, mount, before, draft, typing, tool]; cancelAnimationFrame(frame); frame = requestAnimationFrame(paint); });
  function paint() {
    if (!shade || !over || !pic.w || !fit || busy) return;
    const w = Math.max(1, Math.round(face.w * fine)), h = Math.max(1, Math.round(face.h * fine)), to = times([w / face.w, 0, 0, h / face.h, 0, 0], way);
    const now = JSON.stringify([w, h, to, before, e.light, e.look, e.much]);
    if (now !== lit) { lit = now; shade.edit(w, h, to, before ? NONE : e); }
    if (over.width !== w) over.width = w;
    if (over.height !== h) over.height = h;
    const g = over.getContext("2d")!;
    g.setTransform(1, 0, 0, 1, 0, 0); g.clearRect(0, 0, w, h);
    if (!before) drawMarks(g, draft ? [...e.marks, draft] : e.marks, to, shade.canvas, typing?.id);
    if (under && mount.back !== "none") {
      const k = Math.min(1, 1600 / Math.max(all.w, all.h)), u = under.getContext("2d")!; // soft things only: a small one will do
      under.width = Math.round(all.w * k); under.height = Math.round(all.h * k);
      u.scale(k, k); drawMount(u, face.w, face.h, mount, shade.canvas);
    }
  }

  // It opens out of the photo in the big view and goes back into it. The picture itself moves, the rest fades in around it.
  let stands = $state(false), leaves = false;
  const photo = () => box?.closest(".view")?.querySelector<HTMLElement>("[data-flies]")?.getBoundingClientRect();
  function fly(back: boolean) {
    const how = { duration: back ? 180 : 260, easing: "cubic-bezier(0.23, 1, 0.32, 1)", fill: back ? "forwards" : "backwards" } as const, turns = (l: Keyframe[]) => (back ? l.reverse() : l);
    const own = stage!.getBoundingClientRect(), a = photo(), same = !e.turn && mount.back === "none" && z === 1 && Math.abs((a?.width ?? 0) / (a?.height || 1) - own.width / own.height) < 0.02;
    const list = [...box!.querySelectorAll<HTMLElement>(".ground, .cut, .top, .side, .line")].map((x) => x.animate(turns([{ opacity: 0 }, { opacity: 1 }]), how));
    list.push(stage!.animate(turns(a?.width && own.width && same ? [{ transformOrigin: "0 0", transform: `translate(${a.left - own.left}px, ${a.top - own.top}px) scale(${a.width / own.width}, ${a.height / own.height})` }, { transformOrigin: "0 0", transform: "none" }] : [{ opacity: 0 }, { opacity: 1 }]), how));
    return Promise.all(list.map((x) => x.finished)).catch(() => {});
  }
  /** False: it stays, as there are changes to lose. The second time it goes. */
  function leave() {
    if (leaves || busy) return false;
    if (typing) { typed(); return false; }
    let ends = plain(e) || !pic.w;
    if (!ends) sure.hit("leave", () => (ends = true));
    if (!ends) return false;
    leaves = true;
    (stands && stage && fit ? fly(true) : Promise.resolve()).then(onclose);
  }
  $effect(() => onBack(leave));

  /** Another tool: the picture goes from its place to the new one, from the whole of it to its cut or back. */
  function take(t: Tool) {
    if (t === tool || busy) return;
    typed(); steps.rest();
    const old = tool, a = stage?.getBoundingClientRect(), f = e.frame;
    tool = t; chosen = 0; z = 1; pan = { x: 0, y: 0 };
    save_();
    if ((old === "crop") === (t === "crop") || !a?.width || !stage) return;
    flushSync();
    cancelAnimationFrame(frame); paint();
    const b = stage.getBoundingClientRect(), into = old === "crop";
    // where the cut lay in the whole picture
    const p = into ? { x: a.left + f.x * a.width, y: a.top + f.y * a.height, w: f.w * a.width } : { x: a.left - (f.x * a.width) / f.w, y: a.top - (f.y * a.height) / f.h, w: a.width / f.w };
    if (mount.back !== "none" || (!into && e.mount.back !== "none")) return;
    stage.animate([{ transformOrigin: "0 0", transform: `translate(${p.x - b.left}px, ${p.y - b.top}px) scale(${p.w / b.width})` }, { transformOrigin: "0 0", transform: "none" }], { duration: 220, easing: "cubic-bezier(0.23, 1, 0.32, 1)" });
  }
  const save_ = () => { try { localStorage.setItem(KEPT, JSON.stringify({ tool, ink, sizes, font })); } catch { /* full: the next one starts as new */ } };

  // ---- Crop ----
  const GRIPS: [Grip, string][] = [["nw", "Top left corner"], ["n", "Top side"], ["ne", "Top right corner"], ["e", "Right side"], ["se", "Bottom right corner"], ["s", "Bottom side"], ["sw", "Bottom left corner"], ["w", "Left side"]];
  const SHAPES: [string, string][] = [["", "Free"], ["own", "As it is"], ["1:1", "Square"], ["4:5", "4:5"], ["5:4", "5:4"], ["2:3", "2:3"], ["3:2", "3:2"], ["9:16", "9:16"], ["16:9", "16:9"]];
  let lock = $state("");
  const seen = $derived(e.flipX !== e.flipY ? -1 : 1); // in a mirrored picture a lean goes the other way
  const inFrame = $derived(lock ? (lock === "own" ? 1 : (ratioOf(lock) * shape.h) / shape.w) : 0); // width / height, where the picture is 1 x 1
  const LEAST = 48; // px on the screen
  const least = () => ({ w: Math.min(1, LEAST / (shape.w * fit)), h: Math.min(1, LEAST / (shape.h * fit)) });
  const pullTo = (f: Edit["frame"], g: Grip, dx: number, dy: number) => (inFrame ? pullShaped(f, g, dx, dy, least(), inFrame) : pull(f, g, dx, dy, least()));
  function lockTo(s: string) { lock = s; if (inFrame) set({ frame: shaped(e.frame, inFrame) }); }
  function turn(right: boolean) { change(turned(e, right)); if (lock.includes(":")) lock = lock.split(":").reverse().join(":"); }
  let held: { id: number; grip: Grip; x: number; y: number; was: Edit["frame"] } | undefined;
  function down(v: PointerEvent, grip: Grip) {
    if (v.button || held || busy) return;
    v.stopPropagation();
    (v.currentTarget as HTMLElement).setPointerCapture(v.pointerId);
    steps.rest();
    held = { id: v.pointerId, grip, x: v.clientX, y: v.clientY, was: e.frame };
  }
  function move(v: PointerEvent) {
    if (held?.id !== v.pointerId) return;
    const f = pullTo(held.was, held.grip, (v.clientX - held.x) / (shape.w * fit), (v.clientY - held.y) / (shape.h * fit));
    if (f.x !== e.frame.x || f.y !== e.frame.y || f.w !== e.frame.w || f.h !== e.frame.h) set({ frame: f }, "frame");
  }
  const up = (v: PointerEvent) => { if (held?.id === v.pointerId) { held = undefined; steps.rest(); } };
  const ARROWS: Record<string, Point> = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] };
  function arrows(v: KeyboardEvent, grip: Grip) {
    const by = v.shiftKey ? 0.05 : 0.01, d = ARROWS[v.key];
    if (!d || busy) return;
    v.preventDefault();
    set({ frame: pullTo(e.frame, grip, d[0] * by, d[1] * by) }, `keys ${grip}`);
  }

  // ---- Light and looks ----
  const PARTS: [string, [Light, string][]][] = [
    ["Light", [["exposure", "Brightness"], ["contrast", "Contrast"], ["highlights", "Highlights"], ["shadows", "Shadows"], ["whites", "Whites"], ["blacks", "Blacks"]]],
    ["Colour", [["warmth", "Warmth"], ["tint", "Tint"], ["saturation", "Saturation"], ["vibrance", "Vibrance"]]],
    ["Detail", [["clarity", "Clarity"], ["sharpness", "Sharpness"], ["vignette", "Dark edges"], ["grain", "Grain"]]],
  ];
  const light = (k: Light, v: number) => set({ light: { ...e.light, [k]: v } }, k);
  function byItself() { const g = tiny?.getContext("2d"); if (g) set({ light: { ...e.light, ...auto(g.getImageData(0, 0, tiny!.width, tiny!.height).data) } }); }
  let small = $state.raw<Record<string, string>>({}); // look -> its little picture
  let lightNow = ""; // the light they were made with
  $effect(() => {
    if (tool !== "looks" || !pic.w || !tiny) return;
    const l = untrack(() => e.light);
    if (lightNow === JSON.stringify(l)) return;
    lightNow = JSON.stringify(l);
    try {
      const s = new Shade(), w = 156, h = 116, k = Math.max(w / tiny.width, h / tiny.height), out: Record<string, string> = {};
      s.hold(tiny, tiny.width, tiny.height);
      for (const x of LOOKS) { s.draw(w, h, [k, 0, 0, k, (w - tiny.width * k) / 2, (h - tiny.height * k) / 2], l, x.id, 100); out[x.id] = s.canvas.toDataURL("image/jpeg", 0.85); }
      s.end(); small = out;
    } catch { /* the names are enough */ }
  });

  // ---- Marks: drawing, text and hiding ----
  let ink = $state<string>(/^#[0-9a-f]{6}$/i.test(was.ink) ? was.ink : INKS[0][0]);
  let kind = $state<Kind | "move">("arrow");
  let font = $state<Font>(["sans", "hand", "serif"].includes(was.font) ? was.font : "sans"), plate = $state(false), full = $state(false), cover = $state<Hide>("pixel");
  let sizes = $state<Record<string, number>>({ pen: 22, marker: 45, arrow: 28, line: 22, box: 22, oval: 22, step: 40, text: 45, hide: 40, ...(was.sizes ?? {}) });
  const PART: Record<string, number> = { step: 0.1, text: 0.2, hide: 0.06 }; // the largest one, as a part of the picture
  const long = $derived(Math.max(cutting.w, cutting.h));
  const pxOf = (k: string, v: number) => Math.max(1, long * (PART[k] ?? 0.05) * (v / 100) ** 1.6);
  const partOf = (k: Mark) => Math.round(Math.min(1, (k.size * zoomOf(times(cutting.way, k.m))) / (long * (PART[k.kind] ?? 0.05))) ** (1 / 1.6) * 100);
  const makes = $derived<Kind | "move">(tool === "text" ? "text" : tool === "hide" ? "hide" : tool === "draw" ? kind : "move");
  const marking = $derived(tool === "draw" || tool === "text" || tool === "hide");
  let chosen = $state(0), draft = $state.raw<Mark>(), typing = $state.raw<Mark>(), area = $state<HTMLTextAreaElement>();
  const picked = $derived(typing ?? e.marks.find((k) => k.id === chosen));
  const now_ = $derived<string>(picked?.kind ?? makes); // whose size and colour the panel shows
  let last = 0;
  const wayOf = (k: Mark) => times(cutting.way, k.m); // from the mark to the cut picture
  const put = (k: Mark, what = "") => set({ marks: e.marks.map((x) => (x.id === k.id ? k : x)) }, what && `${what} ${k.id}`);
  /** Changes the one that is picked, else how the next one will be. */
  function alter(part: Partial<Mark>, what: string) {
    if (typing) typing = { ...typing, ...part };
    else if (picked) put({ ...picked, ...part }, what);
  }
  function inkTo(c: string) { ink = c; alter({ color: c }, "ink"); save_(); }
  function sizeTo(v: number) { sizes[now_] = v; if (picked) alter({ size: pxOf(picked.kind, v) / zoomOf(wayOf(picked)) }, "size"); save_(); }
  function remove() { if (typing) { typing = undefined; return; } if (!chosen) return; set({ marks: e.marks.filter((k) => k.id !== chosen) }); chosen = 0; }
  /** The typing is over: the words stand on the picture. An empty text goes. */
  function typed() {
    const k = typing;
    if (!k) return;
    typing = undefined;
    const old = e.marks.find((x) => x.id === k.id), words = (k.text ?? "").trimEnd();
    if (!words) { if (old) set({ marks: e.marks.filter((x) => x.id !== k.id) }); return; }
    if (JSON.stringify(old) !== JSON.stringify({ ...k, text: words })) set({ marks: old ? e.marks.map((x) => (x.id === k.id ? { ...k, text: words } : x)) : [...e.marks, { ...k, text: words }] });
    chosen = k.id;
  }
  async function type(k: Mark) { chosen = k.id; typing = k; await tick(); area?.focus(); area?.setSelectionRange(area.value.length, area.value.length); }

  const spot = (v: { clientX: number; clientY: number }): Point => { const r = over!.getBoundingClientRect(); return [((v.clientX - r.left) / r.width) * cutting.w, ((v.clientY - r.top) / r.height) * cutting.h]; };
  type Drag = { id: number; do: "draw" | "shape" | "move" | "grip" | "grow" | "pan"; from: Point; mark?: Mark; n?: number; x: number; y: number; far?: boolean };
  let drag: Drag | undefined, spaced = $state(false);
  function press(v: PointerEvent) {
    if (whole || drag || busy || !pic.w) return;
    const el = v.currentTarget as HTMLElement, p = spot(v);
    if (v.button === 1 || (!v.button && spaced)) { el.setPointerCapture(v.pointerId); drag = { id: v.pointerId, do: "pan", from: [pan.x, pan.y], x: v.clientX, y: v.clientY }; v.preventDefault(); return; }
    if (v.button) return;
    v.preventDefault(); // no text of the page gets picked, and the box to type in keeps the focus
    const typed_ = !!typing, was_ = chosen; // beside one that is not picked a new one begins
    typed();
    if (!marking) { if (z > 1) { el.setPointerCapture(v.pointerId); drag = { id: v.pointerId, do: "pan", from: [pan.x, pan.y], x: v.clientX, y: v.clientY }; } return; }
    el.setPointerCapture(v.pointerId); steps.rest();
    const base = { id: v.pointerId, from: p, x: v.clientX, y: v.clientY };
    const on = makes === "pen" || makes === "marker" ? undefined : e.marks.findLast((k) => { const m = wayOf(k); return hits(k, at(back(m), p), (makes === "move" || k.id === was_ ? 7 : 2) / fit / zoomOf(m), wideOf(k)); });
    if (on) { chosen = on.id; drag = { ...base, do: "move", mark: on }; return; }
    chosen = 0;
    if (makes === "move" || (typed_ && makes === "text")) { if (z > 1) drag = { ...base, do: "pan", from: [pan.x, pan.y] }; return; }
    const k: Mark = { id: (last = Math.max(last, ...e.marks.map((x) => x.id)) + 1), kind: makes, m: back(cutting.way), pts: [p], size: pxOf(makes, sizes[makes]), color: ink };
    if (makes === "text") { type({ ...k, pts: [[p[0], p[1] - k.size * 0.6]], text: "", font, full: plate }); return; }
    if (makes === "step") { set({ marks: [...e.marks, { ...k, text: nextStep(e.marks) }] }); chosen = k.id; drag = { ...base, do: "move", mark: e.marks.at(-1) }; return; }
    if (makes === "pen" || makes === "marker") { draft = k; drag = { ...base, do: "draw" }; return; }
    drag = { ...base, do: "shape", mark: { ...k, pts: [p, p], full: full && (makes === "box" || makes === "oval"), ...(makes === "hide" ? { hide: cover } : {}) } };
  }
  /** With Shift a line stands straight or at 45 degrees, and a box is a square. */
  function even(k: Mark, [ax, ay]: Point, [x, y]: Point): Point {
    const dx = x - ax, dy = y - ay;
    if (k.kind === "line" || k.kind === "arrow") { const a = (Math.round(Math.atan2(dy, dx) / (Math.PI / 4)) * Math.PI) / 4, d = Math.hypot(dx, dy); return [ax + Math.cos(a) * d, ay + Math.sin(a) * d]; }
    const d = Math.max(Math.abs(dx), Math.abs(dy));
    return [ax + Math.sign(dx || 1) * d, ay + Math.sign(dy || 1) * d];
  }
  function drags(v: PointerEvent) {
    if (!drag || drag.id !== v.pointerId) return;
    const p = spot(v), k = drag.mark;
    if (!drag.far && drag.do !== "draw" && Math.hypot(v.clientX - drag.x, v.clientY - drag.y) < 4) return;
    drag.far = true;
    if (drag.do === "pan") pan = held_(drag.from[0] + v.clientX - drag.x, drag.from[1] + v.clientY - drag.y);
    else if (drag.do === "draw" && draft) { const q = draft.pts.at(-1)!; if (Math.hypot(p[0] - q[0], p[1] - q[1]) * fit > 1.5) draft = { ...draft, pts: [...draft.pts, p] }; }
    else if (drag.do === "shape" && k) draft = { ...k, pts: [drag.from, v.shiftKey ? even(k, drag.from, p) : p] };
    else if (k) {
      const m = back(wayOf(k)), a = at(m, drag.from), b = at(m, p);
      if (drag.do === "move") put(moved(k, b[0] - a[0], b[1] - a[1]), "move");
      else if (drag.do === "grip") { const g = grips(k), other = k.kind === "line" || k.kind === "arrow" ? g[1 - drag.n!] : g[(drag.n! + 2) % 4]; put(pulled(k, drag.n!, v.shiftKey ? even(k, other, b) : b), "grip"); }
      else { const o = boxOf(k, wideOf(k)), c: Point = k.kind === "step" ? k.pts[0] : [o.x, o.y], was = Math.hypot(a[0] - c[0], a[1] - c[1]) || 1; put({ ...k, size: Math.max(4, (k.size * Math.hypot(b[0] - c[0], b[1] - c[1])) / was) }, "grow"); }
    }
  }
  function drop(v: PointerEvent, ends = false) {
    if (!drag || drag.id !== v.pointerId) return;
    const d = drag;
    drag = undefined;
    if (draft && !ends) { const k = draft; set({ marks: [...e.marks, k] }); if (k.kind !== "pen" && k.kind !== "marker") chosen = k.id; }
    draft = undefined;
    steps.rest();
    if (d.do === "move" && !d.far && d.mark?.kind === "text" && v.type === "pointerup" && (makes === "text" || twice(d.mark.id))) type(d.mark);
  }
  let hit = { id: 0, at: 0 };
  const twice = (id: number) => { const t = performance.now(), yes = hit.id === id && t - hit.at < 450; hit = { id, at: t }; return yes; };
  function hold(v: PointerEvent, how: "grip" | "grow", n = 0) {
    if (v.button || drag || !picked || busy) return;
    v.stopPropagation(); v.preventDefault();
    const k = picked;
    typed();
    (v.currentTarget as HTMLElement).setPointerCapture(v.pointerId); steps.rest();
    drag = { id: v.pointerId, do: how, from: spot(v), mark: k, n, x: v.clientX, y: v.clientY };
  }
  /** The corners and the grips of the picked mark, on the screen. */
  const ring = $derived.by(() => {
    if (!picked || whole || !fit) return;
    const m = times([fit, 0, 0, fit, 0, 0], times(cutting.way, picked.m)), b = boxOf(picked, wideOf(picked)), p = picked.kind === "pen" || picked.kind === "marker" || picked.kind === "line" || picked.kind === "arrow" ? picked.size / 2 : picked.kind === "text" ? picked.size * 0.12 : 0;
    const box = ([[b.x - p, b.y - p], [b.x + b.w + p, b.y - p], [b.x + b.w + p, b.y + b.h + p], [b.x - p, b.y + b.h + p]] as Point[]).map((q) => at(m, q));
    return { m, box, grips: grips(picked).map((q) => at(m, q)), grow: picked.kind === "text" || picked.kind === "step" ? box[2] : undefined, line: picked.kind === "line" || picked.kind === "arrow" };
  });

  // ---- Closer: the wheel goes to where the mouse is ----
  const held_ = (x: number, y: number) => { const w = Math.max(0, (all.w * fit - room.w) / 2 + 40), h = Math.max(0, (all.h * fit - room.h) / 2 + 40); return z <= 1 ? { x: 0, y: 0 } : { x: Math.max(-w, Math.min(w, x)), y: Math.max(-h, Math.min(h, y)) }; };
  function closer(to: number, v?: { clientX: number; clientY: number }) {
    if (whole || typing) return;
    const r = box!.querySelector(".room")!.getBoundingClientRect(), x = v ? v.clientX - r.left - r.width / 2 : 0, y = v ? v.clientY - r.top - r.height / 2 : 0, old = z;
    z = Math.max(1, Math.min(12, to));
    pan = held_(x - ((x - pan.x) * z) / old, y - ((y - pan.y) * z) / old);
  }
  function wheel(node: HTMLElement) {
    const f = (v: WheelEvent) => { v.preventDefault(); if (!drag) closer(z * Math.exp(-Math.max(-60, Math.min(60, v.deltaY)) * 0.004), v); };
    node.addEventListener("wheel", f, { passive: false });
    return { destroy: () => node.removeEventListener("wheel", f) };
  }

  // ---- The end ----
  const out = $derived.by(() => { const s = mounted(cutting.w, cutting.h, e.mount); return { w: Math.max(1, Math.round(s.w * e.scale)), h: Math.max(1, Math.round(s.h * e.scale)), full: s.w }; });
  /** The finished picture in its full quality. */
  async function made(kind: "image/png" | "image/jpeg"): Promise<Blob> {
    const near = Math.max(pic.w, pic.h) <= NEAR, b = await bitmap(img!, shade!.most);
    try {
      if (!near) shade!.hold(b, pic.w, pic.h);
      const c = cut(pic.w, pic.h, e), k = Math.min(1, shade!.most / Math.max(c.w, c.h)), w = Math.round(c.w * k), h = Math.round(c.h * k), way = times([w / c.w, 0, 0, h / c.h, 0, 0], c.way);
      shade!.edit(w, h, way, e);
      let done = finish(shade!.canvas, w, h, way, e);
      if (e.scale < 1) {
        for (let left = e.scale; left < 1; ) { // by halves, so that thin lines stay
          const by = Math.max(0.5, left), s = document.createElement("canvas"), end = by === left;
          s.width = end ? out.w : Math.round(done.width * by); s.height = end ? out.h : Math.round(done.height * by);
          const g = s.getContext("2d")!;
          g.imageSmoothingQuality = "high"; g.drawImage(done, 0, 0, s.width, s.height);
          done = s; left = end ? 1 : left / by;
        }
      }
      const p = await new Promise<Blob | null>((r) => done.toBlob(r, kind, 0.95));
      if (!p) throw "This picture is too large to edit here.";
      return p;
    } finally {
      b.close(); lit = "";
      if (!near && !gone) { const s = await bitmap(img!, NEAR); shade!.hold(s, pic.w, pic.h); s.close(); }
    }
  }
  async function work(name: string, job: () => Promise<unknown>, fails: string) {
    typed();
    if (busy || !pic.w) return;
    busy = name; problem = said = "";
    await tick(); await new Promise((r) => setTimeout(r)); // the word shows before the work
    try { await job(); } catch (x) { problem = typeof x === "string" ? x : fails; }
    busy = "";
    cancelAnimationFrame(frame); frame = requestAnimationFrame(paint);
  }
  const save = () => { typed(); if (!plain(e)) return work("save", async () => onsave(await made(lossless ? "image/png" : "image/jpeg")), "This picture was not saved. Press Save once more."); };
  let quiet: ReturnType<typeof setTimeout>;
  const copy = () => work("copy", async () => { await navigator.clipboard.write([new ClipboardItem({ "image/png": made("image/png") })]); said = "Copied"; clearTimeout(quiet); quiet = setTimeout(() => (said = ""), 2500); }, "Not copied. Click into Life OS and press Copy once more.");

  // The keys stay in here: an arrow must not go on to the next photo, nor Delete take it away.
  function key(v: KeyboardEvent) {
    const k = v.key.toLowerCase(), writes = v.target === area || (v.target instanceof HTMLInputElement && v.target.type !== "range" && v.target.type !== "color");
    if (v.key === "Tab") return;
    v.stopPropagation();
    if (v.key === "Escape") { v.preventDefault(); if (typing) typed(); else if (chosen) chosen = 0; else leave(); return; }
    if (v.ctrlKey || v.metaKey) {
      if (k === "s") { v.preventDefault(); save(); }
      else if (writes) return;
      else if (k === "z" || k === "y") { v.preventDefault(); go(k === "y" || v.shiftKey ? "next" : "past"); }
      else if (k === "c") { v.preventDefault(); copy(); }
      return;
    }
    if (writes) return;
    if ((v.key === "Delete" || v.key === "Backspace") && chosen) { v.preventDefault(); remove(); }
    else if (v.key === " " && !(v.target as Element).closest?.("button")) { v.preventDefault(); spaced = true; }
    else if (ARROWS[v.key] && picked && !(v.target as Element).closest?.("input, [role=radiogroup]")) {
      v.preventDefault();
      const m = back(wayOf(picked)), by = (v.shiftKey ? 10 : 1) / fit, a = at(m, [0, 0]), b = at(m, [ARROWS[v.key][0] * by, ARROWS[v.key][1] * by]);
      put(moved(picked, b[0] - a[0], b[1] - a[1]), "keys");
    }
  }
  const KINDS: [Kind | "move", string, string][] = [
    ["move", "Move", "M6 3.500l12 8.7-5.3 1 3 5.6-2.5 1.3-2.9-5.700L6 18z"], ["pen", "Pen", "M4 17c3-9 6-11 7-9s-3 8-1 9 4-6 6-6 1 4 4 4"], ["marker", "Marker", "M4.5 19.500h7M7 16l-1-4 9-8 4.5 4.5-8 9-4 .5z"], ["arrow", "Arrow", "M5 19L19 5M9.5 5H19v9.5"], ["line", "Line", "M5 19L19 5"], ["box", "Box", "M6 5h12a1.5 1.5 0 0 1 1.5 1.500v11A1.5 1.5 0 0 1 18 19H6a1.5 1.5 0 0 1-1.5-1.500v-11A1.5 1.5 0 0 1 6 5z"], ["oval", "Oval", "M12 5c4.7 0 8 3 8 7s-3.3 7-8 7-8-3-8-7 3.3-7 8-7z"], ["step", "Number", "M12 3.500a8.5 8.5 0 1 1 0 17 8.5 8.5 0 0 1 0-17zM10.3 9.200L12.5 8v8"],
  ];
  const BACKS_: [Mount["back"], string][] = [["none", "None"], ["own", "Its colours"], ["white", "White"], ["black", "Black"], ["dawn", "Dawn"], ["sea", "Sea"], ["leaf", "Leaf"], ["plum", "Plum"]];
  const mountTo = (part: Partial<Mount>, what = "") => set({ mount: { ...e.mount, ...part } }, what);
  const HINT: Partial<Record<Kind | "move", string>> = { move: "Press a thing on the picture to change it.", text: "Press where the words go.", hide: "Draw a box over what nobody should read.", step: "Each press puts the next number." };
  const resets = $derived<Record<Tool, Partial<Edit>>>({ crop: { turn: 0, flipX: false, flipY: false, tilt: 0, frame: { ...WHOLE } }, light: { light: noLight() }, looks: { look: "", much: 100 }, draw: { marks: e.marks.filter((k) => k.kind === "text" || k.kind === "hide") }, text: { marks: e.marks.filter((k) => k.kind !== "text") }, hide: { marks: e.marks.filter((k) => k.kind !== "hide") }, mount: { mount: NONE.mount }, size: { scale: 1 } });
  const fresh = $derived(JSON.stringify({ ...e, ...resets[tool] }) === JSON.stringify(e));
  function reset() { typing = undefined; set(resets[tool]); chosen = 0; if (tool === "crop") lock = ""; }
</script>

<svelte:window onkeydowncapture={(v) => { if (v.target instanceof Node && box?.contains(v.target)) return; key(v); }} onkeyup={(v) => { if (v.key === " ") spaced = false; }} onblur={() => (spaced = false)} onresize={() => (dpr = devicePixelRatio)} />

{#snippet colours()}
  <div class="inks" role="group" aria-label="Colour">
    {#each INKS as [c, name] (c)}<button class="ink" class:on={(picked?.color ?? ink) === c} style:--c={c} aria-label={name} aria-pressed={(picked?.color ?? ink) === c} onclick={() => inkTo(c)}></button>{/each}
    <label class="ink own" class:on={!INKS.some(([c]) => c === (picked?.color ?? ink))} style:--c={picked?.color ?? ink}><input type="color" value={picked?.color ?? ink} aria-label="Your own colour" oninput={(v) => inkTo(v.currentTarget.value)} /></label>
  </div>
{/snippet}

<!-- svelte-ignore a11y_no_static_element_interactions -->
<div class="editor" class:stands bind:this={box} onkeydown={key} data-nohold>
  <div class="ground"></div>
  <img bind:this={img} {src} crossorigin="anonymous" alt="" decoding="async" onload={(v) => there(v.currentTarget as HTMLImageElement)} onerror={() => { stands = true; problem = "This picture could not be shown."; }} />

  <div class="top">
    <button class="btn" class:pri={sure.key === "leave"} disabled={!!busy} onclick={leave}>{sure.key === "leave" ? "Drop the changes?" : "Cancel"}</button>
    <span class="gap"></span>
    <button class="round" aria-label="Undo" disabled={!canBack || !!busy} onclick={() => go("past")}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 9.500h10a5.5 5.5 0 0 1 0 11H9M8 5L3.5 9.5 8 14" /></svg></button>
    <button class="round" aria-label="Redo" disabled={!canNext || !!busy} onclick={() => go("next")}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 9.500H10a5.5 5.5 0 0 0 0 11h5M16 5l4.5 4.500L16 14" /></svg></button>
    <button class="btn" class:lit={before} aria-pressed={before} disabled={plain(e) || !!busy} onclick={() => { typed(); before = !before; }}>Before</button>
    <span class="gap"></span>
    <button class="btn copy" disabled={!pic.w || !!busy} onclick={copy}>{busy === "copy" ? "Copying…" : "Copy"}</button>
    <button class="btn pri" disabled={!!busy || !fit || (plain(e) && !typing)} onclick={save}>{busy === "save" ? "Saving…" : "Save a copy"}</button>
  </div>

  <div class="room" class:far={z > 1} class:spaced use:wheel bind:clientWidth={room.w} bind:clientHeight={room.h} onpointerdown={press} onpointermove={drags} onpointerup={(v) => drop(v)} onpointercancel={(v) => drop(v, true)} onlostpointercapture={(v) => drop(v)}
    class:pens={marking && makes !== "move" && makes !== "text"} class:texts={makes === "text"}>
    <div class="stage" bind:this={stage} style:width="{all.w * fit}px" style:height="{all.h * fit}px" style:left="{Math.round((room.w - all.w * fit) / 2)}px" style:top="{Math.round((room.h - all.h * fit) / 2)}px" style:translate="{pan.x}px {pan.y}px">
      {#if mount.back !== "none"}<canvas class="under" bind:this={under}></canvas>{/if}
      <div class="face" style:left="{all.x * fit}px" style:top="{all.y * fit}px" style:width="{face.w * fit}px" style:height="{face.h * fit}px" style:border-radius="{roundOf(face.w, face.h, mount) * fit}px">
        <canvas bind:this={glass}></canvas><canvas class="over" bind:this={over}></canvas>
      </div>
      {#if whole && fit}
        <div class="cut" style:left="{e.frame.x * 100}%" style:top="{e.frame.y * 100}%" style:width="{e.frame.w * 100}%" style:height="{e.frame.h * 100}%">
          <button class="mid" aria-label="Move the frame" onpointerdown={(v) => down(v, "")} onpointermove={move} onpointerup={up} onpointercancel={up} onlostpointercapture={up} onkeydown={(v) => arrows(v, "")}></button>
          {#each GRIPS as [g, name] (g)}
            <button class="grip {g}" aria-label={name} onpointerdown={(v) => down(v, g)} onpointermove={move} onpointerup={up} onpointercancel={up} onlostpointercapture={up} onkeydown={(v) => arrows(v, g)}></button>
          {/each}
        </div>
      {/if}
      {#if ring && !before}
        <div class="marks" style:left="{all.x * fit}px" style:top="{all.y * fit}px">
          {#if !ring.line}<svg class="ring" aria-hidden="true"><polygon points={ring.box.map((p) => p.join()).join(" ")} /></svg>{/if}
          {#if typing}
            <textarea bind:this={area} class:plate={typing.full} aria-label="Words on the picture" spellcheck="false" rows={(typing.text ?? "").split("\n").length} value={typing.text} oninput={(v) => (typing = { ...typing!, text: v.currentTarget.value })} onpointerdown={(v) => v.stopPropagation()}
              style:font={fontOf(typing.font, typing.size)} style:line-height={1.22} style:color={typing.color} style:width="{wideOf(typing) + typing.size}px" style:transform="matrix({ring.m.join()}) translate({typing.pts[0][0]}px, {typing.pts[0][1]}px)"></textarea>
          {/if}
          {#each ring.grips as p, n (n)}<button class="hold" aria-label="Corner {n + 1}" tabindex="-1" style:left="{p[0]}px" style:top="{p[1]}px" onpointerdown={(v) => hold(v, "grip", n)}></button>{/each}
          {#if ring.grow}<button class="hold" aria-label="Make it larger or smaller" tabindex="-1" style:left="{ring.grow[0]}px" style:top="{ring.grow[1]}px" onpointerdown={(v) => hold(v, "grow")}></button>{/if}
        </div>
      {/if}
    </div>
  </div>

  <div class="side">
    <div class="panel nobar" data-tell="Everything you can change on this picture." role="group" aria-label={TOOLS.find(([t]) => t === tool)?.[1]}>
      <div class="head"><h2>{TOOLS.find(([t]) => t === tool)?.[1]}</h2>
        {#if tool === "light"}<button class="btn sm" disabled={!!busy} onclick={byItself}>Auto</button>{/if}
        <button class="btn sm" disabled={fresh || !!busy} onclick={reset}>Reset</button></div>
      {#if tool === "crop"}
        <div class="four">
          <button class="btn icon" aria-label="Turn left" disabled={!!busy} onclick={() => turn(false)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 9.500h9.500a6 6 0 0 1 0 12H9M8 5L3.5 9.5 8 14" /></svg></button>
          <button class="btn icon" aria-label="Turn right" disabled={!!busy} onclick={() => turn(true)}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 9.500h-9.500a6 6 0 0 0 0 12H15M16 5l4.5 4.500L16 14" /></svg></button>
          <button class="btn icon" aria-label="Mirror left and right" disabled={!!busy} onclick={() => change(mirrored(e, true))}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3v18M9 7L3.5 17H9zM15 7l5.5 10H15z" /></svg></button>
          <button class="btn icon" aria-label="Mirror top and bottom" disabled={!!busy} onclick={() => change(mirrored(e, false))}><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 12h18M7 9l10-5.500V9zM7 15l10 5.500V15z" /></svg></button>
        </div>
        <Dial label="Straighten" value={e.tilt * seen || 0} min={-45} max={45} step={0.1} unit="°" oninput={(v) => set({ tilt: v * seen || 0 }, "tilt")} />
        <h3>Shape</h3>
        <div class="chips" role="group" aria-label="Shape of the frame">{#each SHAPES as [s, name] (s)}<button class="chip" class:on={lock === s} aria-pressed={lock === s} onclick={() => lockTo(s)}>{name}</button>{/each}</div>
      {:else if tool === "light"}
        {#each PARTS as [name, list] (name)}<h3>{name}</h3>{#each list as [k, label] (k)}<Dial {label} value={e.light[k]} min={k === "grain" ? 0 : -100} oninput={(v) => light(k, v)} />{/each}{/each}
      {:else if tool === "looks"}
        <div class="looks">{#each LOOKS as l (l.id)}<button class="look" class:on={e.look === l.id} aria-pressed={e.look === l.id} onclick={() => set({ look: l.id })}><span class="pic">{#if small[l.id]}<img src={small[l.id]} alt="" />{/if}</span>{l.name}</button>{/each}</div>
        {#if e.look}<Dial label="How much" value={e.much} min={0} rest={100} unit="%" oninput={(v) => set({ much: v }, "much")} />{/if}
      {:else if marking}
        {#if tool === "draw"}
          <div class="kinds" role="group" aria-label="What to draw">{#each KINDS as [k, name, d] (k)}<button class="kind" class:on={kind === k} aria-pressed={kind === k} onclick={() => { kind = k; chosen = 0; }}><svg viewBox="0 0 24 24" aria-hidden="true"><path {d} /></svg>{name}</button>{/each}</div>
        {:else if tool === "text"}
          <Segmented label="Letters" options={[{ v: "sans", label: "Plain" }, { v: "hand", label: "Hand" }, { v: "serif", label: "Serif" }]} value={picked?.font ?? font} onchange={(v) => { font = v; alter({ font: v }, "font"); save_(); }} />
        {:else}
          <Segmented label="How to hide" options={[{ v: "pixel", label: "Blocks" }, { v: "blur", label: "Blur" }, { v: "black", label: "Solid" }]} value={picked?.hide ?? cover} onchange={(v) => { cover = v; alter({ hide: v }, "hide"); }} />
        {/if}
        {#if now_ !== "move" && (now_ !== "hide" || (picked?.hide ?? cover) === "black")}{@render colours()}{/if}
        {#if now_ !== "move" && !(now_ === "hide" && (picked?.hide ?? cover) === "black")}<Dial label={now_ === "hide" ? "Strength" : "Size"} value={picked ? partOf(picked) : sizes[now_]} min={now_ === "hide" ? 20 : 5} rest={now_ === "hide" ? 40 : now_ === "text" ? 45 : 25} oninput={sizeTo} />{/if}
        {#if now_ === "box" || now_ === "oval"}<div class="row"><span>Filled</span><Switch label="Filled" on={picked?.full ?? full} onchange={(on) => { full = on; alter({ full: on }, "full"); }} /></div>{/if}
        {#if now_ === "text"}<div class="row"><span>On a plate</span><Switch label="On a plate" on={picked?.full ?? plate} onchange={(on) => { plate = on; alter({ full: on }, "full"); }} /></div>{/if}
        {#if picked}<button class="btn" onclick={remove}>Remove it</button>{:else if HINT[makes]}<p class="hint">{HINT[makes]}</p>{/if}
      {:else if tool === "mount"}
        <div class="backs" role="group" aria-label="Behind the picture">{#each BACKS_ as [b, name] (b)}<button class="back" class:on={e.mount.back === b} aria-pressed={e.mount.back === b} onclick={() => mountTo({ back: b })}><span class="swatch" class:none={b === "none"} style:background={b === "none" ? undefined : b === "own" ? (small[""] ?? tiny?.toDataURL("image/jpeg")) && `center / 180% url(${small[""] ?? tiny?.toDataURL("image/jpeg")})` : BACKS[b].length > 1 ? `linear-gradient(135deg, ${BACKS[b].join()})` : BACKS[b][0]}></span>{name}</button>{/each}</div>
        {#if e.mount.back !== "none"}
          <Dial label="Room around" value={e.mount.pad} min={0} max={30} rest={6} unit="%" oninput={(v) => mountTo({ pad: v }, "pad")} />
          <Dial label="Round corners" value={e.mount.round} min={0} rest={20} oninput={(v) => mountTo({ round: v }, "round")} />
          <Dial label="Shadow" value={e.mount.shade} min={0} rest={50} oninput={(v) => mountTo({ shade: v }, "shade")} />
          <h3>Shape</h3>
          <div class="chips" role="group" aria-label="Shape of the whole">{#each [["", "Fits"], ["1:1", "Square"], ["4:5", "4:5"], ["9:16", "9:16"], ["16:9", "16:9"]] as [s, name] (s)}<button class="chip" class:on={e.mount.shape === s} aria-pressed={e.mount.shape === s} onclick={() => mountTo({ shape: s })}>{name}</button>{/each}</div>
        {/if}
      {:else}
        <p class="big">{out.w.toLocaleString("en-GB")} × {out.h.toLocaleString("en-GB")}</p>
        <div class="chips" role="group" aria-label="Size of the copy">{#each [1, 0.75, 0.5, 0.25] as s (s)}<button class="chip" class:on={e.scale === s} aria-pressed={e.scale === s} onclick={() => set({ scale: s })}>{s === 1 ? "Full" : `${s * 100}%`}</button>{/each}</div>
        <label class="row"><span>Width in pixels</span><input class="field" inputmode="numeric" value={out.w} onchange={(v) => { const n = Math.round(Number(v.currentTarget.value.replace(/\D/g, ""))); if (n >= 16) set({ scale: Math.min(1, n / out.full) }); v.currentTarget.value = String(out.w); }} /></label>
      {/if}
    </div>
    <div class="rail nobar" role="group" aria-label="Tools">
      {#each TOOLS as [t, name, d] (t)}<button class:on={tool === t} aria-pressed={tool === t} disabled={!!busy} onclick={() => take(t)}><svg viewBox="0 0 24 24" aria-hidden="true"><path {d} /></svg>{name}</button>{/each}
    </div>
  </div>
  <p class="line" role="status" class:bad={!!problem}>{problem || said || "The original stays as it is."}</p>
</div>

<style>
  .editor { position: absolute; inset: 0; z-index: 3; display: grid; grid-template: "top top" auto "room side" minmax(0, 1fr) "line line" auto / minmax(0, 1fr) auto; gap: 14px 20px; padding: 14px 16px 14px 24px; opacity: 0; } /* nothing of it shows before the picture is read */
  .editor.stands { opacity: 1; }
  .editor > img { position: absolute; width: 1px; height: 1px; opacity: 0; pointer-events: none; }
  .ground { position: absolute; inset: 0; background: rgb(12 6 8); }
  .top, .side, .line, .room { position: relative; }
  .top { grid-area: top; display: flex; align-items: center; gap: 8px; z-index: 2; }
  .top .btn { min-height: 44px; }
  .gap { flex: 1; }
  .round { display: grid; place-items: center; width: 44px; height: 44px; padding: 0; border-radius: 50%; color: var(--ink); transition: background-color 130ms var(--ease-out), transform 130ms var(--ease-out), opacity 130ms var(--ease-out); }
  .round:hover:not(:disabled) { background: var(--hover); }
  .round:active { transform: scale(0.94); }
  .round:disabled { opacity: 0.35; cursor: default; }
  svg { width: 22px; fill: none; stroke: currentColor; stroke-width: 1.8; stroke-linecap: round; stroke-linejoin: round; }
  .top .btn.lit, .top .btn.lit:hover { background: var(--ink); color: var(--bg); }

  .room { grid-area: room; min-width: 0; min-height: 0; touch-action: none; user-select: none; }
  .room.far { overflow: clip; }
  .room.pens { cursor: crosshair; }
  .room.texts { cursor: text; }
  .room.spaced, .room.spaced :global(*) { cursor: grab; }
  .stage { position: absolute; }
  .face { position: absolute; overflow: hidden; }
  canvas { position: absolute; inset: 0; width: 100%; height: 100%; font-size-adjust: none; } /* what is written on them has its size from the picture */
  /* All around the frame is darker: its shadow reaches over the whole picture. */
  .cut { position: absolute; box-shadow: 0 0 0 4000px rgb(8 4 6 / 0.62); outline: 2px solid #fff; outline-offset: -2px; touch-action: none; }
  .mid { position: absolute; inset: 0; width: 100%; padding: 0; border-radius: 0; cursor: move; touch-action: none;
    background: linear-gradient(90deg, transparent calc(33.33% - 0.5px), rgb(255 255 255 / 0.35) 0 calc(33.33% + 0.5px), transparent 0 calc(66.66% - 0.5px), rgb(255 255 255 / 0.35) 0 calc(66.66% + 0.5px), transparent 0), linear-gradient(transparent calc(33.33% - 0.5px), rgb(255 255 255 / 0.35) 0 calc(33.33% + 0.5px), transparent 0 calc(66.66% - 0.5px), rgb(255 255 255 / 0.35) 0 calc(66.66% + 0.5px), transparent 0); }
  .grip { position: absolute; display: grid; place-items: center; width: 44px; height: 44px; margin: -22px; padding: 0; border-radius: 0; background: none; touch-action: none; }
  .grip::before { content: ""; width: 16px; height: 16px; border-radius: 50%; background: #fff; box-shadow: 0 1px 6px rgb(0 0 0 / 0.5); }
  .n::before, .s::before { width: 26px; height: 6px; border-radius: 3px; }
  .e::before, .w::before { width: 6px; height: 26px; border-radius: 3px; }
  .n, .nw, .ne { top: 0; } .s, .sw, .se { top: 100%; } .e, .w { top: 50%; }
  .w, .nw, .sw { left: 0; } .e, .ne, .se { left: 100%; } .n, .s { left: 50%; }
  .n, .s { cursor: ns-resize; } .e, .w { cursor: ew-resize; } .nw, .se { cursor: nwse-resize; } .ne, .sw { cursor: nesw-resize; }

  .marks { position: absolute; width: 0; height: 0; }
  .ring { position: absolute; left: 0; top: 0; width: 1px; height: 1px; overflow: visible; pointer-events: none; stroke: #fff; stroke-width: 1.5; filter: drop-shadow(0 0 1.5px rgb(0 0 0 / 0.8)); }
  .hold { position: absolute; display: grid; place-items: center; width: 32px; height: 32px; margin: -16px; padding: 0; background: none; cursor: grab; touch-action: none; }
  .hold::before { content: ""; width: 13px; height: 13px; border-radius: 50%; background: #fff; box-shadow: 0 1px 5px rgb(0 0 0 / 0.6); }
  .marks textarea { position: absolute; left: 0; top: 0; padding: 0; margin: 0; border: 0; border-radius: 0; background: none; box-shadow: none; outline: none; min-height: 0; resize: none; overflow: hidden; white-space: pre; font-size-adjust: none; transform-origin: 0 0; }
  .marks textarea:focus-visible { outline: none; border: 0; box-shadow: none; }

  .side { grid-area: side; align-self: center; display: flex; gap: 10px; min-height: 0; max-height: 100%; z-index: 2; } /* the panel is as high as the tools beside it, so it keeps its place when a line comes in */
  .panel { display: flex; flex-direction: column; gap: 10px; width: 292px; padding: 16px 18px 20px; border-radius: 20px; background: var(--card); color: var(--ink); overflow: hidden auto; overscroll-behavior: contain; }
  .panel > :global(*) { flex: none; }
  .head { display: flex; align-items: center; gap: 6px; min-height: 32px; }
  h2 { flex: 1; margin: 0; font-size: 19px; font-weight: 700; }
  h3 { margin: 10px 0 -2px; font-size: 14px; font-weight: 600; color: var(--ink-soft); }
  .rail { display: flex; flex-direction: column; justify-content: safe center; gap: 3px; width: 68px; overflow: hidden auto; }
  .rail button, .kind { display: grid; justify-items: center; align-content: center; gap: 3px; min-height: 60px; padding: 4px 2px; border-radius: 16px; font-size: 14px; color: var(--ink-soft); transition: background-color 130ms var(--ease-out), color 130ms var(--ease-out), transform 130ms var(--ease-out); }
  .rail button:hover:not(.on), .kind:hover:not(.on) { background: var(--hover); color: var(--ink); }
  .rail button:active, .kind:active, .look:active, .back:active { transform: scale(0.96); }
  .kind { font-size: 13.5px; }
  .rail .on, .kind.on { background: var(--accent); color: var(--accent-ink); }
  .four { display: grid; grid-template-columns: repeat(4, 1fr); gap: 8px; }
  .icon { min-height: 44px; padding: 0; justify-content: center; }
  .icon svg { width: 21px; height: 21px; }
  .chips { display: flex; flex-wrap: wrap; gap: 6px; }
  .chip { min-height: 34px; padding: 2px 13px; border-radius: 999px; font-size: 14.5px; font-variant-numeric: tabular-nums; background: color-mix(in oklab, var(--ink) 9%, transparent); color: var(--ink); transition: background-color 130ms var(--ease-out), transform 130ms var(--ease-out); }
  .chip:hover:not(.on) { background: color-mix(in oklab, var(--ink) 16%, transparent); }
  .chip:active { transform: scale(0.96); }
  .chip.on { background: var(--accent); color: var(--accent-ink); font-weight: 700; }
  .looks { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 10px 8px; }
  .look { display: grid; justify-items: center; gap: 4px; padding: 0; font-size: 14px; color: var(--ink-soft); transition: transform 130ms var(--ease-out); }
  .look .pic { width: 100%; aspect-ratio: 4 / 3; border-radius: 12px; overflow: hidden; background: color-mix(in oklab, var(--ink) 9%, transparent); }
  .look img { display: block; width: 100%; height: 100%; object-fit: cover; }
  .look.on, .back.on { color: var(--ink); font-weight: 700; }
  .look.on .pic, .back.on .swatch { outline: 3px solid var(--accent); outline-offset: 2px; }
  .kinds { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 4px; }
  .inks { display: grid; grid-template-columns: repeat(9, 1fr); gap: 0; }
  .ink { position: relative; display: grid; place-items: center; height: 34px; padding: 0; cursor: pointer; }
  .ink::before { content: ""; width: 21px; height: 21px; border-radius: 50%; background: var(--c); box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.28); transition: transform 130ms var(--ease-out); }
  .ink.on::before { outline: 2px solid var(--ink); outline-offset: 2px; }
  .ink:active::before { transform: scale(0.9); }
  .own:not(.on)::before { background: conic-gradient(#e5383b, #ffd23f, #3fae5a, #2f7de1, #8a4fd3, #e5383b); }
  .own input { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: pointer; }
  .own:focus-within::before { outline: 2px solid var(--focus); outline-offset: 2px; }
  .backs { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 10px 8px; }
  .back { display: grid; grid-template-columns: 100%; justify-items: center; gap: 4px; padding: 0; font-size: 13.5px; line-height: 1.15; color: var(--ink-soft); transition: transform 130ms var(--ease-out); }
  .swatch { width: 100%; aspect-ratio: 1; border-radius: 12px; box-shadow: inset 0 0 0 1px rgb(255 255 255 / 0.16); }
  .swatch.none { background: linear-gradient(135deg, transparent calc(50% - 1px), var(--ink-soft) 0 calc(50% + 1px), transparent 0); }
  .row { display: flex; align-items: center; justify-content: space-between; gap: 12px; min-height: 40px; font-size: 15.5px; }
  .row .field { width: 104px; min-height: 38px; text-align: right; font-variant-numeric: tabular-nums; }
  .big { margin: 2px 0 4px; font: 400 34px/1.1 var(--serif); font-size-adjust: none; font-variant-numeric: tabular-nums; }
  .hint { margin: 4px 0 0; font-size: 14.5px; color: var(--ink-soft); }
  .line { grid-area: line; justify-self: center; margin: 0; font-size: 14px; color: var(--ink-soft); }
  .line.bad { color: var(--ink); font-weight: 600; }

  @media (max-width: 720px) {
    .editor { grid-template: "top" auto "room" minmax(0, 1fr) "line" auto "side" auto / minmax(0, 1fr); gap: 8px; padding: calc(10px + env(safe-area-inset-top)) 12px calc(10px + env(safe-area-inset-bottom)); }
    .top { gap: 2px; }
    .top .btn { padding: 4px 11px; font-size: 14px; }
    .top .copy { display: none; }
    .side { align-self: stretch; flex-direction: column; min-width: 0; }
    .panel { width: 100%; max-height: 34dvh; padding: 10px 14px 14px; }
    .rail { flex-direction: row; justify-content: normal; width: 100%; overflow: auto hidden; }
    .rail button { flex: 1 0 60px; min-height: 54px; }
    .chip, .ink { min-height: 44px; }
    .room { padding: 0 12px; }
  }
</style>

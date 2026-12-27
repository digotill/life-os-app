// A text box grows with its text, so the page scrolls and not the box, and the browser does not scroll it while a
// selection drags under the floating top bar. This does, for every textarea and editable box.
const ZONE = 60;

/** Pixels per second: 0 away from the edges, faster the further the pointer goes past the zone. Negative is up. */
export function edgeSpeed(y: number, top: number, bottom: number): number {
  const d = y < top + ZONE ? -(top + ZONE - y) : y > bottom - ZONE ? y - (bottom - ZONE) : 0;
  return Math.sign(d) * Math.min(1800, Math.abs(d) * 12);
}

export function scroller(el: Element): HTMLElement | null {
  for (let p = el.parentElement; p; p = p.parentElement)
    if (p.scrollHeight > p.clientHeight && /auto|scroll/.test(getComputedStyle(p).overflowY)) return p;
  return null;
}

/** Call once. `bar` is the bottom of whatever floats over the top of the page. */
export function dragScroll(bar: () => number): () => void {
  let box: HTMLElement | null = null, pane: HTMLElement | null = null;
  let x = 0, y = 0, from = 0, frame = 0, last = 0;
  const selecting = () => box instanceof HTMLTextAreaElement
    ? box.selectionStart !== box.selectionEnd
    : !(getSelection()?.isCollapsed ?? true);
  // The browser does not move the end of the selection when the page scrolls under a still pointer.
  function follow(top: number, bottom: number, b: DOMRect) {
    const at = document.caretPositionFromPoint(
      Math.max(b.left + 2, Math.min(b.right - 2, x)),
      Math.max(top + 6, b.top + 2, Math.min(bottom - 6, b.bottom - 2, y)),
    );
    if (!at || !box!.contains(at.offsetNode)) return;
    if (box instanceof HTMLTextAreaElement) {
      const a = box.selectionDirection === "backward" ? box.selectionEnd : box.selectionStart;
      box.setSelectionRange(Math.min(a, at.offset), Math.max(a, at.offset), at.offset < a ? "backward" : "forward");
    } else getSelection()?.extend(at.offsetNode, at.offset);
  }
  function step(now: number) {
    frame = requestAnimationFrame(step);
    const dt = Math.min(50, now - last) / 1000;
    last = now;
    // A press near an edge scrolls nothing until the pointer has moved.
    if (!box || !pane || Math.abs(y - from) < 6 || !selecting()) return;
    const p = pane.getBoundingClientRect(), b = box.getBoundingClientRect();
    const top = Math.max(p.top, pane.matches(".main") ? bar() : p.top), bottom = Math.min(p.bottom, innerHeight);
    const v = edgeSpeed(y, top, bottom);
    // Only as far as the box itself goes on past the edge.
    if (!((v < 0 && b.top < top + 8) || (v > 0 && b.bottom > bottom - 8))) return;
    pane.scrollTop += v * dt;
    follow(top, bottom, box.getBoundingClientRect());
  }
  function down(e: PointerEvent) {
    stop();
    if (e.button !== 0 || e.pointerType !== "mouse") return;
    box = (e.target as Element).closest?.<HTMLElement>("textarea, [contenteditable='true']") ?? null;
    pane = box && scroller(box);
    if (!pane) return;
    x = e.clientX;
    y = from = e.clientY;
    last = performance.now();
    frame = requestAnimationFrame(step);
  }
  const move = (e: PointerEvent) => { x = e.clientX; y = e.clientY; if (!(e.buttons & 1)) stop(); };
  function stop() { cancelAnimationFrame(frame); box = pane = null; }
  const on = [["pointerdown", down], ["pointermove", move], ["pointerup", stop], ["pointercancel", stop], ["blur", stop]] as const;
  for (const [n, f] of on) addEventListener(n, f as EventListener, true);
  return () => { stop(); for (const [n, f] of on) removeEventListener(n, f as EventListener, true); };
}

// ---- A row dragged sideways ----

const FRICTION = 325; // ms for the glide to lose about two thirds of its speed
const FAST = 6; // the most pixels per millisecond a flick can give

/** The speed of the pointer when it let go, in pixels per millisecond, from its last places [time, x]. 0 after a rest. */
export function flick(trail: [number, number][], now: number): number {
  const recent = trail.filter(([t]) => now - t < 100);
  if (recent.length < 2) return 0;
  const [t0, x0] = recent[0], [t1, x1] = recent[recent.length - 1];
  return t1 > t0 ? Math.max(-FAST, Math.min(FAST, (x1 - x0) / (t1 - t0))) : 0;
}

/** Press on a row, on or between its covers, and drag sideways: it follows the mouse and glides on after. A drag opens
    nothing, a short press still does. `free` turns the row's snap points off until it is moved another way. */
export function grab(el: HTMLElement) {
  let from = 0, at = 0, down = false, dragged = false, frame = 0;
  let trail: [number, number][] = [];
  const rest = () => cancelAnimationFrame(frame);
  const free = (on: boolean) => el.classList.toggle("free", on);
  function glide(speed: number) {
    let last = performance.now();
    const step = (now: number) => {
      const dt = Math.min(50, now - last), was = el.scrollLeft;
      last = now;
      el.scrollLeft = was - speed * dt;
      speed *= Math.exp(-dt / FRICTION);
      if (Math.abs(speed) > 0.02 && (el.scrollLeft !== was || !dt)) frame = requestAnimationFrame(step);
    };
    frame = requestAnimationFrame(step);
  }
  function press(e: PointerEvent) {
    rest();
    dragged = false;
    if (e.button !== 0 || e.pointerType !== "mouse" || el.scrollWidth <= el.clientWidth + 1) return;
    down = true; from = e.clientX; at = el.scrollLeft; trail = [[e.timeStamp, e.clientX]];
  }
  function move(e: PointerEvent) {
    if (!down) return;
    if (!(e.buttons & 1)) return release(e);
    const dx = e.clientX - from;
    if (!dragged) {
      if (Math.abs(dx) < 6) return; // a shaky click is still a click
      dragged = true;
      free(true);
      el.classList.add("grabbing");
      el.setPointerCapture(e.pointerId);
    }
    el.scrollLeft = at - dx;
    trail.push([e.timeStamp, e.clientX]);
    if (trail.length > 8) trail.shift();
  }
  function release(e: PointerEvent) {
    if (!down) return;
    down = false;
    el.classList.remove("grabbing");
    if (dragged) glide(flick(trail, e.timeStamp));
  }
  const click = (e: Event) => { if (dragged) { e.preventDefault(); e.stopPropagation(); dragged = false; } };
  const other = () => { rest(); free(false); }; // the wheel, a key or an arrow moves it now
  const on = [["pointerdown", press], ["pointermove", move], ["pointerup", release], ["pointercancel", release], ["wheel", other], ["keydown", other]] as const;
  for (const [n, f] of on) el.addEventListener(n, f as EventListener, { passive: true });
  el.addEventListener("click", click, true);
  return { destroy: () => { rest(); for (const [n, f] of on) el.removeEventListener(n, f as EventListener); el.removeEventListener("click", click, true); } };
}

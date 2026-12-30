// Draws the dots and lines of the map on the graphics card: thousands of them in one go each. The words lie over it on a canvas of their own.
const DOT = `#version 300 es
in vec2 at; in float size; in vec4 ink; uniform vec2 mid, half_; uniform float zoom, dots; out vec4 c; out float px;
void main() { px = size * dots; gl_PointSize = px + 2.; gl_Position = vec4((at - mid) * zoom / half_ * vec2(1, -1), 0, 1); c = ink; }`;
const DOT_INK = `#version 300 es
precision highp float; in vec4 c; in float px; out vec4 o;
void main() { float r = length(gl_PointCoord - .5) * (px + 2.); float a = c.a * clamp(px * .5 - r + .5, 0., 1.); if (a <= 0.) discard; o = vec4(c.rgb * a, a); }`;
const LINE = `#version 300 es
in vec2 corner; in vec4 ends; in vec4 ink; uniform vec2 mid, half_; uniform float zoom, wide; out vec4 c; out float side;
void main() { vec2 a = (ends.xy - mid) * zoom, b = (ends.zw - mid) * zoom, d = b - a; float l = length(d); vec2 n = l > 0. ? vec2(-d.y, d.x) / l : vec2(0);
  side = corner.y * (wide * .5 + .7); gl_Position = vec4((mix(a, b, corner.x) + n * side) / half_ * vec2(1, -1), 0, 1); c = ink; }`;
const LINE_INK = `#version 300 es
precision highp float; in vec4 c; in float side; uniform float wide; out vec4 o;
void main() { float a = c.a * clamp(wide * .5 + .7 - abs(side), 0., 1.); o = vec4(c.rgb * a, a); }`;

export type Look = { x: number; y: number; zoom: number; w: number; h: number; dots: number };

/** `places` and `ends`: x, y in the map. `inks`: red, green, blue and how solid, 0 to 1. Null when the PC cannot. */
export function drawer(canvas: HTMLCanvasElement) {
  const gl = canvas.getContext("webgl2", { alpha: true, antialias: false, premultipliedAlpha: true, powerPreference: "low-power" });
  if (!gl) return null;
  const program = (v: string, f: string) => {
    const p = gl.createProgram()!;
    for (const [kind, text] of [[gl.VERTEX_SHADER, v], [gl.FRAGMENT_SHADER, f]] as const) { const s = gl.createShader(kind)!; gl.shaderSource(s, text); gl.compileShader(s); gl.attachShader(p, s); }
    gl.linkProgram(p);
    return p;
  };
  const dot = program(DOT, DOT_INK), line = program(LINE, LINE_INK);
  if (!gl.getProgramParameter(dot, gl.LINK_STATUS) || !gl.getProgramParameter(line, gl.LINK_STATUS)) return null;
  const feed = (p: WebGLProgram, name: string, n: number, each: number) => {
    const b = gl.createBuffer(), at = gl.getAttribLocation(p, name);
    gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.enableVertexAttribArray(at); gl.vertexAttribPointer(at, n, gl.FLOAT, false, 0, 0); gl.vertexAttribDivisor(at, each);
    return (d: Float32Array) => { gl.bindBuffer(gl.ARRAY_BUFFER, b); gl.bufferData(gl.ARRAY_BUFFER, d, gl.DYNAMIC_DRAW); };
  };
  const dots = gl.createVertexArray(); gl.bindVertexArray(dots);
  const at = feed(dot, "at", 2, 0), size = feed(dot, "size", 1, 0), ink = feed(dot, "ink", 4, 0);
  const lines = gl.createVertexArray(); gl.bindVertexArray(lines);
  feed(line, "corner", 2, 0)(new Float32Array([0, -1, 1, -1, 0, 1, 1, 1]));
  const ends = feed(line, "ends", 4, 1), lineInk = feed(line, "ink", 4, 1);
  const where = (p: WebGLProgram) => Object.fromEntries(["mid", "half_", "zoom", "dots", "wide"].map((n) => [n, gl.getUniformLocation(p, n)]));
  const uDot = where(dot), uLine = where(line);
  gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
  return {
    places(p: Float32Array, e: Float32Array) { at(p); ends(e); },
    inks(sizes: Float32Array, d: Float32Array, l: Float32Array) { size(sizes); ink(d); lineInk(l); },
    draw(v: Look, nDots: number, nLines: number) {
      gl.viewport(0, 0, canvas.width, canvas.height); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT);
      const set = (u: typeof uDot) => { gl.uniform2f(u.mid, v.x, v.y); gl.uniform2f(u.half_, v.w / 2, v.h / 2); gl.uniform1f(u.zoom, v.zoom); gl.uniform1f(u.dots, v.dots); };
      if (nLines) { gl.useProgram(line); gl.bindVertexArray(lines); set(uLine); gl.uniform1f(uLine.wide, Math.min(2.2, 0.7 + v.zoom * 0.35)); gl.drawArraysInstanced(gl.TRIANGLE_STRIP, 0, 4, nLines); }
      if (nDots) { gl.useProgram(dot); gl.bindVertexArray(dots); set(uDot); gl.drawArrays(gl.POINTS, 0, nDots); }
    },
    gone: () => gl.isContextLost(),
    free() { gl.getExtension("WEBGL_lose_context")?.loseContext(); },
  };
}

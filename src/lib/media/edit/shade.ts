// The light and the colours of the photo editor, on the graphics card: one pass over the picture for all sliders, the look, the crop and the turn.
// @ts-expect-error node needs the .ts extension here and the app build does not allow it
import { back, LIGHTS, type Edit, type Lights, type Mat } from "./edit-logic.ts";

/** A look: a tone for the dark and one for the bright parts, and how much of each thing. `mono`: how much each colour gives to the grey. */
type Look = { id: string; name: string; dark?: number[]; bright?: number[]; contrast?: number; colour?: number; warm?: number; fade?: number; lift?: number; mono?: number[] };
export const LOOKS: Look[] = [
  { id: "", name: "None" },
  { id: "vivid", name: "Vivid", contrast: 0.25, colour: 0.35 },
  { id: "clear", name: "Clear", contrast: 0.12, colour: 0.1, warm: -0.12, lift: 0.08 },
  { id: "golden", name: "Golden", dark: [0.05, 0.0, -0.05], bright: [0.07, 0.03, -0.09], warm: 0.22, colour: 0.08, contrast: 0.06 },
  { id: "film", name: "Film", dark: [-0.02, 0.02, 0.04], bright: [0.05, 0.03, -0.04], fade: 0.09, contrast: 0.16, colour: -0.12 },
  { id: "faded", name: "Faded", dark: [0.03, 0.02, 0.05], fade: 0.16, contrast: -0.08, colour: -0.25, lift: 0.05 },
  { id: "cinema", name: "Cinema", dark: [-0.06, 0.02, 0.07], bright: [0.09, 0.03, -0.07], contrast: 0.22, colour: -0.04 },
  { id: "cold", name: "Cold", dark: [-0.03, 0.0, 0.07], warm: -0.35, colour: -0.12, contrast: 0.1 },
  { id: "berry", name: "Berry", dark: [0.06, -0.03, 0.05], bright: [0.05, -0.01, 0.0], fade: 0.05, contrast: 0.08 },
  { id: "mono", name: "Mono", mono: [0.3, 0.59, 0.11], contrast: 0.1 },
  { id: "noir", name: "Noir", mono: [0.5, 0.4, 0.1], contrast: 0.6 },
  { id: "sepia", name: "Sepia", mono: [0.35, 0.55, 0.1], dark: [0.07, 0.01, -0.05], bright: [0.06, 0.02, -0.09], fade: 0.05 },
];

const VERTEX = `#version 300 es
in vec2 p; uniform vec2 size; out vec2 at;
void main() { at = vec2(p.x * .5 + .5, .5 - p.y * .5) * size; gl_Position = vec4(p, 0, 1); }`;

const PIXEL = `#version 300 es
precision highp float;
in vec2 at; out vec4 dot_;
uniform sampler2D pic, soft;
uniform vec2 size, full;       // of what is drawn, of the picture, in px
uniform mat3 way;              // from what is drawn to the picture
uniform float ${LIGHTS.join(", ")};
uniform vec3 dark, bright, mono;
uniform float isMono, lContrast, lColour, lWarm, lFade, lLift, much;

const vec3 LUM = vec3(.2126, .7152, .0722);
vec3 toLight(vec3 c) { return mix(c / 12.92, pow((c + .055) / 1.055, vec3(2.4)), step(.04045, c)); }
vec3 toScreen(vec3 c) { c = max(c, 0.); return mix(c * 12.92, 1.055 * pow(c, vec3(1. / 2.4)) - .055, step(.0031308, c)); }
float hash(vec2 p) { vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
vec3 curve(vec3 c, float k) { vec3 s = c * c * (3. - 2. * c); return k > 0. ? mix(c, mix(s, s * s * (3. - 2. * s), max(0., k - .7)), k) : mix(c, vec3(.5), -k * .55); }
vec3 warmer(vec3 c, float w, float t) {
  float was = dot(c, LUM);
  c *= vec3(1. + .22 * w + .06 * t, 1. - .10 * t, 1. - .28 * w + .06 * t);
  return c * (was + .001) / (dot(c, LUM) + .001);
}

void main() {
  vec2 uv = (way * vec3(at, 1)).xy / full;
  vec4 px = texture(pic, uv);
  vec3 c = px.rgb;
  vec3 blurry = texture(soft, uv).rgb;

  if (sharpness != 0.) { // the same step for a large and a small copy of the picture
    vec2 d = max(vec2(max(full.x, full.y) / 2400.), vec2(1.)) / full;
    if (sharpness < 0.) d *= 1. - sharpness * 2.;
    vec3 n = texture(pic, uv + vec2(d.x, 0)).rgb + texture(pic, uv - vec2(d.x, 0)).rgb + texture(pic, uv + vec2(0, d.y)).rgb + texture(pic, uv - vec2(0, d.y)).rgb;
    vec3 e = texture(pic, uv + d).rgb + texture(pic, uv - d).rgb + texture(pic, uv + vec2(d.x, -d.y)).rgb + texture(pic, uv + vec2(-d.x, d.y)).rgb;
    vec3 mean = (c * 4. + n * 2. + e) / 16.;
    c = sharpness > 0. ? c + vec3(clamp(dot(c - mean, LUM), -.12, .12)) * sharpness * 2.6 : mix(c, mean, -sharpness);
  }
  float l = dot(c, LUM), b = dot(blurry, LUM);
  c += (l - b) * clarity * .7 * (1. - pow(abs(2. * l - 1.), 2.));

  float gain = exp2(exposure * 2.);
  if (exposure != 0. || warmth != 0. || tint != 0.) {
    vec3 light = toLight(clamp(c, 0., 1.)) * gain;
    light = warmer(light, warmth, tint);
    vec3 over = max(light - .8, 0.); // what would burn out bends instead
    light = min(light, .8) + .2 * (1. - exp(-over * 5.));
    c = gain > 1. ? toScreen(light) : toScreen(min(light, 1.));
    b = toScreen(vec3(toLight(vec3(b)).x * gain)).x;
  }
  float m = clamp(mix(b, dot(c, LUM), .35), 0., 1.), low = (1. - m) * (1. - m), high = smoothstep(.35, 1., m);
  c *= 1. + shadows * low * (shadows > 0. ? 1.1 : .7);
  c = highlights < 0. ? c * (1. + highlights * .38 * high) : c + (1. - c) * highlights * .5 * high;
  float lo = -blacks * .15, hi = 1. - whites * .3;
  c = clamp((c - lo) / (hi - lo), 0., 1.);
  c = curve(c, contrast);

  float g = dot(c, LUM), most = max(c.r, max(c.g, c.b)), least = min(c.r, min(c.g, c.b));
  float k = 1. + saturation + vibrance * (vibrance > 0. ? 1. - (most - least) : 1.) * .8;
  c = clamp(mix(vec3(g), c, max(k, 0.)), 0., 1.);

  if (much > 0.) {
    vec3 s = c + lLift * (1. - c) * c * 2.;
    s = toScreen(clamp(warmer(toLight(s), lWarm, 0.), 0., 1.));
    s = curve(clamp(s, 0., 1.), lContrast);
    float y = dot(s, LUM);
    s = isMono > 0. ? vec3(dot(s, mono)) : mix(vec3(y), s, 1. + lColour);
    y = clamp(y, 0., 1.);
    s += dark * (1. - y) * (1. - y) * 2. * smoothstep(0., .25, y + .12) + bright * y * (1.25 - y * .5);
    s = lFade + s * (1. - lFade * 1.25);
    c = mix(c, clamp(s, 0., 1.), much);
  }

  vec2 v = at / size - .5;
  if (vignette != 0.) { float f = smoothstep(.12, .62, dot(v, v) * 1.5); c = vignette > 0. ? c * (1. - f * vignette * .85) : mix(c, vec3(1), f * -vignette * .8); }
  if (grain > 0.) {
    vec2 cell = floor((way * vec3(at, 1)).xy / max(1., max(full.x, full.y) / 1800.));
    c += (hash(cell) + hash(cell + 517.) - 1.) * grain * .22 * (1. - .6 * abs(2. * dot(c, LUM) - 1.));
  }
  dot_ = vec4(clamp(c, 0., 1.) * px.a, px.a);
}`;

/** Draws one picture as an edit says, on a canvas of its own. */
export class Shade {
  canvas: HTMLCanvasElement;
  w = 0; h = 0; // of the picture it holds
  /** The largest side a picture can have here. */
  most: number;
  #gl: WebGL2RenderingContext;
  #at: Record<string, WebGLUniformLocation | null> = {};
  #program: WebGLProgram;
  #held: WebGLTexture[] = [];

  constructor(canvas = document.createElement("canvas")) {
    this.canvas = canvas;
    const gl = canvas.getContext("webgl2", { preserveDrawingBuffer: true, antialias: false, depth: false, powerPreference: "high-performance" });
    if (!gl) throw "The graphics card gives no room to edit now. Close the editor and open it again.";
    this.#gl = gl;
    this.most = Math.min(gl.getParameter(gl.MAX_TEXTURE_SIZE), gl.getParameter(gl.MAX_RENDERBUFFER_SIZE));
    const p = (this.#program = gl.createProgram()!);
    for (const [kind, text] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, PIXEL]] as const) {
      const s = gl.createShader(kind)!;
      gl.shaderSource(s, text); gl.compileShader(s);
      if (!gl.getShaderParameter(s, gl.COMPILE_STATUS) && !gl.isContextLost()) throw new Error(gl.getShaderInfoLog(s) ?? "shader");
      gl.attachShader(p, s);
    }
    gl.linkProgram(p); gl.useProgram(p);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
    const spot = gl.getAttribLocation(p, "p");
    gl.enableVertexAttribArray(spot); gl.vertexAttribPointer(spot, 2, gl.FLOAT, false, 0, 0);
  }

  /** `w` and `h`: what the picture counts as, also when `pic` is a smaller copy of it. */
  hold(pic: ImageBitmap | HTMLCanvasElement, w: number, h: number) {
    const gl = this.#gl;
    for (const t of this.#held) gl.deleteTexture(t);
    this.w = w; this.h = h;
    // a small blurred copy says what is around each spot
    const k = 256 / Math.max(pic.width, pic.height), blur = document.createElement("canvas");
    blur.width = Math.max(1, Math.round(pic.width * k)); blur.height = Math.max(1, Math.round(pic.height * k));
    const g = blur.getContext("2d")!;
    g.drawImage(pic, 0, 0, blur.width, blur.height); // under it, so that the edges stay full
    g.filter = "blur(4px)";
    g.drawImage(blur, 0, 0);
    this.#held = [pic, blur].map((from, i) => {
      const t = gl.createTexture()!;
      gl.activeTexture(gl.TEXTURE0 + i);
      gl.bindTexture(gl.TEXTURE_2D, t);
      gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, from);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, i ? gl.LINEAR : gl.LINEAR_MIPMAP_LINEAR);
      if (!i) gl.generateMipmap(gl.TEXTURE_2D);
      return t;
    });
    gl.uniform1i(this.#u("pic"), 0); gl.uniform1i(this.#u("soft"), 1);
  }

  #u(name: string) { return (this.#at[name] ??= this.#gl.getUniformLocation(this.#program, name)); }

  /** `way` leads from the picture to the canvas, which is w x h px. */
  draw(w: number, h: number, way: Mat, light: Lights, look: string, much: number) {
    const gl = this.#gl, one = (n: string, v: number) => gl.uniform1f(this.#u(n), v), three = (n: string, v: number[]) => gl.uniform3f(this.#u(n), v[0], v[1], v[2]);
    if (this.canvas.width !== w) this.canvas.width = w;
    if (this.canvas.height !== h) this.canvas.height = h;
    gl.viewport(0, 0, w, h);
    const b = back(way), l = LOOKS.find((x) => x.id === look) ?? LOOKS[0];
    gl.uniformMatrix3fv(this.#u("way"), false, [b[0], b[1], 0, b[2], b[3], 0, b[4], b[5], 1]);
    gl.uniform2f(this.#u("size"), w, h); gl.uniform2f(this.#u("full"), this.w, this.h);
    for (const k of LIGHTS) one(k, light[k] / 100);
    three("dark", l.dark ?? [0, 0, 0]); three("bright", l.bright ?? [0, 0, 0]); three("mono", l.mono ?? [0, 0, 0]);
    one("isMono", l.mono ? 1 : 0); one("lContrast", l.contrast ?? 0); one("lColour", l.colour ?? 0); one("lWarm", l.warm ?? 0); one("lFade", l.fade ?? 0); one("lLift", l.lift ?? 0);
    one("much", l.id ? much / 100 : 0);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
  /** Whether what was drawn since `heard` is really on the canvas: a card that stopped or has no room left draws nothing, or black, and does not say so. */
  drawn(w: number, h: number) { const gl = this.#gl; return !gl.isContextLost() && gl.getError() === gl.NO_ERROR && gl.drawingBufferWidth === w && gl.drawingBufferHeight === h; }
  /** Forgets old errors. */
  heard() { for (let n = 0; n < 9 && this.#gl.getError(); n++); }
  edit(w: number, h: number, way: Mat, e: Edit) { this.draw(w, h, way, e.light, e.look, e.much); }
  /** Gives the graphics card its memory back. */
  end() { this.#gl.getExtension("WEBGL_lose_context")?.loseContext(); }
}

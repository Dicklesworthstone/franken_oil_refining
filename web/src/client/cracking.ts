/**
 * The cracker at work. What the oil has turned into, how hot it is and how fast it goes at every height of the riser comes
 * from `data/riser.json`, which FORL solved; no chemistry is solved here. Catalyst goes round the unit at the rate that the
 * plant measured: up the riser at FORL's speed, and through every other pipe as fast as its width asks for.
 *
 * Colors: the catalyst and the walls show how hot they are, the wisps of vapor how much of the oil is gasoline.
 */
import { AdditiveBlending, BufferAttribute, BufferGeometry, Color, DataTexture, DoubleSide, FloatType, Group, InstancedBufferAttribute, InstancedBufferGeometry, LineSegments, Mesh, MeshStandardMaterial, NearestFilter, Points, RGBAFormat, ShaderMaterial, SRGBColorSpace, Vector2, Vector3 } from "three";
import { AIR, BED, CYCLONE, ENDS, FOOT, HOT, INNER, meets, NOZZLES, PIPE, REGENERATOR, RISER, ROUGH, RUN, slant, SPENT, STANDPIPE, STRIPPER, USUAL } from "../plant3d/cracker";
import type { P2, V3 } from "../plant3d/bits";
import type { Height } from "../riser";
import type { Build } from "./builds";
import { hues, type Hue } from "./froth";
import { CLEAR, metal } from "./metal";
import { geometry } from "./works";

const TAU = Math.PI * 2;
const { heights } = RISER;
const last = heights.at(-1)!;
export const [COLD, WARM] = [RUN.oilKelvin, RUN.catalystKelvin];
export const hue: Hue = hues(COLD, WARM);
/** From heavy oil to gasoline: the more of it there is, the greener. */
const [HEAVY, LIGHT] = [new Color().setStyle("#c9701c", SRGBColorSpace), new Color().setStyle("#35f59a", SRGBColorSpace)];
const ripe = (gasoline: number) => HEAVY.clone().lerp(LIGHT, gasoline / last.gasoline);

/** How long the oil has been on its way at each height that the file lists [s]. */
export const PASSED = heights.reduce<number[]>((all, h, i) => {
  const before = heights[i - 1];
  all.push(before ? all[i - 1]! + ((h.up - before.up) * (1 / before.speed + 1 / h.speed)) / 2 : 0);
  return all;
}, []);
/** The riser at any height [m] over the place where the oil comes in, and how long the oil took to get there. */
export function stand(up: number): Height & { passed: number } {
  const i = Math.max(1, Math.min(heights.length - 1, heights.findIndex((h) => h.up >= up)));
  const [a, b] = [heights[i - 1]!, heights[i]!];
  const part = (up - a.up) / (b.up - a.up);
  const at = (of: keyof Height) => a[of] + (b[of] - a[of]) * part;
  return { up, kelvin: at("kelvin"), gasoline: at("gasoline"), gas: at("gas"), coke: at("coke"), speed: at("speed"), seconds: at("seconds"), passed: PASSED[i - 1]! + (PASSED[i]! - PASSED[i - 1]!) * part };
}

/* ---------- Streams ---------- */
/** One place on a stream's way: when it is there, the middle of the stream, how wide it is, and how far it has turned round it. */
interface Spot {
  t: number;
  x: number;
  y: number;
  r: number;
  turn?: number;
  c: Color;
}
const STEPS = 96;
class Streams {
  way: number[] = [];
  warm: number[] = [];
  /** Seconds that each takes from end to end. */
  long: number[] = [];
  add(spots: Spot[]) {
    const whole = spots.at(-1)!.t;
    let i = 1;
    for (let k = 0; k < STEPS; k++) {
      const t = (whole * k) / (STEPS - 1);
      while (i < spots.length - 1 && spots[i]!.t < t) i++;
      const [a, b] = [spots[i - 1]!, spots[i]!];
      const part = Math.max(0, Math.min(1, (t - a.t) / (b.t - a.t || 1)));
      const at = (p: number, q: number) => p + (q - p) * part;
      this.way.push(at(a.x, b.x), at(a.y, b.y), at(a.r, b.r), at(a.turn ?? 0, b.turn ?? 0));
      const c = a.c.clone().lerp(b.c, part);
      this.warm.push(c.r, c.g, c.b, 1);
    }
    return this.long.push(whole) - 1;
  }
  uniforms(time: { value: number }) {
    const table = (from: number[]) => {
      const t = new DataTexture(new Float32Array(from), STEPS, this.long.length, RGBAFormat, FloatType);
      t.minFilter = t.magFilter = NearestFilter;
      t.needsUpdate = true;
      return { value: t };
    };
    return { time, ways: table(this.way), warms: table(this.warm) };
  }
}
/** `who`: the stream, when this one sets out, how long its way takes, and how long ago this point of its trail is. `lot`: how far out it runs and at which angle, and whether it whirls. */
const FLOW = `
attribute vec4 who; attribute vec3 lot; uniform float time; uniform sampler2D ways; uniform sampler2D warms;
vec4 read(sampler2D from, float at) {
  float i = clamp(at, 0., 1.) * ${STEPS - 1}., f = min(floor(i), ${STEPS - 2}.);
  return mix(texelFetch(from, ivec2(int(f), int(who.x)), 0), texelFetch(from, ivec2(int(f) + 1, int(who.x)), 0), i - f);
}
float gone() { return mod(time + who.y, who.z) - who.w; }
vec3 place(float at) {
  vec4 w = read(ways, at);
  if (lot.z > .5) {
    float r = w.z * (1. - .16 * lot.x), a = w.w;
    return vec3(w.x + cos(a) * r, w.y + (lot.y - .5) * .3 * w.z, sin(a) * r);
  }
  vec2 d = read(ways, at + .01).xy - read(ways, at - .01).xy;
  d /= max(length(d), 1e-5);
  float r = w.z * lot.x;
  return vec3(w.xy + vec2(-d.y, d.x) * r * cos(lot.y), -r * sin(lot.y) - .004);
}`;

/** Shared by everything that is pressed together: grains, as large as they can be told apart, that move along with the catalyst. */
const DENSE = {
  vertex: `
attribute vec3 warm; attribute vec3 lane; varying vec3 vWarm; varying vec3 vLane;
void main() { vWarm = warm; vLane = lane; gl_Position = projectionMatrix * viewMatrix * vec4(position, 1.); }`,
  fragment: `
varying vec3 vWarm; varying vec3 vLane; uniform float time;
float bead(vec2 p) { return fract(sin(dot(floor(p), vec2(12.9898, 78.233))) * 43758.5453); }
void main() {
  // lane: across the stream, along it, and how fast it goes.
  float far_ = max(length(dFdx(vLane.xy)), length(dFdy(vLane.xy))), cell = max(.014, far_ * 1.7);
  float grain = .80 + .30 * bead(vec2(vLane.x, vLane.y - mod(vLane.z * time, 512.)) / cell);
  gl_FragColor = vec4(vWarm * grain * .86, 1.);
#include <colorspace_fragment>
}`,
};
class Dense {
  spots: number[] = [];
  warm: number[] = [];
  lane: number[] = [];
  /** Four corners, counter-clockwise, each with its place across and along the stream. */
  quad(corners: [V3, P2][], c: Color, pace: number) {
    for (const i of [0, 1, 2, 0, 2, 3]) {
      const [p, l] = corners[i]!;
      this.spots.push(...p);
      this.lane.push(...l, pace);
      this.warm.push(c.r, c.g, c.b);
    }
  }
  /** Between two sides, from below: catalyst that sinks at this speed [m/s]. */
  between(sides: [y: number, from: number, to: number][], c: Color, sinks: number) {
    for (let i = 1; i < sides.length; i++) {
      const [[y, a, b], [z, d, e]] = [sides[i - 1]!, sides[i]!];
      this.quad([[[a, y, -0.006], [a, y]], [[b, y, -0.006], [b, y]], [[e, z, -0.006], [e, z]], [[d, z, -0.006], [d, z]]], c, -sinks);
    }
  }
  /** The top of a half-round bed, or of the half ring round a pipe. */
  top(x: number, y: number, inner: number, r: number, c: Color) {
    const n = 40;
    for (let i = 0; i < n; i++) {
      const [a, b] = [i, i + 1].map((j) => Math.PI * (1 + j / n)) as [number, number];
      const at = (q: number, s: number): [V3, P2] => [[x + Math.cos(q) * s, y, Math.sin(q) * s], [Math.cos(q) * s, Math.sin(q) * s]];
      this.quad([at(a, inner), at(b, inner), at(b, r), at(a, r)], c, 0);
    }
  }
  drawn(time: { value: number }) {
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(new Float32Array(this.spots), 3));
    g.setAttribute("warm", new BufferAttribute(new Float32Array(this.warm), 3));
    g.setAttribute("lane", new BufferAttribute(new Float32Array(this.lane), 3));
    return new Mesh(g, new ShaderMaterial({ vertexShader: DENSE.vertex, fragmentShader: DENSE.fragment, side: DoubleSide, uniforms: { time } }));
  }
}

/** A gas pocket in the bed rises with the gas that the bed cannot hold and as fast as one of its width floats up in a liquid [m/s]. */
export interface Void {
  /** The gas that goes through as pockets [m/s], and how wide they are at the foot and near the top [m]. */
  gas: number;
  small: number;
  wide: number;
}
export const VOID: Void = { gas: USUAL.bed, small: 0.14, wide: 0.5 };
/** Steam through the stripper: 2.5 kg for a tonne of catalyst, at the pressure and the heat of the riser's top. */
const STEAM: Void = { gas: ((((0.0025 * RUN.catalyst) / 0.018) * 8.314 * last.kelvin) / RUN.pascal) / (Math.PI * (STRIPPER.r ** 2 - PIPE.out ** 2)), small: 0.05, wide: 0.17 };
export const floats = (v: Void, wide: number) => v.gas + 0.711 * Math.sqrt(9.80665 * wide);
/** How wide a pocket is this far up the bed. They run into each other and split again. */
export const grown = (v: Void, part: number) => v.small + (v.wide - v.small) * Math.min(1, part * 1.6) ** 0.8;
/** The share of the bed that is gas pockets, at this height of it. */
export const hollow = (v: Void, part: number) => v.gas / floats(v, grown(v, part));

const POCKET = {
  vertex: `
attribute vec4 pocket; uniform vec3 rise; uniform vec2 size; uniform float lean; uniform float time; uniform vec3 warm; varying vec2 vAt; varying float vSeen; varying float vTurn;
void main() {
  // pocket: where it starts, when, its rank among those that merge, and its own shape. rise: the bed's foot, its depth, and the time through it.
  float t = mod(time + pocket.y, rise.z) / rise.z, part = t;
  float wide = size.x + (size.y - size.x) * pow(min(1., part * 1.6), .8);
  float left = size.x * size.x / (wide * wide);
  vSeen = (1. - smoothstep(left * .92, left, pocket.z)) * smoothstep(0., .02, part) * (1. - smoothstep(.985, 1., part));
  wide *= .72 + .56 * pocket.w;
  vAt = position.xy * 1.1; vTurn = pocket.w * 40.;
  float sway = .2 * size.y * sin(part * 9. + vTurn) * part;
  vec3 p = vec3(pocket.x * (1. - lean * part) + sway + position.x * wide * .55 * vSeen, rise.x + rise.y * part + position.y * wide * .5 * vSeen, 0.);
  gl_Position = projectionMatrix * modelViewMatrix * vec4(p, 1.);
}`,
  fragment: `
varying vec2 vAt; varying float vSeen; varying float vTurn; uniform vec3 warm; uniform float time;
float bead(vec2 p) { return fract(sin(dot(floor(p), vec2(12.9898, 78.233))) * 43758.5453); }
void main() {
  // A cap: round above, and pushed in from below by the wake that follows it. Its skin is never still.
  float a = atan(vAt.y, vAt.x), edge = length(vAt) + .05 * sin(a * 3. + vTurn + time * 5.) + .02 * sin(a * 7. - vTurn * 2. - time * 8.);
  float wake = length(vAt - vec2(.16 * sin(vTurn), -1.24));
  float inside = (1. - smoothstep(.78, 1.0, edge)) * smoothstep(.58, .86, wake);
  if (inside * vSeen < .01) discard;
  // Through the pocket the bed behind it shows, in the shade, and grains rain down from its roof.
  float rain = step(.90, bead(vec2(vAt.x * 17., vAt.y * 12. + time * 13.) + vTurn));
  gl_FragColor = vec4(warm * (mix(.40, .20, smoothstep(-.7, .7, vAt.y)) + rain * .22), inside * vSeen * .92);
#include <colorspace_fragment>
}`,
};
/** Grains that a bursting pocket throws up over the bed. */
const SPLASH = {
  vertex: `
attribute vec4 toss; uniform float time; uniform vec3 warm; uniform float level; uniform float dot_; varying vec3 vC;
void main() {
  // toss: when, how fast up, how fast sideways, and a number of its own.
  float whole = 2. * toss.y / 9.80665, t = mod(time + toss.x, whole);
  vec3 p = vec3(position.x + toss.z * t, level + toss.y * t - 4.90333 * t * t, position.z);
  vec4 view = viewMatrix * vec4(p, 1.);
  vC = warm * (.75 + .4 * toss.w);
  gl_PointSize = clamp(16. / -view.z, 1.1, 2.6) * dot_;
  gl_Position = projectionMatrix * view;
}`,
  fragment: `varying vec3 vC; void main() { gl_FragColor = vec4(vC, 1.);
#include <colorspace_fragment>
}`,
};

export const cracking: Build = (drawn, _, small) => {
  const group = new Group();
  const steel = new Mesh(geometry(drawn.still), metal());
  steel.castShadow = steel.receiveShadow = true;
  group.add(steel);
  const [time, probe] = [{ value: 0 }, { value: FOOT }];
  let seed = 11;
  const roll = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const [mild, hot] = [hue(last.kelvin), hue(WARM)];

  /* The walls show what they hold: the riser how much of the oil is gasoline by now, and the two vessels how hot the catalyst in them is. */
  const walls = new BufferGeometry();
  {
    const [spots, normals, colors, faces]: [number[], number[], number[], number[]] = [[], [], [], []];
    const half = (x: number, line: [r: number, y: number, c: Color][]) => {
      const [n, first] = [36, spots.length / 3];
      line.forEach(([r, y, c], j) => {
        for (let i = 0; i <= n; i++) {
          const a = Math.PI * (1 + i / n);
          spots.push(x + Math.cos(a) * r, y, Math.sin(a) * r);
          normals.push(-Math.cos(a), 0, -Math.sin(a));
          colors.push(c.r, c.g, c.b);
          const k = first + (j - 1) * (n + 1) + i;
          if (i < n && j) faces.push(k, k + 1, k + n + 2, k, k + n + 2, k + n + 1);
        }
      });
    };
    half(PIPE.x, [[PIPE.r - 0.004, FOOT - 1.9, hot], [PIPE.r - 0.004, FOOT - 0.1, hot], ...heights.map((h): [number, number, Color] => [PIPE.r - 0.004, FOOT + h.up, ripe(h.gasoline)])]);
    half(PIPE.x, INNER.reactor.slice(1, -1).map(([r, y]) => [r - 0.012, y, mild]));
    half(BED.x, INNER.regenerator.slice(1, -1).filter(([, y]) => y >= BED.level - 0.2 || y === REGENERATOR.neck).map(([r, y]) => [r - 0.012, y, hot]));
    for (const [name, from] of [["position", spots], ["normal", normals], ["color", colors]] as const) walls.setAttribute(name, new BufferAttribute(new Float32Array(from), 3));
    walls.setIndex(faces);
  }
  const lit = new MeshStandardMaterial({ roughness: 0.95, metalness: 0, side: DoubleSide, vertexColors: true });
  lit.onBeforeCompile = (s) => {
    Object.assign(s.uniforms, { probe });
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec3 vOwn;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvOwn = position;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec3 vOwn; uniform float probe;")
      .replace("#include <emissivemap_fragment>", `
diffuseColor.rgb = vColor * .22;
float px_ = length(vec2(dFdx(vOwn.y), dFdy(vOwn.y))), near_ = step(length(vOwn.xz - vec2(${PIPE.x.toFixed(3)}, 0.)), ${(PIPE.r + 0.01).toFixed(3)});
float mark_ = near_ * (1. - smoothstep(.02, .02 + px_ * 1.6, abs(vOwn.y - probe)));
totalEmissiveRadiance += vColor * mix(.20, .16, near_) + vec3(1.) * mark_ * 1.5;`);
  };
  lit.customProgramCacheKey = () => "cracker";
  const lining = new Mesh(walls, lit);
  lining.receiveShadow = true;
  group.add(lining);

  /* Catalyst that lies close: the burning bed, the stripper, and the two pipes between them. */
  const dense = new Dense();
    const wall = INNER.regenerator.filter(([, y]) => y <= REGENERATOR.low).map(([r, y]): [number, number] => [y, r]);
  // Bubbles carry catalyst up in their wakes, so what lies between them sinks.
  const sinks = (0.25 * hollow(VOID, 1) * floats(VOID, VOID.wide)) / (1 - 1.25 * hollow(VOID, 1));
  for (const s of [-1, 1]) {
    const side = [...wall.filter(([, r]) => r > AIR), [BED.grid, BED.r] as const].map(([y, r]): [number, number, number] => (s < 0 ? [y, BED.x - r, BED.x - AIR] : [y, BED.x + AIR, BED.x + r]));
    dense.between(side, hot, sinks);
  }
  dense.between([[BED.grid, BED.x - BED.r, BED.x + BED.r], [BED.level, BED.x - BED.r, BED.x + BED.r]], hot, sinks);
  dense.top(BED.x, BED.level, 0, BED.r - 0.01, hot);
  const strip = { level: STRIPPER.high - 0.7, slow: USUAL.stripper / 560 };
  for (const s of [-1, 1]) {
    const lane = (y: number, r: number): [number, number, number] => (s < 0 ? [y, PIPE.x - r, PIPE.x - PIPE.out] : [y, PIPE.x + PIPE.out, PIPE.x + r]);
    dense.between([lane(STRIPPER.low - 0.58, PIPE.out + 0.03), lane(STRIPPER.low, STRIPPER.r), lane(strip.level, STRIPPER.r)], mild, strip.slow);
  }
  dense.top(PIPE.x, strip.level, PIPE.out, STRIPPER.r - 0.01, mild);
  const falls = USUAL.standpipe / 560;
  for (const [[a, b], [from, to], c] of [[HOT, ENDS.hot, hot], [SPENT, ENDS.spent, mild]] as const) {
    const [frame] = slant(a, b);
    const [x, y, , o] = frame;
    const at = (across: number, along: number): [V3, P2] => [[o[0] + x[0] * across + y[0] * along, o[1] + x[1] * across + y[1] * along, 0.004], [across, along]];
    const corner = (s: 1 | -1, wall: typeof from) => at(s * STANDPIPE, meets(frame, wall, STANDPIPE, s > 0 ? 0 : Math.PI));
    dense.quad([corner(1, from), corner(1, to), corner(-1, to), corner(-1, from)], c, falls);
  }
  group.add(dense.drawn(time));

  /* Pockets of gas. Many small ones start over the grid, and those that merge are gone. */
  const quad = new BufferAttribute(new Float32Array([-1, -1, 0, 1, -1, 0, 1, 1, 0, -1, 1, 0]), 3);
  const bubbling = (x: number, lanes: [from: number, to: number][], foot: number, level: number, v: Void, c: Color, lean: number) => {
    const depth = level - foot;
    let through = 0;
    for (let i = 0; i < 40; i++) through += depth / 40 / floats(v, grown(v, (i + 0.5) / 40));
    const list: number[] = [];
    for (const [from, to] of lanes) {
      const wide = to - from - v.wide * 0.8;
      const born = Math.round(((v.gas * (to - from)) / ((Math.PI / 4) * v.small ** 2)) * through);
      // There are more of them in the middle of a wide bed than along its wall.
      for (let i = 0; i < born; i++) list.push((from + to) / 2 + (0.35 * (roll() + roll() - 1) + 0.65 * (2 * roll() - 1)) * (wide / 2), roll() * through, roll(), roll());
    }
    const g = new InstancedBufferGeometry();
    g.setAttribute("position", quad).setIndex([0, 1, 2, 0, 2, 3]);
    g.setAttribute("pocket", new InstancedBufferAttribute(new Float32Array(list), 4));
    const pockets = new Mesh(g, new ShaderMaterial({
      vertexShader: POCKET.vertex, fragmentShader: POCKET.fragment, transparent: true, depthWrite: false,
      uniforms: { time, warm: { value: c }, rise: { value: new Vector3(foot, depth, through) }, size: { value: new Vector2(v.small, v.wide) }, lean: { value: lean } },
    }));
    pockets.position.x = x;
    pockets.frustumCulled = false;
    pockets.renderOrder = 1;
    pockets.layers.set(CLEAR);
    group.add(pockets);
  };
  bubbling(BED.x, [[-BED.r, BED.r]], BED.grid + 0.1, BED.level, VOID, hot, 0.12);
  bubbling(PIPE.x, [[-STRIPPER.r, -PIPE.out], [PIPE.out, STRIPPER.r]], STRIPPER.low + 0.3, strip.level, STEAM, mild, 0);

  const dot_ = { value: Math.min(2, globalThis.devicePixelRatio || 1) };
  {
    const count = small ? 700 : 2200;
    const [spots, toss] = [new Float32Array(count * 3), new Float32Array(count * 4)];
    for (let i = 0; i < count; i++) {
      const [a, r] = [Math.PI * (1 + roll()), BED.r * 0.97 * Math.sqrt(roll())];
      const up = 0.8 + 4.6 * roll() ** 2;
      spots.set([BED.x + Math.cos(a) * r, 0, Math.sin(a) * r - 0.01], i * 3);
      toss.set([roll() * 60, up, (roll() - 0.5) * 0.7, roll()], i * 4);
    }
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(spots, 3)).setAttribute("toss", new BufferAttribute(toss, 4));
    const splash = new Points(g, new ShaderMaterial({ vertexShader: SPLASH.vertex, fragmentShader: SPLASH.fragment, uniforms: { time, warm: { value: hot }, level: { value: BED.level }, dot_ } }));
    splash.frustumCulled = false;
    group.add(splash);
  }

  /* Everything that flies. */
  const streams = new Streams();
  const up = heights.map((h, i) => ({ ...h, y: FOOT + h.up, passed: PASSED[i]! }));
  const grains: [stream: number, count: number, whirls: boolean][] = [];
  const wisps: [stream: number, count: number, whirls: boolean, trail: number][] = [];
  const share = small ? 0.45 : 1;
  /** Kilograms of catalyst that one drawn grain of the riser and the cyclones stands for. */
  const GRAIN = 0.1;
  const pour = (stream: number, kgs: number, whirls = false) => void grains.push([stream, Math.round((kgs * streams.long[stream]! * share) / GRAIN), whirls]);
  // Out of the hot pipe, and lifted by steam to where the oil comes in.
  const lift = heights[0]!.up + FOOT;
  pour(streams.add([
    { t: 0, x: PIPE.x - PIPE.r, y: HOT[1][1] + 0.44, r: 0.3, c: hot }, { t: 0.4, x: PIPE.x - 0.05, y: HOT[1][1] + 0.1, r: 0.3, c: hot },
    { t: 1.1, x: PIPE.x, y: lift - 0.5, r: PIPE.r * 0.96, c: hot }, { t: 1.3, x: PIPE.x, y: lift, r: PIPE.r * 0.96, c: hue(up[0]!.kelvin) },
  ]), RUN.catalyst);
  pour(streams.add(up.map((h) => ({ t: h.seconds, x: PIPE.x, y: h.y, r: PIPE.r * 0.97, c: hue(h.kelvin) }))), RUN.catalyst);
  const vapor = streams.add(up.map((h) => ({ t: h.passed, x: PIPE.x, y: h.y, r: PIPE.r * 0.9, c: ripe(h.gasoline) })));
  wisps.push([vapor, small ? 320 : 900, false, 0.05]);
  // Oil sprays in cold and is vapor within a meter.
  for (const a of NOZZLES) {
    const x = Math.cos(a) * PIPE.r;
    const spray = streams.add([{ t: 0, x: PIPE.x + x, y: FOOT, r: 0.02, c: hue(COLD) }, { t: 0.02, x: PIPE.x + x * 0.4, y: FOOT + 0.35, r: 0.16, c: hue(COLD) }, { t: 0.06, x: PIPE.x, y: FOOT + 0.95, r: 0.32, c: HEAVY }]);
    wisps.push([spray, small ? 24 : 60, false, 0.02]);
  }
  const swirl = USUAL.cyclone / (ROUGH.d / 2);
  for (const s of [-1, 1]) {
    const [cx, y, d] = [PIPE.x + s * ROUGH.away, PIPE.top, ROUGH.d];
    const [from, r] = [-Math.PI / 2, (d / 2) * 0.96];
    const inlet = y - 0.27 * d;
    const arm = ROUGH.away / USUAL.cyclone;
    const whirl = (turns: number) => (turns * TAU) / swirl;
    /** The barrel's or the cone's inside, this far under the roof. */
    const wide = (down: number) => (down < CYCLONE.barrel * d ? d / 2 : d / 2 - ((d / 2 - CYCLONE.dust * d) * (down - CYCLONE.barrel * d)) / ((CYCLONE.whole - CYCLONE.barrel) * d));
    const spots: Spot[] = [{ t: 0, x: PIPE.x, y: y - 0.8, r: 0.2, turn: from, c: mild }, { t: arm, x: cx, y: inlet, r, turn: from, c: mild }];
    const turns = 3.5;
    for (let i = 1; i <= 24; i++) {
      const down = 0.27 * d + (CYCLONE.whole - 0.27) * d * (i / 24);
      spots.push({ t: arm + whirl(turns) * (i / 24), x: cx, y: y - down, r: wide(down) * 0.96, turn: from + (s * turns * TAU * i) / 24, c: mild });
    }
    pour(streams.add(spots), RUN.catalyst / 2, true);
    // The leg hands it down to the stripper's bed.
    const legs = (RUN.catalyst / 2) / (560 * Math.PI * 0.17 ** 2);
    const [top_, low] = [y - CYCLONE.whole * d - 0.15, STRIPPER.high - 1.1];
    pour(streams.add([{ t: 0, x: cx, y: top_, r: 0.16, c: mild }, { t: (top_ - low) / legs, x: cx, y: low, r: 0.16, c: mild }]), RUN.catalyst / 2 / 3);
    // The vapor whirls down along the wall, turns, and leaves up the middle.
    const gas: Spot[] = [{ t: 0, x: PIPE.x, y: y - 0.8, r: 0.2, turn: from, c: LIGHT }, { t: arm, x: cx, y: inlet, r: r * 0.95, turn: from, c: LIGHT }];
    let [t, a] = [arm, from];
    for (let i = 1; i <= 40; i++) {
      const down = i <= 20 ? 0.27 * d + 2.3 * d * (i / 20) : 2.57 * d - (2.57 * d + 0.9) * ((i - 20) / 20);
      const w = i <= 20 ? wide(down) * (0.93 - 0.3 * (i / 20) ** 3) : CYCLONE.finder * d * 0.85;
      t += whirl(0.13);
      a += (s * swirl * whirl(0.13) * (d / 2)) / Math.max(w, 0.3 * d);
      gas.push({ t, x: cx, y: y - down, r: w, turn: a, c: LIGHT });
    }
    wisps.push([streams.add(gas), small ? 160 : 420, true, 0.024]);
  }
  // Smoke over the bed, slow and wide, until the cyclones take it in.
  const roof = REGENERATOR.high - 0.8;
  const slower = USUAL.bed * (BED.r / REGENERATOR.wide) ** 2;
  const neck = (REGENERATOR.shoulder - BED.level) / ((USUAL.bed + slower) / 2);
  const smoke = streams.add([{ t: 0, x: BED.x, y: BED.level, r: BED.r * 0.95, c: hot }, { t: neck, x: BED.x, y: REGENERATOR.shoulder, r: REGENERATOR.wide * 0.95, c: hot }, { t: neck + (roof - REGENERATOR.shoulder) / slower, x: BED.x, y: roof, r: REGENERATOR.wide * 0.9, c: hot }]);
  wisps.push([smoke, small ? 110 : 260, false, 0.5]);
  // Spent catalyst goes dark into the bed and is as hot as the bed a moment later.
  const into = SPENT[1];
  pour(streams.add([{ t: 0, x: into[0] + 0.5, y: into[1] + 0.42, r: STANDPIPE, c: mild }, { t: 1.0, x: into[0] - 0.7, y: into[1] - 0.5, r: 0.55, c: mild }, { t: 2.6, x: into[0] - 1.9, y: into[1] - 1.0, r: 0.95, c: hot }]), RUN.catalyst * 0.6);

  const uniforms = { ...streams.uniforms(time), dot_ };
  {
    const [who, lot]: [number[], number[]] = [[], []];
    for (const [stream, count, whirls] of grains) for (let i = 0; i < count; i++) {
      const long = streams.long[stream]!;
      who.push(stream, roll() * long, long, 0);
      lot.push(whirls ? roll() ** 2 : Math.sqrt(roll()), whirls ? roll() : roll() * Math.PI, whirls ? 1 : 0);
    }
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(new Float32Array((who.length / 4) * 3), 3));
    g.setAttribute("who", new BufferAttribute(new Float32Array(who), 4)).setAttribute("lot", new BufferAttribute(new Float32Array(lot), 3));
    const points = new Points(g, new ShaderMaterial({
      uniforms,
      vertexShader: `${FLOW}
uniform float dot_; varying vec3 vC;
void main() {
  float at = gone() / who.z;
  vec3 p = place(at);
  vec4 view = viewMatrix * vec4(p, 1.);
  vC = read(warms, at).rgb * (lot.z > .5 ? 1.5 : 1.) * (.85 + .6 * fract(who.y * 91.7));
  gl_PointSize = clamp(15. / -view.z, 1.05, 2.4) * dot_;
  // From afar fewer are drawn, because each still takes a whole pixel.
  bool shown = p.z < .004 && fract(who.y * 57.3) < max(.10, 14. / -view.z);
  gl_Position = shown ? projectionMatrix * view : vec4(2., 2., 2., 1.);
}`,
      fragmentShader: `varying vec3 vC; void main() { gl_FragColor = vec4(vC, 1.);
#include <colorspace_fragment>
}`,
    }));
    points.frustumCulled = false;
    group.add(points);
  }
  {
    const BITS = small ? 3 : 5;
    const [who, lot, age]: [number[], number[], number[]] = [[], [], []];
    for (const [stream, count, whirls, trail] of wisps) for (let i = 0; i < count; i++) {
      const long = streams.long[stream]!;
      const [start, out, a] = [roll() * long, whirls ? roll() : Math.sqrt(roll()), whirls ? roll() : roll() * Math.PI];
      for (let b = 0; b < BITS; b++) for (const e of [b, b + 1]) {
        who.push(stream, start, long, (trail * e) / BITS);
        lot.push(out, a, whirls ? 1 : 0);
        age.push(e / BITS);
      }
    }
    const g = new BufferGeometry();
    g.setAttribute("position", new BufferAttribute(new Float32Array(age.length * 3), 3));
    g.setAttribute("who", new BufferAttribute(new Float32Array(who), 4)).setAttribute("lot", new BufferAttribute(new Float32Array(lot), 3)).setAttribute("age", new BufferAttribute(new Float32Array(age), 1));
    const lines = new LineSegments(g, new ShaderMaterial({
      uniforms, transparent: true, depthWrite: false, blending: AdditiveBlending,
      vertexShader: `${FLOW}
attribute float age; varying vec4 vC;
void main() {
  float at = gone() / who.z;
  vec3 p = place(at);
  float seen = step(0., at) * smoothstep(0., .03, at) * (1. - smoothstep(.96, 1., at)) * step(p.z, .004);
  vec4 view = viewMatrix * vec4(p, 1.);
  vC = vec4(read(warms, at).rgb, seen * pow(1. - age, 1.4) * step(fract(who.y * 57.3), max(.22, 18. / -view.z)));
  gl_Position = projectionMatrix * view;
}`,
      fragmentShader: `varying vec4 vC; void main() { gl_FragColor = vec4(vC.rgb * vC.a, 1.);
#include <colorspace_fragment>
}`,
    }));
    lines.frustumCulled = false;
    lines.renderOrder = 2;
    lines.layers.set(CLEAR);
    group.add(lines);
  }

  let here = stand(0);
  return {
    group,
    load(at) {
      here = stand(at * RISER.height);
      probe.value = FOOT + here.up;
    },
    level: () => FOOT + here.up,
    across: () => PIPE.x,
    pose: (_m, dt) => void (time.value += dt),
    read: () => [Math.round(here.kelvin - 273.15), Math.round(here.gasoline * 100), here.speed.toFixed(1), here.passed.toFixed(2)],
  };
};

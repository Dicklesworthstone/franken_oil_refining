/**
 * The exchanger that clogs. The slider goes through the days since it was cleaned, and the readings are FORL's for that day beside
 * the refinery's own thermometer (`data/exchanger.json`). The crust in the sawn tubes and in the tubes' ends is as thick as
 * FORL's resistance makes it. Streaks show the way of both oils. They go as fast as the oils do, ten times slowed: the crude
 * speeds up as its tubes narrow, and creeps where the heads turn it round.
 */
import {
  AdditiveBlending, BufferAttribute, BufferGeometry, DataTexture, FloatType, Group, InstancedMesh, LineSegments, Matrix4, Mesh, MeshStandardMaterial, NearestFilter, PlaneGeometry, RGBAFormat, ShaderMaterial, Vector2,
} from "three";
import { BAFFLES, baffle, CLOG, EDGE, ENDS, HIGH, INNER, LONG, LOW, MOUTH, NOZZLE, OUTER, PITCH, R, ROOM, ROWS, SAWN, SHEET, SPLIT, TUBES } from "../plant3d/bundle";
import { chord } from "../plant3d/trayed";
import type { Build } from "./builds";
import { CLEAR, metal } from "./metal";
import { geometry } from "./works";

/** Both oils go this much slower than they do. */
export const SLOWED = 10;
/** Kilograms in a cubic meter of the residue at about 300 °C. No source prints it for this one. */
const RESIDUE = 780;

const last = CLOG.days.length - 1;
/** The day at this place of the slider: the crust grows evenly between two rows, and all else is that of the row before. */
export function dayAt(at: number) {
  const x = Math.max(0, Math.min(1, at)) * last;
  const i = Math.min(last - 1, Math.floor(x));
  const [a, b] = [CLOG.days[i]!, CLOG.days[i + 1]!];
  const now = x >= last ? b : a;
  return { ...now, thick: a.thick + (b.thick - a.thick) * (x - i), meters: CLOG.meters.findLast((m) => m.day <= now.day)! };
}

const NOISE = `
float bit(vec3 p) { return fract(sin(dot(p, vec3(127.1, 311.7, 74.7))) * 43758.5453); }
float lump(vec3 p) {
  vec3 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(mix(bit(i), bit(i + vec3(1., 0., 0.)), f.x), mix(bit(i + vec3(0., 1., 0.)), bit(i + vec3(1., 1., 0.)), f.x), f.y),
    mix(mix(bit(i + vec3(0., 0., 1.)), bit(i + vec3(1., 0., 1.)), f.x), mix(bit(i + vec3(0., 1., 1.)), bit(i + 1.), f.x), f.y), f.z);
}`;

/** The crust in the tubes that the saw went through: its skin round the bore, and its two sawn edges. */
function lining(thick: { value: number }) {
  const [spots, normals, ways, index]: [number[], number[], number[], number[]] = [[], [], [], []];
  const around = 14;
  const put = (x: number, a: number, s: number, y: number, n: [number, number, number]) => {
    spots.push(x, 0, 0);
    normals.push(...n);
    return ways.push(a, s, y, n[2] === 1 && s < 2 ? 1 : 0) / 4 - 1;
  };
  const quad = (a: number, b: number, c: number, d: number) => index.push(a, b, c, a, c, d);
  for (const up of SAWN) {
    const y = HIGH + up;
    for (let i = 0; i < around; i++) {
      const [a, b] = [(i / around) * Math.PI, ((i + 1) / around) * Math.PI];
      const facing = (t: number): [number, number, number] => [0, -Math.cos(t), Math.min(0.9999, Math.sin(t))];
      quad(put(0, a, 1, y, facing(a)), put(LONG, a, 1, y, facing(a)), put(LONG, b, 1, y, facing(b)), put(0, b, 1, y, facing(b)));
    }
    for (const a of [0, Math.PI]) quad(put(0, a, 0, y, [0, 0, 1]), put(LONG, a, 0, y, [0, 0, 1]), put(LONG, a, 1, y, [0, 0, 1]), put(0, a, 1, y, [0, 0, 1]));
  }
  const g = new BufferGeometry();
  g.setAttribute("position", new BufferAttribute(new Float32Array(spots), 3));
  g.setAttribute("normal", new BufferAttribute(new Float32Array(normals), 3));
  g.setAttribute("way", new BufferAttribute(new Float32Array(ways), 4));
  g.setIndex(index);
  const m = new MeshStandardMaterial({ color: 0x2a2019, roughness: 0.88, metalness: 0, side: 2 });
  m.onBeforeCompile = (s) => {
    s.uniforms.thick = thick;
    s.vertexShader = s.vertexShader
      .replace("#include <common>", "#include <common>\nattribute vec4 way; uniform float thick; varying vec3 vAt; varying vec2 vCut;")
      .replace("#include <begin_vertex>", `float bore = ${INNER.toFixed(5)} - thick * way.y;
vec3 transformed = vec3(position.x, way.z + cos(way.x) * bore, way.w * .0003 - sin(way.x) * bore);
vAt = transformed; vCut = vec2(way.w, thick * way.y);`);
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", `#include <common>\nvarying vec3 vAt; varying vec2 vCut;${NOISE}`)
      .replace("#include <color_fragment>", `
float foot = max(length(dFdx(vAt)), length(dFdy(vAt))), close = clamp(1.5 - foot * 1600., 0., 1.);
float grain = lump(vAt * vec3(420., 900., 900.)) * .6 + lump(vAt * 2600.) * .4;
diffuseColor.rgb *= mix(1., .55 + .95 * grain, close);
// Where the saw went through it, the crust is paler and full of grains.
if (vCut.x > .5) diffuseColor.rgb = vec3(.2, .142, .1) * mix(1., .55 + .5 * lump(vec3(vCut.y * 2600., vAt.x * 1100., 1.)) + .4 * lump(vec3(vCut.y * 9000., vAt.x * 4200., 7.)), close);`)
      // Every normal here looks into the bore already, also where a triangle shows its back.
      .replace("#include <normal_fragment_begin>", "#include <normal_fragment_begin>\nnormal *= faceDirection; nonPerturbedNormal = normal;")
      .replace("#include <normal_fragment_maps>", `#include <normal_fragment_maps>
if (vCut.x < .5) normal = normalize(normal + close * .42 * (vec3(lump(vAt * 700.), lump(vAt * 700. + 31.), lump(vAt * 700. + 57.)) - .5));`);
  };
  const mesh = new Mesh(g, m);
  mesh.receiveShadow = true;
  mesh.frustumCulled = false;
  return mesh;
}

/** The tubes' open ends in their plates: bright steel, a rim of crust, and the dark of the bore. */
function mouths(thick: { value: number }) {
  const spots: Matrix4[] = [];
  const put = (x: number, y: number, z: number, side: number) => spots.push(new Matrix4().makeRotationY((side * Math.PI) / 2).setPosition(x, y, z));
  for (const [z, y] of TUBES) {
    put(-0.0045, LOW + y, z, -1);
    if (z < 0) for (const s of [-1, 1]) put(s < 0 ? -0.0045 : LONG + 0.0045, HIGH + y, z, s);
  }
  const m = new MeshStandardMaterial({ color: 0xffffff, roughness: 0.35, metalness: 0.9 });
  m.onBeforeCompile = (s) => {
    s.uniforms.thick = thick;
    s.vertexShader = s.vertexShader.replace("#include <common>", "#include <common>\nvarying vec2 vQ;").replace("#include <begin_vertex>", "#include <begin_vertex>\nvQ = position.xy;");
    s.fragmentShader = s.fragmentShader
      .replace("#include <common>", "#include <common>\nvarying vec2 vQ; uniform float thick;")
      .replace("#include <color_fragment>", `
float r = length(vQ), w = fwidth(r);
if (r > ${OUTER.toFixed(5)}) discard;
float bore = ${INNER.toFixed(5)} - thick * (1. + .16 * sin(atan(vQ.y, vQ.x) * 5. + vQ.x * 300.));
float steel = smoothstep(-w, w, r - ${INNER.toFixed(5)}), crust = smoothstep(-w, w, r - bore);
diffuseColor.rgb = mix(mix(vec3(.004, .0035, .003), vec3(.17, .105, .062), crust), vec3(.46, .44, .41), steel);`)
      .replace("#include <roughnessmap_fragment>", "float roughnessFactor = mix(.95, .35, steel);")
      .replace("#include <metalnessmap_fragment>", "float metalnessFactor = .85 * steel;");
  };
  const mesh = new InstancedMesh(new PlaneGeometry(OUTER * 2, OUTER * 2), m, spots.length);
  spots.forEach((s, i) => mesh.setMatrixAt(i, s));
  mesh.receiveShadow = true;
  mesh.frustumCulled = false;
  return mesh;
}

/* ---------- The ways of both oils ---------- */
/** A point on the way: where [m], how far streaks stray from it there, up and back, and how fast the oil goes [m/s]. */
interface Step { x: number; y: number; up: number; back: number; speed: number }
type Way = Step[];
const outer = ROWS.filter((r) => r.outer).map((r) => r.y);
const inner = ROWS.filter((r) => !r.outer).map((r) => r.y);
/** Half an ellipse from one height to another, bulging to `x + deep`. */
const round = (x: number, deep: number, from: number, to: number) =>
  Array.from({ length: 11 }, (_, i) => {
    const a = (i / 10) * Math.PI;
    return [x + deep * Math.sin(a), (from + to) / 2 + ((from - to) / 2) * Math.cos(a)] as const;
  });

/** Crude in the upper shell: in at the bottom, four times along the tubes, out at the top. Way `q` keeps to its own rows. */
export function crudeWay(q: number, thick: number, speed: number): Way {
  const free = INNER - thick;
  const pipe = speed * (INNER / free) ** 2;
  const all = (speed * CLOG.tubes * Math.PI * INNER ** 2) / CLOG.passes;
  // In the heads there is more room than in the tubes, about five times as much, and in the nozzles about as much.
  const [head, spout] = [speed / 5, all / (Math.PI * NOZZLE.crude ** 2)];
  const way: Way = [];
  const loose = (points: readonly (readonly [number, number])[], v = head, up = 0.012, back = 0.34) => points.forEach(([x, y]) => way.push({ x, y, up, back, speed: v }));
  const along = (y: number, right: boolean) => (right ? [0, LONG] : [LONG, 0]).forEach((x) => way.push({ x, y, up: free * 0.86, back: free * 0.86, speed: pipe }));
  const near = Math.min(inner.length - 1, Math.floor((q * inner.length) / outer.length));
  const [far, close] = [outer[q]!, inner[inner.length - 1 - near]!];
  const x = MOUTH + 0.1 - (0.2 * (outer.length - 1 - q)) / (outer.length - 1);
  const deep = 0.03 + (0.15 * (q + 1)) / outer.length;
  loose([[x, -R - 0.42], [x, -R]], spout, 0.012, 0.1);
  loose([[x, -far - 0.05], [x + 0.015, -far - 0.015], [x + 0.05, -far], [-0.02, -far]]);
  along(-far, true);
  loose(round(LONG, deep, -far, -close));
  along(-close, false);
  loose(round(0, -(0.05 + (0.35 * close) / SPLIT), -close, close));
  along(close, true);
  loose(round(LONG, deep, close, far));
  along(far, false);
  loose([[-0.02, far], [x + 0.05, far], [x + 0.015, far + 0.015], [x, far + 0.05]]);
  loose([[x, R], [x, R + 0.42]], spout, 0.012, 0.1);
  return way;
}
/** Residue between the baffles, from the nozzle on top to the one below at the other end. `u` is how far it keeps from the baffle before it. */
export function residueWay(u: number, speed: number, upper: boolean): Way {
  const way: Way = [];
  const put = (x: number, y: number, v = speed) => way.push({ x: upper ? x : SHEET.left[1] + SHEET.right[0] - x, y, up: 0, back: 0, speed: v });
  const spout = 1.5;
  const start = ENDS[1];
  const from = (n: number, d: number) => SHEET.right[0] - n * ROOM - d * ROOM;
  put(start - (u - 0.5) * 2 * NOZZLE.residue * 0.8, R + 0.42, spout);
  put(start - (u - 0.5) * 2 * NOZZLE.residue * 0.8, R - 0.02, spout);
  let side = 1;
  let d = u;
  for (let n = 0; n <= BAFFLES; n++) {
    put(from(n, d), side * EDGE);
    put(from(n, d), -side * EDGE);
    if (n === BAFFLES) break;
    // Round the baffle: who is close to it stays close.
    const wall = baffle(BAFFLES - 1 - n);
    const off = (1 - d) * ROOM;
    for (let i = 1; i < 10; i++) {
      const a = (i / 10) * Math.PI;
      put(wall + off * Math.cos(a), -side * (EDGE + (1 - d) * (R - EDGE - 0.03) * Math.sin(a)));
    }
    d = 1 - d;
    side = -side;
  }
  const end = ENDS[0] + (0.5 - d) * 2 * NOZZLE.residue * 0.8;
  put(end, -R + 0.02, spout);
  put(end, -R - 0.42, spout);
  return way;
}
/** The way at equal steps of time, four numbers to a step, and how long all of it takes [s]. */
export function timed(way: Way, steps: number, out: Float32Array, at: number): number {
  const time = [0];
  for (let i = 1; i < way.length; i++) time.push(time[i - 1]! + (Math.hypot(way[i]!.x - way[i - 1]!.x, way[i]!.y - way[i - 1]!.y) * 2) / (way[i]!.speed + way[i - 1]!.speed));
  const all = time.at(-1)!;
  for (let k = 0, i = 1; k < steps; k++) {
    const t = (all * k) / (steps - 1);
    while (i < way.length - 1 && time[i]! < t) i++;
    const [a, b] = [way[i - 1]!, way[i]!];
    const f = Math.min(1, (t - time[i - 1]!) / Math.max(1e-9, time[i]! - time[i - 1]!));
    out.set([a.x + (b.x - a.x) * f, a.y + (b.y - a.y) * f, a.up + (b.up - a.up) * f, a.back + (b.back - a.back) * f], at + k * 4);
  }
  return all;
}

const STEPS = 1024;
const CRUDE = outer.length;
const LANES = 14;
const COLD = CLOG.meters.reduce((low, m) => Math.min(low, m.crudeIn), Infinity);
const HOT = CLOG.meters.reduce((high, m) => Math.max(high, m.residueIn), 0);
const STREAK = {
  vertex: `
attribute vec4 way; attribute vec4 lane; uniform sampler2D ways; uniform float gone[3]; uniform float tail[3]; uniform vec2 warm[3]; varying float vSeen; varying float vWarm;
vec4 stand(float at, int row) { float x = clamp(at, 0., 1.) * ${(STEPS - 1).toFixed(1)}; int i = min(int(x), ${STEPS - 2}); return mix(texelFetch(ways, ivec2(i, row), 0), texelFetch(ways, ivec2(i + 1, row), 0), x - float(i)); }
void main() {
  // position.x is how far behind the streak's head this point is, 0 to 1.
  int kind = int(lane.x + .5);
  float at = fract(way.y + gone[kind]) - position.x * tail[kind];
  vec4 s = stand(at, int(way.x + .5));
  vec3 p = kind == 0
    ? vec3(s.x, ${HIGH.toFixed(3)} + s.y + s.z * way.z * way.w, -.0008 - s.w * way.z * sqrt(max(0., 1. - way.w * way.w)))
    : vec3(s.x + lane.y, 0., lane.z);
  if (kind > 0) {
    // The shell is less deep further from its middle.
    float over = max(0., abs(s.y) - ${EDGE.toFixed(4)});
    p.y = lane.w + sign(s.y) * (min(abs(s.y), ${EDGE.toFixed(4)}) + over * way.z);
  }
  vWarm = mix(warm[kind].x, warm[kind].y, at);
  vec4 a = viewMatrix * vec4(p, 1.);
  vSeen = (1. - position.x) * smoothstep(0., .04, position.x) * step(0., at) * mix(1., .34, smoothstep(2., 9., -a.z));
  gl_Position = projectionMatrix * a;
}`,
  fragment: `varying float vSeen; varying float vWarm; void main() { gl_FragColor = vec4(mix(vec3(.24, .62, 1.), vec3(1., .42, .12), vWarm) * vSeen, 1.);
#include <colorspace_fragment>
}`,
};
const dice = (seed: number) => () => (seed = (seed * 16807) % 2147483647) / 2147483647;

function streaks(small: boolean) {
  const [spots, ways, lanes]: [number[], number[], number[]] = [[], [], []];
  const roll = dice(41);
  const bits = 6;
  const put = (way: number[], lane: number[]) => {
    for (let b = 0; b < bits; b++) for (const at of [b, b + 1]) {
      spots.push(at / bits, 0, 0);
      ways.push(...way);
      lanes.push(...lane);
    }
  };
  const many = small ? 0.5 : 1;
  for (let i = 0; i < 3400 * many; i++) put([i % CRUDE, roll(), Math.sqrt(roll()), roll() * 2 - 1], [0, 0, 0, 0]);
  /** How deep the shell's windows are at this distance from its middle, against the deepest. */
  const deep = (z: number) => Math.max(0.02, (chord(z, R) - 0.03 - EDGE) / (R - 0.03 - EDGE));
  const jitter = () => ((roll() - 0.5) * ROOM) / LANES;
  // Between the first rows behind the saw's cut, and round the front of the bundle that is whole.
  for (let i = 0; i < 1500 * many; i++) {
    const z = -(Math.floor(roll() * 3) + 0.5) * PITCH;
    put([CRUDE + (i % LANES), roll(), deep(z), 0], [1, jitter(), z, HIGH]);
  }
  for (let i = 0; i < 1500 * many; i++) {
    const z = (Math.floor(5 + roll() * 12) + 0.5) * PITCH;
    put([CRUDE + LANES + (i % LANES), roll(), deep(z), 0], [2, jitter(), z, LOW]);
  }
  const g = new BufferGeometry();
  g.setAttribute("position", new BufferAttribute(new Float32Array(spots), 3));
  g.setAttribute("way", new BufferAttribute(new Float32Array(ways), 4));
  g.setAttribute("lane", new BufferAttribute(new Float32Array(lanes), 4));
  const table = new DataTexture(new Float32Array(STEPS * (CRUDE + 2 * LANES) * 4), STEPS, CRUDE + 2 * LANES, RGBAFormat, FloatType);
  table.minFilter = table.magFilter = NearestFilter;
  const [gone, tail, warm] = [[0, 0, 0], [0, 0, 0], [new Vector2(), new Vector2(), new Vector2()] as const];
  const lines = new LineSegments(g, new ShaderMaterial({
    vertexShader: STREAK.vertex, fragmentShader: STREAK.fragment, transparent: true, depthWrite: false, blending: AdditiveBlending,
    uniforms: { ways: { value: table }, gone: { value: gone }, tail: { value: tail }, warm: { value: warm } },
  }));
  lines.layers.set(CLEAR);
  lines.frustumCulled = false;
  lines.renderOrder = 4;
  const rates = [0, 0, 0];
  return {
    lines,
    set(day: ReturnType<typeof dayAt>) {
      const data = table.image.data as unknown as Float32Array;
      let whole = 0;
      for (let q = 0; q < CRUDE; q++) whole += timed(crudeWay(q, day.thick, day.speed), STEPS, data, q * STEPS * 4) / CRUDE;
      const crossing = day.meters.residueFlow / RESIDUE / (2 * R * (1 - (2 * OUTER) / PITCH) * ROOM);
      let round = 0;
      for (const [k, upper] of [true, false].entries())
        for (let i = 0; i < LANES; i++) round += timed(residueWay((i + 0.5) / LANES, crossing, upper), STEPS, data, (CRUDE + k * LANES + i) * STEPS * 4) / (2 * LANES);
      table.needsUpdate = true;
      // A streak is as long as its oil goes in this time [s].
      [tail[0], tail[1], tail[2]] = [0.034 / whole, 0.16 / round, 0.16 / round];
      [rates[0], rates[1], rates[2]] = [1 / whole, 1 / round, 1 / round];
      const { crudeIn, residueIn } = day.meters;
      const share = (kelvin: number) => (kelvin - COLD) / (HOT - COLD);
      const [crude, residue] = [(crudeIn + day.crude) / 2, (residueIn + day.residue) / 2];
      warm[0].set(share(crude), share(day.crude));
      warm[1].set(share(residueIn), share(residue));
      warm[2].set(share(residue), share(day.residue));
    },
    move(dt: number) {
      for (let i = 0; i < 3; i++) gone[i] = (gone[i]! + (dt * rates[i]!) / SLOWED) % 1;
    },
  };
}

export const crusted: Build = (drawn, _, small) => {
  const group = new Group();
  const steel = new Mesh(geometry(drawn.still), metal());
  steel.castShadow = steel.receiveShadow = true;
  const thick = { value: 0 };
  const oils = streaks(small);
  group.add(steel, lining(thick), mouths(thick), oils.lines);
  let day = dayAt(0);
  const celsius = (kelvin: number) => Math.round(kelvin - 273.15);
  return {
    group,
    load(at) {
      day = dayAt(at);
      thick.value = day.thick;
      oils.set(day);
    },
    level: () => HIGH,
    pose: (_m, dt) => oils.move(dt),
    read: () => [(day.thick * 1e3).toFixed(1), (day.heat / 1e6).toFixed(1), (day.clean / 1e6).toFixed(1), celsius(day.crude), celsius(day.meters.crudeOut)],
  };
};

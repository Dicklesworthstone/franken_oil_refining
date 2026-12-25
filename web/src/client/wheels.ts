/**
 * The refinery's steam turbine at work. The slider goes through FORL's day: how much steam its boilers have left over in that
 * hour, how much of it the heaters take at the two taps, and what the rest gives on its way to the condenser
 * (`data/turbine.json`). Rotor and steam are slowed by the same factor, so the blades meet the steam at the speeds that they
 * are bent for. The valves open one after the other, as far as the hour's steam asks for.
 */
import {
  AdditiveBlending, BufferAttribute, BufferGeometry, DataTexture, FloatType, Group, InstancedBufferAttribute, InstancedMesh, LineSegments, Matrix4, Mesh, NearestFilter, RGBAFormat, ShaderMaterial,
} from "three";
import { GOES, LAST, ROWS, SET, way, type Place } from "../plant3d/blading";
import { BAR, bore, MOUTH, PIPES, VALVES, vanesOf } from "../plant3d/turbine";
import type { Build } from "./builds";
import { CLEAR, metal } from "./metal";
import { geometry } from "./works";

/** Rotor and steam go this much slower than they do. */
export const SLOWED = 500;
const TAU = Math.PI * 2;

/** The hour at this place of the slider, and where its steam goes [kg/s]. */
export function hourAt(at: number) {
  const hour = Math.round(Math.max(0, Math.min(1, at)) * (SET.hours.length - 1));
  const now = SET.hours[hour]!;
  const all = now.through.map((t, i) => t + now.around[i]!);
  return { ...now, hour, live: all[0]!, taps: [all[0]! - all[1]!, all[1]! - all[2]!], condenser: all[2]! };
}
/** How far each valve stands open [m] when the bar is up by `lift`: the later its turn, the longer it waits. */
export const opened = (lift: number) => VALVES.order.map((turn) => Math.max(0, lift - turn * VALVES.slack));
/** The first part swallows what the valves let in, and the bar goes up with it. */
export const lifted = (at: number) => (VALVES.lift * hourAt(at).through[0]!) / SET.parts[0]!.steam;

/* ---------- The steam's three ways ---------- */
/** A place on a way, and whether it is still in the valves (1) or in the ring behind them (0), and how near it is to the way out below (1). */
export interface Spot extends Place {
  valve: number;
  out: number;
}
/** Where the steam's ring round the first nozzles lies, and how high over the shaft it leaves the chest [m]. */
export const RINGED = { r: 0.6, top: VALVES.y + 0.04 };
/** A bend from `a` toward `b` and on to `c`. Its third number goes from 0 to 1, slowly at both ends. */
const bow = (a: [number, number], b: [number, number], c: [number, number], n = 16) =>
  Array.from({ length: n + 1 }, (_, i): [number, number, number] => {
    const t = i / n;
    const on = (k: 0 | 1) => (1 - t) ** 2 * a[k] + 2 * t * (1 - t) * b[k] + t * t * c[k];
    return [on(0), on(1), t * t * (3 - 2 * t)];
  });
/** From the chest through the parts up to `parts`, and out: into a tap under the machine, or through the cone into the condenser. */
export function wayOf(share: number, parts: number): Spot[] {
  const inside = way(share, parts).slice(1).map((p): Spot => ({ ...p, valve: 0, out: 0 }));
  const [first, last] = [inside[0]!, inside.at(-1)!];
  const from = { round: 0, kelvin: SET.live.kelvin, dry: SET.live.dry, out: 0 };
  const start: Spot[] = [
    { ...from, x: VALVES.x, r: RINGED.top, axial: 40, valve: 1 },
    ...bow([VALVES.x, RINGED.r], [VALVES.x, first.r], [first.x, first.r]).map(([x, r, f]): Spot => ({ ...from, x, r, axial: 60, round: first.round * f ** 4, valve: 1 - f })),
  ];
  if (parts < 3) {
    const { x, y } = PIPES.taps[parts - 1]!;
    return [...start, ...inside,
      ...bow([last.x, last.r], [x, last.r], [x, 0.72]).slice(1).map(([at, r, f]): Spot => ({ ...last, x: at, r, axial: last.axial + (45 - last.axial) * f, round: last.round * (1 - f) ** 4, out: f })),
      { ...last, x, r: -y - 0.12, axial: 40, round: 0, out: 1 }];
  }
  const wall = (x: number) => {
    const f = (x - LAST.wheel[1]) / (MOUTH[0] - LAST.wheel[1]);
    const [low, high] = [LAST.foot + 0.02 - 0.2 * f, bore(LAST) - 0.05 + (MOUTH[1] - bore(LAST)) * f];
    return low + (high - low) * share;
  };
  const cone = [0.12, 0.35, 0.65, 1].map((f): Spot => {
    const x = LAST.wheel[1] + (GOES - LAST.wheel[1]) * f;
    return { ...last, x, r: wall(Math.min(x, MOUTH[0])), axial: last.axial * (1 - 0.45 * f), round: last.round * (1 - 0.6 * f) };
  });
  return [...start, ...inside, ...cone];
}
/** What the steam goes round the shaft on its way from the valves to its nozzle, or from its blade to the tap [m]. */
const AROUND = 0.9;
/** How long the steam takes from one place to the next [s]. In front of the nozzles and in the taps it goes round to where it has to be. */
const between = (a: Spot, b: Spot) => (Math.hypot(b.x - a.x, b.r - a.r) + AROUND * (Math.abs(b.valve - a.valve) + Math.abs(b.out - a.out))) / ((a.axial + b.axial) / 2);
/** The way at equal steps of time, eight numbers to a step in two rows: x, r, turn, warmth; valve, out. Gives how long all of it takes [s]. */
export function timed(way: Spot[], steps: number, out: Float32Array, at: number, below: number): number {
  const [time, turn] = [[0], [0]];
  for (let i = 1; i < way.length; i++) {
    const [a, b] = [way[i - 1]!, way[i]!];
    const dt = between(a, b);
    time.push(time[i - 1]! + dt);
    turn.push(turn[i - 1]! + ((a.round / a.r + b.round / b.r) / 2) * dt);
  }
  const all = time.at(-1)!;
  for (let k = 0, i = 1; k < steps; k++) {
    const t = (all * k) / (steps - 1);
    while (i < way.length - 1 && time[i]! < t) i++;
    const [a, b] = [way[i - 1]!, way[i]!];
    const f = Math.min(1, (t - time[i - 1]!) / Math.max(1e-12, time[i]! - time[i - 1]!));
    const mix = (x: number, y: number) => x + (y - x) * f;
    out.set([mix(a.x, b.x), mix(a.r, b.r), mix(turn[i - 1]!, turn[i]!), warmth(mix(a.kelvin, b.kelvin))], at + k * 4);
    out.set([mix(a.valve, b.valve), mix(a.out, b.out), 0, 0], below + k * 4);
  }
  return all;
}
const COLD = SET.stages.at(-1)!.behind.kelvin;
const warmth = (kelvin: number) => (kelvin - COLD) / (SET.live.kelvin - COLD);
/** Where the first drops form. */
const WET = warmth(SET.stages.find((s) => s.behind.dry < 1)!.behind.kelvin);

const STEPS = 1024;
const LANES = 8;
const WAYS = 3 * LANES;
/** How far a streak reaches back [s]. */
const TAIL = 0.0008;
const f = (v: number) => v.toFixed(4);
const STREAK = {
  vertex: `
attribute vec4 way; attribute vec2 lane; uniform sampler2D ways; uniform float gone[3]; uniform float tail[3]; uniform vec3 share; uniform vec3 open; varying float vSeen; varying float vWarm;
const float PI2 = 6.2831853;
vec4 stand(float at, int row) { float x = clamp(at, 0., 1.) * ${(STEPS - 1).toFixed(1)}; int i = min(int(x), ${STEPS - 2}); return mix(texelFetch(ways, ivec2(i, row), 0), texelFetch(ways, ivec2(i + 1, row), 0), x - float(i)); }
void main() {
  // position.x is how far behind the streak's head this point is, 0 to 1. Which way a streak goes is the hour's to say.
  int kind = lane.x < share.x ? 0 : lane.x < share.x + share.y ? 1 : 2;
  float at = fract(way.y + gone[kind]) - position.x * tail[kind];
  int row = kind * ${LANES} + int(way.x + .5);
  vec4 s = stand(at, row), g = stand(at, row + ${WAYS});
  float turn = way.z + s.z, r = s.y;
  // Under the machine is where the taps are.
  turn = mix(turn, 3.1415927 + PI2 * floor(turn / PI2), g.y);
  int valve = int(lane.y + .5);
  float side = -float(valve) * ${f(VALVES.apart)};
  float low = sqrt(${f(RINGED.r ** 2)} - side * side);
  if (g.x > .999) {
    float up = mix(low, ${f(RINGED.top)}, clamp((r - ${f(RINGED.r)}) / ${f(RINGED.top - RINGED.r)}, 0., 1.));
    turn = atan(side, up); r = length(vec2(side, up));
  } else turn = mix(turn - PI2 * floor(turn / PI2 + .5), atan(side, low), g.x);
  float width = .05 * max(g.x, g.y);
  vec3 p = vec3(s.x + width * cos(way.z * 7.), r * cos(turn), r * sin(turn) + width * sin(way.z * 7.));
  vWarm = s.w;
  vec4 a = viewMatrix * vec4(p, 1.);
  float flows = valve == 0 ? open.x : valve == 1 ? open.y : open.z;
  vSeen = (1. - position.x) * step(0., at) * step(way.w, share.x + share.y + share.z) * mix(1., .3, smoothstep(3., 12., -a.z)) * (g.x > 0. ? flows : 1.);
  gl_Position = projectionMatrix * a;
}`,
  // Orange where it is hot, blue where it is cold, and white with drops at the end. It covers what lies behind as much as it shines.
  fragment: `varying float vSeen; varying float vWarm; void main() {
  vec3 dry = mix(vec3(.16, .42, 1.), vec3(1., .36, .07), smoothstep(.12, .95, vWarm));
  gl_FragColor = vec4(mix(dry, vec3(.66, .8, 1.), .75 - .75 * smoothstep(0., ${f(WET)}, vWarm)) * vSeen, 1.);
#include <colorspace_fragment>
  gl_FragColor.a = max(gl_FragColor.r, max(gl_FragColor.g, gl_FragColor.b));
}`,
};
const dice = (seed: number) => () => (seed = (seed * 16807) % 2147483647) / 2147483647;

function steam(small: boolean) {
  const [spots, ways, lanes]: [number[], number[], number[]] = [[], [], []];
  const roll = dice(73);
  const bits = 8;
  for (let i = 0; i < (small ? 2600 : 5600); i++) {
    const [way, lane] = [[Math.floor(roll() * LANES), roll(), roll() * TAU, roll()], [roll(), Math.floor(roll() * VALVES.order.length)]];
    for (let b = 0; b < bits; b++) for (const at of [b, b + 1]) {
      spots.push(at / bits, 0, 0);
      ways.push(...way);
      lanes.push(...lane);
    }
  }
  const g = new BufferGeometry();
  g.setAttribute("position", new BufferAttribute(new Float32Array(spots), 3));
  g.setAttribute("way", new BufferAttribute(new Float32Array(ways), 4));
  g.setAttribute("lane", new BufferAttribute(new Float32Array(lanes), 2));
  const data = new Float32Array(STEPS * 2 * WAYS * 4);
  const long = [1, 2, 3].map((parts, kind) => {
    let sum = 0;
    for (let i = 0; i < LANES; i++) {
      const row = kind * LANES + i;
      sum += timed(wayOf((i + 0.5) / LANES, parts), STEPS, data, row * STEPS * 4, (row + WAYS) * STEPS * 4) / LANES;
    }
    return sum;
  });
  const table = new DataTexture(data, STEPS, 2 * WAYS, RGBAFormat, FloatType);
  table.minFilter = table.magFilter = NearestFilter;
  table.needsUpdate = true;
  const gone = [0, 0, 0];
  const [share, open] = [{ value: [0, 0, 1] }, { value: [1, 1, 1] }];
  const lines = new LineSegments(g, new ShaderMaterial({
    vertexShader: STREAK.vertex, fragmentShader: STREAK.fragment, transparent: true, depthWrite: false, blending: AdditiveBlending, premultipliedAlpha: true,
    uniforms: { ways: { value: table }, gone: { value: gone }, tail: { value: long.map((s) => TAIL / s) }, share, open },
  }));
  lines.layers.set(CLEAR);
  lines.frustumCulled = false;
  lines.renderOrder = 4;
  return {
    lines,
    set(at: number) {
      const { through } = hourAt(at);
      const most = SET.parts[0]!.steam;
      share.value = [(through[0]! - through[1]!) / most, (through[1]! - through[2]!) / most, through[2]! / most];
      open.value = opened(lifted(at)).map((v) => (v > 0.001 ? 1 : 0));
    },
    move(dt: number) {
      for (let i = 0; i < 3; i++) gone[i] = (gone[i]! + dt / SLOWED / long[i]!) % 1;
    },
  };
}

export const spinning: Build = (drawn, _, small) => {
  const group = new Group();
  const steel = metal();
  const solid = (name: string) => {
    const o = new Mesh(geometry(name === "still" ? drawn.still : drawn.parts[name]!), steel);
    o.castShadow = o.receiveShadow = true;
    return o;
  };
  /** As many of a part as there are angles, each turned about the shaft by its own. */
  const round = (name: string, angles: number[], shadow: boolean) => {
    const g = geometry(drawn.parts[name]!);
    const roll = dice(5 + angles.length);
    g.setAttribute("shadeOf", new InstancedBufferAttribute(new Float32Array(angles.map(() => 0.5 + 0.12 * roll())), 1));
    const o = new InstancedMesh(g, steel, angles.length);
    const m = new Matrix4();
    angles.forEach((a, i) => o.setMatrixAt(i, m.makeRotationX(a)));
    o.castShadow = shadow;
    o.receiveShadow = true;
    o.frustumCulled = false;
    return o;
  };
  const rotor = new Group();
  rotor.add(solid("rotor"));
  for (const row of ROWS) {
    const long = row.part === 3 && !small;
    rotor.add(round(`blade${row.n}`, Array.from({ length: row.blades }, (_, i) => (i / row.blades) * TAU), long));
    group.add(round(`vane${row.n}`, vanesOf(row), long));
  }
  const bar = solid("bar");
  const plugs = VALVES.order.map((_, i) => {
    const o = solid("plug");
    o.position.set(VALVES.x, 0, -i * VALVES.apart);
    return o;
  });
  const flow = steam(small);
  group.add(solid("still"), rotor, bar, ...plugs, flow.lines);
  let now = hourAt(0);
  const tonnes = (kg: number) => (kg * 3.6).toFixed(0);
  return {
    group,
    load(at) {
      now = hourAt(at);
      flow.set(at);
      const lift = lifted(at);
      bar.position.y = BAR + lift;
      opened(lift).forEach((up, i) => (plugs[i]!.position.y = up));
    },
    pose(_m, dt) {
      rotor.rotation.x = (rotor.rotation.x + (TAU * SET.speed * dt) / SLOWED) % TAU;
      flow.move(dt);
    },
    read: () => [`${now.hour}:00`, (now.power / 1e6).toFixed(1), tonnes(now.live), tonnes(now.taps[0]! + now.taps[1]!), tonnes(now.condenser)],
  };
};

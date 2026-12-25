/**
 * One builder for each cutaway machine: it puts the drawn parts on the graphics card, and on every step moves each one
 * to where the physics says it is. Nothing here is keyframed.
 */
import {
  AdditiveBlending, BoxGeometry, BufferAttribute, BufferGeometry, Color, CustomBlending, Data3DTexture, DataTexture, DataUtils, DoubleSide, DynamicDrawUsage, FloatType, FrontSide,
  Group, HalfFloatType, InstancedBufferAttribute, InstancedBufferGeometry, LinearFilter, Mesh, MeshBasicMaterial, OneFactor, OneMinusSrcAlphaFactor, PlaneGeometry, PointLight,
  RepeatWrapping, RGBAFormat, RGFormat, ShaderMaterial, Vector3, type Material, type Object3D, type PerspectiveCamera,
} from "three";
import { BLOW, COMP, DRIVE, FIRE, meshed, PUSH, RUN, timing, TOOTH, VALVE, VANES } from "../plant3d/machines";
import { CLEAR, metal } from "./metal";
import { POSE, type Drawn, type Facts, type Moved } from "./motion";
import { geometry, works } from "./works";

const RPM = 30 / Math.PI;
const TAU = Math.PI * 2;
const BAR = 1e5;

export interface Shown {
  group: Group;
  /** Hears where the slider is, 0 to 1, if this machine takes its load from no physics. */
  load?(at: number): void;
  /** The height that the slider points at, for a view that rides along with it [m]. */
  level?(): number;
  /** Where that is across the scene, if the view moves sideways too [m]. */
  across?(): number;
  pose(m: Moved, dt: number): void;
  read(m: Moved): (string | number)[];
}
export type Build = (drawn: Drawn, known: Facts, small: boolean) => Shown | Promise<Shown>;

const mesh = (g: BufferGeometry, m: Material) => {
  const o = new Mesh(g, m);
  o.castShadow = o.receiveShadow = true;
  return o;
};
/** Something that light passes through. */
const clear = <T extends Object3D>(o: T, order: number) => {
  o.layers.set(CLEAR);
  o.renderOrder = order;
  o.frustumCulled = false;
  return o;
};

/**
 * The light that the furnace's flame throws outside its shell. It hangs in the scene all the time and is dark for the other
 * machines: a scene with one light more or less needs every shader compiled again.
 */
export const spill = new PointLight(0xff8a3c, 0, 9, 1.6);
spill.position.set(-0.9, -0.2, 1.2);

/* ---------- K-101 ---------- */
export const compressor: Build = (drawn) => {
  const group = new Group();
  const steel = metal();
  group.add(mesh(geometry(drawn.still), steel));
  const crank = mesh(geometry(drawn.parts.crank!), steel);
  group.add(crank);
  const [rod, head, plate] = [geometry(drawn.parts.rod!), geometry(drawn.parts.crosshead!), geometry(drawn.parts.plate!)];
  // Gas, tinted by its pressure: teal at suction, orange at discharge.
  const gas = new BufferGeometry();
  const round = 64;
  const [spots, tris]: [number[], number[]] = [[], []];
  for (let i = 0; i <= round; i++) for (const x of [0, 1]) spots.push(x, Math.cos((i / round) * TAU) * 0.1185, Math.sin((i / round) * TAU) * 0.1185);
  for (let i = 0; i < round; i++) tris.push(i * 2, i * 2 + 1, i * 2 + 3, i * 2, i * 2 + 3, i * 2 + 2);
  gas.setAttribute("position", new BufferAttribute(new Float32Array(spots), 3)).setIndex(tris);
  const [cold, hot] = [new Color("#1fd0c0"), new Color("#ff6a2a")];
  const throws = [1, -1].map((s) => {
    const parts = { s, rod: mesh(rod, steel), head: mesh(head, steel), plates: [] as { o: Object3D; kind: number; end: number }[], gas: [] as { o: Mesh; tint: Color; end: number }[] };
    group.add(parts.rod, parts.head);
    parts.head.rotation.z = s > 0 ? 0 : Math.PI;
    COMP.valves.forEach((x, v) => {
      const end = (s > 0 ? 0 : 2) + v;
      for (const kind of [1, -1]) {
        const o = mesh(plate, steel);
        o.position.set(s * x, 0, s * COMP.throw);
        o.rotation.z = kind > 0 ? 0 : Math.PI;
        group.add(o);
        parts.plates.push({ o, kind, end });
      }
      const m = new MeshBasicMaterial({ transparent: true, opacity: 0.4, depthWrite: false, side: FrontSide });
      const o = clear(new Mesh(gas, m), 3);
      group.add(o);
      parts.gas.push({ o, tint: m.color, end });
    });
    return parts;
  });
  let peak = 0;
  return {
    group,
    pose({ pose }, dt) {
      peak = Math.max(peak * Math.exp(-dt * 0.4), Math.abs(pose[POSE.rodLoad]!));
      const [sin, cos, beta, x] = [pose[POSE.sin]!, pose[POSE.cos]!, pose[POSE.rod]!, pose[POSE.pin]!];
      crank.rotation.z = Math.atan2(sin, cos);
      for (const t of throws) {
        const { s } = t;
        t.rod.position.set(s * COMP.crank * cos, s * COMP.crank * sin, s * COMP.throw);
        t.rod.rotation.z = beta + (s > 0 ? 0 : Math.PI);
        t.head.position.set(s * x, 0, s * COMP.throw);
        for (const p of t.plates) {
          const lift = pose[POSE.ends + p.end * 3 + (p.kind > 0 ? 1 : 2)]! * COMP.lift;
          // A suction plate rests on the seat above it and drops; a discharge plate rests on the one inside it and rises.
          const up = p.kind > 0 ? VALVE.plate + COMP.lift - lift : VALVE.plate + lift;
          p.o.position.y = p.kind * up;
        }
        for (const g of t.gas) {
          const headEnd = g.end % 2 === 0;
          const [a, b] = headEnd ? [x + COMP.piston + COMP.half, COMP.outer] : [COMP.inner, x + COMP.piston - COMP.half];
          g.o.position.set(s * a, 0, s * COMP.throw);
          g.o.scale.set(s * Math.max(0.002, b - a), 1, 1);
          const p = Math.max(0, Math.min(1, (pose[POSE.ends + g.end * 3]! / BAR - 20) / 40));
          g.tint.copy(cold).lerp(hot, p);
          (g.o.material as MeshBasicMaterial).opacity = 0.22 + 0.24 * p;
        }
      }
    },
    read: ({ pose }) => [Math.round(pose[POSE.crankSpeed]! * RPM), Math.round(pose[POSE.delivered]! * 3600), Math.round(pose[POSE.crankPower]! / 1000), Math.round(peak / 1000)],
  };
};

/* ---------- K-201 ---------- */
export const blower: Build = (drawn, known) => {
  const group = new Group();
  const steel = metal();
  const [centres, , , backlash] = known.gears as unknown as [number, number, number, number];
  const [lever, leverAt, ringAt, pins, ahead, keyed] = known.guides as unknown as [number, number, number, number, number, number];
  const part = (name: string) => {
    const o = mesh(geometry(drawn.parts[name]!), steel);
    group.add(o);
    return o;
  };
  group.add(mesh(geometry(drawn.still), steel));
  const [wheel, pinion, ring, cylinder, rod] = [part("wheel"), part("pinion"), part("ring"), part("cylinder"), part("rod")];
  pinion.position.z = centres;
  ring.position.set(BLOW.igv, 0, centres);
  const [vane, link] = [geometry(drawn.parts.vane!), geometry(drawn.parts.link!)];
  const vanes = Array.from({ length: VANES }, (_, i) => {
    const [o, l] = [mesh(vane, steel), mesh(link, steel)];
    o.matrixAutoUpdate = l.matrixAutoUpdate = false;
    group.add(o, l);
    return { o, l, a: (i / VANES) * TAU };
  });
  const [x, y, z, p, q, across] = [new Vector3(), new Vector3(), new Vector3(), new Vector3(BLOW.igv, 0, centres), new Vector3(), new Vector3()];
  const axial = new Vector3(1, 0, 0);
  /** Stands a part at `from` with its y axis toward `to`. */
  const point = (o: Object3D, from: Vector3, to: Vector3, at = from) => {
    y.copy(to).sub(from).normalize();
    x.copy(axial).addScaledVector(y, -y.dot(axial)).normalize();
    z.crossVectors(x, y);
    o.matrix.makeBasis(x, y, z).setPosition(at);
    o.matrixWorldNeedsUpdate = true;
  };
  cylinder.matrixAutoUpdate = rod.matrixAutoUpdate = false;
  const pivot = new Vector3(...PUSH.from);
  // The physics counts the squeeze from flanks that touch; the drawn teeth stand in the middle of their backlash.
  const touch = backlash / 2 / (centres * (23 / 94));
  return {
    group,
    pose({ pose }) {
      wheel.rotation.x = -pose[POSE.wheel]!;
      pinion.rotation.x = pose[POSE.pinion]! - touch;
      const [turned, angle] = [pose[POSE.ring]!, pose[POSE.vane]!];
      ring.rotation.x = turned;
      for (const { o, l, a } of vanes) {
        // Out along the spindle, and round the inlet.
        y.set(0, Math.cos(a), Math.sin(a));
        across.set(0, -Math.sin(a), Math.cos(a));
        x.copy(axial).multiplyScalar(Math.cos(angle)).addScaledVector(across, Math.sin(angle));
        z.crossVectors(x, y);
        o.matrix.makeBasis(x, y, z).setPosition(p);
        o.matrixWorldNeedsUpdate = true;
        const tip = new Vector3().copy(p).addScaledVector(y, leverAt).addScaledVector(axial, lever * Math.cos(angle + keyed)).addScaledVector(across, lever * Math.sin(angle + keyed));
        const b = a + ahead + turned;
        q.set(p.x + ringAt, Math.cos(b) * pins, p.z + Math.sin(b) * pins);
        point(l, tip, q);
      }
      const b = PUSH.round + turned;
      q.set(PUSH.from[0], Math.cos(b) * PUSH.out, centres + Math.sin(b) * PUSH.out);
      point(cylinder, pivot, q);
      point(rod, pivot, q, q);
    },
    read: ({ pose }) => [Math.round(pose[POSE.wheelSpeed]! * RPM), Math.round((pose[POSE.pinionSpeed]! * RPM) / 10) * 10, Math.round((pose[POSE.airFlow]! * 3600) / 10) * 10, Math.round(pose[POSE.toothForce]! / 10) * 10],
  };
};

/* ---------- F-201 ---------- */
/**
 * The flame, as light through hot gas: a ray gathers what each step of it gives off and loses what it takes in. Burnt
 * gas alone is nearly clear. Soot gives more of the light. It forms where the mixture has two to three times the acid gas
 * that the air can burn, and only above some 1,300 K. Heat runs from 0 at 320 K to 1 at 2,320 K.
 */
const SOOT = { from: 0.29, full: 0.37, less: 0.5, none: 0.78, cold: 0.49, hot: 0.63, clear: 0.16, thick: 2.4 };
const [FROM, FULL, LESS, NONE, COLD, HOT, THIN, FOG] = Object.values(SOOT).map((v) => v.toFixed(3));
const THICK = `
float thick(vec2 g) {
  float soot = smoothstep(${FROM}, ${FULL}, g.y) * (1. - smoothstep(${LESS}, ${NONE}, g.y)) * smoothstep(${COLD}, ${HOT}, g.x);
  return g.x * g.x * (${THIN} + ${FOG} * soot);
}`;
const smooth = (a: number, b: number, x: number) => {
  const t = Math.max(0, Math.min(1, (x - a) / (b - a)));
  return t * t * (3 - 2 * t);
};
const thick = (hot: number, rich: number) => hot * hot * (SOOT.clear + SOOT.thick * smooth(SOOT.from, SOOT.full, rich) * (1 - smooth(SOOT.less, SOOT.none, rich)) * smooth(SOOT.cold, SOOT.hot, hot));
/** The camera's setting inside the furnace: brick at 1,450 C comes out bright, and the flame brighter. */
const OPEN = 6.5;
const FLAME = {
  vertex: `varying vec3 vP; void main() { vP = position; gl_Position = projectionMatrix * modelViewMatrix * vec4(position, 1.); }`,
  fragment: `
precision highp sampler3D;
#define BORE ${FIRE.radius.toFixed(3)}
#define CELL ${FIRE.cell.toFixed(5)}
uniform sampler3D gas; uniform sampler2D glow; uniform vec3 eye; uniform vec3 size; uniform float steps;
varying vec3 vP;
float toss(vec2 p) { return fract(52.9829189 * fract(dot(p, vec2(.06711056, .00583715)))); }${THICK}
/** What a camera makes of a flame: it keeps its hue, and only the brightest of it goes pale. */
vec3 film(vec3 c) {
  float most = max(c.r, max(c.g, c.b)), m = 1. - exp(-1.15 * most);
  return m * mix(c / max(most, 1e-5), vec3(1., .90, .66), .92 * smoothstep(.62, 1., m));
}
void main() {
  vec3 d = normalize(vP - eye);
  vec3 lo = vec3(-.5 * size.x, -BORE, -BORE), hi = -lo;
  vec3 a = (lo - eye) / d, b = (hi - eye) / d; vec3 n = min(a, b), f = max(a, b);
  float from = max(max(max(n.x, n.y), n.z), 0.), to = min(min(f.x, f.y), f.z);
  // The bore is round, so most rays through the box's corners miss the gas.
  float qa = dot(d.yz, d.yz), qb = dot(eye.yz, d.yz), qc = dot(eye.yz, eye.yz) - BORE * BORE, root = qb * qb - qa * qc;
  if (root <= 0.) discard;
  root = sqrt(root); from = max(from, (-qb - root) / qa); to = min(to, (-qb + root) / qa);
  if (to <= from) discard;
  float h = (to - from) / steps; float t = from + h * toss(gl_FragCoord.xy);
  vec3 c = vec3(0.); float through = 1.;
  for (int i = 0; i < 64; i++) {
    if (float(i) >= steps || through < .02) break;
    vec3 p = eye + d * t; t += h;
    // Two looks half a cell to either side: what comes out is as smooth as the flow itself is.
    vec3 q = vec3((p.x + .5 * size.x) / size.y + ${((FIRE.face + 1) / FIRE.nx).toFixed(6)}, p.yz / size.z + .5), o = .5 * vec3(CELL / size.y, CELL / size.z, -CELL / size.z);
    vec2 g = .5 * (texture(gas, q + o).rg + texture(gas, q - o).rg);
    if (g.x < .03) continue;
    // The lattice's own steps along the wall do not show: gas thins out over the last cell before the brick.
    float kept = exp(-thick(g) * h * smoothstep(BORE, BORE - 1.5 * CELL, length(p.yz)));
    c += through * (1. - kept) * texture2D(glow, vec2(g.x, .5)).rgb;
    through *= kept;
  }
  gl_FragColor = vec4(film(c * ${OPEN.toFixed(1)}), 1. - through);
#include <colorspace_fragment>
}`,
};
/** A speck of soot, drawn out along its last move, bright as a body at its own heat. */
const SPECK = {
  vertex: `
attribute vec4 speck; attribute vec3 move; uniform sampler2D glow; uniform float half_; uniform float pixel; varying vec3 vC; varying vec2 vQ;
void main() {
  vec4 a = modelViewMatrix * vec4(speck.xyz - vec3(half_, 0., 0.), 1.); vec3 m = mat3(modelViewMatrix) * move * 5.;
  float wide = max(.0026, -a.z * pixel * .8), far = length(m.xy);
  vec2 u = far > 1e-5 ? m.xy / far : vec2(1., 0.);
  vQ = position.xy * 2.;
  a.xyz -= m * (position.x + .5); a.xy += vec2(-u.y, u.x) * position.y * 2. * wide;
  float hot = speck.w;
  vC = texture2D(glow, vec2(hot, .5)).rgb * smoothstep(.45, .62, hot) * min(1., .0026 / wide) * ${OPEN.toFixed(1)};
  gl_Position = hot < .4 ? vec4(2., 2., 2., 1.) : projectionMatrix * a;
}`,
  fragment: `
varying vec3 vC; varying vec2 vQ;
void main() {
  gl_FragColor = vec4(vC * (1. - vQ.y * vQ.y) * (1. - .85 * smoothstep(-1., 1., vQ.x)), 1.);
#include <tonemapping_fragment>
#include <colorspace_fragment>
}`,
};
export const FLAME_STEPS = 2;
export const furnace: Build = (drawn, known, small) => {
  const group = new Group();
  const half = FIRE.long / 2;
  const bore = 2 * FIRE.radius;
  const [nx, n] = [FIRE.nx, FIRE.across];
  const cells = new Uint8Array(nx * n * n * 2);
  const gas = new Data3DTexture(cells, nx, n, n);
  gas.format = RGFormat;
  gas.minFilter = gas.magFilter = LinearFilter;
  gas.unpackAlignment = 1;
  const lut = new Float32Array(256 * 4);
  for (let i = 0; i < 256; i++) lut.set([known.glow[i * 3]!, known.glow[i * 3 + 1]!, known.glow[i * 3 + 2]!, 1], i * 4);
  const glow = new DataTexture(lut, 256, 1, RGBAFormat, FloatType);
  glow.needsUpdate = true;

  // Light on the brick, patch by patch. Each lump of glowing gas lights each patch by the square of its distance and by
  // the angle it is seen at.
  const [px, pa] = [24, 8];
  const [sx, sy] = [24, 4];
  const lit = new Uint16Array(px * pa * 4);
  const fire = new DataTexture(lit, px, pa, RGBAFormat, HalfFloatType);
  fire.minFilter = fire.magFilter = LinearFilter;
  fire.wrapT = RepeatWrapping;
  const [cold, hot] = [known.furnace[5]!, known.furnace[6]!];
  const range = hot - cold;
  const uniforms = {
    fire: { value: fire }, glow: { value: glow }, half_: { value: half }, bore: { value: FIRE.radius }, bright: { value: OPEN },
    lining: { value: new Vector3(...FIRE.lining) }, falls: { value: new Vector3(...FIRE.falls) }, shell: { value: (FIRE.shell - cold) / (hot - cold) },
  };
  const weights = new Float32Array(px * pa * sx * sy * sy);
  for (let j = 0; j < pa; j++) for (let i = 0; i < px; i++) {
    const a = ((j + 0.5) / pa) * TAU;
    const [wx, wy, wz] = [((i + 0.5) / px) * FIRE.long, Math.sin(a) * FIRE.radius, Math.cos(a) * FIRE.radius];
    for (let c = 0; c < sy; c++) for (let b = 0; b < sy; b++) for (let s = 0; s < sx; s++) {
      const [dx, dy, dz] = [((s + 0.5) / sx) * FIRE.long - wx, ((b + 0.5) / sy - 0.5) * bore - wy, ((c + 0.5) / sy - 0.5) * bore - wz];
      const r2 = dx * dx + dy * dy + dz * dz + 0.02;
      const facing = -(dy * Math.sin(a) + dz * Math.cos(a)) / Math.sqrt(r2);
      weights[(j * px + i) * sx * sy * sy + (c * sy + b) * sx + s] = Math.max(0, facing) / (4 * Math.PI * r2);
    }
  }
  const power = new Float32Array(sx * sy * sy * 3);
  // The heat that each lump gives off, as the fourth power of its temperature, and how many cells were counted for it.
  const [fourth, cellsOf] = [new Float32Array(sx * sy * sy), new Float32Array(sx * sy * sy)];
  const warm = new Float32Array(px * pa * 4);
  group.add(mesh(geometry(drawn.still), metal("FIRED", uniforms)));

  const eye = { value: new Vector3() };
  const body = clear(new Mesh(
    new BoxGeometry(FIRE.long, bore, bore),
    new ShaderMaterial({
      vertexShader: FLAME.vertex, fragmentShader: FLAME.fragment,
      uniforms: { gas: { value: gas }, glow: { value: glow }, eye, size: { value: new Vector3(FIRE.long, nx * FIRE.cell, n * FIRE.cell) }, steps: { value: small ? 26 : 52 } },
      transparent: true, depthWrite: false, blending: CustomBlending, blendSrc: OneFactor, blendDst: OneMinusSrcAlphaFactor, side: FrontSide,
    }),
  ), 3);
  body.onBeforeRender = (_r, _s, camera) => void eye.value.copy(camera.position);
  group.add(body);

  const quad = new PlaneGeometry(1, 1);
  const specks = new InstancedBufferGeometry();
  specks.setAttribute("position", quad.getAttribute("position")).setIndex(quad.index);
  const most = 2400;
  const spot = new InstancedBufferAttribute(new Float32Array(most * 4), 4).setUsage(DynamicDrawUsage);
  const move = new InstancedBufferAttribute(new Float32Array(most * 3), 3).setUsage(DynamicDrawUsage);
  specks.setAttribute("speck", spot).setAttribute("move", move);
  specks.instanceCount = 0;
  const pixel = { value: 0.001 };
  const streaks = clear(new Mesh(specks, new ShaderMaterial({ vertexShader: SPECK.vertex, fragmentShader: SPECK.fragment, uniforms: { glow: { value: glow }, half_: { value: half }, pixel }, transparent: true, depthWrite: false, blending: AdditiveBlending, side: DoubleSide })), 4);
  streaks.onBeforeRender = (r, _s, camera) => void (pixel.value = (2 * Math.tan(((camera as PerspectiveCamera).fov * Math.PI) / 360)) / r.domElement.height);
  group.add(streaks);

  let glare = 0;
  /** A byte of heat as a temperature, to the nearest ten degrees. */
  const celsius = (heat: number) => Math.round((cold + (heat / 255) * (hot - cold) - 273) / 10) * 10;
  let [peak, outlet, first, count] = [0, 0, true, 0];
  return {
    group,
    pose({ furnace: field, soot }, dt) {
      if (!field || field.length !== cells.length) return;
      cells.set(field);
      gas.needsUpdate = true;
      peak = 0;
      count = 0;
      for (const sum of [power, fourth, cellsOf]) sum.fill(0);
      let [out, outs] = [0, 0];
      // Every second cell each way is plenty for the light it throws.
      for (let z = 1; z < n - 1; z += 2) for (let y = 1; y < n - 1; y += 2) {
        const row = (z * n + y) * nx;
        const block = Math.min(sy - 1, Math.floor(((z - 1) * sy) / (n - 2))) * sy + Math.min(sy - 1, Math.floor(((y - 1) * sy) / (n - 2)));
        for (let x = FIRE.face + 1; x < nx; x += 2) {
          const hot = field[(row + x) * 2]!;
          if (!hot) continue;
          count++;
          if (hot > peak) peak = hot;
          const rich = field[(row + x) * 2 + 1]! / 255;
          const gives = thick(hot / 255, rich);
          const s = block * sx + Math.min(sx - 1, Math.floor(((x - FIRE.face - 1) * sx) / (nx - FIRE.face - 1)));
          for (let c = 0; c < 3; c++) power[s * 3 + c]! += gives * lut[hot * 4 + c]!;
          fourth[s]! += (cold + (hot / 255) * range) ** 4;
          cellsOf[s]!++;
          if (x > nx - 8) [out, outs] = [out + hot, outs + 1];
        }
      }
      // Brick is slow to heat and slow to cool. Behind it is so much insulation that a patch of wall settles where it gives
      // back all the heat that it gets: the mean of the gas before it, each lump by how much of the patch's view it fills.
      const soak = first ? 1 : 1 - Math.exp(-dt / 0.3);
      const volume = 8 * FIRE.cell ** 3;
      let whole = 0;
      for (let i = 0; i < px * pa; i++) {
        const sum = [0, 0, 0, 0, 0];
        for (let s = 0; s < sx * sy * sy; s++) {
          const w = weights[i * sx * sy * sy + s]!;
          for (let c = 0; c < 3; c++) sum[c]! += w * power[s * 3 + c]!;
          sum[3]! += w * fourth[s]!;
          sum[4]! += w * cellsOf[s]!;
        }
        const wall = (Math.max(sum[3]! / Math.max(sum[4]!, 1e-9), cold ** 4) ** 0.25 - cold) / range;
        for (let c = 0; c < 4; c++) {
          const w = (warm[i * 4 + c]! += ((c < 3 ? sum[c]! * volume : wall) - warm[i * 4 + c]!) * soak);
          lit[i * 4 + c] = DataUtils.toHalfFloat(w);
        }
        whole += lut[Math.min(255, Math.round(wall * 255)) * 4]! / (px * pa);
      }
      fire.needsUpdate = true;
      if (outs) outlet += (out / outs - outlet) * (first ? 1 : 0.05);
      spill.intensity = glare += (whole * OPEN * 9 - glare) * (first ? 1 : 0.08);
      first = false;
      if (soot) {
        const many = Math.min(most, soot.length / 7);
        for (let i = 0; i < many; i++) {
          spot.setXYZW(i, soot[i * 7]!, soot[i * 7 + 1]!, soot[i * 7 + 2]!, soot[i * 7 + 3]!);
          move.setXYZ(i, soot[i * 7 + 4]!, soot[i * 7 + 5]!, soot[i * 7 + 6]!);
        }
        specks.instanceCount = many;
        spot.needsUpdate = move.needsUpdate = true;
      }
    },
    read: () => [celsius(peak), celsius(outlet), Math.round(known.furnace[4]!), most],
  };
};

/* ---------- E-101 ---------- */
/**
 * Smoke, cool blue as it is drawn up and warm once it has crossed the tubes. While a thread is thin it is a ribbon that
 * always shows its flat to the eye. Once the air has stirred it wider than that, it is a row of soft puffs.
 */
const TONE = "vec3 tone(float warm) { return mix(vec3(.36, .60, .92), vec3(1.05, .42, .16), smoothstep(.04, .75, warm)) * 1.15; }";
const SMOKE = {
  vertex: `
attribute vec3 way; attribute vec4 look; varying vec3 vL;
void main() {
  vec4 p = modelViewMatrix * vec4(position, 1.); vec3 w = mat3(modelViewMatrix) * way;
  vec3 out_ = cross(w, normalize(p.xyz)); float l = length(out_);
  p.xyz += (l > 1e-5 ? out_ / l : vec3(0.)) * look.x * look.w; vL = look.xyz;
  gl_Position = projectionMatrix * p;
}`,
  fragment: `
varying vec3 vL;
${TONE}
void main() {
  gl_FragColor = vec4(tone(vL.y), pow(max(0., 1. - vL.x * vL.x), 1.4) * vL.z);
#include <tonemapping_fragment>
#include <colorspace_fragment>
}`,
};
const PUFF = {
  vertex: `
attribute vec4 puff; attribute vec2 look; varying vec2 vAt; varying vec2 vL;
void main() {
  vec4 p = modelViewMatrix * vec4(puff.xyz, 1.);
  // One that would fill the view is smoke with the eye inside it.
  vL = vec2(look.x, look.y * smoothstep(1.2, 4., -p.z / puff.w)); vAt = position.xy * 2.;
  p.xy += vAt * puff.w;
  gl_Position = vL.y > .002 ? projectionMatrix * p : vec4(2., 2., 2., 1.);
}`,
  fragment: `
varying vec2 vAt; varying vec2 vL;
${TONE}
void main() {
  float r = dot(vAt, vAt); if (r > 1.) discard;
  gl_FragColor = vec4(tone(vL.x), vL.y * (exp(-r * 3.1) - .045));
#include <tonemapping_fragment>
#include <colorspace_fragment>
}`,
};
/** Seconds between two bits of a thread, as the physics lets them in, and how far apart they are in steady air [m]. */
const [EVERY, APART] = [0.009, 0.045];
/** How fast the air mixes smoke outward [m2/s]: calm below the fan, stirred by the blades, then broken up by the tubes. */
const MIXING = { below: 0.0002, blades: 0.005, tubes: 0.016 };
const [THREADS, BITS] = [32, 252];
export const cooler: Build = (drawn) => {
  const group = new Group();
  const steel = metal();
  group.add(mesh(geometry(drawn.still), steel));
  const rotor = mesh(geometry(drawn.parts.rotor!), steel);
  const drive = mesh(geometry(drawn.parts.drive!), steel);
  drive.position.x = DRIVE.centres;
  group.add(rotor, drive);
  // The belt is drawn afresh for every angle: each tooth goes where the two sheaves want it.
  const rows = DRIVE.teeth * TOOTH.length;
  const strap = new BufferGeometry();
  const at = new BufferAttribute(new Float32Array(rows * 4 * 3), 3).setUsage(DynamicDrawUsage);
  const face = new BufferAttribute(new Float32Array(rows * 4 * 3), 3).setUsage(DynamicDrawUsage);
  strap.setAttribute("position", at).setAttribute("normal", face);
  strap.setAttribute("tint", new BufferAttribute(new Uint8Array(rows * 16).map((_, i) => [40, 40, 43, 190][i % 4]!), 4, true)).setAttribute("make", new BufferAttribute(new Uint8Array(rows * 16).map((_, i) => (i % 4 === 3 ? 150 : 0)), 4, true));
  const index: number[] = [];
  for (let i = 0; i < rows; i++) {
    const [a, b] = [i * 4, ((i + 1) % rows) * 4];
    for (const [p, q] of [[0, 1], [1, 3], [3, 2], [2, 0]] as const) index.push(a + p, a + q, b + q, a + p, b + q, b + p);
  }
  strap.setIndex(index);
  const belt = mesh(strap, steel);
  belt.frustumCulled = false;
  group.add(belt);
  function run(theta: number) {
    const { first, motor } = meshed(theta);
    drive.rotation.y = motor;
    let v = 0;
    for (let i = 0; i < DRIVE.teeth; i++) for (const [across, inward] of TOOTH) {
      const { p, n } = timing(first + (i + across) * DRIVE.pitch);
      for (const [off, side] of [[0.003, 1], [0.003, -1], [-inward, 1], [-inward, -1]] as const) {
        at.setXYZ(v, p[0] + n[0] * off, DRIVE.y + side * 0.029, p[1] + n[1] * off);
        const s = off > 0 ? 1 : -1;
        face.setXYZ(v++, n[0] * s * 0.9, side * 0.42, n[1] * s * 0.9);
      }
    }
    at.needsUpdate = face.needsUpdate = true;
  }
  const ribbon = new BufferGeometry();
  const all = THREADS * BITS * 2;
  const [spot, way, look] = [3, 3, 4].map((k) => new BufferAttribute(new Float32Array(all * k), k).setUsage(DynamicDrawUsage)) as [BufferAttribute, BufferAttribute, BufferAttribute];
  ribbon.setAttribute("position", spot).setAttribute("way", way).setAttribute("look", look);
  const strips: number[] = [];
  for (let t = 0; t < THREADS; t++) for (let b = 0; b < BITS - 1; b++) {
    const v = (t * BITS + b) * 2;
    strips.push(v, v + 1, v + 3, v, v + 3, v + 2);
  }
  ribbon.setIndex(strips);
  group.add(clear(new Mesh(ribbon, new ShaderMaterial({ vertexShader: SMOKE.vertex, fragmentShader: SMOKE.fragment, transparent: true, depthWrite: false, side: DoubleSide })), 4));
  const cloud = new InstancedBufferGeometry();
  const flat = new PlaneGeometry(1, 1);
  cloud.setIndex(flat.index).setAttribute("position", flat.getAttribute("position"));
  const puff = new InstancedBufferAttribute(new Float32Array((THREADS * BITS) / 2 * 4), 4).setUsage(DynamicDrawUsage);
  const hue = new InstancedBufferAttribute(new Float32Array((THREADS * BITS) / 2 * 2), 2).setUsage(DynamicDrawUsage);
  cloud.setAttribute("puff", puff).setAttribute("look", hue);
  group.add(clear(new Mesh(cloud, new ShaderMaterial({ vertexShader: PUFF.vertex, fragmentShader: PUFF.fragment, transparent: true, depthWrite: false })), 5));
  function drift(smoke: Float32Array) {
    let puffs = 0;
    for (let t = 0; t < THREADS; t++) {
      // Smoke spreads by mixing: its width squared grows by twice the mixing rate each second.
      let spread = 0.0055 ** 2;
      let thin = 1;
      // Where a thread is not there yet, its strip folds up on the last bit that is.
      let last = 0;
      let whole = 0;
      for (let b = 0; b < BITS; b++) {
        const i = (t * BITS + b) * 4;
        const there = smoke[i + 3]! >= 0;
        if (there) last = b;
        // It thins out toward a place where the thread is broken, on either side.
        whole = there ? Math.min(1, whole + 0.1) : 0;
        let ahead = 1;
        for (let f = 1; f < 10; f++) if (b + f < BITS && smoke[i + f * 4 + 3]! < 0) { ahead = f / 10; break; }
        const own = (t * BITS + last) * 4;
        const warm = smoke[own + 3]!;
        spread += 2 * EVERY * (warm > 0.04 ? MIXING.tubes : smoke[own + 1]! > 0 ? MIXING.blades : MIXING.below);
        const wide = Math.sqrt(spread);
        // The way it runs is taken over a few bits, or a tight bend would fold the ribbon over.
        let [first, final] = [last, last];
        while (first > 0 && last - first < 4 && smoke[(t * BITS + first - 1) * 4 + 3]! >= 0) first--;
        while (final < BITS - 1 && final - last < 4 && smoke[(t * BITS + final + 1) * 4 + 3]! >= 0) final++;
        const [before, next] = [(t * BITS + first) * 4, (t * BITS + final) * 4];
        // The same smoke, drawn out or spread out, lets more light by.
        const long = Math.hypot(smoke[next]! - smoke[before]!, smoke[next + 1]! - smoke[before + 1]!, smoke[next + 2]! - smoke[before + 2]!) / Math.max(1, final - first);
        thin += (Math.min(1, APART / Math.max(long, 1e-3)) - thin) * 0.3;
        const age = b / (BITS - 1);
        const ends = Math.min(1, age / 0.03) * Math.min(1, (1 - age) / 0.35);
        const deep = there ? 0.6 * Math.min(whole, ahead) * ends * thin * (0.0055 / wide) ** 0.58 : 0;
        const stirred = Math.min(1, Math.max(0, (wide - 0.022) / 0.03));
        if (b % 2 === 0 && deep * stirred > 0.002) {
          puff.setXYZW(puffs, smoke[own]!, smoke[own + 1]!, smoke[own + 2]!, wide * 2.5);
          hue.setXY(puffs++, warm, deep * stirred * Math.min(1, (2 * APART) / (2.5 * wide)));
        }
        for (const s of [0, 1]) {
          const v = (t * BITS + b) * 2 + s;
          spot.setXYZ(v, smoke[own]!, smoke[own + 1]!, smoke[own + 2]!);
          way.setXYZ(v, smoke[next]! - smoke[before]!, smoke[next + 1]! - smoke[before + 1]!, smoke[next + 2]! - smoke[before + 2]!);
          look.setXYZW(v, s * 2 - 1, warm, deep * (1 - stirred), wide * 2.2);
        }
      }
    }
    cloud.instanceCount = puffs;
    spot.needsUpdate = way.needsUpdate = look.needsUpdate = puff.needsUpdate = hue.needsUpdate = true;
  }
  return {
    group,
    pose({ pose, smoke }) {
      const theta = pose[POSE.fans]!;
      rotor.rotation.y = theta;
      run(theta);
      if (smoke && smoke.length === THREADS * BITS * 4) drift(smoke);
    },
    read: ({ pose }) => [Math.round(pose[POSE.fans + 1]! * RPM), pose[POSE.fans + 2]!.toFixed(1), Math.round(pose[POSE.fans + 3]! / 10) * 10, (pose[POSE.fans + 4]! / 1000).toFixed(1)],
  };
};

/* ---------- V-301 ---------- */
export const sulfur: Build = (drawn, _known, small) => {
  const slip = { value: 0 };
  const steel = metal();
  const made = works({ metal: steel, rubber: metal("RUBBER", { slip }) }, RUN, small ? 0.8 : 1);
  made.group.add(mesh(geometry(drawn.still), steel));
  return {
    group: made.group,
    pose(m) {
      slip.value = m.pose[POSE.belt]! % 100;
      made.pose(m);
    },
    read({ pose, lumps }) {
      let n = 0;
      for (let i = 3; lumps && i < lumps.length; i += 8) if (lumps[i]!) n++;
      return [pose[POSE.beltSpeed]!.toFixed(1), pose[POSE.heap]!.toFixed(1), n, Math.round(pose[POSE.tonnes]!)];
    },
  };
};

/**
 * The refinery behind the headline, in one real hour: the plot plan of `plant3d/yard.ts` under the sky that the physics
 * works out for that hour, and in the lamplight that `plant3d/bake.ts` traced for it. What moves is moved by the physics
 * crate in `web/motion`: the cooler's fans, the steam over the cooling tower, the trees and the windsock, the belt and
 * every lump that rolls down the heap. The bright dots are data: each is a share of the sulfur charge, on the way out
 * that FORL's engine gave it.
 */
import {
  ACESFilmicToneMapping, AdditiveBlending, BufferAttribute, BufferGeometry, CanvasTexture, Color, CubeCamera, DataTexture, DoubleSide,
  DynamicDrawUsage, Group, HalfFloatType, IcosahedronGeometry, InstancedBufferAttribute, InstancedBufferGeometry, InstancedMesh, LinearFilter,
  LinearMipmapLinearFilter, Matrix4, Mesh, PerspectiveCamera, PlaneGeometry, Points, Quaternion, RGBAFormat, Scene, ShaderMaterial, SRGBColorSpace, Vector2, Vector3, Vector4,
  WebGLCubeRenderTarget, WebGLRenderTarget, type Texture,
} from "three";
import { elbows, type V3 } from "../plant3d/kit";
import { GROUND as LAID } from "../plant3d/light";
import { fanRotor } from "../plant3d/moving";
import { BELT, FANS, ROUTES, SUPPLIES, type Fate } from "../plant3d/yard";
import type { Yard } from "./draft";
import { chip } from "./chip";
import { empty, framed, photographed, planted, sown, type Sitter, type Sward } from "./country";
import { Fade, frame, linked, loaded, pause, sliced } from "./fade";
import { rain } from "./rain";
import { daylight } from "./daylight";
import { DOME, GROUND, LEAF, NOISE, OUT, SKY, STEEL, WOOD } from "./glsl";
import { aired, facts, moment, POSE, set as tell, SHOWS, turn, under, watch, yard, type Moment, type Moved, type Weathered } from "./motion";
import { draw as cut, geometry, works } from "./works";

export type { Fate };
export interface Flows {
  /** Share of the charged sulfur that leaves by each way out, 0 to 1. */
  fates: Record<Fate, number>;
  /** How open each supply is, 0 to 1 of its slider. */
  hydrogen: number;
  steam: number;
  air: number;
  /** The engine declined this run: nothing moves. */
  refused: boolean;
}
export interface Plant {
  set(flows: Flows): void;
  /** Shows the plant in another hour of the year. */
  hour(of: Moment): Promise<void>;
  dispose(): void;
}

/** `n` points at equal distances along a polyline, as a flat array a particle can index by time. */
function track(line: V3[], n = 320) {
  const p = line.map((q) => new Vector3(...q));
  const at = [0];
  for (let i = 1; i < p.length; i++) at.push(at[i - 1]! + p[i]!.distanceTo(p[i - 1]!));
  const total = at[at.length - 1]!;
  const out = new Float32Array(n * 3);
  let j = 1;
  const q = new Vector3();
  for (let i = 0; i < n; i++) {
    const d = (i / (n - 1)) * total;
    while (j < p.length - 1 && at[j]! < d) j++;
    q.copy(p[j - 1]!).lerp(p[j]!, Math.min(1, (d - at[j - 1]!) / (at[j]! - at[j - 1]! || 1)));
    out.set([q.x, q.y, q.z], i * 3);
  }
  return { at: out, n, length: total };
}

/** Where the clock of the plant's walk and of its dots begins [s]. Narrow screens show the plant's middle then, as the photograph does. */
const SETS_OUT = 3;
const DOTS = {
  vertex: `attribute vec3 hue; attribute float size; varying vec3 c; uniform float scale; uniform float near; uniform float blink; uniform float strength;
void main() {
  vec4 p = viewMatrix * vec4(position, 1.);
  c = hue * strength; if (size < 0.) c *= blink;
  // Drawn a little toward the eye, so that a dot rides on its pipe and a lamp clears its own housing.
  p.xyz *= 1. - near / length(p.xyz);
  float s = abs(size) * scale / -p.z;
  c *= min(1., s / 1.6); gl_PointSize = max(s, 1.6);
  gl_Position = projectionMatrix * p;
}`,
  lamp: `varying vec3 c; void main() { float r = length(gl_PointCoord - .5) * 2.; if (r > 1.) discard; float g = pow(1. - r, 3.); gl_FragColor = vec4(c * (g * .20 + smoothstep(.15, .02, r) * .9), 1.);
#include <colorspace_fragment>
}`,
  atom: `varying vec3 c; void main() { float r = length(gl_PointCoord - .5) * 2.; if (r > 1.) discard; gl_FragColor = vec4(c * (smoothstep(.44, .14, r) * 1.2 + pow(1. - r, 2.6) * .5), 1.);
#include <colorspace_fragment>
}`,
};

/** A lit thing that stands in one place and was not traced: `glow` is the lamplight there. */
const MOVER = {
  vertex: `
attribute vec4 tint; attribute vec4 make;
#ifdef USE_INSTANCING
attribute float shadeOf;
#endif
varying vec3 vP; varying vec3 vN; varying vec4 vTint; varying vec4 vMake;
void main() {
  mat4 m = modelMatrix;
#ifdef USE_INSTANCING
  m = modelMatrix * instanceMatrix;
#endif
  vec4 p = m * vec4(position, 1.); vN = normalize(mat3(m) * normal);
  vP = p.xyz; vMake = make; vTint = vec4(tint.rgb * tint.rgb, tint.a);
#ifdef USE_INSTANCING
  vTint.rgb *= .62 + .6 * shadeOf;
#endif
  gl_Position = projectionMatrix * viewMatrix * p;
}`,
  fragment: `
uniform vec4 lampAt[4]; uniform vec3 lampHue[4]; uniform samplerCube env; uniform float shine;
varying vec3 vP; varying vec3 vN; varying vec4 vTint; varying vec4 vMake;
${NOISE}${SKY}
void main() {
  vec3 n = normalize(vN); if (!gl_FrontFacing) n = -n;
  vec3 v = normalize(cameraPosition - vP); vec3 base = vTint.rgb;
  vec3 e = vec3(0.);
  for (int i = 0; i < 4; i++) { vec3 d = lampAt[i].xyz - vP; float l = length(d); e += lampOn * lampHue[i] * lampAt[i].w * 15. * max(0., dot(n, d) / l * .85 + .15) / (l * l + 1.); }
  e += day(n);
  float facing = max(0., dot(n, sunAt));
  if (facing > 0.) e += sunHue * facing * sunlit(vP, n);
  vec3 f0 = mix(vec3(.04), base, vMake.r);
  vec3 f = f0 + (max(vec3(1. - vTint.a), f0) - f0) * pow(1. - clamp(dot(n, v), 0., 1.), 5.);
  vec3 c = base * (1. - vMake.r) * e + f * (textureLod(env, reflect(-v, n), vTint.a * 5.4).rgb * shine + e * .4);
  gl_FragColor = vec4(haze(c, cameraPosition, vP), 1.);
${OUT}
}`,
};

/**
 * The cloud over the cooling tower: droplets that take nothing out of the light and only send it other ways. It is lit
 * by the whole sky, by the sun, which shines through its edges, and by the plant's lamps, and is gone where it has mixed.
 */
const PLUME = {
  vertex: `
attribute vec4 puff; attribute vec2 state; attribute vec3 glow; attribute vec3 flow;
varying vec2 vUv; varying vec2 vS; varying vec3 vP; varying vec3 vGlow; varying vec3 vRel; varying vec3 vTo; varying vec3 vFlow; varying float vR;
void main() {
  vec2 q = position.xy * 2.; vec4 c = viewMatrix * vec4(puff.xyz, 1.);
  vec3 r = vec3(viewMatrix[0].x, viewMatrix[1].x, viewMatrix[2].x), u = vec3(viewMatrix[0].y, viewMatrix[1].y, viewMatrix[2].y);
  vUv = q; vS = state; vGlow = glow; vFlow = flow; vR = puff.w; vTo = vec3(viewMatrix[0].z, viewMatrix[1].z, viewMatrix[2].z);
  vRel = (r * q.x + u * q.y) * puff.w * 1.7; vP = puff.xyz + vRel;
  c.xy += q * puff.w * 1.7;
  gl_Position = projectionMatrix * c;
}`,
  fragment: `
varying vec2 vUv; varying vec2 vS; varying vec3 vP; varying vec3 vGlow; varying vec3 vRel; varying vec3 vTo; varying vec3 vFlow; varying float vR;
${NOISE}${SKY}
void main() {
  float r = length(vUv); if (r > 1.) discard;
  float speed = max(length(vFlow), .3); vec3 along = vFlow / speed;
  // The point on the cloud's near side, how far from the plume's middle it is, and when the air there left the fan. Air
  // keeps its eddies on the way, so every puff that covers a point shows the same billow there.
  vec3 near1 = vRel + vTo * sqrt(1. - r * r) * vR;
  float s = dot(near1, along); vec3 side = (near1 - along * s) / vR;
  float left = vS.y - s / speed;
  float n = noise(side * 1.5 + along * left * .42) * .46 + noise(side * 3.3 + along * left * 1.0 + 11.) * .32 + noise(side * 7.1 + along * left * 2.3 + 5.) * .22;
  float off = length(vRel - along * dot(vRel, along)) / vR;
  float body = smoothstep(0., .45, 1.08 - off + (n - .5) * 1.9) * (1. - smoothstep(.55, 1., r));
  float depth = vS.x * 1.25 * body;
  if (depth < .002) discard;
  float lump = clamp((n - .3) * 2.5, 0., 1.);
  // Droplets much wider than a wave of light send it onward, so more than half of what one sees in a thin cloud is the
  // light behind it, spread out. The rest comes from all round, and from the side that this point faces.
  vec3 d = normalize(vP - cameraPosition);
  vec3 behind = mix(day(d), skyAt(normalize(vec3(d.x, max(d.y, 0.) + .1, d.z))), .6 * smoothstep(-.12, .04, d.y));
  vec3 round1 = .5 * (day(vec3(0., 1., 0.)) + day(vec3(0., -1., 0.)));
  vec3 c = behind * mix(.62, .46, lump) + mix(round1, day(normalize(side + vTo * .2)), .65) * mix(.30, .58, lump) + vGlow * lampOn;
  if (sunHue.r > 0.) {
    float ahead = dot(d, sunAt);
    // Henyey and Greenstein's law with g = .85: edges against the sun shine.
    float onward = .25 * .2775 / pow(1.7225 - 1.7 * ahead, 1.5);
    c += sunHue * (.34 * max(0., .35 + .65 * dot(normalize(side), sunAt)) * mix(.6, 1.1, lump) + onward * exp(-depth * 3.));
  }
  gl_FragColor = vec4(haze(c, cameraPosition, vP), 1. - exp(-depth));
${OUT}
}`,
};

/** Paints the foliage: a loblolly shoot with its needles in threes, a live-oak twig, and a beard of Spanish moss. */
function foliage(): Texture {
  const size = 256;
  const canvas = document.createElement("canvas");
  canvas.width = size * 3;
  canvas.height = size;
  const c = canvas.getContext("2d")!;
  let seed = 9;
  const roll = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const span = (a: number, b: number) => a + (b - a) * roll();
  c.lineCap = "round";
  // Needles 15 to 23 cm on a shoot of about 45 cm: they leave it all round and sweep forward.
  c.strokeStyle = "#6d4a30";
  c.lineWidth = 5;
  c.beginPath();
  c.moveTo(128, 256);
  c.quadraticCurveTo(124, 170, 130, 92);
  c.stroke();
  for (let i = 0; i < 96; i++) {
    const t = i / 96;
    const y = 214 - t * 124;
    const side = i % 2 ? 1 : -1;
    const lean = span(0.1, 1.5) * (1 - t * 0.4);
    const l = span(84, 122);
    const [x2, y2] = [128 + side * Math.sin(lean) * l, y - Math.cos(lean) * l];
    c.strokeStyle = `hsl(${span(76, 98)} ${span(26, 42)}% ${span(20, 44)}%)`;
    c.lineWidth = span(1.8, 3);
    c.beginPath();
    c.moveTo(128, y);
    c.quadraticCurveTo(128 + side * Math.sin(lean) * l * 0.45, y - Math.cos(lean) * l * 0.62, x2, y2 + span(0, 9));
    c.stroke();
  }
  // Live oak: small leathery ovals without lobes, thick along short side twigs, glossy above and pale beneath.
  c.save();
  c.translate(size, 0);
  const twig = (x: number, y: number, a: number, l: number, deep: number) => {
    const [x2, y2] = [x + Math.sin(a) * l, y - Math.cos(a) * l];
    c.strokeStyle = "#5b4a3b";
    c.lineWidth = deep ? 2.4 : 4;
    c.beginPath();
    c.moveTo(x, y);
    c.lineTo(x2, y2);
    c.stroke();
    if (!deep) for (let i = 0; i < 10; i++) {
      const t = 0.08 + i * 0.086;
      twig(x + (x2 - x) * t, y + (y2 - y) * t, a + (i % 2 ? 1 : -1) * span(0.75, 1.35), span(58, 92) * (1 - 0.55 * t), 1);
    }
    for (let i = 0; i < (deep ? 9 : 5); i++) {
      const t = deep ? 0.12 + i * 0.11 : 0.68 + i * 0.08;
      const turned = a + (i % 2 ? 1 : -1) * span(0.45, 1.1);
      const long = span(27, 42);
      c.save();
      c.translate(x + (x2 - x) * t, y + (y2 - y) * t);
      c.rotate(turned);
      c.fillStyle = `hsl(${span(78, 104)} ${span(18, 32)}% ${roll() < 0.14 ? span(40, 54) : span(14, 30)}%)`;
      c.beginPath();
      c.moveTo(0, 0);
      c.bezierCurveTo(long * 0.36, -long * 0.25, long * 0.3, -long * 0.8, 0, -long);
      c.bezierCurveTo(-long * 0.3, -long * 0.8, -long * 0.36, -long * 0.25, 0, 0);
      c.fill();
      c.strokeStyle = "rgb(190 200 140 / .35)";
      c.lineWidth = 0.9;
      c.beginPath();
      c.moveTo(0, 0);
      c.lineTo(0, -long * 0.9);
      c.stroke();
      c.restore();
    }
  };
  twig(128, 256, 0, 206, 0);
  c.restore();
  // Moss: grey-green threads that hang in tapering skeins. The card's top is its attachment, at the canvas's foot.
  for (let i = 0; i < 90; i++) {
    let x = size * 2 + 128 + span(-34, 34);
    let y = 256;
    const end = span(20, 200);
    c.strokeStyle = `hsl(${span(78, 105)} ${span(8, 17)}% ${span(40, 62)}%)`;
    c.lineWidth = span(1.2, 2.4);
    c.beginPath();
    c.moveTo(x, y);
    while (y > end) {
      x += span(-6, 6) + (size * 2 + 128 - x) * 0.05;
      y -= 9;
      c.lineTo(x, y);
    }
    c.stroke();
  }
  const t = new CanvasTexture(canvas);
  t.minFilter = LinearMipmapLinearFilter;
  t.anisotropy = 4;
  return t;
}

/** Lamplight by kind, in linear colour, as `plant3d/bake.ts` traces it. */
const LAMP = { warm: [1, 0.62, 0.3], cool: [0.86, 0.94, 1], fire: [1, 0.36, 0.08], red: [1, 0.05, 0.03] } satisfies Record<string, [number, number, number]>;
const SULFUR = new Color("#ffc21f");
const STRAY = new Color("#ff5f8a");
const ORDER: Fate[] = ["oil", "gas", "water", "sulfur", "stack"];

export function plant(canvas: HTMLCanvasElement, labels: HTMLElement | null, calm: boolean, ready: () => void): Plant {
  const small = matchMedia("(max-width: 899px)").matches;
  const renderer = chip({ canvas });
  renderer.outputColorSpace = SRGBColorSpace;
  renderer.toneMapping = ACESFilmicToneMapping;
  const fade = new Fade(renderer);
  /** The plant is between two lights: nothing can be drawn but the picture that was kept. */
  let dark = false;
  const light = daylight(small);
  const sky = light.uniforms;
  /** How far the clouds have drifted [m], and where the noise is cut so that they hide the share of the sky that was reported. */
  const [drift, bell] = [{ value: new Vector2() }, { value: 0 }];
  const scene = new Scene();
  const camera = new PerspectiveCamera(34, 1, 1, 1200);
  const time = { value: 0 };
  const blink = { value: 1 };
  const fire = { value: 1 };
  const shine = { value: 0 };
  const cube = new WebGLCubeRenderTarget(small ? 128 : 256, { type: HalfFloatType, generateMipmaps: true, minFilter: LinearMipmapLinearFilter });
  /** What metal mirrors. Empty until it has been drawn: a picture cannot be read while it is being painted. */
  const env: { value: Texture | null } = { value: null };

  const dome = new Mesh(new IcosahedronGeometry(1, 5), new ShaderMaterial({ vertexShader: DOME.vertex, fragmentShader: DOME.fragment, uniforms: { ...sky, drift, bell }, defines: { LAYERS: small ? 3 : 8 }, side: DoubleSide, depthWrite: false }));
  dome.frustumCulled = false;
  // Last of all that is solid: the clouds are worked out only where nothing stands before them.
  dome.renderOrder = 1;
  scene.add(dome);

  /* ---------- Dots: lamps, and the engine's flows ---------- */
  const scale = { value: 1 };
  /** The flows light up when a control moves them, and fade once they have been seen. */
  const follow = { value: 0 };
  let hot = 0;
  let told = false;
  function dots(n: number, fragment: string, near: number, strength = { value: 1 }) {
    const g = new BufferGeometry();
    const at = new BufferAttribute(new Float32Array(n * 3), 3).setUsage(DynamicDrawUsage);
    const hue = new BufferAttribute(new Float32Array(n * 3), 3).setUsage(DynamicDrawUsage);
    const size = new BufferAttribute(new Float32Array(n), 1).setUsage(DynamicDrawUsage);
    g.setAttribute("position", at).setAttribute("hue", hue).setAttribute("size", size);
    const points = new Points(g, new ShaderMaterial({ vertexShader: DOTS.vertex, fragmentShader: fragment, transparent: true, depthWrite: false, blending: AdditiveBlending, uniforms: { scale, near: { value: near }, blink, strength } }));
    points.frustumCulled = false;
    points.renderOrder = 5;
    scene.add(points);
    return { at, hue, size, points, n };
  }
  const tracks = Object.fromEntries(ORDER.map((f) => [f, track(elbows(ROUTES[f], 0.5, 5))])) as Record<Fate, ReturnType<typeof track>>;
  const COUNT = small ? 180 : 320;
  const atoms = dots(COUNT, DOTS.atom, 1.1, follow);
  const phase = Float32Array.from({ length: COUNT }, (_, i) => (i * 0.61803398875) % 1);
  const wobble = Float32Array.from({ length: COUNT * 2 }, (_, i) => ((i * 0.7548776662) % 1) - 0.5);
  const fateOf: Fate[] = Array(COUNT).fill("oil");
  const supplies = [
    { route: track(elbows(SUPPLIES.hydrogen, 0.4, 5)), hue: new Color("#37d9c4"), n: small ? 26 : 46, open: 0.5 },
    { route: track(elbows(SUPPLIES.steam, 0.4, 5)), hue: new Color("#d3dcff"), n: small ? 18 : 30, open: 0.6 },
    { route: track(elbows(SUPPLIES.air, 0.4, 5)), hue: new Color("#6fa8ff"), n: small ? 8 : 12, open: 0.4 },
  ];
  const supply = dots(supplies.reduce((sum, s) => sum + s.n, 0), DOTS.atom, 1.1, follow);

  let flows: Flows | undefined;
  let clock = SETS_OUT;
  const place = (into: typeof atoms, i: number, route: ReturnType<typeof track>, t: number, a: number, b: number) => {
    const f = t * (route.n - 1);
    const j = Math.min(route.n - 2, Math.floor(f));
    const u = f - j;
    const r = route.at;
    into.at.setXYZ(i, r[j * 3]! + (r[j * 3 + 3]! - r[j * 3]!) * u + a * 0.16, r[j * 3 + 1]! + (r[j * 3 + 4]! - r[j * 3 + 1]!) * u + b * 0.16, r[j * 3 + 2]! + (r[j * 3 + 5]! - r[j * 3 + 2]!) * u + (a - b) * 0.12);
  };
  function move() {
    atoms.points.visible = supply.points.visible = follow.value > 0.01;
    if (follow.value <= 0.01) return;
    for (let i = 0; i < COUNT; i++) {
      const route = tracks[fateOf[i]!];
      const t = (phase[i]! + (clock * 5.2) / route.length) % 1;
      place(atoms, i, route, t, wobble[i * 2]!, wobble[i * 2 + 1]!);
      atoms.size.setX(i, (0.36 + (i % 5) * 0.03) * Math.min(1, t * 40, (1 - t) * 40));
    }
    let k = 0;
    for (const s of supplies) {
      for (let i = 0; i < s.n; i++, k++) {
        const t = (((i * 0.618) % 1) + (clock * 6) / s.route.length) % 1;
        place(supply, k, s.route, t, wobble[i * 2]!, wobble[i * 2 + 1]!);
        supply.size.setX(k, i < Math.round(s.n * s.open) ? 0.36 * Math.min(1, t * 20, (1 - t) * 20) : 0);
      }
    }
    for (const d of [atoms, supply]) d.at.needsUpdate = d.size.needsUpdate = true;
  }

  /* ---------- The yard, once it is drawn up ---------- */
  let built = false;
  const swaying: { sway: InstancedBufferAttribute; which: number[] }[] = [];
  /** The trees' leaves, and how many cards each kind of tree has. */
  const crowns: { leaf: InstancedBufferGeometry; all: number }[] = [];
  /** The grass, and the trees that the woods' pictures are taken of. */
  let sward: Sward | undefined;
  let shower: ReturnType<typeof rain> | undefined;
  const sitters: Sitter[] = [];
  const photo = { value: 0 };
  const mirrorTarget = small ? null : new WebGLRenderTarget(4, 4, { type: HalfFloatType, generateMipmaps: true, minFilter: LinearMipmapLinearFilter, magFilter: LinearFilter });
  /** Whether the ground mirrors the plant. A dry slab gives back less than a hundredth of the light, so there the sky alone will do. */
  const glass = { value: 0 };
  const mirrorCamera = new PerspectiveCamera();
  const mirror = new Matrix4();
  let ground: Mesh | undefined;
  let belt: Mesh | undefined;
  let steam: Mesh | undefined;
  let bulbs: ReturnType<typeof dots> | undefined;
  const album = empty();
  const middle = new CubeCamera(0.5, 900, cube);
  middle.position.set(12, 7, 13);
  let lamps: Yard["lamps"] = [];
  /** Lamps near the heap and the belt, for what was not traced. */
  const near = { lampAt: { value: Array.from({ length: 4 }, () => new Vector4()) }, lampHue: { value: Array.from({ length: 4 }, () => new Color()) } };
  const mover = () => new ShaderMaterial({ vertexShader: MOVER.vertex, fragmentShader: MOVER.fragment, uniforms: { ...sky, ...near, env, shine }, side: DoubleSide });

  function build(y: Yard) {
    const steel = new ShaderMaterial({ vertexShader: STEEL.vertex, fragmentShader: STEEL.fragment, uniforms: { ...sky, env, shine, blink, fire }, side: DoubleSide, alphaToCoverage: true });
    const iron = new Mesh(geometry(y.shape, y.light), steel);
    iron.frustumCulled = false;
    scene.add(iron);

    const lit = new DataTexture(y.ground, LAID.nx, LAID.nz, RGBAFormat);
    lit.minFilter = lit.magFilter = LinearFilter;
    lit.needsUpdate = true;
    ground = new Mesh(
      new PlaneGeometry(1600, 1600, 1, 1),
      new ShaderMaterial({
        vertexShader: GROUND.vertex, fragmentShader: GROUND.fragment,
        uniforms: { ...sky, lit: { value: lit }, view: { value: mirrorTarget?.texture ?? null }, glass, mirror: { value: mirror }, area: { value: new Vector4(LAID.x, LAID.z, LAID.w, LAID.d) }, time },
      }),
    );
    ground.rotation.x = -Math.PI / 2;
    ground.frustumCulled = false;
    scene.add(ground);

    // Lamp glare. The tip of the stack blinks as a red obstruction light does.
    lamps = y.lamps;
    const shining = (bulbs = dots(y.lamps.length, DOTS.lamp, 0.6, light.glare));
    y.lamps.forEach((l, i) => {
      const c = { warm: new Color(1, 0.66, 0.34), cool: new Color(0.8, 0.9, 1), fire: new Color(1, 0.38, 0.1), red: new Color(1, 0.06, 0.04) }[l.hue];
      shining.at.setXYZ(i, ...l.p);
      shining.hue.setXYZ(i, c.r, c.g, c.b);
      shining.size.setX(i, l.hue === "red" ? -2.6 : l.hue === "fire" ? 1.5 : 2 + Math.sqrt(l.power) * 0.75);
    });

    const leaves = { value: foliage() };
    for (const t of y.timber) {
      const n = t.stand.which.length;
      const sway = new InstancedBufferAttribute(new Float32Array(n * 2), 2).setUsage(DynamicDrawUsage);
      swaying.push({ sway, which: t.stand.which });
      const dress = (g: InstancedBufferGeometry) => {
        g.instanceCount = n;
        g.setAttribute("spot", new InstancedBufferAttribute(t.stand.spot, 4)).setAttribute("size", new InstancedBufferAttribute(t.stand.size, 1));
        g.setAttribute("glowFrom", new InstancedBufferAttribute(t.stand.from, 3)).setAttribute("glow", new InstancedBufferAttribute(t.stand.glow, 3)).setAttribute("sway", sway);
        return g;
      };
      const wood = dress(new InstancedBufferGeometry());
      const from = geometry(t.wood);
      for (const name of ["position", "normal", "tint"]) wood.setAttribute(name, from.getAttribute(name));
      wood.setAttribute("open", new BufferAttribute(t.open, 4, true));
      wood.setIndex(from.index);
      const leaf = dress(new InstancedBufferGeometry());
      leaf.setAttribute("position", new BufferAttribute(t.leaf.position, 3)).setAttribute("face", new BufferAttribute(t.leaf.face, 4, true)).setAttribute("open", new BufferAttribute(t.leaf.open, 4, true)).setAttribute("cell", new BufferAttribute(t.leaf.cell, 4));
      leaf.setIndex(new BufferAttribute(t.leaf.index, 1));
      crowns.push({ leaf, all: t.leaf.index.length / 6 });
      const uniforms = { ...sky, tall: { value: t.height }, time, leaves, photo };
      const bark = new ShaderMaterial({ vertexShader: WOOD.vertex, fragmentShader: WOOD.fragment, uniforms });
      const green = new ShaderMaterial({ vertexShader: LEAF.vertex, fragmentShader: LEAF.fragment, uniforms, side: DoubleSide, alphaToCoverage: true });
      for (const mesh of [new Mesh(wood, bark), new Mesh(leaf, green)]) {
        mesh.frustumCulled = false;
        scene.add(mesh);
      }
      // The same tree alone, in still air and out of the lamps' reach.
      let wide = 0;
      for (let i = 0; i < t.leaf.position.length; i += 3) wide = Math.max(wide, Math.hypot(t.leaf.position[i]!, t.leaf.position[i + 2]!));
      sitters.push({
        height: t.height * 1.04,
        wide: wide * 2.1,
        stand: (turned) => [[wood, bark], [leaf, green]].map(([from, dress]) => {
          const g = new InstancedBufferGeometry();
          g.instanceCount = 1;
          for (const [name, a] of Object.entries((from as InstancedBufferGeometry).attributes)) if (!(a instanceof InstancedBufferAttribute)) g.setAttribute(name, a);
          g.setIndex((from as InstancedBufferGeometry).index);
          for (const [name, v] of Object.entries({ spot: [0, 0, 0, turned], size: [1], sway: [0, 0], glowFrom: [0, 1, 0], glow: [0, 0, 0] })) g.setAttribute(name, new InstancedBufferAttribute(new Float32Array(v), v.length));
          const mesh = new Mesh(g, dress as ShaderMaterial);
          mesh.frustumCulled = false;
          return mesh;
        }),
      });
    }
    sward = sown(y.grass, time, sky);
    scene.add(sward.mesh);
    shower = rain(sky, time, sward.wind, sward.gone, small);
    shower.falls(moment().hour.rain);
    scene.add(shower.mesh);
    // The lamps that matter for the heap.
    const [hx, hz] = [BELT.x - 2, BELT.z];
    [...y.lamps].sort((a, b) => b.power / ((b.p[0] - hx) ** 2 + (b.p[2] - hz) ** 2 + 9) - a.power / ((a.p[0] - hx) ** 2 + (a.p[2] - hz) ** 2 + 9)).slice(0, 4).forEach((l, i) => {
      near.lampAt.value[i]!.set(...l.p, l.power);
      near.lampHue.value[i]!.setRGB(...LAMP[l.hue]);
    });

    resize();
  }
  /** The way to a share of a bell curve: how many deviations from its middle leave that share above (Acklam's middle branch, and its tails held). */
  const cut1 = (share: number) => {
    const q = Math.max(0.03, Math.min(0.97, share)) - 0.5;
    const r = q * q;
    return (q * (2.506628277 + r * (-30.66479807 + r * (138.3577519 + r * (-275.9285104 + r * (220.9460984 - 39.69683028 * r)))))) / (1 + r * (-13.28068155 + r * (66.80131189 + r * (-155.6989799 + r * (161.5858369 - 54.47609880 * r)))));
  };
  function take(w: Weathered) {
    shower?.falls(moment().hour.rain);
    light.take(w.sky, w.wet);
    glass.value = mirrorTarget && w.wet > 0.02 ? 1 : 0;
    bell.value = cut1(w.sky[14]!);
    renderer.toneMappingExposure = light.exposure;
  }
  /**
   * Everything that has to be drawn anew when the light changes: the sun's shadows, the woods' pictures, and what steel
   * mirrors. That is as much work as a dozen frames, so it is done in parts, while nothing else is drawn.
   */
  function* relit() {
    light.cast(renderer, scene, [dome, ground, belt, sward?.mesh, shower?.mesh, steam, bulbs?.points, atoms.points, supply.points]);
    yield;
    // The pictures are taken from close by, and far from the lamps. The haze on the way to where the trees stand comes later.
    const [thick, lit] = [sky.air!.value as Vector3, sky.lampOn!.value as Vector3];
    const [was, on] = [thick.z, lit.clone()];
    [thick.z, photo.value] = [0, 1];
    lit.set(0, 0, 0);
    for (let i = 0; i < sitters.length; i++) {
      photographed(renderer, sitters, album, i);
      yield;
    }
    [thick.z, photo.value] = [was, 0];
    lit.copy(on);
    env.value = null;
    shine.value = 0;
    // The six sides of the picture that steel mirrors. The last one makes the smaller copies for all.
    middle.updateMatrixWorld();
    if (middle.coordinateSystem !== renderer.coordinateSystem) {
      middle.coordinateSystem = renderer.coordinateSystem;
      middle.updateCoordinateSystem();
    }
    for (const [i, side] of middle.children.entries()) {
      cube.texture.generateMipmaps = i === 5;
      renderer.setRenderTarget(cube, i);
      renderer.render(scene, side as PerspectiveCamera);
      renderer.setRenderTarget(null);
      if (i % 2) yield;
    }
    env.value = cube.texture;
    shine.value = 1;
  }
  /** Lets the driver compile every shader off the page's thread, for each kind of target it will draw to. */
  async function compiled() {
    for (const target of [cube, null]) for (const o of [...scene.children, fade.quad]) {
      renderer.setRenderTarget(target);
      renderer.compile(o, camera, scene);
      renderer.setRenderTarget(null);
      await pause(0);
      if (gone) return;
    }
    await linked(renderer);
  }

  /* ---------- What the physics moves ---------- */
  let apply: ((m: Moved) => void) | undefined;
  /** What moves. */
  const moving = new Group();
  function machines(blade: Float32Array) {
    scene.add(moving);
    const rotor = cut((k) => fanRotor(k, blade), 0.6);
    const metal = mover();
    const fans = FANS.x.map((x) => {
      const mesh = new Mesh(rotor, metal);
      mesh.position.set(x, FANS.y, FANS.z);
      moving.add(mesh);
      return mesh;
    });

    const yellow = works({ metal, rubber: metal }, 18.5, 0.6);
    yellow.group.position.set(BELT.x, 0, BELT.z);
    yellow.group.rotation.y = BELT.turn;
    moving.add(yellow.group);

    // Five cones of cloth, joined at their hoops: orange and white, as an airfield has them.
    const [rings, round] = [11, 14];
    const cloth = new BufferGeometry();
    const at = new BufferAttribute(new Float32Array(rings * 2 * round * 3), 3).setUsage(DynamicDrawUsage);
    const face = new BufferAttribute(new Float32Array(rings * 2 * round * 3), 3).setUsage(DynamicDrawUsage);
    const dye = new Uint8Array(rings * 2 * round * 4);
    const index: number[] = [];
    for (let band = 0; band < 5; band++) for (let e = 0; e < 2; e++) for (let i = 0; i < round; i++) {
      const v = (band * 2 + e) * round + i;
      dye.set(band % 2 ? [230, 228, 222, 200] : [246, 120, 28, 200], v * 4);
      if (!e) index.push(v, v + round, band * 2 * round + round + ((i + 1) % round), v, band * 2 * round + round + ((i + 1) % round), band * 2 * round + ((i + 1) % round));
    }
    cloth.setAttribute("position", at).setAttribute("normal", face).setAttribute("tint", new BufferAttribute(dye, 4, true)).setAttribute("make", new BufferAttribute(new Uint8Array(dye.length), 4, true));
    cloth.setIndex(index);
    const sock = new Mesh(cloth, metal);
    sock.frustumCulled = false;
    moving.add(sock);

    const quad = new PlaneGeometry(1, 1);
    const smoke = new InstancedBufferGeometry();
    smoke.setAttribute("position", quad.getAttribute("position")).setIndex(quad.index);
    const puff = new InstancedBufferAttribute(new Float32Array(600), 4).setUsage(DynamicDrawUsage);
    const flow = new InstancedBufferAttribute(new Float32Array(450), 3).setUsage(DynamicDrawUsage);
    const state = new InstancedBufferAttribute(new Float32Array(300), 2).setUsage(DynamicDrawUsage);
    const glow = new InstancedBufferAttribute(new Float32Array(450), 3).setUsage(DynamicDrawUsage);
    smoke.setAttribute("puff", puff).setAttribute("state", state).setAttribute("glow", glow).setAttribute("flow", flow);
    smoke.instanceCount = 0;
    const plume = (steam = new Mesh(smoke, new ShaderMaterial({ vertexShader: PLUME.vertex, fragmentShader: PLUME.fragment, uniforms: sky, transparent: true, depthWrite: false, side: DoubleSide })));
    plume.frustumCulled = false;
    plume.renderOrder = 4;
    moving.add(plume);

    const [p3, s3, x3, y3, z3] = [new Vector3(), new Vector3(), new Vector3(), new Vector3(), new Vector3()];
    apply = (moved) => {
      const { pose, plume: vapour } = moved;
      fans.forEach((f, i) => (f.rotation.y = pose[POSE.fans + i * 5]!));
      yellow.pose(moved);
      sward?.wind.value.set(pose[POSE.wind]!, pose[POSE.wind + 2]!);
      for (let band = 0; band < 5; band++) {
        const from = POSE.sock + band * 6;
        x3.fromArray(pose, from);
        y3.fromArray(pose, from + 3);
        z3.copy(y3).sub(x3).normalize();
        s3.set(Math.abs(z3.y) > 0.9 ? 1 : 0, Math.abs(z3.y) > 0.9 ? 0 : 1, 0).cross(z3).normalize();
        p3.copy(z3).cross(s3);
        for (let e = 0; e < 2; e++) {
          const r = 0.3 - 0.03 * (band + e);
          for (let i = 0; i < round; i++) {
            const a = (i / round) * Math.PI * 2;
            const [c, s] = [Math.cos(a), Math.sin(a)];
            const v = (band * 2 + e) * round + i;
            const [nx, ny, nz] = [s3.x * c + p3.x * s, s3.y * c + p3.y * s, s3.z * c + p3.z * s];
            const o = e ? y3 : x3;
            at.setXYZ(v, o.x + nx * r, o.y + ny * r, o.z + nz * r);
            face.setXYZ(v, nx, ny, nz);
          }
        }
      }
      at.needsUpdate = face.needsUpdate = true;
      for (const t of swaying) {
        t.which.forEach((g, i) => t.sway.setXY(i, pose[POSE.trees + g * 2]!, pose[POSE.trees + g * 2 + 1]!));
        t.sway.needsUpdate = true;
      }
      if (vapour) {
        // Far puffs first, so that near ones lie over them.
        let n = vapour.length / 6;
        while (n && !vapour[n * 6 - 3]) n--;
        const order = Array.from({ length: n }, (_, i) => i).filter((i) => vapour[i * 6 + 4]! > 0.0008);
        const far = (i: number) => (vapour[i * 6]! - camera.position.x) ** 2 + (vapour[i * 6 + 1]! - camera.position.y) ** 2 + (vapour[i * 6 + 2]! - camera.position.z) ** 2;
        order.sort((a, b2) => far(b2) - far(a));
        order.forEach((i, j) => {
          puff.setXYZW(j, vapour[i * 6]!, vapour[i * 6 + 1]!, vapour[i * 6 + 2]!, vapour[i * 6 + 3]!);
          state.setXY(j, vapour[i * 6 + 4]!, vapour[i * 6 + 5]!);
          // How the air moves here: from the puff that left after this one to the one that left before it.
          const [late, soon] = [Math.min(n - 1, i + 2) * 6, Math.max(0, i - 2) * 6];
          const took = Math.max(0.2, vapour[late + 5]! - vapour[soon + 5]!);
          flow.setXYZ(j, (vapour[soon]! - vapour[late]!) / took, (vapour[soon + 1]! - vapour[late + 1]!) / took, (vapour[soon + 2]! - vapour[late + 2]!) / took);
          // Lamplight that reaches the puff: the lamps look down, and a tenth of what they give goes up.
          let [r, g, b] = [0, 0, 0];
          for (const l of lamps) {
            const [dx, dy, dz] = [l.p[0] - vapour[i * 6]!, l.p[1] - vapour[i * 6 + 1]!, l.p[2] - vapour[i * 6 + 2]!];
            const e = (l.power * 15 * 0.1 * 0.25) / (dx * dx + dy * dy + dz * dz + 4);
            const hue = LAMP[l.hue];
            [r, g, b] = [r + e * hue[0], g + e * hue[1], b + e * hue[2]];
          }
          glow.setXYZ(j, r, g, b);
        });
        smoke.instanceCount = order.length;
        puff.needsUpdate = state.needsUpdate = glow.needsUpdate = flow.needsUpdate = true;
      }
    };
  }

  /* ---------- Camera and frame ---------- */
  let width = 0;
  let height = 0;
  let aimX = 0;
  let leanX = 0;
  const look = new Vector3();
  const tags = labels ? [...labels.querySelectorAll<HTMLElement>("[data-at]")].map((el) => ({ el, at: new Vector3(...(JSON.parse(el.dataset.at!) as V3)) })) : [];
  const spot = new Vector3();
  function frameCamera() {
    const aspect = width / height;
    const half = Math.tan((camera.fov * Math.PI) / 360);
    if (width >= 760) {
      // Wide screens: the process units stand in the free space right of the headline, and the tank farm runs on
      // behind it. Tablets have that space under the headline instead.
      const wide = width >= 1100;
      const turned = 0.16 + leanX * 0.05;
      // A very wide window must not come so close that the top of the stack leaves the frame.
      const reach = (52 / 2 / half / (wide ? Math.min(aspect, 1.5) : aspect)) * (wide ? 1.78 : 1.12);
      look.set(wide ? 12.5 : 11, 9.4, -4);
      camera.position.set(look.x + Math.sin(turned) * reach, 12.6, look.z + Math.cos(turned) * reach);
      camera.lookAt(look);
      camera.setViewOffset(width, height, wide ? -width * 0.125 : 0, height * (wide ? 0.07 : -0.13), width, height);
    } else {
      // Narrow ones travel along it.
      const reach = 25 / 2 / half / aspect;
      const x = 12 + Math.sin((clock - SETS_OUT) * 0.075 + 0.361) * 17;
      look.set(x, 8.6, -3);
      camera.position.set(x + 7, 11.5, look.z + reach * 0.98);
      camera.lookAt(look);
      camera.setViewOffset(width, height, 0, -height * 0.25, width, height);
    }
    camera.updateMatrixWorld();
  }
  /**
   * How far the picture is cut back to keep it moving, from 0 to 3. A machine that cannot draw 40 frames a second first
   * gets its reflections less often, then a coarser picture, then thinner crowns. A step that gains nothing is undone:
   * then it is not the picture that takes the time.
   */
  let strain = 0;
  let before = 0;
  let governed = false;
  let pace = 16;
  let watched = -45;
  let stuck = 0;
  function govern(interval: number) {
    // One long gap is a pause. Six in a row are a machine that is better off with the photograph.
    stuck = interval > 250 ? stuck + 1 : 0;
    if (stuck > 5) {
      gone = true;
      unwatch();
      canvas.parentElement!.classList.remove("live");
    }
    if (stuck || !governed || dark || fade.on) return;
    pace += (interval - pace) * 0.06;
    if (++watched < 45) return;
    const vain = before > 0 && pace > before * 0.93;
    if (!vain && (pace < 25 || strain === 3)) return void (before = 0);
    // A busy processor makes frames late as well, and a coarser picture would not help it.
    if (!vain && chipTime < 14) return void ((watched = -240), (pace = 16));
    before = vain ? 0 : pace;
    if (vain) governed = false;
    strain += vain ? -1 : 1;
    watched = -10;
    pace = 16;
    // Nobody should see the step: the picture as it was thins out over the new one.
    draw();
    fade.keep();
    fade.release(0.8);
    resize();
  }
  /** What the graphics chip needs for a frame [ms], from a fence behind one frame in twenty. */
  let chipTime = 0;
  let fenced = 0;
  function fence() {
    if (++fenced % 20) return;
    const gl = renderer.getContext() as WebGL2RenderingContext;
    const mark = gl.fenceSync(gl.SYNC_GPU_COMMANDS_COMPLETE, 0);
    if (!mark) return;
    gl.flush();
    const from = performance.now();
    const look = () => {
      if (gone) return;
      const passed = gl.clientWaitSync(mark, 0, 0) !== gl.TIMEOUT_EXPIRED;
      if (!passed && performance.now() - from < 200) return void setTimeout(look, 1);
      gl.deleteSync(mark);
      const took = performance.now() - from;
      // The shortest of late counts: what is longer has waited for something else.
      chipTime = chipTime ? Math.min(took, chipTime + (took - chipTime) * 0.25) : took;
    };
    setTimeout(look, 1);
  }
  /**
   * Finds out behind the photograph how fine a picture this machine can keep moving, so that nobody sees it change its
   * mind. Each of a few frames is waited for to the end, and the quickest one counts.
   */
  async function weigh() {
    const gl = renderer.getContext();
    const one = new Uint8Array(4);
    // The first dissolve should find everything ready too.
    draw();
    fade.keep();
    draw();
    fade.drop();
    let best = Infinity;
    for (let i = 0; i < 6; i++) {
      await frame();
      if (gone) return;
      const from = performance.now();
      draw();
      gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, one);
      best = Math.min(best, performance.now() - from);
    }
    const share = [1, 0.75, 0.5, 0.3];
    while (strain < 3 && best * share[strain]! > 28) strain++;
    if (strain) resize();
  }
  function resize() {
    const box = canvas.parentElement!.getBoundingClientRect();
    if (!box.width || !box.height) return;
    width = box.width;
    height = box.height;
    const ratio = Math.min(devicePixelRatio || 1, small ? 1.6 : 1.75) * [1, 0.85, 0.7, 0.55][strain]!;
    const full = (small ? 0.6 : 1) * [1, 1, 0.6, 0.35][strain]!;
    for (const { leaf, all } of crowns) leaf.setDrawRange(0, Math.round(all * full) * 6);
    if (sward) sward.geometry.instanceCount = Math.round(sward.all * full);
    // Every new size wipes the canvas, so it is set once, and only if it is one.
    if (canvas.width !== Math.floor(width * ratio) || canvas.height !== Math.floor(height * ratio)) renderer.setDrawingBufferSize(width, height, ratio);
    mirrorTarget?.setSize(Math.round(width * 0.6), Math.round(height * 0.6));
    camera.aspect = width / height;
    camera.updateProjectionMatrix();
    drawn = 0;
    draw();
  }
  let drawn = 0;
  function draw() {
    if (!width || !built) return;
    if (dark) {
      if (!fade.on) return;
      renderer.clear();
      return fade.draw();
    }
    frameCamera();
    scale.value = (renderer.getPixelRatio() * height) / (2 * Math.tan((camera.fov * Math.PI) / 360));
    // Each frame looks up its mirror image by where the eye stood when that was drawn, so every second one can use the last.
    if (glass.value && mirrorTarget && ground && !(drawn++ % [2, 3, 5, 8][strain]!)) {
      mirrorCamera.position.copy(camera.position).setY(-camera.position.y);
      mirrorCamera.up.set(0, -1, 0);
      mirrorCamera.lookAt(look.x, -look.y, look.z);
      mirrorCamera.projectionMatrix.copy(camera.projectionMatrix);
      // The reflected eye is upside down, so the frame's offsets turn over with it.
      mirrorCamera.projectionMatrix.elements[8]! *= -1;
      mirrorCamera.projectionMatrix.elements[9]! *= -1;
      mirrorCamera.updateMatrixWorld();
      mirrorCamera.matrixWorldInverse.copy(mirrorCamera.matrixWorld).invert();
      mirror.set(0.5, 0, 0, 0.5, 0, 0.5, 0, 0.5, 0, 0, 0.5, 0.5, 0, 0, 0, 1);
      mirror.multiply(mirrorCamera.projectionMatrix).multiply(mirrorCamera.matrixWorldInverse);
      const wet = shower?.mesh.visible;
      if (shower) shower.mesh.visible = false;
      ground.visible = false;
      renderer.setRenderTarget(mirrorTarget);
      renderer.clear();
      renderer.render(scene, mirrorCamera);
      renderer.setRenderTarget(null);
      ground.visible = true;
      if (shower) shower.mesh.visible = wet!;
    }
    shower?.before(camera.position, camera.getWorldDirection(spot), 1 / scale.value);
    renderer.render(scene, camera);
    fade.draw();
    for (const { el, at } of tags) {
      spot.copy(at).project(camera);
      el.style.transform = `translate(${((spot.x + 1) / 2) * width}px, ${((1 - spot.y) / 2) * height}px) translate(-50%, -100%)`;
    }
  }

  let last = 0;
  let frameId = 0;
  let onScreen = true;
  let gone = false;
  function tick(now: number) {
    frameId = 0;
    govern(now - last);
    const dt = Math.min(0.05, (now - last) / 1000 || 0.016);
    last = now;
    fade.step(dt);
    if (calm) {
      draw();
      return wake();
    }
    // The photograph shows where the walk along the plant begins, so it does not set out before the photograph has gone.
    if (up) clock += dt * (flows?.refused ? 0 : 1);
    time.value += dt;
    if (sward) {
      sward.gone.value.addScaledVector(sward.wind.value, dt);
      // The clouds go with the wind. At their height it blows about twice as hard as ten metres up.
      drift.value.addScaledVector(sward.wind.value, -2 * dt);
    }
    if (up) leanX += (aimX - leanX) * Math.min(1, dt * 2.5);
    hot = Math.max(0, hot - dt);
    follow.value += ((hot > 0 ? 1 : 0) - follow.value) * Math.min(1, dt * (hot > 0 ? 6 : 1.4));
    // Obstruction lights: red, 30 flashes a minute.
    const beat = (time.value / 2) % 1;
    blink.value = 0.12 + 0.88 * Math.max(0, Math.sin(Math.min(1, beat * 1.8) * Math.PI));
    turn(now);
    // Behind the photograph the physics runs already, and nothing is drawn yet.
    if (!dark && up) {
      move();
      draw();
      fence();
    }
    wake();
  }
  const wake = () => {
    if ((!calm || (fade.on && !dark)) && built && !gone && !frameId && onScreen && !document.hidden) {
      frameId = requestAnimationFrame(tick);
    }
  };
  const still = () => {
    move();
    draw();
  };
  /** Whoever waits for the next pose. */
  let heard: (() => void)[] = [];
  const took = (m: Moved, _: number, shows: number) => {
    apply?.(m);
    if (shows & SHOWS.site) for (const done of heard.splice(0)) done();
  };
  /** Settles once the physics has put everything that moves in its place, in the air of the hour that was asked for last. */
  async function placed() {
    await aired();
    const next = new Promise<void>((done) => heard.push(done));
    if (calm) {
      // For those who asked for less motion, the physics is asked just once where everything stands.
      const off = watch({ ask: () => ({ shows: SHOWS.site | SHOWS.cooler | SHOWS.sulfur, slow: [0, 0, 1], flame: 0 }), moved: (...m) => (off(), took(...m)) });
      turn(performance.now());
      turn(performance.now() + 16);
      return next;
    }
    // Out of sight nothing asks for a pose, and nobody misses it.
    if (onScreen && !document.hidden) await Promise.race([next, pause(1500)]);
  }
  const unwatch = watch({
    ask: () => (built && onScreen && !calm ? { shows: SHOWS.site | SHOWS.cooler | SHOWS.sulfur, slow: [0, 0, 1], flame: 0 } : undefined),
    moved: took,
  });

  /** Lights the plant for the hour and moves everything to where it stands then. The page goes on answering meanwhile. */
  async function lit() {
    dark = true;
    try {
      await sliced(relit(), up ? 5 : 12);
      await placed();
    } finally {
      dark = false;
      drawn = 0;
    }
  }
  /** The photograph has given way to the plant. */
  let up = false;
  /** The hour that the plant stands in. A visitor may ask for others while it is being built, or while the graphics card is away. */
  let stands = moment();
  let coming = under(stands);
  /** Dissolves into the hour that was asked for last. One change waits for the other: two lights at once would mix. */
  let changes = Promise.resolve();
  const change = () =>
    (changes = changes.catch(() => {}).then(async () => {
      const of = moment();
      if (gone || !built || of === stands) return;
      const weathered = await coming;
      // Only the last hour asked for is shown, and whoever asked for it is next in line.
      if (gone || !built || moment() !== of) return;
      stands = of;
      // The picture stands still for as long as the new light takes, a sixth of a second or so, and then dissolves into it.
      draw();
      fade.keep();
      dark = true;
      take(weathered);
      await lit();
      if (gone || !built) return;
      // Out of sight there are no frames for a dissolve, and the old hour would wait there for the reader to come back.
      if (onScreen) fade.release(0.8);
      else fade.drop();
      still();
      wake();
    }));
  // The sky comes first: nothing here has a colour without it.
  Promise.all([coming, yard(), facts()])
    .then(async ([weathered, y, known]) => {
      if (gone) return;
      take(weathered);
      move();
      build(y);
      belt = planted(y.woods, album.texture, framed(sitters), sky);
      scene.add(belt);
      await frame();
      machines(known.blade);
      await compiled();
      if (gone) return;
      await sliced(loaded(renderer, scene), 12);
      if (gone) return;
      built = true;
      resize();
      wake();
      await lit();
      if (gone) return;
      if (!calm) await weigh();
      if (gone) return;
      still();
      [up, governed] = [true, true];
      ready();
      wake();
      change().catch(() => {});
    })
    .catch((e) => {
      built = false;
      console.info("The 3D plant is off:", e);
    });

  const seen = new IntersectionObserver(([e]) => {
    onScreen = e!.isIntersecting;
    last = performance.now();
    [pace, watched] = [16, -45];
    if (!onScreen && fade.on && !dark) {
      fade.drop();
      draw();
    }
    wake();
  });
  seen.observe(canvas);
  // A phone that runs short of memory takes the graphics card away, and may give it back. The photograph stands in meanwhile.
  const lost = () => {
    built = false;
    canvas.parentElement!.classList.remove("live");
  };
  const back = async () => {
    if (gone || !up) return;
    built = true;
    resize();
    wake();
    await (changes = changes.catch(() => {}).then(lit));
    if (gone || !built) return;
    still();
    ready();
    change().catch(() => {});
  };
  canvas.addEventListener("webglcontextlost", lost);
  canvas.addEventListener("webglcontextrestored", back);
  const sized = new ResizeObserver(resize);
  sized.observe(canvas.parentElement!);
  const point = (e: PointerEvent) => {
    if (e.pointerType === "mouse") aimX = (e.clientX / innerWidth) * 2 - 1;
  };
  if (!calm) addEventListener("pointermove", point, { passive: true });
  document.addEventListener("visibilitychange", wake);

  return {
    set(next) {
      flows = next;
      if (told) hot = 9;
      if (told && calm) follow.value = 1;
      told = true;
      let i = 0;
      let sum = 0;
      for (const fate of ORDER) {
        sum += next.fates[fate];
        // At least one dot for any route that carries sulfur at all.
        const until = Math.max(next.fates[fate] > 0 ? i + 1 : i, Math.round(sum * COUNT));
        for (; i < Math.min(COUNT, until); i++) fateOf[i] = fate;
      }
      for (; i < COUNT; i++) fateOf[i] = "oil";
      for (let k = 0; k < COUNT; k++) {
        const c = fateOf[k] === "stack" ? STRAY : SULFUR;
        atoms.hue.setXYZ(k, c.r, c.g, c.b);
      }
      supplies[0]!.open = next.hydrogen;
      supplies[1]!.open = next.steam;
      supplies[2]!.open = next.air;
      let k = 0;
      for (const s of supplies) for (let j = 0; j < s.n; j++, k++) supply.hue.setXYZ(k, s.hue.r, s.hue.g, s.hue.b);
      atoms.hue.needsUpdate = supply.hue.needsUpdate = true;
      fire.value = next.refused ? 0.25 : 0.45 + 0.55 * Math.min(1, next.air * 1.6);
      tell({ hydrogen: next.hydrogen, steam: next.steam, air: next.air, recovered: next.fates.sulfur }, !next.refused);
      if (calm) still();
      else wake();
    },
    async hour(of) {
      coming = under(of);
      await (up ? change() : coming);
    },
    dispose() {
      gone = true;
      cancelAnimationFrame(frameId);
      unwatch();
      seen.disconnect();
      sized.disconnect();
      removeEventListener("pointermove", point);
      document.removeEventListener("visibilitychange", wake);
      canvas.removeEventListener("webglcontextlost", lost);
      canvas.removeEventListener("webglcontextrestored", back);
      fade.dispose();
      renderer.dispose();
    },
  };
}

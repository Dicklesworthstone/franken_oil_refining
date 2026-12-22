/**
 * The trees beyond the fence of a Gulf Coast refinery, each grown to its own species' habit.
 *
 * Loblolly pine, Pinus taeda: one straight trunk, bare for half its height, whorls of branches that climb near the
 * top and level out below, and stiff needles 15 to 23 cm long in tufts at the branch ends.
 * Southern live oak, Quercus virginiana: a short thick trunk that forks low, limbs that run out further than the tree
 * is tall and dip toward the ground, a dense dome of small leathery leaves, and Spanish moss.
 *
 * How bright each spray is comes from light traced through the crown's own leaves (`through`).
 */
import { add, cross, dice, len, mul, paint, sub, unit, Kit, type Shape, type V3 } from "./kit";

/**
 * Numbers per spray of foliage: where it is attached, which way it points, its roll, its length, its picture, and which
 * way the tuft or pad that it belongs to faces there.
 */
export const SPRAY = 12;
export const KIND = { needles: 0, leaves: 1, moss: 2 } as const;
export interface Tree {
  wood: Shape;
  sprays: Float32Array;
  /** For each spray, and for each point of the wood: how open the crown is from there (see `through`). */
  open: { sprays: Int8Array; wood: Int8Array };
  height: number;
  /** Trunk diameter at breast height [cm] and the crown's drag area [m2], for the wind. */
  trunk: number;
  area: number;
}

const PINE_BARK = paint(0x5d4a3a, 0.95, 0);
const PINE_TOP = paint(0x8a5a3a, 0.95, 0);
const TWIG = paint(0x4a3c31, 0.95, 0);
const OAK_BARK = paint(0x4a433d, 0.96, 0);

/**
 * How much of the light from each side gets through the crown to a point. Leaves stop light by Beer and Lambert's law:
 * the share that is left falls as e to the minus half the leaf area passed. The leaves are counted into half-metre
 * boxes, `area` [m2] for each spray, and rays go out through the boxes. The answer is four numbers for a point: the
 * mean over all sides, and how it leans to x, y and z.
 */
function through(sprays: number[], area: number): (x: number, y: number, z: number) => [number, number, number, number] {
  const cell = 0.5;
  const low: V3 = [Infinity, Infinity, Infinity];
  const high: V3 = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < sprays.length; i += SPRAY) {
    for (let c = 0; c < 3; c++) {
      low[c] = Math.min(low[c]!, sprays[i + c]! - 1);
      high[c] = Math.max(high[c]!, sprays[i + c]! + 1);
    }
  }
  const nx = Math.ceil((high[0] - low[0]) / cell);
  const ny = Math.ceil((high[1] - low[1]) / cell);
  const nz = Math.ceil((high[2] - low[2]) / cell);
  const dense = new Float32Array(nx * ny * nz);
  for (let i = 0; i < sprays.length; i += SPRAY) {
    if (sprays[i + 8] === KIND.moss) continue;
    const half = sprays[i + 7]! / 2;
    const at = (c: number) => Math.floor((sprays[i + c]! + sprays[i + 3 + c]! * half - low[c]!) / cell);
    dense[(at(2) * ny + at(1)) * nx + at(0)]! += area / cell ** 3;
  }
  const rays: V3[] = Array.from({ length: 18 }, (_, i) => {
    const y = 1 - (2 * i + 1) / 18;
    const a = i * 2.399963;
    return [Math.cos(a) * Math.sqrt(1 - y * y), y, Math.sin(a) * Math.sqrt(1 - y * y)];
  });
  return (x, y, z) => {
    const out: [number, number, number, number] = [0, 0, 0, 0];
    for (const [dx, dy, dz] of rays) {
      let met = 0;
      for (let t = 0.45, step = 0.45; t < 26 && met < 9; t += step, step *= 1.18) {
        const ix = Math.floor((x + dx * t - low[0]) / cell);
        const iy = Math.floor((y + dy * t - low[1]) / cell);
        const iz = Math.floor((z + dz * t - low[2]) / cell);
        if (ix < 0 || iy < 0 || iz < 0 || ix >= nx || iy >= ny || iz >= nz) break;
        met += dense[(iz * ny + iy) * nx + ix]! * step;
      }
      const left = Math.exp(-0.5 * met) / rays.length;
      out[0] += left;
      out[1] += 3 * left * dx;
      out[2] += 3 * left * dy;
      out[3] += 3 * left * dz;
    }
    return out;
  };
}
/** Packs that for every spray and every point of the wood. The lean is halved to fit. */
function opened(wood: Shape, sprays: number[], area: number): Tree["open"] {
  const look = through(sprays, area);
  const byte = (v: number) => Math.round(Math.max(-1, Math.min(1, v)) * 127);
  const pack = (points: ArrayLike<number>, every: number) => {
    const out = new Int8Array((points.length / every) * 4);
    for (let i = 0; i < points.length / every; i++) {
      const [mean, x, y, z] = look(points[i * every]!, points[i * every + 1]!, points[i * every + 2]!);
      out.set([byte(mean), byte(x / 2), byte(y / 2), byte(z / 2)], i * 4);
    }
    return out;
  };
  return { sprays: pack(sprays, SPRAY), wood: pack(wood.position, 3) };
}

/** A tapering limb through its points. */
function limb(k: Kit, line: V3[], from: number, to: number, sides: number) {
  let side: V3 | undefined;
  const rings: number[] = [];
  for (let i = 0; i < line.length; i++) {
    const d = unit(sub(line[Math.min(line.length - 1, i + 1)]!, line[Math.max(0, i - 1)]!));
    const base: V3 = side ?? (Math.abs(d[1]) > 0.8 ? [1, 0, 0] : [0, 1, 0]);
    const x = unit(cross(cross(d, base), d));
    side = x;
    const y = cross(d, x);
    const r = from + ((to - from) * i) / (line.length - 1);
    rings.push(k.count);
    for (let s = 0; s <= sides; s++) {
      const a = (s / sides) * Math.PI * 2;
      const n = add(mul(x, Math.cos(a)), mul(y, Math.sin(a)));
      k.vertex(add(line[i]!, mul(n, r)), n);
    }
  }
  for (let i = 0; i < rings.length - 1; i++) for (let s = 0; s < sides; s++) k.quad(rings[i]! + s, rings[i]! + s + 1, rings[i + 1]! + s + 1, rings[i + 1]! + s);
}

export function loblolly(seed: number, height: number): Tree {
  const roll = dice(seed);
  const span = (a: number, b: number) => a + (b - a) * roll();
  const k = new Kit(0.6);
  const sprays: number[] = [];
  const dbh = height * 0.0185;
  const crown = height * span(0.46, 0.55);
  // The trunk: nearly straight, with the slow lean and recovery of a tree that grew among others.
  const lean = span(-0.02, 0.02);
  const phase = span(0, 6);
  const axis = (h: number): V3 => [Math.sin(h * 0.22 + phase) * 0.09 + lean * h, h, Math.cos(h * 0.19 + phase) * 0.08];
  const girth = (h: number) => Math.max(0.012, (dbh / 2) * (1 - h / height) ** 0.72 * (1 + 0.55 * Math.exp(-h / 0.45)));
  const n = 26;
  for (let i = 0; i < n; i++) {
    const [a, b] = [(height * i) / n, (height * (i + 1)) / n];
    // Orange-brown plates high up, grey-brown and furrowed below.
    k.use(a > height * 0.5 ? PINE_TOP : PINE_BARK);
    limb(k, [axis(a), axis((a + b) / 2), axis(b)], girth(a), girth(b), i < 6 ? 11 : 7);
  }
  /** Needles stay on for two years, so only the last half metre of a shoot wears them, in a brush about 35 cm across. */
  const brush = (p: V3, d: V3, size: number, middle: V3) => {
    const u = unit(d);
    const out = unit(add(sub(add(p, mul(u, size / 2)), middle), [0, 0.25, 0]));
    sprays.push(p[0], p[1], p[2], u[0], u[1], u[2], span(0, Math.PI), size, KIND.needles, out[0], out[1], out[2]);
  };
  // Dead stubs below the living crown.
  k.use(PINE_BARK);
  for (let i = 0; i < 11; i++) {
    const h = span(height * 0.24, crown);
    const a = span(0, 6.28);
    const p = axis(h);
    limb(k, [p, add(p, [Math.cos(a) * 0.5, -0.02, Math.sin(a) * 0.5]), add(p, [Math.cos(a) * span(0.7, 1.5), span(-0.2, 0), Math.sin(a) * span(0.7, 1.5)])], 0.03, 0.008, 4);
  }
  const reach = height * span(0.17, 0.2);
  let turn = span(0, 6);
  for (let h = crown; h < height - 0.5; h += span(0.6, 1.2) * (height / 21)) {
    const t = (h - crown) / (height - crown);
    // Shade kills most of the low branches: the lowest whorls keep one or two of theirs.
    const arms = Math.max(1, Math.round((t < 0.18 ? 1.6 : 3.4) + span(-0.8, 0.8)));
    for (let i = 0; i < arms; i++) {
      turn += (Math.PI * 2) / arms + span(-0.5, 0.5);
      // Widest a quarter of the way up and round at the top, with no two branches alike.
      const long = reach * Math.sqrt(Math.max(0, 1 - t ** 2.2)) * (0.72 + 0.28 * Math.min(1, t / 0.25)) * span(0.42, 1.18) + 0.3;
      // Steep at the top, level or drooping lower down; the tip always turns back up to the light.
      const climb = -0.12 + 0.95 * t ** 1.4 + span(-0.16, 0.22);
      const out: V3 = [Math.cos(turn), 0, Math.sin(turn)];
      const side = cross(out, [0, 1, 0]);
      const base = axis(h);
      const wave = span(-0.09, 0.09);
      const spot = (s: number): V3 => add(add(base, mul(side, long * wave * Math.sin(s * 5.2))), add(mul(out, s * long), [0, long * (climb * s + 0.3 * s * s - 0.13 * Math.sin(s * 3.1)), 0]));
      const line = [0, 0.2, 0.4, 0.6, 0.8, 1].map(spot);
      k.use(t > 0.4 ? PINE_TOP : PINE_BARK);
      limb(k, line, 0.012 + long * 0.0125, 0.008, 5);
      /** One shoot: its wood, a full brush at the end, and last year's thinner ones behind it. */
      const shoot = (p: V3, d: V3, l: number) => {
        const u = unit(d);
        const middle = add(p, mul(u, l * 0.5));
        k.use(TWIG);
        limb(k, [p, add(p, mul(u, l))], 0.0065, 0.004, 3);
        brush(add(p, mul(u, l * 0.72)), add(u, [span(-0.15, 0.15), span(0, 0.35), span(-0.15, 0.15)]), span(0.4, 0.52), middle);
        for (let q = 0; q < 4; q++) brush(add(p, mul(u, l * span(0.45, 0.95))), add(u, [span(-0.75, 0.75), span(-0.35, 0.85), span(-0.75, 0.75)]), span(0.3, 0.42), middle);
      };
      let s = span(0.42, 0.56);
      let hand = roll() < 0.5 ? 1 : -1;
      while (s < 0.96) {
        // Side branches leave by turns to either hand, long near the trunk and short toward the tip.
        const l = (long * (1 - s) * 0.72 + 0.34) * span(0.7, 1.1);
        const d = unit(add(add(mul(out, 0.8), mul(side, hand * span(0.55, 1))), [0, span(0.06, 0.42), 0]));
        const p = spot(s);
        const twig = (f: number): V3 => add(add(p, mul(d, l * f)), [0, l * 0.14 * f * f, 0]);
        k.use(TWIG);
        limb(k, [p, twig(0.5), twig(1)], 0.01, 0.006, 3);
        shoot(twig(0.93), add(d, [0, 0.35, 0]), 0.3);
        const across = cross(d, [0, 1, 0]);
        for (let f = span(0.5, 0.62), q = 1; f < 0.97; f += span(0.1, 0.16) / Math.max(0.6, l), q = -q) shoot(twig(f), add(add(d, mul(across, q * span(0.5, 1.05))), [0, span(0.05, 0.6), 0]), span(0.22, 0.4));
        s += span(0.15, 0.25) * (2.1 / Math.max(1.3, long));
        hand = -hand;
      }
      shoot(line[5]!, add(out, [0, 0.8, 0]), 0.3);
      for (const f of [0.86, 0.93]) shoot(spot(f), add(add(out, mul(side, span(-0.9, 0.9))), [0, span(0.4, 0.9), 0]), 0.26);
    }
  }
  // The leader, with the ring of candles round it.
  for (let i = 0; i < 9; i++) brush(axis(height - 0.55 + i * 0.05), [Math.cos(i * 2.4) * (i ? 0.9 : 0), 1, Math.sin(i * 2.4) * (i ? 0.9 : 0)], 0.46, axis(height - 0.6));
  // Three square metres of needles, counted on one side, over each square metre that the crown covers.
  const each = (3 * Math.PI * (reach * 0.8) ** 2 * SPRAY) / sprays.length;
  const wood = k.shape();
  return { wood, sprays: new Float32Array(sprays), open: opened(wood, sprays, each), height, trunk: dbh * 100, area: height * reach * 0.42 };
}

/** Limbs grow toward unfilled light: space colonisation (Runions and others, 2007) inside the species' crown. */
export function liveOak(seed: number, height: number): Tree {
  const roll = dice(seed);
  const span = (a: number, b: number) => a + (b - a) * roll();
  const k = new Kit(0.6);
  const sprays: number[] = [];
  const wide = height * span(0.86, 0.94);
  const low = height * 0.17;
  // Where the leaves will be: pads a metre or so apart, nearly all of them near the outside of a broad dome that is
  // flat underneath and hangs lower at its rim. Lobes stand out where one great limb carries the crown further.
  const lights: V3[] = [];
  for (let tries = 0; tries < 26000 && lights.length < 900; tries++) {
    const p: V3 = [span(-1.15, 1.15), span(0, 1), span(-1.15, 1.15)];
    const q = Math.hypot(p[0], p[2]);
    const a = Math.atan2(p[2], p[0]);
    const lobe = 1 + 0.14 * Math.sin(a * 3 + seed) + 0.08 * Math.sin(a * 5 + seed * 2);
    const roof = Math.max(0, 1 - (q / lobe) ** 2.3) ** 0.55 * (0.9 + 0.1 * Math.sin(p[0] * 17 + seed) * Math.sin(p[2] * 15.4 + p[0] * 5));
    if (q > lobe || p[1] > roof || p[1] < roof * 0.34 - 0.16 * q) continue;
    if (Math.max(q / lobe, p[1] / roof) < 0.8 && roll() < 0.9) continue;
    const here: V3 = [p[0] * wide, low + p[1] * (height - low - 0.4), p[2] * wide];
    if (lights.every((l) => (l[0] - here[0]) ** 2 + ((l[1] - here[1]) * 1.35) ** 2 + (l[2] - here[2]) ** 2 > 0.98)) lights.push(here);
  }
  interface Node {
    p: V3;
    up: number;
    kids: number;
    r: number;
  }
  const nodes: Node[] = [];
  const grow = (p: V3, up: number) => {
    nodes.push({ p, up, kids: 0, r: 0 });
    if (up >= 0) nodes[up]!.kids++;
    return nodes.length - 1;
  };
  let tip = grow([0, 0, 0], -1);
  for (let h = 0.4; h < height * 0.15; h += 0.4) tip = grow([0.05 * Math.sin(h * 2), h, 0.05 * Math.cos(h * 1.7)], tip);
  // Five or six great limbs leave the fork almost flat and sag before their ends lift.
  const great = 5 + Math.floor(roll() * 2);
  for (let i = 0; i < great; i++) {
    let last = tip;
    const a = (i / great) * Math.PI * 2 + span(-0.3, 0.3);
    const long = wide * span(0.5, 0.72);
    const rise = span(0.32, 0.72);
    for (let s = 0.4; s < long; s += 0.4) {
      const t = s / long;
      const bend = a + Math.sin(t * 5 + i * 2) * 0.2;
      last = grow([Math.cos(bend) * s, nodes[tip]!.p[1] + long * (rise * t - 0.4 * rise * t * t) + 0.16 * Math.sin(t * 9 + i), Math.sin(bend) * s], last);
    }
  }
  const [step, near, far] = [0.42, 0.55, 5.5];
  const live = lights.map((p) => ({ p, best: -1, d: Infinity }));
  let seen = 0;
  for (let turn = 0; turn < 90 && live.length; turn++) {
    for (const l of live) for (let i = seen; i < nodes.length; i++) {
      const d = len(sub(l.p, nodes[i]!.p));
      if (d < l.d) [l.d, l.best] = [d, i];
    }
    seen = nodes.length;
    const pull = new Map<number, V3>();
    for (let i = live.length - 1; i >= 0; i--) {
      const l = live[i]!;
      if (l.d < near) live.splice(i, 1);
      else if (l.d < far) pull.set(l.best, add(pull.get(l.best) ?? [0, 0, 0], unit(sub(l.p, nodes[l.best]!.p))));
    }
    if (!pull.size) break;
    for (const [i, d] of pull) grow(add(nodes[i]!.p, mul(unit(add(unit(d), [span(-0.4, 0.4), span(-0.3, 0.25), span(-0.4, 0.4)])), step)), i);
  }
  // Leonardo's rule, a little softened: a limb's section is the sum of what it carries.
  for (let i = nodes.length - 1; i > 0; i--) {
    const node = nodes[i]!;
    if (!node.kids) node.r = 0.016;
    const parent = nodes[node.up]!;
    parent.r = (parent.r ** 1.9 + node.r ** 1.9) ** (1 / 1.9);
  }
  k.use(OAK_BARK);
  const heir = new Map<number, number>();
  for (let i = 1; i < nodes.length; i++) {
    const was = heir.get(nodes[i]!.up);
    if (was === undefined || nodes[was]!.r < nodes[i]!.r) heir.set(nodes[i]!.up, i);
  }
  for (let i = 0; i < nodes.length; i++) {
    if (i && heir.get(nodes[i]!.up) === i) continue;
    // One limb from its fork to its tip.
    const chain = i ? [nodes[i]!.up, i] : [i];
    for (let next = heir.get(i); next !== undefined; next = heir.get(next)) chain.push(next);
    for (let c = 0; c < chain.length - 1; c += 3) {
      const part = chain.slice(c, c + 4).map((j) => nodes[j]!);
      if (part.length < 2) break;
      const [a, b] = [i && c === 0 ? part[1]!.r : part[0]!.r, part[part.length - 1]!.r];
      const flare = i === 0 && c === 0 ? 1.45 : 1;
      limb(k, part.map((q) => q.p), a * flare, b, a > 0.12 ? 9 : a > 0.03 ? 5 : 3);
    }
  }
  /** A pad of leaves: wider than it is deep, densest on top, and its twigs point outward and up. */
  const pad = (c: V3, many: number, size: number) => {
    for (let q = 0; q < many; q++) {
      const y = 1 - 1.55 * roll();
      const a = span(0, Math.PI * 2);
      const flat = Math.sqrt(Math.max(0, 1 - y * y));
      const out: V3 = [Math.cos(a) * flat, y, Math.sin(a) * flat];
      const r = Math.cbrt(span(0.12, 1)) * size;
      const u = unit(add(out, [span(-0.7, 0.7), span(-0.3, 0.6), span(-0.7, 0.7)]));
      const long = span(0.2, 0.32);
      const p = add(add(c, [out[0] * r, out[1] * r * 0.6, out[2] * r]), mul(u, -long / 2));
      sprays.push(p[0], p[1], p[2], u[0], u[1], u[2], span(0, Math.PI), long, KIND.leaves, out[0], out[1], out[2]);
    }
  };
  for (const node of nodes) {
    if (node.up < 0 || node.r > 0.035) continue;
    if (node.kids) pad(node.p, 5, 0.34);
    else pad(add(node.p, mul(unit(sub(node.p, nodes[node.up]!.p)), 0.12)), 30, span(0.5, 0.76));
  }
  const leaves = sprays.length / SPRAY;
  for (const node of nodes) {
    if (node.r < 0.03 || node.r > 0.22 || node.p[1] < height * 0.24 || roll() > 0.13) continue;
    sprays.push(node.p[0], node.p[1] - node.r, node.p[2], 0, -1, 0, span(0, Math.PI), span(0.5, 1.5), KIND.moss, 0, 0, 1);
  }
  // Five square metres of leaf over each square metre of ground: a live oak keeps its leaves all winter.
  const wood = k.shape();
  return { wood, sprays: new Float32Array(sprays), open: opened(wood, sprays, (5 * Math.PI * wide * wide) / leaves), height, trunk: nodes[1]!.r * 200, area: wide * height * 0.7 };
}

/** Where they stand: species, seed and height, then x, z and turn. The wind is worked out for each one. */
export const GROVE: { kind: "pine" | "oak"; model: number; x: number; z: number; turn: number; size: number }[] = [
  { kind: "pine", model: 0, x: -58, z: -58, turn: 0.4, size: 1 },
  { kind: "pine", model: 1, x: -50, z: -66, turn: 2.1, size: 0.94 },
  { kind: "pine", model: 2, x: -41, z: -59, turn: 4, size: 1.04 },
  { kind: "pine", model: 0, x: -31, z: -70, turn: 1.7, size: 1.08 },
  { kind: "pine", model: 1, x: -22, z: -58, turn: 5.2, size: 0.9 },
  { kind: "pine", model: 2, x: -13, z: -66, turn: 0.9, size: 1.1 },
  { kind: "pine", model: 1, x: -6, z: -61, turn: 3.3, size: 1.02 },
  { kind: "pine", model: 0, x: 15.6, z: -58, turn: 2.6, size: 1.12 },
  { kind: "pine", model: 2, x: 19.4, z: -67, turn: 5.8, size: 1.05 },
  { kind: "pine", model: 1, x: 37, z: -60, turn: 0.2, size: 1.06 },
  { kind: "pine", model: 2, x: 44, z: -68, turn: 1.4, size: 0.98 },
  { kind: "pine", model: 0, x: 62, z: -62, turn: 3.9, size: 1.02 },
  { kind: "oak", model: 0, x: 47, z: -35, turn: 0.7, size: 1 },
  { kind: "oak", model: 0, x: -56, z: -32, turn: 3.6, size: 0.9 },
];
export function grove(): { pines: Tree[]; oaks: Tree[] } {
  return { pines: [loblolly(11, 21), loblolly(29, 22.5), loblolly(47, 20)], oaks: [liveOak(5, 13)] };
}

/**
 * Refinery hardware, drawn to the sizes it is built in: ASME B16.5 flanges, 2:1 heads, OSHA ladders and rails,
 * wide-flange steel. Each function draws one real thing at the place it is given.
 */
import { add, along, at, cross, dice, dot, elbows, len, mul, paint, square, sub, unit, type Kit, type V3 } from "./kit";

export const P = {
  jacket: paint(0xb9bcc2, 0.36, 0.82),
  band: paint(0x8f939b, 0.4, 0.85),
  steel: paint(0x8d9198, 0.42, 0.75),
  bright: paint(0xd2d6db, 0.2, 0.95),
  galvanised: paint(0x9aa0a6, 0.55, 0.62),
  grey: paint(0x7d8288, 0.6, 0.15),
  dark: paint(0x33363c, 0.62, 0.35),
  rail: paint(0xe0a81c, 0.5, 0.05),
  grating: paint(0x868b91, 0.6, 0.55, { thin: 0.42 }),
  mesh: paint(0x8e9399, 0.6, 0.5, { thin: 0.68 }),
  white: paint(0xdcdedd, 0.5, 0.04),
  cream: paint(0xcfcbbb, 0.55, 0.03),
  concrete: paint(0x8b8883, 0.92, 0),
  motor: paint(0x2f5d7c, 0.48, 0.12),
  pump: paint(0x486a5a, 0.5, 0.12),
  guard: paint(0xe8781a, 0.5, 0.04),
  red: paint(0xb3261e, 0.45, 0.06),
  green: paint(0x2f7a4d, 0.5, 0.05),
  black: paint(0x17181b, 0.55, 0.1),
  rubber: paint(0x1d1d1f, 0.86, 0),
  bolt: paint(0x6f7479, 0.45, 0.8),
  brass: paint(0xb98f45, 0.32, 0.9),
  copper: paint(0xb4693f, 0.34, 0.9),
  aluminium: paint(0xc9ccd0, 0.38, 0.88),
  brick: paint(0xa77a58, 0.92, 0),
  hotbrick: paint(0xd9b48e, 0.9, 0),
  heat: paint(0x6f6a72, 0.5, 0.45),
  sulfur: paint(0xf0c419, 0.82, 0),
  cable: paint(0x26282c, 0.7, 0.05),
  lens: paint(0xfff1d6, 0.3, 0, { glow: 1 }),
  cool: paint(0xe9f3ff, 0.3, 0, { glow: 1 }),
  warn: paint(0xff3b2f, 0.3, 0, { glow: 1 }),
  port: paint(0xff9a4a, 0.3, 0, { glow: 0.8 }),
  glass: paint(0x9fc3d1, 0.12, 0.1),
} as const;

/** A lamp for the light trace: where it hangs, its colour, and its strength in candela-like units. */
export interface Lamp {
  p: V3;
  hue: "warm" | "cool" | "fire" | "red";
  power: number;
}
export interface Yard {
  k: Kit;
  lamps: Lamp[];
}

const TAU = Math.PI * 2;
/** Direction at an angle round a vessel. 0 is +x, a quarter turn is +z. */
export const round = (a: number): V3 => [Math.cos(a), 0, Math.sin(a)];

/* ---------- Bolting and flanges ---------- */
/** Hex nuts with their studs on a circle about `d`. Left out where a nut would be smaller than a pixel. */
export function studs(k: Kit, p: V3, d: V3, circle: number, n: number, size: number, reach: number, stays?: (out: V3) => boolean) {
  if (k.detail < 0.8) return;
  const f = along(p, d);
  k.use(P.bolt).in(f, () => {
    for (let i = 0; i < n; i++) {
      const a = ((i + 0.5) / n) * TAU;
      if (stays && !stays(add(mul(f[0], Math.cos(a)), mul(f[2], Math.sin(a))))) continue;
      k.in(at(Math.cos(a) * circle, 0, Math.sin(a) * circle, a), () => {
        k.lathe([[size, 0], [size, size * 0.86], [size * 0.86, size], [0, size]], { cuts: 6 });
        k.lathe([[size * 0.5, size], [size * 0.5, reach], [0, reach]], { cuts: 8 });
      });
    }
  });
}
/** A pair of weld-neck flanges bolted up, centred on `p`. `r` is the pipe's outside radius. */
export function flange(k: Kit, p: V3, d: V3, r: number, m = P.steel) {
  const [out, thick, neck] = [r * 1.62 + 0.035, r * 0.16 + 0.018, r * 0.75 + 0.03];
  const n = Math.max(4, Math.min(24, 4 * Math.round((r * 26 + 3) / 4)));
  k.use(m).in(along(p, d), () => {
    k.lathe([[r, -neck], [r * 1.18, -thick], [out, -thick], [out, -0.004], [r, -0.004]]);
    k.lathe([[r, 0.004], [out, 0.004], [out, thick], [r * 1.18, thick], [r, neck]]);
    if (k.detail >= 0.8) k.use(P.dark).lathe([[out * 0.72, -0.004], [out * 0.72, 0.004]]);
  });
  const u = unit(d);
  studs(k, add(p, mul(u, thick)), u, (r * 1.18 + out) / 2, n, r * 0.075 + 0.009, r * 0.075 + 0.03);
  studs(k, sub(p, mul(u, thick)), mul(u, -1), (r * 1.18 + out) / 2, n, r * 0.075 + 0.009, r * 0.075 + 0.03);
}
/** A branch that ends in a flange: from the wall at `p`, out along `d`. */
export function nozzle(k: Kit, p: V3, d: V3, r: number, reach: number, blind = false) {
  const u = unit(d);
  k.use(P.steel).rod(p, add(p, mul(u, reach)), r);
  // Reinforcing pad on the shell.
  k.in(along(p, u), () => k.lathe([[r * 1.7, -0.03], [r * 1.7, 0.012], [r, 0.02]]));
  const end = add(p, mul(u, reach));
  flange(k, end, u, r);
  if (blind) k.use(P.steel).in(along(end, u), () => k.lathe([[r * 1.6 + 0.035, 0.004], [r * 1.6 + 0.035, r * 0.16 + 0.02], [0, r * 0.16 + 0.02]]));
}
/** A 24-inch manway with a hinged cover on its davit. */
export function manway(k: Kit, p: V3, d: V3, r = 0.31) {
  const u = unit(d);
  nozzle(k, p, u, r, 0.28, true);
  const side = unit(cross([0, 1, 0], u));
  const hinge = add(add(p, mul(u, 0.24)), mul(side, r * 1.75));
  k.use(P.galvanised).pipe([sub(hinge, [0, r * 1.2, 0]), add(hinge, [0, r * 2.2, 0]), add(add(hinge, [0, r * 2.2, 0]), mul(side, -r * 1.75)), add(add(hinge, [0, r * 1.5, 0]), mul(side, -r * 1.75))], 0.025, { bend: 0.12, cuts: 6 });
}

/* ---------- Access ---------- */
/** Vertical ladder on a wall whose face passes `foot` and looks along `out`, caged above head height. */
export function ladder(k: Kit, foot: V3, top: number, out: V3, caged = true) {
  const side = unit(cross([0, 1, 0], out));
  const stand = add(foot, mul(out, 0.2));
  const rise = top - foot[1];
  k.use(P.rail);
  for (const s of [-0.21, 0.21]) k.rod(add(stand, mul(side, s)), add(add(stand, mul(side, s)), [0, rise + 1.1, 0]), 0.026, { cuts: 5 });
  const step = k.detail >= 0.8 ? 0.3 : 0.6;
  for (let y = 0.3; y < rise; y += step) k.rod(add(add(stand, mul(side, -0.21)), [0, y, 0]), add(add(stand, mul(side, 0.21)), [0, y, 0]), 0.012, { cuts: 4 });
  for (let y = 0.6; y < rise; y += 2.4) for (const s of [-0.21, 0.21]) k.rod(add(add(foot, mul(side, s)), [0, y, 0]), add(add(stand, mul(side, s)), [0, y, 0]), 0.015, { cuts: 4 });
  if (!caged || rise < 4) return;
  const centre = add(stand, mul(out, 0.33));
  const start = Math.atan2(-out[2], -out[0]);
  const from = 2.3;
  const bars: V3[] = [];
  const arc = Array.from({ length: 9 }, (_, i) => start + 0.55 + (i / 8) * (TAU - 1.1));
  for (let y = from; y <= rise + 1; y += 1.2) {
    const ring = arc.map((a): V3 => add(add(centre, [0, y, 0]), mul(round(a), 0.37)));
    k.sweep(ring, [[-0.004, -0.025], [0.004, -0.025], [0.004, 0.025], [-0.004, 0.025]], { up: [0, 1, 0], smooth: false });
  }
  for (const i of [1, 2, 4, 6, 7]) bars.push(add(centre, mul(round(arc[i]!), 0.37)));
  for (const b of bars) k.rod(add(b, [0, from, 0]), add(b, [0, rise + 1.05, 0]), 0.012, { cuts: 4 });
}

/** A guard rail along a line of points: posts, top rail, mid rail and toe plate. */
export function rail(k: Kit, line: V3[], closed = false) {
  const pts = closed ? [...line, line[0]!] : line;
  const lift = (y: number) => pts.map((p): V3 => add(p, [0, y, 0]));
  const bar: [number, number][] = [[0.021, 0], [0, 0.021], [-0.021, 0], [0, -0.021]];
  k.use(P.rail);
  k.sweep(lift(1.07), bar);
  k.sweep(lift(0.55), bar);
  k.sweep(lift(0.06), [[-0.004, -0.06], [0.004, -0.06], [0.004, 0.06], [-0.004, 0.06]], { up: [0, 1, 0], smooth: false });
  let run = 99;
  for (let i = 0; i < pts.length; i++) {
    if (i) run += len(sub(pts[i]!, pts[i - 1]!));
    if (run >= 1.5 || i === pts.length - 1) {
      k.rod(pts[i]!, add(pts[i]!, [0, 1.07, 0]), 0.021, { cuts: 4 });
      run = 0;
    }
  }
}

/** A walkway round a vessel: grating on brackets, railed, with a gap where the ladder comes through. */
export function gallery(y: Yard, x: number, z: number, height: number, inner: number, outer: number, from = 0, to = TAU, gate?: number, lamps: number[] = []) {
  const { k } = y;
  const whole = to - from > TAU - 0.01;
  k.in(at(x, height, z), () => {
    const opts = whole ? {} : { from, to, caps: true };
    k.use(P.grating).lathe([[inner, -0.03], [outer, -0.03], [outer, 0], [inner, 0]], opts);
    k.use(P.galvanised).lathe([[outer - 0.012, -0.16], [outer, -0.16], [outer, 0.01], [outer - 0.012, 0.01]], opts);
    // Brackets: a beam under the deck and a knee brace down to the shell.
    const n = Math.max(2, Math.round(((to - from) * outer) / 1.7));
    for (let i = 0; i <= (whole ? n - 1 : n); i++) {
      const d = round(from + ((to - from) * i) / n);
      k.beam(add(mul(d, inner - 0.05), [0, -0.12, 0]), add(mul(d, outer - 0.02), [0, -0.12, 0]), 0.14, 0.08);
      k.angle(add(mul(d, inner - 0.03), [0, -0.12 - (outer - inner), 0]), add(mul(d, outer - 0.12), [0, -0.18, 0]), 0.07);
    }
    const span = to - from;
    const cuts = Math.max(6, Math.round((k.round(outer) * span) / TAU));
    const gap = gate === undefined ? 0 : 0.42 / outer;
    const pts: V3[] = [];
    const start = gate === undefined ? from : gate + gap;
    const reach = gate === undefined ? span : whole ? TAU - 2 * gap : to - start;
    for (let i = 0; i <= cuts; i++) pts.push(mul(round(start + (reach * i) / cuts), outer - 0.03));
    if (gate !== undefined && !whole && gate - gap > from) rail(k, Array.from({ length: 5 }, (_, i) => mul(round(from + ((gate - gap - from) * i) / 4), outer - 0.03)));
    rail(k, pts);
    if (!whole) for (const a of [from, to]) rail(k, [mul(round(a), inner + 0.05), mul(round(a), outer - 0.03)]);
    for (const a of lamps) floodlight(y, add(mul(round(a), outer - 0.03), [0, 1.07, 0]), round(a));
  });
}

/** An LED flood on a bent stanchion, 2.4 m over the walkway it lights. */
export function floodlight(y: Yard, foot: V3, out: V3, hue: "warm" | "cool" = "warm", power = 1) {
  const { k } = y;
  const head = add(add(foot, [0, 1.35, 0]), mul(out, -0.42));
  k.use(P.galvanised).pipe([foot, add(foot, [0, 1.35, 0]), head], 0.021, { bend: 0.2, cuts: 5 });
  k.use(P.dark).box(add(head, [0, -0.03, 0]), [0.3, 0.09, 0.22]);
  k.use(hue === "warm" ? P.lens : P.cool).box(add(head, [0, -0.085, 0]), [0.24, 0.02, 0.16]);
  y.lamps.push({ p: k.where(add(head, [0, -0.16, 0])), hue, power });
}
/** A street lamp on a tapered pole. */
export function pole(y: Yard, x: number, z: number, height: number, toward: number, power = 5) {
  const { k } = y;
  const d = round(toward);
  k.use(P.concrete).in(at(x, 0, z), () => k.lathe([[0.3, 0], [0.3, 0.35], [0, 0.35]], { cuts: 12 }));
  k.use(P.galvanised).rod([x, 0.35, z], [x, height, z], 0.09, { to: 0.05, cuts: 8 });
  const tip: V3 = add([x, height + 0.25, z], mul(d, 1.5));
  k.rod([x, height - 0.05, z], tip, 0.035, { cuts: 6 });
  k.use(P.dark).in(along(add(tip, mul(d, 0.3)), d, [0, 1, 0]), () => k.box([0, 0, 0], [0.09, 0.75, 0.28]));
  k.use(P.lens).in(along(add(tip, mul(d, 0.3)), d, [0, 1, 0]), () => k.box([-0.05, 0, 0], [0.02, 0.6, 0.22]));
  y.lamps.push({ p: add(add(tip, mul(d, 0.3)), [0, -0.12, 0]), hue: "warm", power });
}

/* ---------- Piping ---------- */
/** A wedge gate valve with a rising stem and a spoked handwheel. */
export function gate(k: Kit, p: V3, d: V3, r: number, up: V3 = [0, 1, 0], m = P.steel) {
  const u = unit(d);
  const w = r * 1.5 + 0.06;
  flange(k, add(p, mul(u, w)), u, r, m);
  flange(k, sub(p, mul(u, w)), u, r, m);
  k.use(m).in(along(p, u), () => k.lathe([[r * 1.05, -w], [r * 1.35, -w * 0.55], [r * 1.5, 0], [r * 1.35, w * 0.55], [r * 1.05, w]]));
  const high = r * 5 + 0.22;
  k.in(along(p, up, u), () => {
    k.lathe([[r * 1.25, 0], [r * 1.2, r * 1.6], [r * 1.55, r * 1.65], [r * 1.55, r * 1.95], [r * 0.95, r * 2.1], [r * 0.4, r * 2.9], [0, r * 2.9]]);
    for (const s of [-1, 1]) k.rod([s * r * 0.75, r * 2.0, 0], [s * r * 0.3, high - 0.05, 0], r * 0.16 + 0.006, { cuts: 5 });
    k.lathe([[r * 0.45, high - 0.08], [r * 0.45, high + 0.03], [0, high + 0.03]], { cuts: 8 });
    k.use(P.bright).rod([0, r * 2.9, 0], [0, high + r * 1.4 + 0.08, 0], r * 0.11 + 0.005, { cuts: 6, ends: true });
    k.use(P.red);
    const wheel = r * 1.25 + 0.08;
    k.hoop([0, high, 0], wheel, 0.011 + r * 0.05, { cuts: Math.max(10, Math.round(24 * k.detail)), round: 6 });
    for (let i = 0; i < 5; i++) k.rod([0, high, 0], add([0, high, 0], mul(round((i / 5) * TAU), wheel)), 0.008 + r * 0.03, { cuts: 4 });
  });
}
/** A globe control valve with its spring-and-diaphragm actuator and positioner. */
export function control(k: Kit, p: V3, d: V3, r: number) {
  const u = unit(d);
  const w = r * 1.9 + 0.08;
  flange(k, add(p, mul(u, w)), u, r);
  flange(k, sub(p, mul(u, w)), u, r);
  k.use(P.steel).in(along(p, u), () => k.lathe([[r * 1.05, -w], [r * 1.5, -w * 0.5], [r * 1.75, 0], [r * 1.5, w * 0.5], [r * 1.05, w]]));
  k.in(along(p, [0, 1, 0], u), () => {
    k.lathe([[r * 1.3, 0], [r * 1.3, r * 2], [r * 1.6, r * 2], [r * 1.6, r * 2.3], [r * 0.5, r * 2.5]]);
    const y = r * 2.4;
    for (const s of [-1, 1]) k.rod([s * r * 0.7, y, 0], [s * r * 0.7, y + r * 3 + 0.12, 0], r * 0.18 + 0.006, { cuts: 5 });
    k.use(P.bright).rod([0, y, 0], [0, y + r * 3 + 0.12, 0], r * 0.14 + 0.004, { cuts: 6 });
    const c = y + r * 3 + 0.12;
    const a = r * 2.4 + 0.09;
    k.use(P.grey).lathe([[r * 0.8, c], [a * 0.55, c + a * 0.12], [a * 0.9, c + a * 0.42], [a * 1.06, c + a * 0.44], [a * 1.06, c + a * 0.54], [a * 0.9, c + a * 0.56], [a * 0.35, c + a * 0.8], [a * 0.2, c + a * 1.25], [0, c + a * 1.25]]);
    k.use(P.dark).box([r * 0.9 + 0.07, y + r * 2, 0], [0.1, 0.16, 0.13]);
  });
}
/** A pressure gauge on its siphon and root valve. */
export function gauge(k: Kit, p: V3, face: V3) {
  if (k.detail < 0.8) return;
  k.use(P.steel).rod(p, add(p, [0, 0.16, 0]), 0.011, { cuts: 6 });
  k.in(along(add(p, [0, 0.23, 0]), face), () => {
    k.use(P.black).lathe([[0, -0.02], [0.075, -0.02], [0.075, 0.018], [0.066, 0.022]], { cuts: 24 });
    k.use(P.white).lathe([[0.066, 0.016], [0, 0.016]], { cuts: 24 });
    k.use(P.red).box([0.02, 0.02, 0.012], [0.055, 0.003, 0.006], 0.6);
  });
}
/** A pipe shoe or a U-bolt saddle under a line at `p`. */
export function shoe(k: Kit, p: V3, d: V3, r: number, drop = 0.1) {
  const side = unit(cross(d, [0, 1, 0]));
  k.use(P.galvanised);
  k.in([unit(d), [0, 1, 0], mul(side, -1), sub(p, [0, r, 0])], () => {
    k.box([0, -drop / 2, 0], [0.26, drop, 0.014]);
    k.box([0, -drop, 0], [0.3, 0.014, Math.max(0.12, r)]);
  });
}

/* ---------- Vessels ---------- */
/** Half of a 2:1 (or, with `hemi`, a hemispherical) head, from the tangent line outward. */
const head = (r: number, y: number, up: number, hemi: boolean, cuts: number): [number, number][] =>
  Array.from({ length: cuts + 1 }, (_, i): [number, number] => {
    const a = (i / cuts) * (Math.PI / 2);
    return [Math.cos(a) * r, y + up * Math.sin(a) * r * (hemi ? 1 : 0.5)];
  });

export interface Vessel {
  x: number;
  z: number;
  /** Outside radius of the insulation, height of the lower tangent line and of the upper one. */
  r: number;
  base: number;
  top: number;
  hemi?: boolean;
  /** Decks: height, and the arc they cover. */
  decks?: { y: number; from?: number; to?: number; lamps?: number[] }[];
  /** Which way the ladder faces. */
  ladder?: number;
  manways?: [height: number, angle: number][];
  nozzles?: [height: number, angle: number, radius: number][];
  /** A section of a smaller radius above this height. */
  neck?: { y: number; r: number };
  davit?: boolean;
}
/** An insulated column or reactor on its skirt. */
export function vessel(y: Yard, v: Vessel) {
  const { k } = y;
  const { x, z, r, base, top, hemi = false } = v;
  const cuts = Math.max(4, Math.round(9 * k.detail));
  const lower = head(r, base, -1, hemi, cuts).reverse();
  const upTo = v.neck ? v.neck.r : r;
  // The shell is cut every metre or so: the lamp light is stored on its rings.
  const wall = (a: number, b: number, q: number) => {
    const n = Math.max(1, Math.round((b - a) / 0.9));
    return Array.from({ length: n + 1 }, (_, i): [number, number] => [q, a + ((b - a) * i) / n]);
  };
  const shell = v.neck
    ? [...wall(base, v.neck.y, r), ...wall(v.neck.y + (r - upTo) * 1.7, top, upTo)]
    : wall(base, top, r);
  k.in(at(x, 0, z), () => {
    k.use(P.jacket).lathe([...lower, ...shell.slice(1), ...head(upTo, top, 1, hemi, cuts).slice(1)]);
    // Jacketing bands and the lap of every sheet.
    k.use(P.band);
    for (let h = base + 0.45; h < top; h += 0.9) {
      const q = v.neck && h > v.neck.y ? (h > v.neck.y + (r - upTo) * 1.7 ? upTo : 0) : r;
      if (q) k.lathe([[q + 0.001, h - 0.012], [q + 0.01, h - 0.012], [q + 0.01, h + 0.012], [q + 0.001, h + 0.012]]);
    }
    // Skirt with fireproofing, an access opening, vents and the bolted base ring.
    const s = r * 0.99;
    k.use(P.concrete).lathe([[s, 0.3], [s, base - r * (hemi ? 0.35 : 0.16)]]);
    k.use(P.steel).lathe([[s + 0.17, 0.3], [s + 0.17, 0.34], [s, 0.34]]);
    k.lathe([[s + 0.17, 0.62], [s + 0.17, 0.65], [s, 0.65]]);
    const chairs = Math.max(8, Math.round(r * 9));
    for (let i = 0; i < chairs; i++) {
      const d = round((i / chairs) * TAU);
      k.in(along(mul(d, s + 0.085), d, [0, 1, 0]), () => k.box([0.48, 0, 0], [0.3, 0.17, 0.014]));
      if (i % 2 === 0) k.rod(add(mul(d, s + 0.1), [0, 0.3, 0]), add(mul(d, s + 0.1), [0, 0.76, 0]), 0.02, { cuts: 5 });
    }
    const hatch = round((v.ladder ?? 0) + 2.2);
    k.use(P.black).in(along(mul(hatch, s - 0.02), hatch, [0, 1, 0]), () => k.lathe([[0.3, 0], [0.3, 0.08], [0.25, 0.08], [0.25, 0.03], [0, 0.03]]));
    // The foundation: an octagonal pier on its footing.
    k.use(P.concrete).lathe([[s + 0.55, -0.02], [s + 0.55, 0.26], [s + 0.5, 0.3], [0, 0.3]], { cuts: 8 });
    // The top nozzle, turned down in an elbow.
    k.use(P.steel);
    const crown = top + upTo * (hemi ? 1 : 0.5);
    nozzle(k, [0, crown - 0.05, 0], [0, 1, 0], Math.min(0.22, upTo * 0.24), 0.42);
    for (const [h, a] of v.manways ?? []) manway(k, add(mul(round(a), (v.neck && h > v.neck.y ? upTo : r) - 0.02), [0, h, 0]), round(a));
    for (const [h, a, q] of v.nozzles ?? []) nozzle(k, add(mul(round(a), (v.neck && h > v.neck.y ? upTo : r) - 0.02), [0, h, 0]), round(a), q, 0.34);
    if (v.davit) {
      const foot = mul(round((v.ladder ?? 0) + 1), upTo * 0.86);
      k.use(P.rail).pipe([add(foot, [0, top, 0]), add(foot, [0, crown + 2.1, 0]), add(mul(foot, 1.9), [0, crown + 2.1, 0])], 0.06, { bend: 0.5, cuts: 8 });
      k.use(P.dark).box(add(mul(foot, 1.9), [0, crown + 1.92, 0]), [0.12, 0.2, 0.12]);
    }
    // Lifting trunnions.
    k.use(P.steel);
    for (const s2 of [0, Math.PI]) k.in(along(mul(round(s2 + 0.7), upTo - 0.02), round(s2 + 0.7)), () => k.lathe([[0.16, 0], [0.16, 0.26], [0.24, 0.26], [0.24, 0.3], [0, 0.3]]));
  });
  const face = v.ladder ?? 0;
  let foot = 0.05;
  const decks = [...(v.decks ?? [])].sort((a, b) => a.y - b.y);
  decks.forEach((deck, i) => {
    const q = v.neck && deck.y > v.neck.y ? upTo : r;
    gallery(y, x, z, deck.y, q + 0.06, q + 1.02, deck.from, deck.to, face + (i % 2 ? 0.42 : 0), deck.lamps ?? []);
    const a = face + (i % 2 ? 0.42 : 0);
    ladder(k, add([x, foot, z], mul(round(a), q + 0.12)), deck.y, round(a));
    foot = deck.y;
  });
}

/** A horizontal drum on two saddles, its axis along `yaw`. Returns nothing; nozzles are given along its length. */
export interface Drum {
  x: number;
  y: number;
  z: number;
  r: number;
  /** Tangent to tangent. */
  long: number;
  yaw?: number;
  /** Radius of a water boot under it. */
  boot?: number;
  manway?: boolean;
  /** Nozzles on the top: distance from the middle, radius. */
  tops?: [number, number][];
  /** Height of the slab it stands on. */
  floor?: number;
}
export function drum(k: Kit, d: Drum) {
  const cuts = Math.max(4, Math.round(8 * k.detail));
  k.in(at(d.x, d.y, d.z, d.yaw ?? 0), () => {
    const half = d.long / 2;
    const n = Math.max(2, Math.round(d.long / 0.8));
    k.in([[0, 1, 0], [1, 0, 0], [0, 0, -1], [0, 0, 0]], () => {
      const wall = Array.from({ length: n + 1 }, (_, i): [number, number] => [d.r, -half + (d.long * i) / n]);
      k.use(P.jacket).lathe([...head(d.r, -half, -1, false, cuts).reverse(), ...wall.slice(1), ...head(d.r, half, 1, false, cuts).slice(1)]);
      k.use(P.band);
      for (let s = -half + 0.4; s < half; s += 0.8) k.lathe([[d.r + 0.001, s - 0.012], [d.r + 0.01, s - 0.012], [d.r + 0.01, s + 0.012], [d.r + 0.001, s + 0.012]]);
    });
    saddles(k, d.r, d.long, d.y - (d.floor ?? 0));
    for (const [s, r] of d.tops ?? []) nozzle(k, [s, d.r - 0.03, 0], [0, 1, 0], r, 0.36);
    if (d.manway) manway(k, [half + d.r * 0.42, 0, 0], [1, 0, 0]);
    if (d.boot) {
      const b = d.boot;
      k.use(P.jacket).in(at(-half * 0.45, -d.r * 0.93, 0), () => k.lathe([...head(b, -b * 2.4, -1, false, cuts).reverse(), [b, 0.1]]));
      nozzle(k, [-half * 0.45, -d.r * 0.93 - b * 2.85, 0], [0, -1, 0], 0.05, 0.18);
    }
    // Level gauge: a glass between its two cocks.
    if (k.detail >= 0.45) {
      const g: V3 = [half * 0.55, 0, d.r + 0.18];
      k.use(P.steel);
      for (const h of [-0.45, 0.45]) k.rod([g[0], h * d.r * 1.2, Math.sqrt(Math.max(0, 1 - (h * 1.2) ** 2)) * d.r - 0.02], [g[0], h * d.r * 1.2, g[2]], 0.018, { cuts: 6 });
      k.use(P.dark).box(g, [0.09, d.r * 1.15, 0.05]);
      k.use(P.glass).box([g[0], 0, g[2] + 0.028], [0.03, d.r * 1.0, 0.01]);
    }
  });
}
/** Two welded saddles under a horizontal shell of radius `r` lying along x, `down` above the slab. */
export function saddles(k: Kit, r: number, long: number, down: number) {
  const wrap = 1.05;
  const arc = Array.from({ length: 13 }, (_, i): [number, number] => {
    const a = -Math.PI / 2 + wrap - (2 * wrap * i) / 12;
    return [Math.cos(a) * r * 1.004, Math.sin(a) * r * 1.004];
  });
  const w = Math.sin(wrap) * r;
  const pier = Math.max(0.25, Math.min(down - r - 0.3, down * 0.6));
  const web: [number, number][] = [[-w * 0.92, -down + pier], [w * 0.92, -down + pier], ...arc];
  for (const s of [-1, 1]) {
    k.in([[0, 0, 1], [0, 1, 0], [-1, 0, 0], [s * long * 0.3, 0, 0]], () => {
      k.use(P.grey).plate(web, -0.01, 0.01);
      for (const q of [-0.8, -0.27, 0.27, 0.8]) {
        const x = q * w;
        k.box([x, (-down + pier - Math.sqrt(Math.max(0, r * r - x * x))) / 2, 0], [0.014, Math.abs(-down + pier + Math.sqrt(Math.max(0, r * r - x * x))), 0.24]);
      }
      k.box([0, -down + pier + 0.01, 0], [w * 2, 0.022, 0.32]);
      k.use(P.concrete).box([0, -down + pier / 2, 0], [w * 2 + 0.3, pier, 0.55]);
    });
  }
}

/** Shell-and-tube exchanger along x of its frame: channel, tubesheet flanges, shell and rear head. */
export function exchanger(k: Kit, x: number, y: number, z: number, r: number, long: number, yaw = 0, floor = 0) {
  k.in(at(x, y, z, yaw), () => {
    const half = long / 2;
    k.in([[0, 1, 0], [1, 0, 0], [0, 0, -1], [0, 0, 0]], () => {
      const lip = r * 1.17 + 0.03;
      const t = 0.05 + r * 0.06;
      k.use(P.jacket).lathe([[r, -half + 0.62], [r, 0], [r, half - 0.06]]);
      k.use(P.heat).lathe([[0, -half - 0.02], [r * 1.0, -half - 0.02], [r, -half + 0.5]]);
      k.lathe([...head(r * 1.03, half, 1, false, 6)]);
      k.use(P.steel);
      for (const s of [-half - 0.02, -half + 0.52, half - 0.06]) {
        k.lathe([[r, s - t], [lip, s - t], [lip, s - 0.004], [r, s - 0.004]]);
        k.lathe([[r, s + 0.004], [lip, s + 0.004], [lip, s + t], [r, s + t]]);
        studs(k, [0, s + t, 0], [0, 1, 0], (lip + r) / 2 + 0.005, Math.round(r * 40 + 8), 0.017, 0.045);
        studs(k, [0, s - t, 0], [0, -1, 0], (lip + r) / 2 + 0.005, Math.round(r * 40 + 8), 0.017, 0.045);
      }
      k.use(P.band);
      for (let s = -half + 1.1; s < half - 0.3; s += 0.8) k.lathe([[r + 0.001, s - 0.01], [r + 0.009, s - 0.01], [r + 0.009, s + 0.01], [r + 0.001, s + 0.01]]);
    });
    nozzle(k, [-half + 0.25, r - 0.02, 0], [0, 1, 0], 0.09, 0.22);
    nozzle(k, [-half + 0.25, -r + 0.02, 0], [0, -1, 0], 0.09, 0.2);
    nozzle(k, [-half + 1.0, r - 0.02, 0], [0, 1, 0], 0.12, 0.24);
    nozzle(k, [half - 0.7, -r + 0.02, 0], [0, -1, 0], 0.1, 0.2);
    saddles(k, r, long, y - floor);
  });
}

/* ---------- Rotating equipment, as the yard sees it ---------- */
/** A totally enclosed fan-cooled motor with its shaft along +x at the origin's height; `r` is the frame radius. */
export function motor(k: Kit, r: number, long: number, m = P.motor) {
  k.in([[0, 1, 0], [1, 0, 0], [0, 0, -1], [0, 0, 0]], () => {
    k.use(m).lathe([[r * 0.93, -long / 2], [r * 0.93, long / 2]]);
    // End bells and the fan cowl.
    k.lathe([[r * 0.93, long / 2], [r * 1.02, long / 2 + 0.01], [r * 1.02, long / 2 + r * 0.14], [r * 0.55, long / 2 + r * 0.4], [r * 0.3, long / 2 + r * 0.42], [r * 0.3, long / 2 + r * 0.5], [0, long / 2 + r * 0.5]]);
    k.lathe([[0, -long / 2 - r * 0.72], [r * 0.7, -long / 2 - r * 0.72], [r * 0.99, -long / 2 - r * 0.52], [r * 1.05, -long / 2], [r * 0.93, -long / 2 + 0.01]]);
    k.use(P.black);
    for (const q of [0.2, 0.36, 0.52, 0.66]) k.hoop([0, -long / 2 - r * 0.725, 0], r * q, r * 0.022, { round: 4 });
    // Cooling fins.
    k.use(m);
    const fins = Math.round(34 * Math.max(0.55, k.detail));
    for (let i = 0; i < fins; i++) {
      const a = (i / fins) * TAU;
      if (Math.abs(Math.sin(a) - 1) < 0.12) continue;
      k.in(along([Math.cos(a) * r * 0.99, 0, Math.sin(a) * r * 0.99], [0, 1, 0], round(a)), () => k.box([0, 0, 0], [r * 0.16, long * 0.97, r * 0.028]));
    }
  });
  // Feet, terminal box and lifting eye.
  for (const s of [-1, 1]) for (const e of [-0.33, 0.33]) k.box([e * long, -r * 1.02, s * r * 0.82], [long * 0.2, r * 0.16, r * 0.42]);
  k.box([0, r * 0.35, r * 1.15], [r * 0.9, r * 0.75, r * 0.5]);
  k.use(P.dark).box([0, r * 0.35, r * 1.42], [r * 0.82, r * 0.66, r * 0.05]);
  k.use(P.bright).rod([long / 2 + r * 0.5, 0, 0], [long / 2 + r * 1.05, 0, 0], r * 0.17, { ends: true });
  k.use(P.steel).hoop([0, r * 1.16, 0], r * 0.13, r * 0.035, { axis: [1, 0, 0], round: 6 });
}

/** API 610 overhung process pump with its motor on a grouted baseplate. The shaft lies along x, discharge up. */
export function pump(k: Kit, x: number, z: number, yaw = 0, size = 1) {
  const s = size;
  k.in(at(x, 0, z, yaw), () => {
    k.use(P.concrete).box([0.1 * s, 0.14, 0], [3.2 * s, 0.3, 1.15 * s]);
    k.use(P.grey).box([0.1 * s, 0.34, 0], [2.95 * s, 0.1, 0.92 * s]);
    const h = 0.86 * s;
    k.in(at(-0.72 * s, h, 0), () => motor(k, 0.29 * s, 0.72 * s));
    k.box([-0.72 * s, 0.46 * s, 0], [0.8 * s, 0.16 * s, 0.62 * s]);
    // Coupling under its guard.
    k.use(P.guard).in([[0, 1, 0], [1, 0, 0], [0, 0, -1], [0, h, 0]], () => k.lathe([[0.15 * s, -0.12 * s], [0.15 * s, 0.24 * s]]));
    k.box([0.06 * s, 0.56 * s, 0], [0.34 * s, 0.36 * s, 0.1 * s]);
    // Bearing bracket, then the volute.
    k.use(P.pump).in([[0, 1, 0], [1, 0, 0], [0, 0, -1], [0, h, 0]], () => {
      k.lathe([[0.05 * s, 0.22 * s], [0.13 * s, 0.22 * s], [0.14 * s, 0.5 * s], [0.2 * s, 0.56 * s], [0.31 * s, 0.6 * s], [0.31 * s, 0.68 * s]]);
    });
    volute(k, [0.8 * s, h, 0], 0.2 * s, 0.34 * s, 0.075 * s);
    k.use(P.pump).in([[0, 1, 0], [1, 0, 0], [0, 0, -1], [0, h, 0]], () => k.lathe([[0.26 * s, 0.7 * s], [0.27 * s, 0.9 * s], [0.12 * s, 1.0 * s], [0.11 * s, 1.16 * s]]));
    flange(k, [1.2 * s, h, 0], [1, 0, 0], 0.11 * s);
    for (const e of [-1, 1]) k.use(P.pump).box([0.8 * s, 0.6 * s, e * 0.3 * s], [0.2 * s, 0.46 * s, 0.05 * s]);
    // Seal plan tubing.
    if (k.detail >= 0.45) k.use(P.bright).pipe([[0.52 * s, h + 0.12 * s, 0], [0.52 * s, h + 0.34 * s, 0], [0.52 * s, h + 0.34 * s, 0.3 * s], [0.78 * s, h + 0.34 * s, 0.3 * s], [0.78 * s, h + 0.2 * s, 0.2 * s]], 0.011, { cuts: 5 });
  });
  return { suction: k.where(add([x, 0.86 * s, z], turned([1.28 * s, 0, 0], yaw))), discharge: k.where(add([x, 0, z], turned([0.8 * s, 1.52 * s, 0.31 * s], yaw))) };
}
export const turned = (p: V3, yaw: number): V3 => [p[0] * Math.cos(yaw) + p[2] * Math.sin(yaw), p[1], -p[0] * Math.sin(yaw) + p[2] * Math.cos(yaw)];

/** A spiral casing about the x axis: the throat grows round the turn and leaves upward. */
export function volute(k: Kit, c: V3, inner: number, outer: number, throat: number, m = P.pump, cutaway = false) {
  const n = Math.max(16, Math.round(44 * k.detail));
  const sides = Math.max(8, Math.round(18 * k.detail));
  const rings: number[][] = [];
  k.use(m);
  const sweepTo = cutaway ? 0.7 : 1;
  for (let i = 0; i <= n; i++) {
    const t = (i / n) * sweepTo;
    const a = Math.PI * 0.06 - t * TAU * 0.98;
    const q = throat * (0.35 + 1.05 * t);
    const middle = inner + (outer - inner) * 0.35 + q * 0.9;
    const d: V3 = [0, Math.sin(a), Math.cos(a)];
    const ring: number[] = [];
    for (let j = 0; j <= sides; j++) {
      const b = (j / sides) * TAU;
      const [u, v] = [Math.cos(b) * q, Math.sin(b) * q * 1.15];
      ring.push(k.vertex(add(c, add(mul(d, middle + u), [v, 0, 0])), add(mul(d, Math.cos(b)), [Math.sin(b), 0, 0])));
    }
    rings.push(ring);
  }
  for (let i = 0; i < n; i++) for (let j = 0; j < sides; j++) k.quad(rings[i]![j]!, rings[i]![j + 1]!, rings[i + 1]![j + 1]!, rings[i + 1]![j]!);
  // Side plates of the casing.
  k.in([[0, 1, 0], [1, 0, 0], [0, 0, -1], c], () => {
    k.lathe([[0, -throat * 0.75], [inner * 1.55, -throat * 0.75], [inner * 1.7, -throat * 0.5]]);
    k.lathe([[inner * 1.7, throat * 0.5], [inner * 1.55, throat * 0.75], [0, throat * 0.75]]);
  });
  // The discharge leaves at the end of the spiral.
  const q = throat * 1.4;
  const start: V3 = add(c, [0, 0.0, outer * 0.62 + q * 0.55]);
  k.rod(start, add(start, [0, outer * 1.7, 0]), q * 0.92, { to: q * 1.0 });
  flange(k, add(start, [0, outer * 1.7 + q * 0.7, 0]), [0, 1, 0], q);
}

/* ---------- Tanks ---------- */
/** An API 650 cone-roof tank: shell courses, wind girder, spiral stair, roof rail, vent and gauge hatch. */
export function tank(y: Yard, x: number, z: number, r: number, h: number, stair = 0.6, m = P.white) {
  const { k } = y;
  k.in(at(x, 0, z), () => {
    k.use(P.concrete).lathe([[r + 0.45, -0.02], [r + 0.45, 0.32], [r - 0.2, 0.34]]);
    const wall: [number, number][] = [];
    for (let i = 0; i <= Math.ceil(h / 0.8); i++) wall.push([r, 0.34 + (h * i) / Math.ceil(h / 0.8)]);
    const top = 0.34 + h;
    k.use(m).lathe(wall);
    const cone = r * 0.075;
    k.lathe([[r + 0.06, top - 0.02], [r + 0.06, top + 0.03], [r * 0.75, top + cone * 0.25 + 0.03], [r * 0.5, top + cone * 0.5 + 0.03], [r * 0.25, top + cone * 0.75 + 0.03], [0, top + cone + 0.03]]);
    // Horizontal weld seams between courses, and the stiffening ring.
    const course = 2.4;
    for (let s = course; s < h; s += course) k.lathe([[r + 0.001, 0.34 + s - 0.01], [r + 0.007, 0.34 + s], [r + 0.001, 0.34 + s + 0.01]]);
    k.lathe([[r, top - 0.5], [r + 0.16, top - 0.48], [r + 0.16, top - 0.4], [r, top - 0.38]]);
    k.lathe([[r + 0.08, 0.34], [r + 0.08, 0.37], [r, 0.37]]);
    // Spiral stair, a real tread every 0.2 m of rise.
    const rise = 0.2 / Math.min(1, k.detail * 1.4 + 0.2);
    const steps = Math.floor(h / rise);
    const swing = h / Math.tan(0.7) / r;
    const outerLine: V3[] = [];
    k.use(P.galvanised);
    for (let i = 0; i <= steps; i++) {
      const a = stair + (swing * i) / steps;
      const hh = 0.34 + (h * i) / steps;
      const d = round(a);
      k.in([d, [0, 1, 0], cross(d, [0, 1, 0]), mul(d, r + 0.42)], () => k.box([0, hh, 0], [0.76, 0.03, 0.24]));
      if (i % Math.max(1, Math.round(1.2 / rise / 1.4)) === 0 || i === steps) outerLine.push(add(mul(d, r + 0.8), [0, hh, 0]));
    }
    const strip: [number, number][] = [[-0.005, -0.12], [0.005, -0.12], [0.005, 0.12], [-0.005, 0.12]];
    k.sweep(outerLine, strip, { up: [0, 1, 0], smooth: false });
    rail(k, outerLine);
    const edge = stair + swing;
    const posts = Math.round(k.round(r) * 0.8);
    rail(k, Array.from({ length: posts + 1 }, (_, i) => add(mul(round(edge + 0.1 + ((TAU - 0.2) * i) / posts), r - 0.08), [0, top + 0.05, 0])));
    // Vent, gauge hatch, shell manway and nozzles.
    k.use(P.steel).pipe([[0, top + cone, 0], [0, top + cone + 0.7, 0], [0.35, top + cone + 0.7, 0], [0.35, top + cone + 0.45, 0]], 0.1, { bend: 0.17 });
    k.in(at(r * 0.72 * Math.cos(edge), top + cone * 0.28, r * 0.72 * Math.sin(edge)), () => k.lathe([[0.11, 0], [0.11, 0.35], [0.16, 0.35], [0.16, 0.42], [0, 0.42]]));
    manway(k, add(mul(round(stair - 0.5), r - 0.02), [0, 1.05, 0]), round(stair - 0.5));
    nozzle(k, add(mul(round(stair - 0.95), r - 0.02), [0, 0.8, 0]), round(stair - 0.95), 0.1, 0.3);
  });
  y.lamps.push({ p: [x + Math.cos(stair + 0.3) * (r + 1.1), h * 0.55, z + Math.sin(stair + 0.3) * (r + 1.1)], hue: "warm", power: 1.1 });
}

/* ---------- Steelwork ---------- */
/** A gabled roof with its ridge along x: ribbed sheets on purlins, a ridge cap, and a gutter at each eave. */
export function gable(k: Kit, x0: number, x1: number, z: number, half: number, eave: number, ridge: number, m = P.white) {
  const rise = ridge - eave;
  k.use(P.galvanised);
  for (const s of [-1, 1]) for (const t of [0.06, 0.36, 0.66, 0.94]) k.beam([x0 + 0.1, ridge - rise * t - 0.1, z + s * half * t], [x1 - 0.1, ridge - rise * t - 0.1, z + s * half * t], 0.15, 0.06);
  k.use(m);
  sheet(k, [x0, eave, z + half], [x1 - x0, 0, 0], [0, rise, -half]);
  sheet(k, [x0, ridge, z], [x1 - x0, 0, 0], [0, -rise, -half]);
  for (const s of [-1, 1]) {
    const n = unit([0, half, s * rise]);
    k.in([[1, 0, 0], n, cross([1, 0, 0], n), [(x0 + x1) / 2, ridge - rise * 0.055 + 0.045, z + s * half * 0.055]], () => k.box([0, 0, 0], [x1 - x0 + 0.04, 0.012, half * 0.12]));
    k.box([(x0 + x1) / 2, eave - 0.02, z + s * (half + 0.07)], [x1 - x0, 0.13, 0.13]);
  }
}
/** A box-ribbed wall or roof sheet: `u` runs across the ribs, `v` along them. Ribs stand a foot apart and 32 mm proud. */
export function sheet(k: Kit, corner: V3, u: V3, v: V3, pitch = 0.305, deep = 0.032) {
  const ribs = Math.max(2, Math.round(len(u) / pitch));
  const n = unit(cross(v, u));
  const line: V3[] = [];
  for (let i = 0; i < ribs; i++) for (const [part, up] of [[0, 0], [0.66, 0], [0.74, 1], [0.92, 1]] as const) line.push(add(add(corner, mul(u, (i + part) / ribs)), mul(n, up * deep)));
  line.push(add(corner, u));
  const rows = Math.max(1, Math.round(len(v) / 1.6));
  for (let i = 0; i < line.length - 1; i++) {
    for (let j = 0; j < rows; j++) {
      const [a, b] = [mul(v, j / rows), mul(v, (j + 1) / rows)];
      // Two skins a finger apart: in one plane they would fight for every pixel.
      const skin = (lift: number) => [add(line[i]!, a), add(line[i + 1]!, a), add(line[i + 1]!, b), add(line[i]!, b)].map((p) => add(p, mul(n, lift)));
      k.face(skin(0.006).reverse());
      k.face(skin(-0.006));
    }
  }
}
/** A steel stair between two levels, with checker treads and rails both sides. */
export function stairs(k: Kit, foot: V3, topPoint: V3, width = 0.9) {
  const d = sub(topPoint, foot);
  const flat: V3 = [d[0], 0, d[2]];
  const side = unit(cross([0, 1, 0], flat));
  const steps = Math.max(2, Math.round(d[1] / (k.detail >= 0.8 ? 0.2 : 0.3)));
  for (const s of [-width / 2, width / 2]) {
    const [a, b] = [add(foot, mul(side, s)), add(topPoint, mul(side, s))];
    k.use(P.galvanised).beam(a, b, 0.22, 0.07);
    rail(k, [a, add(a, mul(d, 0.5)), b]);
  }
  k.use(P.grating);
  const f = unit(flat);
  for (let i = 1; i <= steps; i++) k.in([side, [0, 1, 0], f, add(foot, mul(d, i / steps))], () => k.box([0, -0.02, 0], [width, 0.035, 0.27]));
}

/** Weathering that belongs to a place: a steady number for each spot. */
export const speck = dice(20261222);
export { dot, elbows, len, square };

/**
 * E-101, one bay of the air cooler, sawn open toward the viewer: fan, toothed belt and motor under the ring, the plenum,
 * and four rows of finned tubes between their headers. The blades are cut to the sections that `motion/src/cooler.rs`
 * solves, and the bay to the walls that `motion/src/draught.rs` puts round its air.
 */
import type { Facts } from "../client/motion";
import { add, along, anchor, arc, at, badge, CAST, CUT, FORGED, GROUND, gusset, IRON, mul, nut, onX, plinth, ringOf, screw, SKID, sub, TAU, TURNED, type Kit, type P2, type V3 } from "./bits";
import { bored } from "./bits";
import { paint } from "./kit";
import type { Machine } from "./machines";
import { fanRotor } from "./moving";
import { flange, motor, P, rail } from "./parts";

const ZINC = P.galvanised;
const FIN = paint(0xc3c8cd, 0.4, 0.9, { finish: "forged" });
const ORANGE = P.guard;

export function cooler(facts: Facts): Machine {
  const keep = { from: -3.72, to: 0.32, caps: true, cut: CUT, cuts: 144 };
  const [w, d, open] = [2.15, 2.15, 0.5];
  return {
    still(k) {
      // Fan ring with a bell mouth, rolled from sheet, stiffened by two angles.
      k.use(ZINC).lathe([[1.785, 0.24], [1.785, -0.12], [1.8, -0.19], [1.84, -0.26], [1.9, -0.315], [1.965, -0.34], [1.968, -0.334], [1.904, -0.309], [1.846, -0.254], [1.806, -0.186], [1.791, -0.118], [1.791, 0.24], [1.785, 0.24]], keep);
      for (const y of [-0.06, 0.12]) k.lathe([[1.791, y], [1.85, y], [1.85, y + 0.006], [1.797, y + 0.006], [1.797, y + 0.045], [1.791, y + 0.045], [1.791, y]], keep);
      plenum(k, w, d, open, keep);
      bundle(k, w, d);
      structure(k, w);
      machinery(k);
      walkway(k);
    },
    parts: {
      /** Rotor, shaft and the big toothed sheave, about y. */
      rotor(k) {
        fanRotor(k, facts.blade);
        k.use(GROUND).rod([0, -0.62, 0], [0, 0.1, 0], 0.036, { cuts: 48, ends: true });
        sheave(k, 0.285, 112, -0.16);
      },
      /** Motor sheave, about y: 28 teeth to the fan's 112, so the motor turns four times as fast. */
      drive(k) {
        sheave(k, 0.07125, 28, -0.16);
        k.use(GROUND).rod([0, -0.36, 0], [0, -0.1, 0], 0.024, { cuts: 32, ends: true });
      },
    },
  };
}
/** The box that evens the air out between the fan and the tubes: sheet on an angle frame, screwed at every flange. */
function plenum(k: Kit, w: number, d: number, open: number, keep: { from: number; to: number }) {
  const [low, high] = [0.24, 0.95];
  const wall = (p: V3, q: V3, out: V3) => {
    const u = sub(q, p);
    const long = Math.hypot(...u);
    const n = Math.round(long / 0.62);
    k.in([mul(u, 1 / long), [0, 1, 0], out, p], () => {
      k.use(ZINC).box([long / 2, (low + high) / 2, 0], [long, high - low, 0.004]);
      for (let i = 0; i <= n; i++) {
        const x = (long * i) / n;
        k.use(ZINC).box([Math.min(long - 0.02, Math.max(0.02, x)), (low + high) / 2, 0.012], [0.006, high - low, 0.024]);
        // Every panel is cross-broken so that it does not drum.
        if (i < n) for (const s of [-1, 1]) {
          const [a, b]: V3[] = [[x + 0.04, (low + high) / 2 - s * 0.31, 0.003], [x + long / n - 0.04, (low + high) / 2 + s * 0.31, 0.003]];
          k.rod(a!, b!, 0.0035, { cuts: 6 });
        }
      }
      for (const y of [low + 0.02, high - 0.02]) k.use(ZINC).box([long / 2, y, 0.024], [long, 0.04, 0.005]);
      for (let x = 0.1; x < long; x += 0.2) for (const y of [low + 0.02, high - 0.02]) k.use(P.bolt).in(along([x, y, 0.0265], [0, 0, 1]), () => k.lathe([[0.0085, 0], [0.0085, 0.006], [0, 0.0065]], { cuts: 6 }));
    });
  };
  wall([-w, 0, -d], [w, 0, -d], [0, 0, 1]);
  wall([-w, 0, open], [-w, 0, -d], [-1, 0, 0]);
  wall([w, 0, -d], [w, 0, open], [1, 0, 0]);
  // The deck between the ring and the walls.
  k.use(ZINC);
  const n = 90;
  const edge = (t: number, y: number): V3 => {
    const [c, s] = [Math.cos(t), -Math.sin(t)];
    const q = Math.min(w / Math.max(1e-6, Math.abs(c)), (s > 0 ? open : d) / Math.max(1e-6, Math.abs(s)));
    return [c * Math.max(1.79, q), y, s * Math.max(1.79, q)];
  };
  for (let i = 0; i < n; i++) {
    const [a, b] = [i, i + 1].map((v) => -(keep.from + (v / n) * (keep.to - keep.from))) as [number, number];
    const ring = (t: number, y: number): V3 => [Math.cos(t) * 1.79, y, -Math.sin(t) * 1.79];
    k.face([ring(b, low), edge(b, low), edge(a, low), ring(a, low)]);
    k.face([ring(a, low - 0.005), edge(a, low - 0.005), edge(b, low - 0.005), ring(b, low - 0.005)]);
  }
}
/** Four rows of 25 mm steel tube with 57 mm aluminium fins, between plug headers. The near rows show every fin. */
function bundle(k: Kit, w: number, d: number) {
  const rows = 4;
  for (let row = 0; row < rows; row++) for (let i = 0; i < 40; i++) {
    const z = -d + 0.06 + i * 0.0635 + (row % 2) * 0.03175;
    if (z > 0.46) continue;
    const y = 1.05 + row * 0.055;
    const near = z > 0.33;
    k.use(P.steel).rod([-w - 0.02, y, z], [w + 0.02, y, z], 0.0127, { cuts: near ? 20 : 8 });
    k.use(FIN);
    if (!near) k.rod([-w + 0.03, y, z], [w - 0.03, y, z], 0.0285, { cuts: 10 });
    else for (let x = -w + 0.03; x < w - 0.03; x += k.detail >= 0.8 ? 0.0085 : 0.017) k.in(onX([x, y, z]), () => k.lathe([[0.0127, 0], [0.0285, 0.0002], [0.0285, 0.0008], [0.0127, 0.001]], { cuts: 16 }));
  }
  for (const s of [-1, 1]) {
    // Header boxes with a shoulder plug opposite every tube.
    const x = s * (w + 0.09);
    const span = d + 0.5;
    k.use(IRON).box([x, 1.133, (-d + 0.5) / 2], [0.15, 0.3, span]);
    for (const y of [0.975, 1.291]) k.use(P.steel).box([x, y, (-d + 0.5) / 2], [0.166, 0.018, span + 0.016]);
    for (let row = 0; row < rows; row++) for (let i = 0; i < 40; i++) {
      const z = -d + 0.06 + i * 0.0635 + (row % 2) * 0.03175;
      if (z > 0.46) continue;
      k.use(P.brass).in(along([x + s * 0.075, 1.05 + row * 0.055, z], [s, 0, 0]), () => {
        k.lathe([[0.02, 0], [0.02, 0.005], [0.015, 0.006]], { cuts: 20 });
        k.lathe([[0.0155, 0.005], [0.0155, 0.017], [0.013, 0.02], [0, 0.02]], { cuts: 6 });
      });
    }
    for (const z of [-1.55, -0.55]) {
      k.use(P.steel).in(at(x, 1.3, z), () => k.lathe([[0.1, 0], [0.09, 0.012], [0.079, 0.02]]));
      k.use(P.jacket).rod([x, 1.29, z], [x, 1.46, z], 0.075);
      flange(k, [x, 1.5, z], [0, 1, 0], 0.075);
      k.use(P.jacket).rod([x, 1.52, z], [x, 1.76, z], 0.075);
      k.use(CUT).in(at(x, 1.76, z), () => k.lathe([[0.075, 0], [0.063, 0]]));
      k.use(P.dark).in(at(x, 1.55, z), () => k.lathe([[0.063, 0.21], [0.063, 0], [0, 0]]));
    }
    badge(k, [x + s * 0.0762, 1.27 - 0.0, -2.0], [s, 0, 0], [0, 1, 0], 0.1, 0.03);
  }
  // Side frames, and the keepers that hold the tubes apart and down.
  k.use(ZINC).box([0, 1.133, -d - 0.02], [2 * w, 0.42, 0.008]);
  for (const y of [0.93, 1.336]) k.box([0, y, -d - 0.055], [2 * w, 0.008, 0.075]);
  for (const x of [-1.44, -0.48, 0.48, 1.44]) {
    for (const y of [1.012, 1.264]) k.use(ZINC).box([x, y, (-d + 0.47) / 2], [0.05, 0.012, d + 0.47]);
    for (const y of [1.0775, 1.1325, 1.1875]) k.use(P.aluminium).box([x, y, (-d + 0.47) / 2], [0.03, 0.003, d + 0.47]);
    k.use(P.bolt).rod([x, 0.99, 0.462], [x, 1.29, 0.462], 0.006, { cuts: 12, ends: true });
    nut(k, [x, 1.27, 0.462], [0, 1, 0], 0.0085);
  }
}
/** Columns, the girts between them, braces, and piers. */
function structure(k: Kit, w: number) {
  const floor = -2.2;
  const [back, near] = [-2.15, 0.44];
  const X = w + 0.06;
  for (const x of [-X, X]) for (const z of [back, near]) {
    k.use(P.grey).beam([x, floor + 0.03, z], [x, 0.93, z], 0.16, 0.16, [1, 0, 0]);
    k.box([x, floor + 0.022, z], [0.34, 0.03, 0.34]);
    k.box([x, 0.935, z], [0.24, 0.018, 0.24]);
    for (const dx of [-0.13, 0.13]) for (const dz of [-0.13, 0.13]) anchor(k, x + dx, floor + 0.037, z + dz, 0.018);
    for (const s of [-1, 1]) {
      k.use(P.grey);
      gusset(k, [x + s * 0.08, floor + 0.037, z], [s, 0, 0], [0, 1, 0], 0.08, 0.16, 0.012);
    }
    plinth(k, x, floor + 0.007, z, 0.56, 0.16, 0.56);
  }
  const girt = -0.98;
  for (const z of [back, near]) {
    k.use(P.grey).beam([-X + 0.08, girt, z], [X - 0.08, girt, z], 0.2, 0.1);
    for (const s of [-1, 1]) {
      k.use(P.grey).box([s * (X - 0.085), girt, z], [0.012, 0.24, 0.14]);
      for (const y of [-0.07, 0.07]) for (const dz of [-0.045, 0.045]) nut(k, [s * (X - 0.092), girt + y, z + dz], [-s, 0, 0], 0.013);
      // Knee braces to the ring's deck.
      k.use(P.grey).angle([s * (X - 0.07), -0.46, z], [s * (X - 0.62), 0.2, z], 0.06);
    }
  }
  for (const x of [-X, X]) k.use(P.grey).beam([x, girt, back + 0.08], [x, girt, near - 0.08], 0.2, 0.1);
  // Cross bracing in the back bay, on a plate where the rods meet.
  for (const s of [-1, 1]) k.use(P.grey).angle([-s * (X - 0.1), floor + 0.24, back], [s * (X - 0.1), girt - 0.14, back], 0.06);
  k.use(P.grey).box([0, (floor + 0.24 + girt - 0.14) / 2, back + 0.01], [0.22, 0.2, 0.012]);
  for (const [dx, dy] of [[-0.06, -0.03], [0.06, 0.03], [-0.06, 0.03], [0.06, -0.03]] as const) nut(k, [dx, (floor + 0.1 + girt) / 2 + dy, back + 0.017], [0, 0, 1], 0.011);
}
/** The fan's bearing, its motor on a slide base, and the guard behind the belt. */
function machinery(k: Kit) {
  const deck = -0.86;
  for (const z of [-0.24, 0.24]) {
    k.use(P.grey).beam([-2.18, deck, z], [2.18, deck, z], 0.18, 0.09);
    for (const s of [-1, 1]) k.use(P.grey).angle([s * 2.12, deck - 0.02, z], [s * 2.12, deck - 0.02, z > 0 ? 0.42 : -2.12], 0.08);
  }
  // Two flange bearings on one cast column, with a grease line to each.
  k.use(FORGED).box([0, deck + 0.105, 0], [0.42, 0.03, 0.6]);
  for (const x of [-0.17, 0.17]) for (const z of [-0.24, 0.24]) nut(k, [x, deck + 0.12, z], [0, 1, 0], 0.016, 0.008);
  k.use(CAST).lathe([[0.15, -0.74], [0.15, -0.716], [0.1, -0.708], [0.082, -0.68], [0.074, -0.62], [0.074, -0.47], [0.082, -0.42], [0.105, -0.395], [0.105, -0.34], [0.09, -0.325], [0.055, -0.322], [0.055, -0.308], [0.037, -0.306]]);
  for (let i = 0; i < 6; i++) {
    const a = ((i + 0.5) / 6) * TAU;
    k.use(CAST);
    gusset(k, [Math.cos(a) * 0.078, -0.716, Math.sin(a) * 0.078], [Math.cos(a), 0, Math.sin(a)], [0, 1, 0], 0.066, 0.3, 0.012);
  }
  ringOf(k, [0, -0.716, 0], [0, 1, 0], 0.13, 6, 0.0125);
  ringOf(k, [0, -0.325, 0], [0, 1, 0], 0.076, 6, 0.007);
  for (const y of [-0.37, -0.66]) k.use(P.copper).pipe([[0, y, 0.09], [0, y, 0.16], [-0.3, y, 0.16], [-0.3, deck + 0.14, 0.16]], 0.004, { cuts: 10, bend: 0.03 });
  // Motor, shaft up, on a plate that slides to tighten the belt.
  const x = DRIVE.centres;
  k.in([[0, 1, 0], [-1, 0, 0], [0, 0, 1], [x, -0.53, 0]], () => motor(k, 0.17, 0.4));
  k.use(FORGED).box([x + 0.205, -0.54, 0], [0.024, 0.56, 0.5]);
  for (const z of [-0.2, 0.2]) {
    k.use(P.grey);
    gusset(k, [x + 0.218, deck + 0.094, z], [1, 0, 0], [0, 1, 0], 0.3, 0.54, 0.014);
    k.box([x + 0.26, deck + 0.1, z], [0.58, 0.018, 0.13]);
    for (const dx of [-0.2, 0.2]) nut(k, [x + 0.26 + dx, deck + 0.109, z + Math.sign(z) * 0.035], [0, 1, 0], 0.014, 0.006);
    // Jacking screw.
    k.use(TURNED).rod([x + 0.21, deck + 0.17, z], [x + 0.62, deck + 0.17, z], 0.009, { cuts: 16, ends: true });
    k.use(P.grey).box([x + 0.53, deck + 0.15, z], [0.016, 0.1, 0.09]);
    nut(k, [x + 0.539, deck + 0.17, z], [1, 0, 0], 0.014);
    nut(k, [x + 0.521, deck + 0.17, z], [-1, 0, 0], 0.014);
  }
  // The guard: a pan under the belt with a rim behind it. Its near side is off.
  const { big, small } = DRIVE;
  const [ro, ri] = [big + 0.075, small + 0.085];
  const lean = Math.asin((ro - ri) / x);
  const outline: P2[] = [...arc([0, 0], ro, Math.PI, Math.PI * 1.5 + lean, 26), ...arc([x, 0], ri, Math.PI * 1.5 + lean, TAU, 14)];
  k.use(ORANGE).sweep(outline.map(([px, pz]): V3 => [px, -0.16, pz]), [[-0.0015, -0.075], [0.0015, -0.075], [0.0015, 0.075], [-0.0015, 0.075]], { up: [0, 1, 0], smooth: false, ends: true });
  for (const y of [-0.235, -0.085]) k.sweep(outline.map(([px, pz]): V3 => [px, y, pz]), [[-0.012, -0.0018], [0.012, -0.0018], [0.012, 0.0018], [-0.012, 0.0018]], { up: [0, 1, 0], smooth: false, ends: true });
  for (const [px, pz] of [[-ro * 0.72, -ro * 0.7], [0.62, -0.262]] as const) {
    k.use(ORANGE).box([px, (deck + 0.09 - 0.235) / 2, pz], [0.04, -0.235 - deck - 0.09, 0.006]);
    k.box([px, deck + 0.094, pz + 0.02], [0.05, 0.008, 0.06]);
  }
}
/** Where a fitter stands to reach the plugs: grating on brackets with a rail and kickplate. */
function walkway(k: Kit) {
  const [x0, x1, y] = [2.36, 3.06, 0.62];
  const [z0, z1] = [-2.23, 0.52];
  k.use(P.grating).box([(x0 + x1) / 2, y, (z0 + z1) / 2], [x1 - x0, 0.03, z1 - z0]);
  for (const x of [x0 + 0.02, x1 - 0.02]) k.use(SKID).box([x, y - 0.045, (z0 + z1) / 2], [0.04, 0.12, z1 - z0]);
  for (const z of [-2.15, 0.44]) {
    k.use(SKID).beam([2.29, y - 0.09, z], [x1, y - 0.09, z], 0.1, 0.07);
    k.angle([2.29, y - 0.66, z], [x1 - 0.1, y - 0.14, z], 0.05);
  }
  rail(k, [[x0 + 0.04, y + 0.02, z0 + 0.04], [x1 - 0.04, y + 0.02, z0 + 0.04], [x1 - 0.04, y + 0.02, z1 - 0.04]]);
}
/**
 * The toothed belt drive: 112 teeth on the fan's sheave, 28 on the motor's, 204 on the belt. The shafts stand where
 * a belt of that many whole teeth is tight.
 */
export const DRIVE = (() => {
  const [big, small, teeth] = [0.285, 0.07125, 204];
  const pitch = (TAU * big) / 112;
  const round1 = (c: number) => {
    const lean = Math.asin((big - small) / c);
    return big * (Math.PI + 2 * lean) + small * (Math.PI - 2 * lean) + 2 * Math.sqrt(c ** 2 - (big - small) ** 2);
  };
  let [low, high] = [0.6, 1.6];
  for (let i = 0; i < 60; i++) {
    const c = (low + high) / 2;
    if (round1(c) < teeth * pitch) low = c;
    else high = c;
  }
  return { pitch, centres: (low + high) / 2, y: -0.16, big, small, teeth };
})();
function sheave(k: Kit, r: number, teeth: number, y: number) {
  const outline: P2[] = [];
  for (let i = 0; i < teeth; i++) {
    const a = (i / teeth) * TAU;
    const p = TAU / teeth;
    for (const [f, q] of [[-0.27, r - 0.002], [-0.2, r - 0.006], [0, r - 0.0075], [0.2, r - 0.006], [0.27, r - 0.002], [0.5, r - 0.0012]] as const) outline.push([Math.cos(a + f * p) * q, Math.sin(a + f * p) * q]);
  }
  k.in([[1, 0, 0], [0, 0, -1], [0, 1, 0], [0, y, 0]], () => {
    k.use(TURNED);
    bored(k, outline, r * 0.78, -0.034, 0.034);
  });
  k.use(IRON).lathe([[0.02, y - 0.044], [r * 0.28, y - 0.044], [r * 0.31, y - 0.012], [r * 0.72, y - 0.0085], [r * 0.78, y - 0.02]]);
  k.lathe([[r * 0.78, y + 0.02], [r * 0.72, y + 0.0085], [r * 0.31, y + 0.012], [r * 0.28, y + 0.044], [0.02, y + 0.044]]);
  for (const s of [-1, 1]) k.use(ZINC).lathe(s > 0 ? [[r - 0.02, y + 0.034], [r + 0.0055, y + 0.034], [r + 0.0095, y + 0.0385], [r + 0.0085, y + 0.0395], [r - 0.02, y + 0.037]] : [[r - 0.02, y - 0.037], [r + 0.0085, y - 0.0395], [r + 0.0095, y - 0.0385], [r + 0.0055, y - 0.034], [r - 0.02, y - 0.034]]);
  // Taper bush, and holes through the web of the big one.
  k.use(FORGED).lathe([[0.024, y + 0.046], [0.024, y + 0.048], [r * 0.2, y + 0.048], [r * 0.2, y + 0.044]].reverse() as P2[], { cuts: 40 });
  for (let i = 0; i < 3; i++) screw(k, [Math.cos(i * 2.094) * r * 0.24, y + 0.0445, Math.sin(i * 2.094) * r * 0.24], [0, 1, 0], Math.min(0.0085, r * 0.05));
  if (r > 0.2) for (let i = 0; i < 6; i++) {
    const [c, s] = [Math.cos(((i + 0.5) / 6) * TAU) * r * 0.535, Math.sin(((i + 0.5) / 6) * TAU) * r * 0.535];
    for (const e of [-1, 1]) k.use(P.black).in(along([c, y + e * 0.0112, s], [0, e, 0]), () => k.lathe([[0.038, 0], [0, 0.0003]], { cuts: 32 }));
  }
}
/** The place `round1` metres along the belt's pitch line, and the way out from there. In plan: x, z. */
export function timing(round1: number): { p: [number, number]; n: [number, number] } {
  const { big, small, centres } = DRIVE;
  const lean = Math.asin((big - small) / centres);
  const flat = Math.sqrt(centres ** 2 - (big - small) ** 2);
  const [wrapBig, wrapSmall] = [Math.PI + 2 * lean, Math.PI - 2 * lean];
  const total = DRIVE.teeth * DRIVE.pitch;
  let s = ((round1 % total) + total) % total;
  // Counter-clockwise seen from above with z down the page: round the big sheave first.
  const start = Math.PI / 2 - lean;
  if (s < big * wrapBig) {
    const a = start + s / big;
    return { p: [Math.cos(a) * big, Math.sin(a) * big], n: [Math.cos(a), Math.sin(a)] };
  }
  s -= big * wrapBig;
  const a1 = start + wrapBig;
  const n1: [number, number] = [Math.cos(a1), Math.sin(a1)];
  if (s < flat) return { p: [n1[0] * big - n1[1] * s, n1[1] * big + n1[0] * s], n: n1 };
  s -= flat;
  if (s < small * wrapSmall) {
    const a = a1 + s / small;
    return { p: [centres + Math.cos(a) * small, Math.sin(a) * small], n: [Math.cos(a), Math.sin(a)] };
  }
  s -= small * wrapSmall;
  const n2: [number, number] = [Math.cos(start), Math.sin(start)];
  return { p: [centres + n2[0] * small - n2[1] * s, n2[1] * small + n2[0] * s], n: n2 };
}
/** For one angle of the fan: where the belt's first tooth is, and how far the motor has turned for its sheave to fit it. */
export function meshed(theta: number): { first: number; motor: number } {
  const { big, small, centres } = DRIVE;
  const lean = Math.asin((big - small) / centres);
  const start = Math.PI / 2 - lean;
  const first = -big * (start + theta);
  const toSmall = big * (Math.PI + 2 * lean) + Math.sqrt(centres ** 2 - (big - small) ** 2);
  return { first, motor: -(start + Math.PI + 2 * lean) - (first - toSmall) / small };
}
/** How far the belt stands in from its pitch line across one tooth, whose width runs from -0.5 to 0.5. */
export const TOOTH: [across: number, inward: number][] = [[-0.5, 0.0012], [-0.3, 0.0012], [-0.2, 0.0055], [0, 0.0072], [0.2, 0.0055], [0.3, 0.0012]];
export { add };

/**
 * K-201, the Claus air blower, opened up: motor, speed-increasing gearbox, overhung impeller, scroll and guide vanes.
 * The teeth are `fs-machine`'s involutes cut to two opposite hands, and the guide vanes hang on the linkage that
 * `motion/src/blower.rs` solves.
 */
import type { Facts } from "../client/motion";
import {
  add, anchor, arc, at, along, BABBITT, badge, BORE, BRONZE, CAST, cross, CUT, FORGED, gearFrame, GROUND, gusset, helical, IRON, mul, nut, onX, pairs, plinth, ringOf, screw, SKID,
  sub, TAU, TURNED, unit, type Kit, type P2, type V3,
} from "./bits";
import { paint } from "./kit";
import type { Machine } from "./machines";
import { flange, motor, P } from "./parts";

export const BLOW = { impeller: 0.44, tip: 0.29, igv: 0.735, floor: -0.7 };
/** Guide vanes round the inlet, and where the ring that turns them is pushed: how far round, and how far out [m]. */
export const VANES = 11;
export const PUSH = { round: 2.25, out: 0.192, from: [0.781, -0.36, 0.52] as V3, rod: 0.2 };

export function blower(facts: Facts): Machine {
  const [c, , , , , row, groove, wheelTwist, pinionTwist] = facts.gears as unknown as number[] as [number, number, number, number, number, number, number, number, number];
  const [lever, leverAt, ringAt, pins, ahead, keyed] = facts.guides as unknown as number[] as [number, number, number, number, number, number];
  const face = row + groove / 2;
  const [hub, shroud] = [
    // Meridional lines of the impeller, from its eye to its tip: radius, and place along the shaft.
    (t: number): P2 => [0.042 + (BLOW.tip - 0.042) * t ** 2.1, 0.158 * (1 - t) ** 1.55],
    (t: number): P2 => [0.128 + (BLOW.tip - 0.128) * t ** 1.75, 0.158 - 0.14 * t ** 1.25],
  ];
  return {
    still(k) {
      gearbox(k, c, face);
      casing(k, c, shroud);
      inlet(k, c);
      base(k, c);
    },
    parts: {
      /** Low-speed shaft and wheel, about x. */
      wheel(k) {
        const teeth = pairs(facts.wheel);
        const root = Math.min(...teeth.map(([x, y]) => Math.hypot(x, y)));
        k.in(gearFrame, () => {
          k.use(TURNED);
          helical(k, teeth, 0.099, groove / 2, face, wheelTwist);
          helical(k, teeth, 0.099, -face, -groove / 2, wheelTwist);
          k.use(P.rail).box([(0.099 + root) / 2, 0, face + 0.0004], [0.014, 0.0035, 0.0008]);
        });
        k.in(onX(), () => {
          // The rim and the gap where the hob ran out, the web, and the hub, shrunk onto its shaft.
          k.use(TURNED).lathe([[root - 0.002, -groove / 2], [root - 0.002, groove / 2]], { cuts: 120 });
          k.use(FORGED).lathe([[0.099, -face], [0.099, -0.02], [0.092, -0.011], [0.056, -0.011], [0.05, -0.018], [0.05, -0.046], [0.034, -0.046]]);
          k.lathe([[0.034, 0.046], [0.05, 0.046], [0.05, 0.018], [0.056, 0.011], [0.092, 0.011], [0.099, 0.02], [0.099, face]]);
          // Shaft with its bearing journals, oil slingers and seal land.
          k.use(GROUND).lathe([[0, -0.36], [0.029, -0.36], [0.031, -0.358], [0.031, -0.19], [0.034, -0.187], [0.034, -0.105], [0.04, -0.102], [0.04, -0.094], [0.036, -0.092], [0.036, -0.046]], { cuts: 64 });
          k.lathe([[0.036, 0.046], [0.036, 0.092], [0.04, 0.094], [0.04, 0.102], [0.034, 0.105], [0.034, 0.158], [0.032, 0.162], [0, 0.162]], { cuts: 64 });
          // Half coupling toward the motor, with its pack of flexible discs.
          k.use(TURNED).lathe([[0.031, -0.34], [0.052, -0.34], [0.052, -0.385], [0.06, -0.392], [0.102, -0.394], [0.102, -0.41], [0.03, -0.41]]);
          for (let i = 0; i < 5; i++) k.use(P.bright).lathe([[0.045, -0.4215 + i * 0.0018], [0.096, -0.4215 + i * 0.0018], [0.096, -0.4205 + i * 0.0018], [0.045, -0.4205 + i * 0.0018]]);
          k.use(TURNED).lathe([[0, -0.425], [0.102, -0.425], [0.102, -0.441], [0.06, -0.443], [0.05, -0.45], [0.05, -0.53], [0.047, -0.534], [0.028, -0.534]]);
        });
        for (let i = 0; i < 8; i++) {
          const a = (i / 8) * TAU;
          const d: V3 = [0, Math.cos(a), Math.sin(a)];
          // Lightening holes through the web, and the coupling's bolts.
          for (const s of [-1, 1]) k.use(P.black).in(along(add([s * 0.0112, 0, 0], mul(d, 0.0745)), [s, 0, 0]), () => k.lathe([[0.0125, 0], [0, 0.0003]], { cuts: 24 }));
          k.use(BORE).in(along(add([-0.0112, 0, 0], mul(d, 0.0745)), [-1, 0, 0]), () => k.lathe([[0.0135, 0], [0.0125, 0.0005]], { cuts: 24 }));
          if (i % 2) nut(k, add([-0.394, 0, 0], mul(d, 0.083)), [1, 0, 0], 0.011, 0.005);
          else nut(k, add([-0.441, 0, 0], mul(d, 0.083)), [-1, 0, 0], 0.011, 0.005);
        }
      },
      /** Pinion shaft with the impeller overhung on its end, about x. */
      pinion(k) {
        const teeth = pairs(facts.pinion);
        const root = Math.min(...teeth.map(([x, y]) => Math.hypot(x, y)));
        k.in(gearFrame, () => {
          k.use(BORE);
          helical(k, teeth, 0.024, groove / 2, face + 0.003, -pinionTwist);
          helical(k, teeth, 0.024, -face - 0.003, -groove / 2, -pinionTwist);
          k.use(P.rail).box([0.031, 0, face + 0.0034], [0.01, 0.003, 0.0008]);
        });
        k.in(onX(), () => {
          k.use(BORE).lathe([[root - 0.001, -groove / 2], [root - 0.001, groove / 2]], { cuts: 64 });
          k.use(GROUND).lathe([[0, -0.17], [0.021, -0.17], [0.0245, -0.166], [0.0245, -0.1], [0.03, -0.098], [0.03, -0.09], [0.026, -0.088], [0.026, -face]], { cuts: 48 });
          k.lathe([[0.026, face], [0.026, 0.088], [0.03, 0.09], [0.03, 0.098], [0.0245, 0.1], [0.0245, 0.3], [0.0275, 0.302], [0.0275, BLOW.impeller - 0.02]], { cuts: 48 });
          // Labyrinth teeth behind the wheel.
          k.use(BRONZE);
          for (let i = 0; i < 9; i++) k.lathe([[0.0275, 0.318 + i * 0.007], [0.0325, 0.3192 + i * 0.007], [0.0325, 0.3198 + i * 0.007], [0.0275, 0.3215 + i * 0.007]], { cuts: 48 });
        });
        k.in(at(BLOW.impeller, 0, 0), () => impeller(k, hub, shroud));
      },
      /** One guide vane about its spindle, which points out along +y from the pinion's axis, with the lever that turns it. */
      vane(k) {
        const rows = 7;
        const n = 22;
        const chord = (y: number) => 0.066 + 0.024 * ((y - 0.024) / 0.1);
        const ring = (y: number) => Array.from({ length: n }, (_, i): V3 => {
          const a = (i / n) * TAU;
          const x = (1 + Math.cos(a)) / 2;
          const t = 0.6 * (0.2969 * Math.sqrt(x) - 0.126 * x - 0.3516 * x * x + 0.2843 * x ** 3 - 0.1036 * x ** 4);
          return [(x - 0.45) * chord(y), y, Math.sign(Math.sin(a)) * t * chord(y)];
        });
        k.use(paint(0xc2c6ca, 0.26, 0.92, { finish: "forged" }));
        const lines = Array.from({ length: rows + 1 }, (_, i) => ring(0.024 + (0.1 * i) / rows));
        const ids = lines.map((line, j) => line.map((p, i) => {
          const u = sub(line[(i + 1) % n]!, line[(i + n - 1) % n]!);
          const v = sub(lines[Math.min(rows, j + 1)]![i]!, lines[Math.max(0, j - 1)]![i]!);
          return k.vertex(p, unit(cross(v, u)));
        }));
        for (let j = 0; j < rows; j++) for (let i = 0; i < n; i++) k.quad(ids[j]![i]!, ids[j + 1]![i]!, ids[j + 1]![(i + 1) % n]!, ids[j]![(i + 1) % n]!);
        for (const [line, s] of [[lines[0]!, -1], [lines[rows]!, 1]] as const) k.flat(line.map((p): P2 => [p[0], p[2]]), (p) => [p[0], line[0]![1], p[1]], [0, s, 0]);
        // Spindle in its bush, and the lever keyed to the end of it.
        k.use(GROUND).rod([0, 0.118, 0], [0, leverAt + 0.014, 0], 0.0055, { cuts: 20, ends: true });
        k.use(BRONZE).in(at(0, 0, 0), () => k.lathe([[0.0056, 0.151], [0.0105, 0.151], [0.0105, 0.166], [0.0056, 0.166]], { cuts: 24 }));
        k.in(at(0, leverAt - 0.0035, 0, -keyed), () => {
          k.use(FORGED).in([[1, 0, 0], [0, 0, -1], [0, 1, 0], [0, 0, 0]], () => k.plate([...arc([0, 0], 0.0105, Math.PI / 2, (3 * Math.PI) / 2, 12), ...arc([lever, 0], 0.0065, -Math.PI / 2, Math.PI / 2, 10)], -0.0035, 0.0035, true));
          nut(k, [0, 0.0035, 0], [0, 1, 0], 0.0075, 0.004);
          ball(k, [lever, 0.0035, 0]);
        });
      },
      /** The drive ring about the pinion's axis at mid stroke, with a pin for every link and the lug it is pushed by. */
      ring(k) {
        k.in(onX(), () => k.use(paint(0xb9bdc2, 0.34, 0.9, { finish: "turned" })).lathe([[0.1585, ringAt - 0.007], [0.1685, ringAt - 0.007], [0.1685, ringAt + 0.007], [0.1585, ringAt + 0.007], [0.1585, ringAt - 0.007]], { cuts: 128 }));
        for (let i = 0; i < VANES; i++) {
          const a = (i / VANES) * TAU + ahead;
          const d: V3 = [0, Math.cos(a), Math.sin(a)];
          k.use(FORGED).in([cross(d, [1, 0, 0]), d, [1, 0, 0], add([ringAt, 0, 0], mul(d, 0.168))], () => k.box([0, 0.0022, 0], [0.018, 0.0045, 0.013]));
          k.in(along(add([ringAt, 0, 0], mul(d, pins - 0.0035)), d), () => ball(k, [0, 0.0035, 0]));
        }
        const d: V3 = [0, Math.cos(PUSH.round), Math.sin(PUSH.round)];
        k.use(FORGED).in([cross(d, [1, 0, 0]), d, [1, 0, 0], [ringAt, 0, 0]], () => k.plate([[-0.016, 0.166], [0.016, 0.166], ...arc([0, PUSH.out], 0.0095, 0, Math.PI, 12)], -0.0045, 0.0045));
        k.use(GROUND).rod(add([ringAt - 0.014, 0, 0], mul(d, PUSH.out)), add([ringAt + 0.014, 0, 0], mul(d, PUSH.out)), 0.0045, { cuts: 16, ends: true });
      },
      /** One link, from the lever's ball at the origin to the ring's along +y. Its length is the physics'. */
      link(k) {
        const long = Math.hypot(lever - ringAt, pins * Math.sin(ahead), leverAt - pins * Math.cos(ahead));
        k.use(TURNED).rod([0, 0.0058, 0], [0, long - 0.0058, 0], 0.0026, { cuts: 14 });
        for (const y of [0.0105, long - 0.0105]) k.use(P.bolt).in(at(0, y - 0.0018, 0), () => k.lathe([[0.0026, 0], [0.0046, 0], [0.0046, 0.0036], [0.0026, 0.0036]], { cuts: 6 }));
        for (const y of [0, long]) k.use(FORGED).in([[1, 0, 0], [0, 0, 1], [0, -1, 0], [0, y, 0]], () => k.lathe([[0.0044, -0.0024], [0.0064, -0.002], [0.0064, 0.002], [0.0044, 0.0024]], { cuts: 24 }));
      },
      /** The actuator's body, its pivot at the origin and its rod coming out along +y. */
      cylinder(k) {
        k.use(FORGED).in([[0, 0, 1], [0, 1, 0], [-1, 0, 0], [0, 0, 0]], () => k.plate([...arc([0, 0], 0.014, Math.PI, TAU, 14), [0.014, 0.03], [-0.014, 0.03]], -0.008, 0.008));
        k.use(P.aluminium).lathe([[0, 0.03], [0.034, 0.03], [0.034, 0.05], [0.028, 0.052], [0.028, 0.18], [0.034, 0.182], [0.034, 0.204], [0.014, 0.204], [0.014, 0.21], [0.0085, 0.21]], { cuts: 48 });
        for (let i = 0; i < 4; i++) {
          const [x, z] = [Math.cos((i + 0.5) * (Math.PI / 2)) * 0.0325, Math.sin((i + 0.5) * (Math.PI / 2)) * 0.0325];
          k.use(P.bright).rod([x, 0.04, z], [x, 0.196, z], 0.003, { cuts: 10 });
          nut(k, [x, 0.204, z], [0, 1, 0], 0.006);
        }
        // Instrument air, one line to each end.
        for (const y of [0.042, 0.193]) k.use(P.brass).in(along([0, y, -0.034], [0, 0, -1]), () => k.lathe([[0.0085, 0], [0.0085, 0.01], [0.0045, 0.01], [0.0045, 0.018], [0, 0.018]], { cuts: 6 }));
      },
      /** The actuator's rod, its eye at the origin and the piston away along -y. */
      rod(k) {
        k.use(GROUND).rod([0, -0.2, 0], [0, -0.012, 0], 0.0075, { cuts: 24, ends: true });
        k.use(P.bolt).in(at(0, -0.024, 0), () => k.lathe([[0.0075, 0], [0.0125, 0], [0.0125, 0.007], [0.0075, 0.007]], { cuts: 6 }));
        for (const s of [-1, 1]) k.use(FORGED).in([[0, 0, 1], [0, 1, 0], [-1, 0, 0], [0, 0, 0]], () => k.plate([...arc([0, 0], 0.0095, 0, Math.PI, 14), [-0.0095, -0.017], [0.0095, -0.017]], s * 0.0105 - 0.003, s * 0.0105 + 0.003));
        k.use(FORGED).box([0, -0.0155, 0], [0.027, 0.008, 0.019]);
      },
    },
  };
}
function ball(k: Kit, p: V3) {
  k.use(GROUND).rod([p[0], p[1] - 0.007, p[2]], [p[0], p[1] + 0.0045, p[2]], 0.0022, { cuts: 12, ends: true });
  k.sphere(p, 0.0044, 18);
}

/** Lower half of the box, its bearings, oil and pipework. The cover is off, and the near wall is cut down to its pedestals. */
function gearbox(k: Kit, c: number, face: number) {
  const { floor } = BLOW;
  const [z0, z1] = [-0.2, c + 0.118];
  const middle = (z0 + z1) / 2;
  const wide = 0.136;
  k.use(CAST).box([0, -0.232, middle], [2 * wide + 0.022, 0.034, z1 - z0 + 0.022]);
  k.box([0, -0.12, z0], [2 * wide, 0.226, 0.022]);
  k.box([0, -0.175, z1], [2 * wide, 0.116, 0.022]);
  // The split line has a machined flange with its studs waiting for the cover.
  k.box([0, -0.013, z0 - 0.02], [2 * wide + 0.03, 0.026, 0.062]);
  k.use(BORE).box([0, 0.0004, z0 - 0.02], [2 * wide + 0.024, 0.0012, 0.056]);
  for (const x of [-0.12, -0.04, 0.04, 0.12]) k.use(P.bolt).rod([x, 0, z0 - 0.03], [x, 0.05, z0 - 0.03], 0.0065, { cuts: 16, ends: true });
  const seat = (z: number, r: number): P2[] => arc([-z, 0], r, Math.PI, 0, 28).map(([a, b]) => [a, -Math.abs(b)]);
  for (const x of [-wide, wide]) k.in([[0, 0, -1], [0, 1, 0], [1, 0, 0], [x, 0, 0]], () => {
    // Each end wall carries both shafts in split journal bearings. A pad under each spreads the load into the wall.
    if (x > 0) {
      k.use(CAST).plate([[-z1, -0.235], [-z0, -0.235], [-z0, 0], ...seat(0, 0.052).reverse(), ...seat(c, 0.042).reverse(), [-z1, 0]], -0.011, 0.011);
      k.use(BORE).plate([[-z1, 0], [-c - 0.042, 0], [-c - 0.042, 0.0012], [-z1, 0.0012]], -0.017, 0.017);
      k.use(CAST).plate([[-z1, -0.024], [-c - 0.042, -0.024], [-c - 0.042, 0], [-z1, 0]], 0.011, 0.024);
      k.plate([[0.052, -0.024], [-z0, -0.024], [-z0, 0], [0.052, 0]], 0.011, 0.024);
    }
    for (const [z, r, w] of [[0, 0.052, 0.074], [c, 0.042, 0.06]] as const) {
      k.use(CAST).plate([[-z - w * 0.78, -0.235], [-z + w * 0.78, -0.235], [-z + w, -0.02], [-z + w, 0], ...seat(z, r).reverse(), [-z - w, 0], [-z - w, -0.02]], -0.024, 0.024);
      for (const s of [-1, 1]) k.in([[1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 0, 0]], () => nut(k, [-z + s * (w - 0.0105), 0, 0], [0, 1, 0], 0.0085, 0.03));
    }
  });
  for (const x of [-wide, wide]) for (const [z, r, shaft] of [[0, 0.052, 0.034], [c, 0.042, 0.0245]] as const) {
    // Lower shells: a steel back lined with white metal, with an oil groove at the split.
    const half = { from: Math.PI / 2, to: (3 * Math.PI) / 2, caps: true, cuts: 72 };
    k.use(TURNED).in(onX([x, 0, z]), () => k.lathe([[r - 0.006, -0.026], [r + 0.004, -0.026], [r + 0.004, -0.024], [r, -0.024], [r, 0.024], [r + 0.004, 0.024], [r + 0.004, 0.026], [r - 0.006, 0.026], [r - 0.006, -0.026]], half));
    k.use(BABBITT).in(onX([x, 0, z]), () => k.lathe([[shaft + 0.0003, -0.026], [r - 0.006, -0.026], [r - 0.006, 0.026], [shaft + 0.0003, 0.026], [shaft + 0.0003, -0.026]], half));
  }
  // Oil in the sump, a gauge glass on the back, and a spray bar over the mesh with one jet to each row of teeth.
  k.use(paint(0x7a4a0c, 0.05, 0)).box([0, -0.198, middle], [2 * wide - 0.022, 0.003, z1 - z0 - 0.024]);
  const mesh = c * 0.755;
  k.use(P.copper).pipe([[0.085, -0.02, z0 + 0.024], [0.085, 0.205, z0 + 0.024], [0.085, 0.205, mesh], [-0.05, 0.205, mesh]], 0.0055, { cuts: 14, bend: 0.03, ends: true });
  for (const x of [-face * 0.56, face * 0.56]) {
    k.use(P.copper).rod([x, 0.202, mesh], [x, 0.118, mesh], 0.0035, { cuts: 12 });
    k.use(P.brass).in(at(x, 0.088, mesh), () => k.lathe([[0.0016, 0], [0.004, 0.002], [0.0062, 0.014], [0.0062, 0.022]], { cuts: 20 }));
    k.in(at(x, 0.11, mesh), () => k.lathe([[0.0075, 0], [0.0075, 0.009], [0.0035, 0.009]], { cuts: 6 }));
  }
  // Pedestal under the box: walls with ribs, a door in the near side, and feet on the baseplate.
  const top = -0.249;
  k.use(IRON).box([0, (floor + 0.095 + top) / 2, middle], [0.24, top - floor - 0.095, z1 - z0 - 0.03]);
  k.box([0, top - 0.008, middle], [2 * wide + 0.03, 0.016, z1 - z0 + 0.02]);
  k.box([0, floor + 0.106, middle], [0.36, 0.022, z1 - z0 + 0.04]);
  for (const s of [-1, 1]) for (const z of [z0 + 0.03, middle, z1 - 0.03]) {
    gusset(k, [s * 0.12, floor + 0.117, z], [s, 0, 0], [0, 1, 0], 0.055, 0.2, 0.012);
    anchor(k, s * 0.155, floor + 0.117, z + (z === middle ? 0.04 : 0.034 * (z < middle ? 1 : -1)), 0.014);
  }
  for (const s of [-1, 1]) for (const z of [z0 + 0.05, z1 - 0.05]) nut(k, [s * (wide + 0.002), top, z], [0, 1, 0], 0.012, 0.004);
  k.use(CAST).box([0.0, -0.44, z1 - 0.012], [0.15, 0.13, 0.012]);
  for (const x of [-0.062, 0.062]) for (const y of [-0.492, -0.388]) nut(k, [x, y, z1 - 0.006], [0, 0, 1], 0.007);
  badge(k, [0.0, -0.18, z1 + 0.011], [0, 0, 1], [0, 1, 0], 0.09, 0.05);
  // Drain, and a thermometer pocket at each bearing.
  k.use(P.brass).in(along([-0.1, -0.214, z1 + 0.011], [0, 0, 1]), () => k.lathe([[0.013, 0], [0.013, 0.012], [0, 0.012]], { cuts: 6 }));
  for (const z of [-0.1, c + 0.085]) {
    k.use(P.bright).rod([wide + 0.02, -0.012, z], [wide + 0.02, 0.075, z], 0.0045, { cuts: 12 });
    k.use(P.dark).in(at(wide + 0.02, 0.075, z), () => k.lathe([[0.012, 0], [0.016, 0.006], [0.016, 0.03], [0.012, 0.036], [0, 0.036]], { cuts: 24 }));
  }
}

/**
 * One ring of the scroll at an angle about the shaft: 0 is toward the viewer, a quarter turn is up. The air turns over
 * the top and toward the viewer, so the scroll grows that way round, from its tongue at the back to the outlet above it.
 */
function bowl(a: number, skin: number, cuts: number): { p: V3; n: V3 }[] {
  const t = ((((Math.PI - a) % TAU) + TAU) % TAU) / TAU;
  const q = 0.045 + 0.065 * t;
  const middle = BLOW.tip + 0.035 + q;
  return Array.from({ length: cuts + 1 }, (_, i) => {
    const b = (i / cuts) * TAU;
    const d: V3 = [0, Math.sin(a), Math.cos(a)];
    const m: V3 = add(mul(d, Math.cos(b)), [Math.sin(b), 0, 0]);
    return { p: add(mul(d, middle), mul(m, q + skin)), n: m };
  });
}
/** How far apart the two shafts are: 94 teeth of 3.5 mm module between them, as `motion/src/blower.rs` has it [m]. */
export const CENTRES = 0.1645;
/** Middle of the outlet's flange, from the low-speed shaft. */
export const OUTLET: V3 = [BLOW.impeller + 0.03, 0.64, CENTRES - BLOW.tip - 0.145];
/** Where the inlet pipe's flange ends, on the pinion's axis. */
export const INLET: V3 = [1.185, 0, CENTRES];
/** How high the low-speed shaft is above the ground that the plinth stands on. */
export const SHAFT = -BLOW.floor + 0.275;

/** The same machine with its covers on, as it stands in the yard. */
export function running(k: Kit) {
  const { floor } = BLOW;
  const c = CENTRES;
  // Motor on its stool, and the guard over the coupling.
  k.in(at(-1.12, 0, 0), () => motor(k, 0.255, 0.62));
  k.use(SKID).box([-1.12, floor + 0.21, 0], [0.62, 0.25, 0.46]);
  k.box([-1.12, floor + 0.345, 0], [0.8, 0.024, 0.58]);
  k.use(P.guard).in(onX(), () => k.lathe([[0.03, -0.6], [0.131, -0.6], [0.131, -0.18], [0.03, -0.18]]));
  k.box([-0.4, (floor + 0.09 - 0.13) / 2, 0], [0.2, -0.13 - floor - 0.09, 0.006]);
  // Gearbox: sump, split flange, ribbed cover with its breather, and the caps over both shafts' bearings.
  const [z0, z1] = [-0.2, c + 0.118];
  const middle = (z0 + z1) / 2;
  k.use(CAST).box([0, -0.125, middle], [0.285, 0.25, z1 - z0 + 0.01]);
  k.box([0, 0, middle], [0.33, 0.045, z1 - z0 + 0.07]);
  k.in([[0, 0, -1], [0, 1, 0], [1, 0, 0], [0, 0, 0]], () => k.plate([[-z1, 0.02], [-z1, 0.09], [-z1 + 0.07, 0.15], [-0.09, 0.205], [0.11, 0.205], [-z0, 0.12], [-z0, 0.02]], -0.135, 0.135));
  for (const [z, r] of [[0, 0.078], [c, 0.064]] as const) k.in(onX([0, 0, z]), () => k.lathe([[0.03, -0.172], [r, -0.172], [r, 0.172], [0.03, 0.172]]));
  k.use(P.brass).in(at(0, 0.205, -0.02), () => k.lathe([[0.016, 0], [0.016, 0.03], [0.03, 0.034], [0.03, 0.06], [0, 0.068]]));
  k.use(IRON).box([0, (floor + 0.095 - 0.249) / 2, middle], [0.24, -0.249 - floor - 0.095, z1 - z0 - 0.03]);
  k.box([0, floor + 0.106, middle], [0.36, 0.022, z1 - z0 + 0.04]);
  // Scroll all the way round, its back plate and shroud, the feet and the outlet.
  k.in(at(BLOW.impeller + 0.03, 0, c), () => {
    const [n, cuts] = [Math.round(72 * k.detail) + 12, Math.round(18 * k.detail) + 6];
    let before: number[] | undefined;
    k.use(IRON);
    for (let i = 0; i <= n; i++) {
      const ids = bowl(Math.PI - 0.02 - ((TAU - 0.04) * i) / n, 0.013, cuts).map(({ p, n: m }) => k.vertex(p, m));
      if (before) for (let j = 0; j < cuts; j++) k.quad(before[j]!, before[j + 1]!, ids[j + 1]!, ids[j]!);
      before = ids;
    }
    k.in(onX(), () => {
      k.lathe([[0.04, -0.13], [0.09, -0.13], [0.1, -0.06], [0.385, -0.058], [0.385, -0.03]]);
      k.use(P.aluminium).lathe([[0.385, -0.012], [0.37, 0.008], [0.3, 0.018], [0.236, 0.05], [0.188, 0.1], [0.158, 0.16], [0.15, 0.2]]);
      // The guide vanes' housing, with a cover over the ring that turns them.
      k.lathe([[0.15, 0.2], [0.205, 0.205], [0.205, 0.33], [0.15, 0.335], [0.15, 0.415], [0.19, 0.42], [0.19, 0.46], [0.137, 0.462]]);
      k.use(P.galvanised).lathe([[0.137, 0.462], [0.136, 0.69], [0.2, 0.695], [0.2, 0.715], [0.13, 0.715]]);
    });
    const back = OUTLET[2] - c;
    k.use(IRON).rod([0, 0.05, back], [0, 0.62, back], 0.128);
    flange(k, [0, 0.64, back], [0, 1, 0], 0.128, IRON);
    for (const z of [-0.23, 0.17]) {
      k.use(IRON).box([-0.005, (floor + 0.11 - 0.37) / 2, z], [0.075, -0.37 - floor - 0.11, 0.03]);
      k.box([-0.005, floor + 0.106, z], [0.17, 0.022, 0.09]);
    }
  });
  // The vanes' actuator on its post.
  const [x, y, z] = PUSH.from;
  k.use(SKID).box([x, (floor + 0.08 + y) / 2, z], [0.05, y - floor - 0.08, 0.05]);
  k.use(P.aluminium).rod([x, y, z], [x, -0.12, c + 0.17], 0.032, { ends: true });
  // Baseplate on its grouted plinth.
  k.use(SKID);
  for (const s of [-0.42, 0.55]) k.beam([-1.6, floor, s], [1.0, floor, s], 0.16, 0.12);
  k.box([-0.3, floor + 0.086, 0.065], [2.58, 0.012, 1.05]);
  k.use(P.concrete).box([-0.3, floor - 0.175, 0.066], [2.86, 0.2, 1.42]);
}

/** Scroll, back plate, shroud and outlet on the pinion's axis, with the near quarter sawn away. */
function casing(k: Kit, c: number, shroud: (t: number) => P2) {
  const n = 120;
  const cuts = 36;
  const [open, shut] = [-0.95, 1.95];
  k.in(at(BLOW.impeller + 0.03, 0, c), () => {
    const wall = 0.013;
    const ringAt = (a: number, skin: number) => bowl(a, skin, cuts);
    // The scroll is open to the diffuser on its inner side.
    const slot = (j: number) => Math.cos(((j + 0.5) / cuts) * TAU) < -0.86;
    for (const [skin, sign, coat] of [[wall, 1, IRON], [0, -1, RUST]] as const) {
      let before: number[] | undefined;
      for (let i = 0; i <= n; i++) {
        const a = shut + ((TAU - (shut - open)) * i) / n;
        k.use(coat);
        const ids = ringAt(a, skin).map(({ p, n: m }) => k.vertex(p, mul(m, sign)));
        if (before) for (let j = 0; j < cuts; j++) {
          if (slot(j)) continue;
          if (sign > 0) k.quad(before[j]!, before[j + 1]!, ids[j + 1]!, ids[j]!);
          else k.quad(ids[j]!, ids[j + 1]!, before[j + 1]!, before[j]!);
        }
        before = ids;
      }
    }
    for (const [a, s] of [[open, 1], [shut, -1]] as const) {
      const [o, i] = [ringAt(a, wall), ringAt(a, 0)];
      const look: V3 = mul([0, Math.cos(a), -Math.sin(a)], s);
      k.use(CUT);
      const ids = o.map((v, j) => [k.vertex(v.p, look), k.vertex(i[j]!.p, look)] as const);
      for (let j = 0; j < cuts; j++) {
        if (slot(j)) continue;
        const q = [ids[j]![0], ids[j + 1]![0], ids[j + 1]![1], ids[j]![1]] as const;
        if (s > 0) k.quad(q[3], q[2], q[1], q[0]);
        else k.quad(...q);
      }
    }
    // Back plate, shroud with its bell mouth, and the vaneless diffuser between them.
    const span = { from: shut - Math.PI / 2, to: open - Math.PI / 2 + TAU, caps: true, cut: CUT };
    const gone = (d: V3) => {
      const a = (Math.atan2(-d[2], d[1]) + 2 * TAU) % TAU;
      return !(a > ((span.from + TAU) % TAU) + 0.05 && a < ((span.to + TAU) % TAU || TAU) - 0.05);
    };
    k.in(onX(), () => {
      k.use(IRON).lathe([[0.036, -0.062], [0.075, -0.062], [0.075, -0.078], [0.1, -0.078], [0.1, -0.06], [0.37, -0.058], [0.37, -0.043], [0.036, -0.043], [0.036, -0.062]], span);
      k.use(BRONZE).lathe([[0.033, -0.13], [0.05, -0.13], [0.05, -0.062], [0.033, -0.062], [0.033, -0.13]], span);
      const inside = Array.from({ length: 24 }, (_, i) => shroud(1 - i / 23)).map(([r, x]): P2 => [r + 0.0016, x - 0.028]);
      k.use(P.aluminium).lathe([[0.37, -0.01], [0.37, 0.008], [0.3, 0.018], [0.236, 0.05], [0.188, 0.1], [0.158, 0.16], [0.15, 0.2], [0.15, 0.415], [0.19, 0.42], [0.19, 0.44], [0.13, 0.44], [0.13, 0.15], ...inside.reverse().slice(1), [0.37, -0.01]], span);
    });
    ringOf(k, [0.012, 0, 0], [1, 0, 0], 0.342, 24, 0.0095, 0.005, gone);
    // Outlet, straight up from the end of the scroll.
    const back = -(BLOW.tip + 0.145);
    k.use(IRON).pipe([[0, 0.05, back], [0, 0.62, back]], 0.115 + wall);
    k.use(RUST).in(at(0, 0, back), () => k.lathe([[0.115, 0.62], [0.115, 0.2]]));
    flange(k, [0, 0.64, back], [0, 1, 0], 0.115 + wall, IRON);
    k.use(P.black).in(at(0, 0.71, back), () => k.lathe([[0.124, 0], [0, 0.0005]], { cuts: 48 }));
    // Feet cast onto the back of the scroll.
    const { floor } = BLOW;
    for (const z of [-0.23, 0.17]) {
      k.use(IRON).box([-0.005, (floor + 0.11 - 0.37) / 2, z], [0.075, -0.37 - floor - 0.11, 0.03]);
      k.box([-0.005, floor + 0.106, z], [0.17, 0.022, 0.09]);
      for (const s of [-1, 1]) {
        gusset(k, [-0.005 + s * 0.037, floor + 0.117, z], [s, 0, 0], [0, 1, 0], 0.04, 0.12, 0.012);
        anchor(k, -0.005 + s * 0.063, floor + 0.117, z + 0.028, 0.012);
      }
    }
  });
}
const RUST = paint(0x6b5a4c, 0.72, 0.35, { finish: "cast" });

/** Nine full blades and nine splitters on their disc, swept back from the direction of rotation. */
function impeller(k: Kit, hub: (t: number) => P2, shroud: (t: number) => P2) {
  const milled = paint(0xc4c8cc, 0.27, 0.95, { finish: "turned" });
  k.in(onX(), () => {
    k.use(milled).lathe([[0.0275, -0.022], [0.09, -0.02], [0.1, -0.016], [BLOW.tip, -0.007], [BLOW.tip, 0], ...Array.from({ length: 34 }, (_, i) => hub(1 - (i + 1) / 34))], { cuts: 144 });
    k.use(FORGED).lathe([[0.042, 0.158], [0.032, 0.166], [0.032, 0.176], [0.03, 0.18]], { cuts: 48 });
    k.lathe([[0.028, 0.178], [0.028, 0.2], [0.024, 0.204], [0, 0.204]], { cuts: 6 });
  });
  for (let b = 0; b < 18; b++) {
    const start = b % 2 ? 0.34 : 0;
    const turnBy = (b / 18) * TAU;
    const [rows, cols] = [30, 12];
    const spot = (i: number, j: number, side: number): V3 => {
      const t = start + ((1 - start) * i) / rows;
      const [h, s] = [hub(t), shroud(t)];
      const f = j / cols;
      const [r, x] = [h[0] + (s[0] - h[0]) * f, h[1] + (s[1] - h[1]) * f];
      // The inducer meets the air at its own angle: more twist where the blade moves faster.
      const lead = 0.62 * t ** 1.25 - (0.16 + 0.5 * f) * (1 - t) ** 2.4;
      // Thick at the root, where the milling cutter also leaves a fillet, thin at the tip and at both edges.
      const thick = (0.0036 - 0.0016 * f + 0.004 * Math.max(0, 1 - f * 9) ** 2) * Math.min(1, 0.35 + (t - start) * 9, 0.45 + (1 - t) * 9);
      const a = turnBy - lead + (side * thick) / 2 / Math.max(r, 0.03);
      return [x, Math.cos(a) * r, Math.sin(a) * r];
    };
    k.use(milled);
    for (const side of [1, -1]) {
      const ids = Array.from({ length: rows + 1 }, (_, i) =>
        Array.from({ length: cols + 1 }, (_, j) => {
          const u = sub(spot(Math.min(rows, i + 1), j, side), spot(Math.max(0, i - 1), j, side));
          const v = sub(spot(i, Math.min(cols, j + 1), side), spot(i, Math.max(0, j - 1), side));
          const m = unit(cross(u, v));
          const p = spot(i, j, side);
          // Outward is toward this side of the blade. The cutter's passes run along it.
          const out: V3 = mul([0, -p[2], p[1]], side);
          return k.vertex(p, m[1] * out[1] + m[2] * out[2] < 0 ? mul(m, -1) : m, (j / cols) * 0.1);
        }),
      );
      for (let i = 0; i < rows; i++) for (let j = 0; j < cols; j++) {
        const q = [ids[i]![j]!, ids[i + 1]![j]!, ids[i + 1]![j + 1]!, ids[i]![j + 1]!] as const;
        if (side > 0) k.quad(q[3], q[2], q[1], q[0]);
        else k.quad(...q);
      }
    }
    // Edges: along the shroud, at the inlet and at the tip.
    const edge = (line: P2[]) => {
      for (let i = 0; i < line.length - 1; i++) {
        const [a, z] = [line[i]!, line[i + 1]!];
        k.face([spot(a[0], a[1], -1), spot(z[0], z[1], -1), spot(z[0], z[1], 1), spot(a[0], a[1], 1)]);
      }
    };
    edge(Array.from({ length: rows + 1 }, (_, i) => [i, cols]));
    edge(Array.from({ length: cols + 1 }, (_, j) => [0, j]));
    edge(Array.from({ length: cols + 1 }, (_, j) => [rows, cols - j]));
  }
}

/** Inlet pipe with its flange, the rollers that carry the guide vanes' ring, and the bracket of its actuator. */
function inlet(k: Kit, c: number) {
  k.in(onX([0, 0, c]), () => {
    const span = { from: 0.4, to: 3.75, caps: true, cut: CUT };
    k.use(P.galvanised).lathe([[0.13, 0.912], [0.19, 0.912], [0.19, 0.93], [0.137, 0.93], [0.136, 1.16], [0.2, 1.165], [0.2, 1.185], [0.13, 1.185], [0.13, 0.912]], span);
  });
  const gone = (d: V3) => {
    const a = (Math.atan2(-d[2], d[1]) + TAU) % TAU;
    return a < 0.46 || a > 3.7;
  };
  ringOf(k, [0.93, 0, c], [1, 0, 0], 0.168, 16, 0.009, 0.006, gone);
  for (const a of [0.55, 1.9, 3.25, 4.5, 5.6]) {
    const d: V3 = [0, Math.cos(a), Math.sin(a)];
    const p = add([PUSH.from[0], 0, c], mul(d, 0.1535));
    k.use(FORGED).in(along(p, [1, 0, 0]), () => k.lathe([[0, -0.012], [0.0048, -0.012], [0.0048, -0.0085], [0.0042, -0.0075], [0.0042, 0.0075], [0.0048, 0.0085], [0.0048, 0.012], [0, 0.012]], { cuts: 20 }));
  }
  const [x, y, z] = PUSH.from;
  k.use(SKID).box([x, (BLOW.floor + 0.08 + y - 0.02) / 2, z], [0.05, y - 0.02 - BLOW.floor - 0.08, 0.05]);
  k.use(FORGED).box([x, y - 0.024, z], [0.056, 0.012, 0.05]);
  for (const s of [-1, 1]) k.in([[0, 0, 1], [0, 1, 0], [-1, 0, 0], [x, y, z]], () => k.plate([...arc([0, 0], 0.013, 0, Math.PI, 14), [-0.018, -0.02], [0.018, -0.02]], s * 0.0125 - 0.004, s * 0.0125 + 0.004));
  k.use(GROUND).rod([x - 0.022, y, z], [x + 0.022, y, z], 0.0055, { cuts: 18, ends: true });
}

/** Motor on its stool, coupling guard, and the baseplate and plinth under everything. */
function base(k: Kit, c: number) {
  const { floor } = BLOW;
  k.in(at(-1.12, 0, 0), () => motor(k, 0.255, 0.62));
  k.use(SKID);
  for (const x of [-1.36, -0.88]) k.beam([x, floor + 0.09, 0], [x, floor + 0.33, 0], 0.2, 0.46, [1, 0, 0]);
  k.box([-1.12, floor + 0.345, 0], [0.8, 0.024, 0.58]);
  k.box([-1.12, floor + 0.1, 0], [0.86, 0.02, 0.6]);
  for (const x of [-1.33, -0.91]) for (const z of [-0.21, 0.21]) anchor(k, x + (x < -1.1 ? -0.028 : 0.028), floor + 0.357, z, 0.016);
  for (const z of [-0.42, 0.55]) k.beam([-1.6, floor, z], [1.0, floor, z], 0.16, 0.12);
  for (const x of [-1.55, -0.76, -0.2, 0.22, 0.64, 0.95]) k.beam([x, floor, -0.36], [x, floor, 0.49], 0.14, 0.1);
  k.use(paint(0x31363c, 0.62, 0.2)).box([-0.3, floor + 0.086, 0.065], [2.58, 0.01, 1.05]);
  for (const x of [-1.5, -0.98, -0.48, 0.02, 0.5, 0.9]) for (const z of [-0.42, 0.55]) anchor(k, x, floor - 0.066, z + (z < 0 ? -0.045 : 0.045), 0.014);
  // The guard round the coupling, its near side cut back.
  k.use(P.guard).in(onX(), () => k.lathe([[0.128, -0.565], [0.131, -0.565], [0.131, -0.26], [0.128, -0.26], [0.128, -0.565]], { from: 0.25, to: Math.PI + 0.55, caps: true }));
  for (const x of [-0.55, -0.275]) {
    k.use(P.guard).in(onX(), () => k.lathe([[0.131, x - 0.012], [0.139, x - 0.012], [0.139, x + 0.012], [0.131, x + 0.012]], { from: 0.25, to: Math.PI + 0.55, caps: true }));
    k.box([x, (floor + 0.09 - 0.13) / 2, -0.02], [0.04, -0.13 - floor - 0.09, 0.006]);
  }
  plinth(k, -0.3, floor - 0.075, c * 0.4, 2.86, 0.2, 1.42);
}
export { screw };

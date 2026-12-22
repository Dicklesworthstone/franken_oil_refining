/**
 * K-101, the hydrogen compressor, opened up: two throws on one crankshaft, double-acting cylinders with ring-plate
 * valves, and a sixteen-pole cage motor whose rotor is shrunk onto the same shaft. Crank, rod, bore and stroke are those
 * of `motion/src/compressor.rs`.
 */
import {
  add, along, anchor, arc, at, BABBITT, badge, BORE, bored, BRONZE, CAST, CUT, FORGED, GROUND, gusset, IRON, mul, nut, onX, onZ, plinth, ringOf, screw, SEAL, SKID, TAU, TURNED, unit,
  type Frame, type Kit, type P2, type V3,
} from "./bits";
import { cross, paint } from "./kit";
import type { Machine } from "./machines";
import { flange, P, studs } from "./parts";

export const COMP = {
  crank: 0.125, rod: 0.62, bore: 0.12, pistonRod: 0.035,
  /** Offset of the two throws along the shaft, and of a piston from its wrist pin. */
  throw: 0.16, piston: 0.86, half: 0.055,
  /** Inner faces of the cylinder heads, and where the valves sit along the bore. */
  inner: 1.285, outer: 1.675, valves: [1.625, 1.335],
  floor: -1.12,
  /** Valve plates lift 2.5 mm. */
  lift: 0.0025,
};
/** Seat and guard rings of a valve [m], the plate's thickness, and the height at which the lower of the two ends. */
export const VALVE = {
  seat: [[0, 0.012], [0.024, 0.036], [0.048, 0.071]],
  guard: [[0, 0.02], [0.03, 0.042], [0.055, 0.071]],
  thick: 0.002,
  plate: 0.156,
} as const;
/** What a cutaway keeps: from just past the top, down the far side, to just under the near side. */
const KEEP: [number, number] = [0.12, 4.42];
const flip = ([a, b]: [number, number]): [number, number] => [Math.PI - b, Math.PI - a];
/** The side of throw `s`: the second cylinder is the first turned half round about the crank. */
const side = (s: 1 | -1): Frame => (s > 0 ? [[1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 0, COMP.throw]] : [[-1, 0, 0], [0, -1, 0], [0, 0, 1], [0, 0, -COMP.throw]]);

const MOTOR = { z: -1.38, bore: 0.4, rotor: 0.396, core: 0.2, slots: 72 };
const LAMINATED = paint(0x5f6063, 0.42, 0.85, { finish: "turned" });
const TAPED = paint(0x8a3b1e, 0.6, 0.05);
const COPPER = paint(0xb4693f, 0.32, 0.92, { finish: "turned" });
/** Vessels and their piping leave the shop in grey enamel. */
const ENAMEL = paint(0xaeb4b6, 0.42, 0.04);
const RODDED = paint(0xd8dbdf, 0.12, 0.98, { finish: "turned" });

/** A tapped hole in a machined face at `p` that looks along `d`. */
const hole = (k: Kit, p: V3, d: V3, r: number) => k.use(P.black).in(along(p, d), () => k.lathe([[r, 0], [0, 0.0004]], { cuts: 14 }));
/** The end of a pipe that runs on in the plant: sawn through, its wall painted. `r` is the pipe's outside radius. */
function sawn(k: Kit, p: V3, d: V3, r: number, long: number) {
  k.in(along(p, d), () => {
    k.use(ENAMEL).lathe([[r, 0], [r, long]]);
    k.use(CUT).lathe([[r, long], [r * 0.84, long]]);
    k.use(P.dark).lathe([[r * 0.84, long], [r * 0.84, 0], [0, 0]]);
  });
}

function throwOf(k: Kit, s: 1 | -1) {
  // The second cylinder is the first turned half round about the crank, so up is down in its frame.
  const [from, to] = s > 0 ? KEEP : flip(KEEP);
  const cut = { from, to, caps: true, cut: CUT };
  const back = { from: from + 0.05, to: to - 0.05, caps: true, cut: CUT };
  const stays = ([, y, z]: V3) => {
    const a = (Math.atan2(-z, y) - from + 2 * TAU) % TAU;
    return a > 0.07 && a < to - from - 0.07;
  };
  k.in(side(s), () => {
    k.in(onX(), () => {
      // Crosshead guide, with its bored slipper ways, and the distance piece that keeps oil and gas apart.
      k.use(CAST).lathe([[0.125, 0.374], [0.27, 0.374], [0.27, 0.402], [0.18, 0.41], [0.152, 0.426], [0.145, 0.45], [0.145, 0.85], [0.152, 0.866], [0.2, 0.876], [0.2, 0.905], [0.125, 0.905], [0.125, 0.374]], cut);
      k.use(BORE).lathe([[0.125, 0.905], [0.1165, 0.905], [0.1165, 0.38], [0.125, 0.374]], cut);
      k.use(CAST).lathe([[0.06, 0.905], [0.2, 0.905], [0.2, 0.928], [0.165, 0.936], [0.15, 0.952], [0.15, 1.1], [0.165, 1.12], [0.215, 1.13], [0.215, 1.16], [0.135, 1.16], [0.135, 0.945], [0.06, 0.945], [0.06, 0.905]], cut);
      // Oil wiper packing, then the pressure packing in its cups.
      k.use(P.brass).lathe([[0.0355, 0.9], [0.06, 0.9], [0.06, 0.95], [0.0355, 0.95], [0.0355, 0.9]], back);
      k.use(P.steel).lathe([[0.036, 1.13], [0.075, 1.13], [0.075, 1.16], [0.119, 1.16], [0.119, COMP.inner], [0.036, COMP.inner], [0.036, 1.13]], cut);
      for (let i = 0; i < 5; i++) {
        k.use(BRONZE).lathe([[0.0352, 1.15 + i * 0.025], [0.055, 1.15 + i * 0.025], [0.055, 1.156 + i * 0.025], [0.0352, 1.156 + i * 0.025], [0.0352, 1.15 + i * 0.025]], back);
        k.use(SEAL).lathe([[0.0352, 1.157 + i * 0.025], [0.055, 1.157 + i * 0.025], [0.055, 1.164 + i * 0.025], [0.0352, 1.164 + i * 0.025], [0.0352, 1.157 + i * 0.025]], back);
      }
      // Liner, water jacket and barrel. The gap between them is the jacket water.
      k.use(BORE).lathe([[COMP.bore + 0.0004, 1.17], [0.136, 1.17], [0.136, 1.79], [COMP.bore + 0.0004, 1.79], [COMP.bore + 0.0004, 1.17]], cut);
      k.use(IRON).lathe([
        [0.136, 1.162], [0.24, 1.162], [0.24, 1.192], [0.222, 1.2], [0.213, 1.216],
        ...[1.33, 1.48, 1.63].flatMap((x): P2[] => [[0.213, x - 0.016], [0.224, x - 0.009], [0.224, x + 0.009], [0.213, x + 0.016]]),
        [0.213, 1.744], [0.222, 1.76], [0.24, 1.768], [0.24, 1.8], [0.136, 1.8], [0.136, 1.77], [0.185, 1.74], [0.185, 1.22], [0.136, 1.19], [0.136, 1.162],
      ], cut);
      // Outer head, with its turned joint.
      k.lathe([[0, COMP.outer], [0.119, COMP.outer], [0.119, 1.8], [0.24, 1.8], [0.24, 1.836], [0.172, 1.843], [0.156, 1.856], [0.15, 1.874], [0.07, 1.878], [0.066, 1.892], [0, 1.892]], cut);
      k.use(SEAL).lathe([[0.137, 1.7985], [0.2405, 1.7985], [0.2405, 1.8015], [0.137, 1.8015]], cut);
    });
    ringOf(k, [1.836, 0, 0], [1, 0, 0], 0.215, 16, 0.015, 0.012, (d) => !stays(d));
    ringOf(k, [1.768 - 0.001, 0, 0], [-1, 0, 0], 0.2275, 16, 0.0085, 0.004, (d) => !stays(d));
    ringOf(k, [0.402, 0, 0], [1, 0, 0], 0.247, 14, 0.015, 0.01, (d) => !stays(d));
    ringOf(k, [1.13, 0, 0], [-1, 0, 0], 0.193, 12, 0.012, 0.008, (d) => !stays(d));
    ringOf(k, [0.876, 0, 0], [-1, 0, 0], 0.179, 12, 0.011, 0.008, (d) => !stays(d));
    // Ribs run along the guide between its two flanges.
    for (let i = 0; i < 8; i++) {
      const a = (i / 8) * TAU + 0.2;
      const d: V3 = [0, Math.cos(a), -Math.sin(a)];
      if (!stays(d)) continue;
      k.use(CAST);
      gusset(k, add([0.4, 0, 0], mul(d, 0.142)), [1, 0, 0], d, 0.2, 0.105, 0.012);
      gusset(k, add([0.878, 0, 0], mul(d, 0.142)), [-1, 0, 0], d, 0.13, 0.052, 0.012);
    }
    valves(k, s);
  });
  bottles(k, s);
}
/** Valve pockets: suction above, discharge below, one of each for either end of the cylinder. */
function valves(k: Kit, s: 1 | -1) {
  for (const x of COMP.valves) for (const kind of [1, -1]) {
    const out: V3 = [0, kind * s, 0];
    const f = along([x, 0, 0], out, [1, 0, 0]);
    // Half of each pocket is sawn off with the rest of the near side.
    const near = Math.atan2(f[2][2], f[0][2]);
    const half = { from: near + Math.PI / 2 + 0.05, to: near + (3 * Math.PI) / 2 - 0.05, caps: true, cut: CUT };
    k.in(f, () => {
      k.use(IRON).lathe([[0.072, 0.19], [0.122, 0.19], [0.104, 0.215], [0.1, 0.24], [0.1, 0.295], [0.125, 0.303], [0.125, 0.325], [0.072, 0.325], [0.072, 0.19]], half);
      // Seat with its ring slots, the guard that stops the plate, and the cage that holds both down. A suction
      // valve opens into the cylinder and a discharge valve out of it, so the two are stacked the other way up.
      const suction = kind > 0;
      const { seat, guard, thick, plate } = VALVE;
      const top = plate + thick + COMP.lift;
      const ports = (rings: readonly (readonly [number, number])[], low: number, high: number) => {
        for (const [a, b] of rings) k.lathe([[a, low], [b, low], [b, high], [a, high], [a, low]], half);
        for (const a of [near + 1.75, near + Math.PI, near + 4.53]) k.box([Math.cos(a) * 0.035, (low + high) / 2, Math.sin(a) * 0.035], [0.066, (high - low) * 0.7, 0.006], -a);
      };
      k.use(suction ? TURNED : BORE);
      ports(suction ? guard : seat, 0.137, plate);
      k.use(suction ? BORE : TURNED);
      ports(suction ? seat : guard, top, 0.181);
      k.use(P.galvanised).lathe([[0.058, 0.181], [0.071, 0.181], [0.071, 0.325], [0.058, 0.325], [0.058, 0.181]], half);
      k.use(IRON).lathe([[0, 0.325], [0.125, 0.325], [0.125, 0.349], [0.075, 0.354], [0.05, 0.366], [0.022, 0.368], [0.022, 0.39], [0, 0.39]], half);
      // The set screw that bears on the cage, and the springs that close the plate.
      k.use(P.bolt).lathe([[0.012, 0.39], [0.012, 0.415], [0, 0.418]], { cuts: 6 });
      for (const a of [near + 2.2, near + 2.9, near + 3.4, near + 4.1]) {
        const [cx, cz] = [Math.cos(a) * 0.0485, Math.sin(a) * 0.0485];
        const [low, high] = suction ? [plate - 0.013, plate + COMP.lift] : [plate + thick, top + 0.013];
        k.use(P.bright).pipe(Array.from({ length: 61 }, (_, i): V3 => [cx + Math.cos(i * 0.62) * 0.0042, low + (i / 60) * (high - low), cz + Math.sin(i * 0.62) * 0.0042]), 0.0009, { cuts: 6, bend: 0.0001 });
      }
    });
    ringOf(k, add([x, 0, 0], mul(out, 0.3495)), out, 0.107, 8, 0.0105, 0.012, (d) => d[2] > -0.05);
  }
}
/** Gas nozzles between a cylinder's valves with a pulsation bottle on each, and what carries them down to the skid. */
function bottles(k: Kit, s: 1 | -1) {
  const { floor } = COMP;
  k.in(side(s), () => {
    for (const kind of [1, -1]) {
      const up = kind * s;
      k.use(IRON).rod([1.48, up * 0.2, 0], [1.48, up * 0.46, 0], 0.058);
      flange(k, [1.48, up * 0.47, 0], [0, up, 0], 0.055);
      k.use(ENAMEL).rod([1.48, up * 0.49, 0], [1.48, up * 0.58, 0], 0.055);
      const head = Array.from({ length: 11 }, (_, i): P2 => [Math.sin((i / 10) * (Math.PI / 2)) * 0.16, 1.165 - Math.cos((i / 10) * (Math.PI / 2)) * 0.08]);
      k.in(onX([0, up * 0.72, 0]), () => {
        k.lathe([...head, ...[...head].reverse().map(([r, x]): P2 => [r, 2.96 - x])]);
        // Weld beads round the heads, and the reinforcing pad under the nozzle.
        for (const x of [1.165, 1.795]) k.use(P.steel).lathe([[0.16, x - 0.007], [0.1635, x], [0.16, x + 0.007]]);
      });
      k.use(P.steel).in(along([1.48, up * 0.57, 0], [0, up, 0]), () => k.lathe([[0.055, -0.02], [0.064, -0.008], [0.1, 0.012], [0.1, 0.03]]));
      // Gas comes in from above and leaves sideways, clear of the floor.
      const way: V3 = kind > 0 ? [0, up, 0] : [0, 0, 1];
      const mouth = (d: number) => add([1.24, up * 0.72, 0], mul(way, d));
      k.use(ENAMEL).rod(mouth(0.14), mouth(0.26), 0.045);
      k.use(P.steel).in(along(mouth(0.158), way), () => k.lathe([[0.054, -0.012], [0.045, 0.004]]));
      flange(k, mouth(0.29), way, 0.045);
      sawn(k, mouth(0.3), way, 0.045, 0.13);
      // A drain on the bottom of each bottle, with its valve.
      if (kind < 0) k.use(P.steel).rod([1.72, up * 0.88, 0], [1.72, up * 0.93, 0], 0.013, { ends: true });
      badge(k, [1.6, up * 0.72, 0.162], [0, 0, 1], [0, s, 0], 0.09, 0.055);
    }
    // Jacket water in below and out on top, behind the valves.
    for (const up of [1, -1]) {
      k.use(P.copper).pipe([[1.24, up * 0.2, -0.06], [1.24, up * 0.3, -0.06], [1.24, up * 0.3, -0.26]], 0.014, { cuts: 14, ends: true });
      k.use(P.brass).in(along([1.24, up * 0.21, -0.06], [0, up, 0]), () => k.lathe([[0.024, 0], [0.024, 0.016], [0.014, 0.018]], { cuts: 6 }));
    }
  });
  // The distance piece stands on a cradle, and the lower bottle on two.
  const cradle = (x: number, y: number, z: number, r: number, foot: number, top: number, wide: number) => {
    k.in([[0, 0, -1], [0, 1, 0], [1, 0, 0], [x, 0, z]], () => {
      const seat = arc([0, y], r, -Math.PI / 2 + wide, -Math.PI / 2 - wide, 18);
      k.use(SKID).plate([[-foot, floor + 0.05], [foot, floor + 0.05], [top, floor + 0.13], [seat[0]![0] + 0.012, seat[0]![1]], ...seat, [seat.at(-1)![0] - 0.012, seat.at(-1)![1]], [-top, floor + 0.13]], -0.008, 0.008);
    });
  };
  const x = s * 0.985;
  const z = s * COMP.throw;
  for (const dx of [-0.045, 0.045]) cradle(x + dx, 0, z, 0.152, 0.2, 0.135, 0.85);
  k.use(SKID).box([x, (floor - 0.12) / 2, z], [0.09, -0.15 - floor - 0.05, 0.014]);
  k.box([x, floor + 0.04, z], [0.22, 0.024, 0.46]);
  for (const dx of [-0.075, 0.075]) for (const dz of [-0.19, 0.19]) anchor(k, x + dx, floor + 0.052, z + dz, 0.016);
  for (const bx of [1.3, 1.66]) {
    cradle(s * bx, -0.72, z, 0.162, 0.17, 0.12, 0.95);
    k.use(SKID).box([s * bx, floor + 0.04, z], [0.12, 0.024, 0.4]);
    for (const dz of [-0.165, 0.165]) anchor(k, s * bx, floor + 0.052, z + dz, 0.013);
    // The strap over the bottle.
    k.use(P.galvanised).in(onX([s * bx, -0.72, z]), () => k.lathe([[0.16, -0.02], [0.1635, -0.02], [0.1635, 0.02], [0.16, 0.02]], { from: -2.05, to: 2.05, caps: true }));
  }
}

/** The motor's stator, with one quarter sawn away so that the cage turning in it can be seen. */
function stator(k: Kit, open: boolean) {
  const { z, bore: hollow, core, slots } = MOTOR;
  const { floor } = COMP;
  const span = open ? { from: 1.28, to: TAU + 0.02, caps: true, cut: CUT } : {};
  const gone = (a: number) => open && (((a % TAU) + TAU) % TAU) > 0.02 && (((a % TAU) + TAU) % TAU) < 1.28;
  k.in(onZ([0, 0, z]), () => {
    k.use(P.motor).lathe([[0.578, -0.36], [0.6, -0.36], ...[-0.24, -0.08, 0.08, 0.24].flatMap((x): P2[] => [[0.6, x - 0.012], [0.624, x - 0.008], [0.624, x + 0.008], [0.6, x + 0.012]]), [0.6, 0.36], [0.578, 0.36], [0.578, -0.36]], span);
    // End shields, dished out to their bearings; the one at the far end carries the shaft.
    k.lathe([[0.1, 0.36], [0.6, 0.36], [0.6, 0.378], [0.53, 0.384], [0.42, 0.392], [0.2, 0.43], [0.13, 0.436], [0.1, 0.436], [0.1, 0.36]].map(([r, x]): P2 => [r!, x!]), span);
    k.lathe([[0, -0.47], [0.13, -0.47], [0.14, -0.44], [0.2, -0.43], [0.42, -0.392], [0.6, -0.378], [0.6, -0.36], [0, -0.36]]);
    k.use(LAMINATED).lathe([[hollow, -core], [0.552, -core], [0.552, core], [hollow, core], [hollow, -core]], open ? { ...span, cut: LAMINATED } : {});
    for (const x of [-0.15, 0, 0.15]) k.use(P.motor).lathe([[0.55, x - 0.008], [0.58, x - 0.008], [0.58, x + 0.008], [0.55, x + 0.008]], span);
    k.use(P.brass).lathe([[0.0755, 0.43], [0.1, 0.43], [0.1, 0.462], [0.0755, 0.462]]);
  });
  if (open) {
    // The winding: a slot wedge down the bore for every slot, and a diamond coil that leaves it and enters the fifth one on.
    for (let i = 0; i < slots; i++) {
      const a = (i / slots) * TAU;
      const spot = (r: number, b: number, x: number): V3 => [Math.cos(b) * r, Math.sin(b) * r, z + x];
      if (!gone(a)) k.use(P.dark).in([[Math.cos(a), Math.sin(a), 0], [-Math.sin(a), Math.cos(a), 0], [0, 0, 1], spot(hollow + 0.0012, a, 0)], () => k.box([0, 0, 0], [0.004, 0.0075, 2 * core + 0.012]));
      const b = a + (5 / slots) * TAU;
      if (gone(a - 0.03) || gone(b + 0.03) || gone((a + b) / 2)) continue;
      for (const s of [1, -1]) {
        const line = Array.from({ length: 13 }, (_, j): V3 => {
          const t = j / 12;
          const out = Math.sin(Math.PI * t) ** 0.62;
          const r = 0.442 + 0.026 * (0.5 - 0.5 * Math.cos(Math.PI * t)) * 2;
          return spot(r, a + (b - a) * (t < 0.08 ? 0 : t > 0.92 ? 1 : (t - 0.08) / 0.84), s * (core + 0.008 + out * 0.088));
        });
        k.use(TAPED).sweep([spot(0.442, a, s * (core - 0.005)), ...line, spot(0.494, b, s * (core - 0.005))], [[-0.01, -0.0062], [0.01, -0.0062], [0.01, 0.0062], [-0.01, 0.0062]], { smooth: false, up: [Math.cos(a), Math.sin(a), 0] });
      }
    }
    for (const s of [1, -1]) k.use(P.cable).hoop([0, 0, z + s * (core + 0.075)], 0.51, 0.009, { axis: [0, 0, 1], round: 8, from: 0, to: TAU });
    ringOf(k, [0, 0, z + 0.379], [0, 0, 1], 0.578, 20, 0.0105, 0.004, (d) => gone(Math.atan2(d[1], d[0])));
  }
  // Air in through louvres in the lower half, feet, and the box where the cables arrive.
  k.use(P.dark);
  for (const s of [-1, 1]) for (let i = 0; i < 7; i++) {
    const a = -0.32 - i * 0.075;
    const d: V3 = [Math.cos(a) * s, Math.sin(a), 0];
    k.in(along([d[0] * 0.6015, d[1] * 0.6015, z], d, [0, 0, 1]), () => k.box([0, 0, 0], [0.13, 0.004, 0.018]));
  }
  k.use(P.motor);
  for (const s of [-1, 1]) {
    k.box([s * 0.46, -0.52, z], [0.12, 0.36, 0.62]);
    k.box([s * 0.52, -0.75, z], [0.3, 0.045, 0.74]);
    for (const dz of [-0.28, 0, 0.28]) {
      k.use(P.motor);
      gusset(k, [s * 0.52, -0.728, z + dz], [s, 0, 0], [0, 1, 0], 0.12, 0.24, 0.018);
      if (dz) anchor(k, s * 0.6, -0.728, z + dz * 0.75, 0.022);
    }
  }
  k.use(P.motor).box([-0.74, 0.08, z], [0.28, 0.4, 0.42]);
  k.box([-0.885, 0.08, z], [0.016, 0.43, 0.45]);
  for (const y of [-0.1, 0.26]) for (const dz of [-0.19, 0.19]) nut(k, [-0.893, y, z + dz], [-1, 0, 0], 0.009);
  k.use(P.galvanised).pipe([[-0.76, -0.12, z], [-0.76, floor + 0.3, z], [-0.76, floor + 0.12, z - 0.24]], 0.034, { cuts: 18 });
  k.use(P.steel).hoop([0, 0.655, z], 0.036, 0.011, { axis: [0, 0, 1], round: 10 });
  for (const x of [-0.42, 0.42]) k.use(SKID).beam([x, floor + 0.12, z - 0.5], [x, floor + 0.12, 0.44], 0.24, 0.18);
  for (const x of [-0.52, 0.52]) k.use(SKID).beam([x, floor + 0.295, z - 0.36], [x, floor + 0.295, z + 0.36], 0.11, 0.16);
}
/** Skid and foundation. */
function bed(k: Kit) {
  const { floor } = COMP;
  k.use(SKID);
  for (const z of [-0.36, 0.36]) k.beam([-1.95, floor + 0.12, z], [1.95, floor + 0.12, z], 0.24, 0.16);
  k.box([0, floor + 0.655, 0], [0.92, 0.036, 1.04]);
  k.box([0, floor + 0.25, 0], [0.96, 0.024, 1.08]);
  for (const x of [-0.36, 0.36]) {
    k.box([x, floor + 0.45, 0], [0.02, 0.38, 0.86]);
    for (const z of [-0.3, 0, 0.3]) gusset(k, [x + Math.sign(x) * 0.01, floor + 0.262, z], [Math.sign(x), 0, 0], [0, 1, 0], 0.09, 0.37, 0.014);
  }
  for (const z of [-0.42, 0.42]) k.box([0, floor + 0.45, z], [0.72, 0.38, 0.02]);
  for (const x of [-0.16, 0.16]) for (const s of [-1, 1]) gusset(k, [x, floor + 0.262, s * 0.43], [0, 0, s], [0, 1, 0], 0.08, 0.37, 0.014);
  for (const x of [-0.43, 0.43]) for (const z of [-0.46, -0.16, 0.16, 0.46]) anchor(k, x, floor + 0.262, z, 0.02);
  for (const x of [-1.8, -1.12, -0.62, 0.62, 1.12, 1.8]) k.use(SKID).beam([x, floor + 0.12, -0.36], [x, floor + 0.12, 0.36], 0.2, 0.12);
  for (const s of [-1, 1]) k.use(SKID).box([s * 1.45, floor + 0.034, s * COMP.throw], [1.2, 0.012, 0.6]);
  for (const x of [-1.9, -1.0, 1.0, 1.9]) for (const s of [-1, 1]) anchor(k, x, floor + 0.012, s * 0.4 + s * 0.0, 0.018);
  plinth(k, 0, floor + 0.0, -0.62, 4.3, 0.2, 2.9);
}

/** The same machine with its covers on, as it stands in the yard: what a cutaway takes away is back in place. */
export function running(k: Kit) {
  // Crankcase, its top cover, a door before each throw, and the guard over the flywheel.
  k.use(CAST).box([0, -0.07, 0], [0.745, 0.73, 0.94]);
  k.box([0, 0.315, 0], [0.7, 0.045, 0.88]);
  for (const x of [-0.17, 0.17]) {
    k.box([x, -0.06, 0.478], [0.29, 0.44, 0.02]);
    for (const dx of [-0.12, 0.12]) for (const y of [-0.24, -0.06, 0.12]) k.use(P.bolt).rod([x + dx, y, 0.488], [x + dx, y, 0.505], 0.014, { cuts: 6, ends: true });
    k.use(CAST);
  }
  k.use(P.guard).in(onZ([0, 0, -0.68]), () => k.lathe([[0, 0.16], [0.44, 0.16], [0.46, 0.14], [0.46, -0.14], [0.44, -0.16], [0, -0.16]]));
  for (const s of [1, -1] as const) {
    k.in(side(s), () => {
      k.in(onX(), () => {
        k.use(CAST).lathe([[0, 0.374], [0.27, 0.374], [0.27, 0.402], [0.16, 0.41], [0.145, 0.44], [0.145, 0.86], [0.2, 0.875], [0.2, 0.93], [0.15, 0.94], [0.15, 1.115], [0.215, 1.13], [0.215, 1.162]]);
        k.use(P.grey).lathe([[0.215, 1.162], [0.24, 1.162], [0.24, 1.2], [0.215, 1.215], [0.215, 1.745], [0.24, 1.76], [0.24, 1.838], [0.16, 1.845], [0.15, 1.87], [0, 1.87]]);
      });
      studs(k, [1.838, 0, 0], [1, 0, 0], 0.222, 16, 0.013, 0.032);
      for (const x of COMP.valves) for (const v of [1, -1]) {
        k.use(P.grey).in(along([x, 0, 0], [0, v, 0], [1, 0, 0]), () => k.lathe([[0.1, 0.19], [0.1, 0.325], [0.125, 0.325], [0.125, 0.352], [0, 0.352]]));
        studs(k, [x, v * 0.352, 0], [0, v, 0], 0.113, 8, 0.009, 0.02);
      }
    });
    bottles(k, s);
  }
  stator(k, false);
  bed(k);
}

/** The crankcase with its cover and doors off: one iron casting, its joint faces machined and drilled. */
function crankcase(k: Kit) {
  const [w, d, low, top] = [0.36, 0.47, -0.4, 0.29];
  k.use(CAST).box([0, -0.4, 0], [0.82, 0.07, 1.0]);
  // Each end wall is a plate round the opening for its crosshead.
  for (const s of [-1, 1] as const) {
    const z = s * COMP.throw;
    const edge: P2[] = [];
    const corners: P2[] = [[-d - z, low], [d - z, low], [d - z, top], [-d - z, top]];
    corners.forEach((p, i) => {
      const q = corners[(i + 1) % 4]!;
      for (let j = 0; j < 14; j++) edge.push([p[0] + ((q[0] - p[0]) * j) / 14, p[1] + ((q[1] - p[1]) * j) / 14]);
    });
    k.use(CAST).in([[0, 0, 1], [0, 1, 0], [-1, 0, 0], [s * (w - 0.011), 0, z]], () => bored(k, edge, 0.132, -0.0245, 0.0245));
    for (const c of [-0.42, 0.42]) gusset(k, [s * (w + 0.0), -0.365, c], [s, 0, 0], [0, 1, 0], 0.05, 0.42, 0.026);
  }
  k.box([0, -0.055, -d + 0.02], [2 * w - 0.03, 0.69, 0.04]);
  k.box([0, -0.27, d - 0.02], [2 * w - 0.03, 0.26, 0.04]);
  for (const x of [-0.24, 0, 0.24]) k.box([x, -0.06, -d - 0.012], [0.022, 0.6, 0.03]);
  // Joint faces: a flange round the top for the cover, and one round the front for the doors.
  const strip = (centre: V3, size: V3, face: V3) => {
    k.use(CAST).box(centre, size);
    k.use(BORE).box(add(centre, [face[0] * (size[0] / 2 + 0.0003), face[1] * (size[1] / 2 + 0.0003), face[2] * (size[2] / 2 + 0.0003)]), [face[0] ? 0.001 : size[0] - 0.006, face[1] ? 0.001 : size[1] - 0.006, face[2] ? 0.001 : size[2] - 0.006]);
  };
  for (const s of [-1, 1]) strip([s * (w + 0.004), top - 0.004, 0], [0.074, 0.024, 2 * d + 0.03], [0, 1, 0]);
  strip([0, top - 0.004, -d + 0.008], [2 * w - 0.066, 0.024, 0.066], [0, 1, 0]);
  strip([0, -0.13, d - 0.004], [2 * w - 0.03, 0.05, 0.03], [0, 0, 1]);
  for (const s of [-1, 1]) for (let i = 0; i < 7; i++) hole(k, [s * (w + 0.012), top + 0.0094, -0.42 + i * 0.14], [0, 1, 0], 0.0088);
  for (let i = 0; i < 5; i++) hole(k, [-0.26 + i * 0.13, top + 0.0094, -d + 0.0], [0, 1, 0], 0.0088);
  for (let i = 0; i < 6; i++) hole(k, [-0.3 + i * 0.12, -0.13, d + 0.0116], [0, 0, 1], 0.007);
  for (const [z, b] of [[0.35, 0.1], [0, 0.07], [-0.35, 0.1]] as const) {
    // Main bearing: pedestal, shells and a cap drawn down by four studs, with a tie bar over it from wall to wall.
    k.use(CAST).plate([[-0.31, -0.37], [0.31, -0.37], [0.19, -0.2], [0.155, -0.06], [0.155, -0.004], ...arc([0, 0], 0.0885, 0, -Math.PI, 28), [-0.155, -0.004], [-0.155, -0.06], [-0.19, -0.2]], z - b / 2, z + b / 2);
    k.use(IRON).plate([[0.155, 0.004], [0.155, 0.052], [0.098, 0.06], ...arc([0, 0], 0.132, 0.62, Math.PI - 0.62, 18), [-0.098, 0.06], [-0.155, 0.052], [-0.155, 0.004], ...arc([0, 0], 0.0885, Math.PI, 0, 28)], z - b / 2, z + b / 2);
    k.use(BABBITT).in(onZ([0, 0, z]), () => k.lathe([[0.0755, -b / 2 - 0.004], [0.088, -b / 2 - 0.004], [0.088, b / 2 + 0.004], [0.0755, b / 2 + 0.004], [0.0755, -b / 2 - 0.004]], { cuts: 72 }));
    for (const x of [-0.125, 0.125]) for (const dz of b > 0.08 ? [-0.026, 0.026] : [0]) nut(k, [x, 0.055, z + dz], [0, 1, 0], 0.0145, 0.02);
    k.use(P.brass).in(at(0, 0.131, z), () => k.lathe([[0.011, 0], [0.011, 0.012], [0.006, 0.014]], { cuts: 6 }));
    k.use(FORGED).rod([-w + 0.012, 0.262, z], [w - 0.012, 0.262, z], 0.0135, { cuts: 24 });
    for (const s of [-1, 1]) nut(k, [s * (w - 0.036), 0.262, z], [-s, 0, 0], 0.0145);
  }
  // Seal where the shaft leaves for the motor.
  k.use(TURNED).in(onZ([0, 0, -d - 0.004]), () => k.lathe([[0.076, -0.03], [0.12, -0.03], [0.12, 0], [0.076, 0]]));
  ringOf(k, [0, 0, -d - 0.034], [0, 0, -1], 0.104, 8, 0.009);
  // Oil lies in the sump.
  k.use(paint(0x6b430e, 0.05, 0)).box([0, -0.352, 0], [2 * w - 0.07, 0.003, 2 * d - 0.08]);
  badge(k, [0.0, -0.27, d + 0.0005], [0, 0, 1], [0, 1, 0], 0.15, 0.08);
}

export const compressor: Machine = {
  still(k) {
    crankcase(k);
    throwOf(k, 1);
    throwOf(k, -1);
    stator(k, true);
    bed(k);
    // Forced lubrication: header along the back wall with a drop to each bearing.
    k.use(P.copper).pipe([[-0.3, -0.35, -0.41], [-0.3, 0.225, -0.41], [0.29, 0.225, -0.41], [0.29, 0.225, 0.35]], 0.0085, { cuts: 14, bend: 0.03 });
    for (const z of [-0.35, 0, 0.35]) k.pipe([[0.29, 0.225, z], [0, 0.225, z], [0, 0.14, z]], 0.0055, { cuts: 12, bend: 0.03 });
    for (const z of [-0.35, 0, 0.35]) k.use(P.brass).in(along([0.29, 0.225, z], [-1, 0, 0]), () => k.lathe([[0.013, -0.012], [0.013, 0.014], [0.0055, 0.018]], { cuts: 6 }));
  },
  parts: {
    /** Turns about z. The throw of cylinder 0 points to +x. */
    crank(k) {
      const web = (s: 1 | -1, z: number, w: number) => {
        const c: P2 = [s * COMP.crank, 0];
        const a = s > 0 ? 0 : Math.PI;
        // Counterweight behind the journal, tapering to the pin's boss.
        k.use(FORGED).plate([...arc(c, 0.093, a - Math.PI / 2, a + Math.PI / 2, 24), ...arc([0, 0], 0.232, a + Math.PI - 1.02, a + Math.PI + 1.02, 40)], z - w / 2, z + w / 2, true);
      };
      for (const s of [1, -1] as const) {
        const z = s * COMP.throw;
        web(s, z + 0.091, 0.05);
        web(s, z - 0.091, 0.05);
        k.use(GROUND).in(onZ([s * COMP.crank, 0, z]), () => k.lathe([[0.072, -0.066], [0.0655, -0.063], [0.0645, -0.058], [0.0645, 0.058], [0.0655, 0.063], [0.072, 0.066]], { cuts: 72 }));
        // The oil drilling comes out at the pin's plugged end.
        k.use(P.brass).in(along([s * COMP.crank, 0, z + 0.116], [0, 0, 1]), () => k.lathe([[0.016, 0], [0.016, 0.004], [0, 0.004]], { cuts: 6 }));
      }
      k.use(GROUND).in(onZ(), () => {
        k.lathe([[0.075, 0.27], [0.075, 0.43], [0.066, 0.44], [0.012, 0.44]], { cuts: 72 });
        k.lathe([[0.075, -0.05], [0.075, 0.05]], { cuts: 72 });
        k.lathe([[0.075, -0.97], [0.075, -0.27]], { cuts: 72 });
      });
      k.use(P.black).in(onZ(), () => k.lathe([[0.012, 0.44], [0, 0.4395]], { cuts: 24 }));
      // Flywheel, bolted to its hub, with holes round the rim to bar it over by hand.
      const f = -0.66;
      k.use(TURNED).in(onZ([0, 0, f]), () => {
        k.lathe([[0.075, -0.09], [0.13, -0.09], [0.142, -0.08], [0.142, -0.035], [0.16, -0.024], [0.29, -0.02], [0.305, -0.03], [0.31, -0.07], [0.398, -0.07], [0.405, -0.063], [0.405, 0.063], [0.398, 0.07], [0.31, 0.07], [0.305, 0.03], [0.29, 0.02], [0.16, 0.024], [0.142, 0.035], [0.142, 0.08], [0.13, 0.09], [0.075, 0.09]], { cuts: 150 });
      });
      for (let i = 0; i < 24; i++) {
        const a = (i / 24) * TAU;
        const d: V3 = [Math.cos(a), Math.sin(a), 0];
        k.use(P.black).in(along(add(mul(d, 0.4052), [0, 0, f]), d, [0, 0, 1]), () => k.lathe([[0.017, 0], [0, 0.0005]], { cuts: 20 }));
      }
      for (let i = 0; i < 6; i++) {
        const a = ((i + 0.5) / 6) * TAU;
        for (const s of [-1, 1]) {
          k.use(P.black).in(along([Math.cos(a) * 0.224, Math.sin(a) * 0.224, f + s * 0.0225], [0, 0, s]), () => k.lathe([[0.036, 0], [0, 0.0003]], { cuts: 32 }));
          k.use(BORE).in(along([Math.cos(a) * 0.224, Math.sin(a) * 0.224, f + s * 0.0225], [0, 0, s]), () => k.lathe([[0.0395, 0], [0.036, 0.0005]], { cuts: 32 }));
        }
      }
      ringOf(k, [0, 0, f + 0.09], [0, 0, 1], 0.11, 8, 0.0145);
      // One bright line on the rim, so that the eye can follow a revolution.
      k.use(P.rail).box([0.4055, 0, f], [0.004, 0.026, 0.126]);
      // The motor's rotor: laminations on their spider, the cage's end rings with their fan blades, and its shaft end.
      const { z, rotor, core } = MOTOR;
      k.in(onZ([0, 0, z]), () => {
        k.use(FORGED).lathe([[0.075, 0.41], [0.075, 0.26], [0.12, 0.25], [0.12, -0.25], [0.075, -0.26], [0.075, -0.36]]);
        k.use(LAMINATED).lathe([[0.2, -core], [rotor, -core], [rotor, core], [0.2, core], [0.2, -core]], { cuts: 150 });
        for (const s of [-1, 1]) {
          const face = (r: number, x: number): P2 => [r, s * (core + x)];
          const line = [face(0.318, 0), face(0.318, 0.042), face(0.388, 0.042), face(0.388, 0)];
          k.use(COPPER).lathe(s > 0 ? line.reverse() : line, { cuts: 120 });
        }
      });
      const bars = 58;
      for (let i = 0; i < bars; i++) {
        const a = (i / bars) * TAU;
        const f1: Frame = [[Math.cos(a), Math.sin(a), 0], [-Math.sin(a), Math.cos(a), 0], [0, 0, 1], [Math.cos(a) * rotor, Math.sin(a) * rotor, z]];
        k.use(COPPER).in(f1, () => k.box([-0.0015, 0, 0], [0.004, 0.0055, 2 * core + 0.004]));
        if (i % 4 === 0) for (const s of [-1, 1]) k.use(COPPER).in(f1, () => k.box([-0.043, 0, s * (core + 0.062)], [0.056, 0.005, 0.042]));
      }
      for (let i = 0; i < 8; i++) {
        const a = (i / 8) * TAU;
        k.use(P.motor).in([[Math.cos(a), Math.sin(a), 0], [-Math.sin(a), Math.cos(a), 0], [0, 0, 1], [Math.cos(a) * 0.16, Math.sin(a) * 0.16, z]], () => k.box([0, 0, 0], [0.086, 0.022, 2 * core - 0.02]));
      }
    },
    /** Connecting rod about its big end; the wrist pin is `rod` along +x. */
    rod(k) {
      const L = COMP.rod;
      // Big end in two halves, bolted, over white-metal shells; the small end over its bronze bush.
      const w = 0.05;
      k.use(FORGED).plate([[0.0015, 0.1175], [0.05, 0.112], ...arc([0, 0], 0.118, 1.12, 0.46, 8), [0.135, 0.044], [0.17, 0.036], [0.17, -0.036], [0.135, -0.044], ...arc([0, 0], 0.118, -0.46, -1.12, 8), [0.05, -0.112], [0.0015, -0.1175], [0.0015, -0.0755], ...arc([0, 0], 0.0755, -1.55, 1.55, 36), [0.0015, 0.0755]], -w, w, true);
      k.plate([[-0.0015, 0.0755], ...arc([0, 0], 0.0755, Math.PI - 1.55, Math.PI + 1.55, 36), [-0.0015, -0.0755], [-0.0015, -0.1175], ...arc([0, 0], 0.118, Math.PI + 1.2, Math.PI - 1.2, 24), [-0.0015, 0.1175]], -w, w, true);
      k.use(BABBITT).in(onZ(), () => k.lathe([[0.065, -0.053], [0.0755, -0.053], [0.0755, 0.053], [0.065, 0.053], [0.065, -0.053]], { cuts: 72 }));
      for (const y of [-0.0965, 0.0965]) for (const z of [-0.025, 0.025]) {
        k.use(FORGED).in(along([-0.068, y, z], [1, 0, 0]), () => k.lathe([[0.0185, 0], [0.0185, 0.03], [0.012, 0.034]], { cuts: 24 }));
        k.use(P.bolt).rod([-0.066, y, z], [0.066, y, z], 0.0095, { cuts: 18 });
        nut(k, [-0.068, y, z], [-1, 0, 0], 0.013, 0.006);
        nut(k, [0.052, y, z], [1, 0, 0], 0.013);
      }
      // The shank is an I-section: a thin web between two flanges that run out into both ends.
      const [a, b] = [0.15, L - 0.045];
      k.use(FORGED).plate([[a, -0.034], [b, -0.024], [b, 0.024], [a, 0.034]], -0.009, 0.009);
      for (const s of [-1, 1]) k.plate(s > 0 ? [[a, 0.028], [a + 0.05, 0.027], [b, 0.02], [b, 0.036], [a + 0.05, 0.043], [a, 0.052]] : [[a, -0.052], [a + 0.05, -0.043], [b, -0.036], [b, -0.02], [a + 0.05, -0.027], [a, -0.028]], -0.032, 0.032, true);
      k.in([[1, 0, 0], [0, 1, 0], [0, 0, 1], [L, 0, 0]], () => bored(k, arc([0, 0], 0.066, 0, TAU, 72).slice(0, -1), 0.0455, -0.04, 0.04, true));
      k.use(BRONZE).in(onZ([L, 0, 0]), () => k.lathe([[0.0385, -0.042], [0.0455, -0.042], [0.0455, 0.042], [0.0385, 0.042], [0.0385, -0.042]], { cuts: 72 }));
      // Oil gallery plug, and the forging's number.
      k.use(P.bolt).in(along([a + 0.03, 0, 0.009], [0, 0, 1]), () => k.lathe([[0.01, 0], [0.01, 0.006], [0, 0.006]], { cuts: 6 }));
    },
    /** Crosshead, piston rod and piston, about the wrist pin. */
    crosshead(k) {
      k.in(onX(), () => {
        // Slippers top and bottom run in the guide; the rod's small end works between the cheeks.
        for (const m of [0, Math.PI]) {
          k.use(BABBITT).lathe([[0.108, -0.1], [0.1155, -0.095], [0.1155, 0.095], [0.108, 0.1], [0.108, -0.1]], { from: m - 0.72, to: m + 0.72, caps: true });
          k.use(IRON).lathe([[0.075, -0.092], [0.108, -0.092], [0.108, 0.092], [0.075, 0.092], [0.075, -0.092]], { from: m - 0.66, to: m + 0.66, caps: true });
        }
        k.use(FORGED).lathe([[0, 0.074], [0.086, 0.074], [0.092, 0.086], [0.09, 0.1], [0.066, 0.114], [0.054, 0.13], [0.05, 0.15], [0, 0.15]]);
      });
      for (const z of [-0.061, 0.061]) k.use(FORGED).in([[1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 0, z]], () => bored(k, [...arc([0, 0], 0.062, Math.PI / 2, (3 * Math.PI) / 2, 30), [0.04, -0.068], [0.085, -0.078], [0.085, 0.078], [0.04, 0.068]], 0.0385, -0.016, 0.016, true));
      k.use(GROUND).in(onZ(), () => k.lathe([[0, -0.084], [0.036, -0.084], [0.038, -0.082], [0.038, 0.082], [0.036, 0.084], [0.014, 0.084], [0.014, 0.076], [0, 0.076]], { cuts: 64 }));
      for (const a of [0.8, 2.4, 4, 5.5]) screw(k, [Math.cos(a) * 0.026, Math.sin(a) * 0.026, 0.084], [0, 0, 1], 0.004);
      k.use(P.bolt).in(onX(), () => k.lathe([[0.035, 0.15], [0.058, 0.15], [0.058, 0.186], [0.035, 0.186]], { cuts: 6 }));
      const [a, b] = [COMP.piston - COMP.half, COMP.piston + COMP.half];
      k.use(RODDED).rod([0.15, 0, 0], [a, 0, 0], COMP.pistonRod, { cuts: 64 });
      // Piston: aluminium, two rider bands and three rings in their grooves, held on by its nut.
      const r = COMP.bore - 0.0008;
      const grooves = [a + 0.03, a + 0.049, a + 0.068];
      k.in(onX(), () => {
        const line: P2[] = [[COMP.pistonRod, a], [r - 0.004, a], [r, a + 0.004]];
        for (const g of grooves) line.push([r, g], [r - 0.011, g], [r - 0.011, g + 0.009], [r, g + 0.009]);
        line.push([r, b - 0.004], [r - 0.004, b], [0.062, b], [0.058, b - 0.014], [0, b - 0.014]);
        k.use(paint(0xc9ccd0, 0.3, 0.94, { finish: "turned" })).lathe(line, { cuts: 120 });
        for (const g of grooves) k.use(SEAL).lathe([[r - 0.009, g + 0.0008], [COMP.bore, g + 0.0008], [COMP.bore, g + 0.0082], [r - 0.009, g + 0.0082]], { cuts: 120 });
        for (const g of [a + 0.007, a + 0.083]) k.use(SEAL).lathe([[r, g], [r + 0.0006, g], [r + 0.0006, g + 0.02], [r, g + 0.02]], { cuts: 120 });
        k.use(P.bolt).lathe([[0.046, b - 0.014], [0.046, b - 0.001], [0.042, b], [0.02, b], [0.019, b - 0.004], [0, b - 0.004]], { cuts: 6 });
      });
    },
    /** A valve plate: two thin rings on webs, about the pocket's axis, at rest on its seat. */
    plate(k) {
      for (const [a, b] of [[0.01, 0.026], [0.034, 0.05]] as const) k.use(GROUND).lathe([[a, 0], [b, 0], [b, 0.002], [a, 0.002], [a, 0]], { cuts: 72 });
      for (let i = 0; i < 3; i++) k.box([Math.cos((i / 3) * TAU) * 0.03, 0.001, Math.sin((i / 3) * TAU) * 0.03], [0.012, 0.002, 0.006], -(i / 3) * TAU);
    },
  },
};
export { cross, unit };

/**
 * F-201, the Claus reaction furnace, sawn open along its length: windbox, swirl vanes and acid-gas gun, two courses of
 * brick in a steel shell, the choke ring, and the tube sheet of the boiler behind it. Wherever gas goes, the walls are
 * the ones that `motion/src/flame.rs` solves the flow between.
 */
import { along, anchor, arc, at, badge, BRONZE, CUT, GROUND, IRON, mul, onX, plinth, ringOf, SKID, TAU, TURNED, unit, type Kit, type P2, type V3 } from "./bits";
import { cross, dice, paint, sub } from "./kit";
import type { Machine } from "./machines";
import { flange, P } from "./parts";

const CELL = 0.06875;
const NX = 92;
const FACE = 3;
/** The flame's lattice, and the furnace that it stands in: the burner's face is where x is 0 [m]. */
export const FIRE = {
  nx: NX, across: 34, face: FACE, cell: CELL,
  /** From the burner's face to the tube sheet, the bore, the burner tile, the choke ring, and the gun, its lip and the air's throat. */
  long: (NX - FACE - 1) * CELL, radius: 1.1, tile: [0.683, 0.894, 0.481], choke: [3.919, 4.125, 0.726], gun: [0.286, 0.363, 0.649],
  /**
   * The lining from the bore outward: where dense brick, insulating brick and blanket end [m], and the share of the fall
   * in temperature that each of them takes, from their thickness over 2.2, 0.35 and 0.17 W/m K. The shell is at 500 K.
   */
  lining: [1.308, 1.42, 1.459], falls: [0.15, 0.5, 0.35], shell: 500,
} as const;

const SHELL = paint(0x6c675f, 0.55, 0.25, { finish: "cast" });
const BLANKET = paint(0xb9b1a0, 0.97, 0, { finish: "fired" });
const CASTABLE = paint(0x9c8a74, 0.95, 0, { finish: "fired" });
const CERAMIC = paint(0xc2ab8c, 0.9, 0, { finish: "fired" });
const STAINLESS = paint(0xb0aca6, 0.3, 0.92, { finish: "turned" });
const SCALED = paint(0x6e625a, 0.62, 0.6, { finish: "cast" });

export const furnace: Machine = {
  still(k) {
    const { long: L, gun } = FIRE;
    const keep = { from: 0.02, to: Math.PI + 0.35, caps: true, cut: CUT };
    const far = (d: V3) => d[2] > 0.06 && d[1] > -0.92;
    k.in([[1, 0, 0], [0, 1, 0], [0, 0, 1], [-L / 2, 0, 0]], () => {
      k.in(onX(), () => {
        // Steel shell, a ceramic blanket behind the bricks, and the rain shield on its spacers.
        k.use(SHELL).lathe([[1.46, -0.45], [1.476, -0.45], [1.476, L + 0.06], [1.46, L + 0.06], [1.46, -0.45]], keep);
        for (const x of [0.9, 2.9, 4.9]) k.lathe([[1.476, x], [1.525, x], [1.525, x + 0.014], [1.476, x + 0.014]], keep);
        k.use(BLANKET).lathe([[1.421, -0.02], [1.459, -0.02], [1.459, L + 0.05], [1.421, L + 0.05], [1.421, -0.02]], { ...keep, cut: BLANKET });
        k.use(P.galvanised).lathe([[1.568, 0.45], [1.5715, 0.45], [1.5715, L - 0.25], [1.568, L - 0.25], [1.568, 0.45]], { ...keep, to: Math.PI + 0.02 });
        for (let x = 0.7; x < L - 0.3; x += 0.95) k.use(P.steel).lathe([[1.476, x], [1.568, x], [1.568, x + 0.03], [1.476, x + 0.03], [1.476, x]], { ...keep, to: Math.PI + 0.02 });
        // Laps where the shield's sheets meet, held by screws.
        for (let x = 1.45; x < L - 0.4; x += 0.95) k.use(P.galvanised).lathe([[1.5715, x - 0.03], [1.575, x - 0.028], [1.575, x + 0.028], [1.5715, x + 0.03]], { from: keep.from, to: Math.PI + 0.02 });
        bricks(k, keep);
        burner(k, keep);
      });
      vanes(k);
      ringOf(k, [-0.48, 0, 0], [-1, 0, 0], 1.543, 44, 0.02, 0.014, far);
      ringOf(k, [-1.225, 0, 0], [-1, 0, 0], 0.985, 32, 0.013, 0.01, far);
      // Acid gas comes up out of the ground, turns, and runs down the gun.
      flange(k, [-1.58, 0, 0], [1, 0, 0], gun[0] + 0.024, P.steel);
      k.use(P.jacket).in(onX(), () => k.lathe([[0.2, -1.86], [0.2, -1.83], [gun[0] + 0.024, -1.64], [gun[0] + 0.024, -1.6]]));
      k.pipe([[-1.84, 0, 0], [-2.24, 0, 0], [-2.24, -1.85, 0]], 0.2, { bend: 0.3 });
      for (const y of [-0.7, -1.4]) k.use(P.band).in(at(-2.24, y, 0), () => k.lathe([[0.2, -0.012], [0.205, -0.012], [0.205, 0.012], [0.2, 0.012]]));
      flange(k, [-2.24, -1.8, 0], [0, 1, 0], 0.2, P.steel);
      // Pilot, flame scanner and peephole on the windbox's cover.
      for (const [y, z, r, long] of [[0.62, -0.4, 0.03, 0.24], [-0.02, -0.7, 0.038, 0.16], [-0.57, -0.45, 0.03, 0.2]] as const) {
        k.use(STAINLESS).rod([-1.225, y, z], [-1.225 - long, y, z], r, { cuts: 24 });
        k.use(P.brass).in(along([-1.225 - long, y, z], [-1, 0, 0]), () => k.lathe([[r * 1.55, 0], [r * 1.55, 0.03], [r * 1.2, 0.036], [r * 1.2, 0.05], [0, 0.05]], { cuts: 24 }));
      }
      badge(k, [-1.226, 0.3, -0.74], [-1, 0, 0], [0, 1, 0], 0.14, 0.08);
      sheetAndTubes(k, keep);
      for (const x of [1.0, 4.85]) saddle(k, x);
      // Thermocouples in their wells, down through both courses.
      for (const x of [1.45, 3.2, 5.2]) {
        const z = -0.075;
        k.use(STAINLESS).rod([x, 1.02, z], [x, 1.66, z], 0.017, { cuts: 20, ends: true });
        k.use(SHELL).rod([x, 1.46, z], [x, 1.62, z], 0.036, { cuts: 28 });
        flange(k, [x, 1.645, z], [0, 1, 0], 0.036);
        k.use(IRON).in(at(x, 1.69, z), () => k.lathe([[0.02, 0], [0.024, 0.05], [0.05, 0.07], [0.058, 0.09], [0.058, 0.15], [0.05, 0.166], [0, 0.17]], { cuts: 36 }));
        k.use(P.dark).pipe([[x + 0.05, 1.8, z], [x + 0.14, 1.8, z], [x + 0.14, 1.59, z]], 0.009, { cuts: 12, bend: 0.05 });
      }
    });
  },
  parts: {},
};

/** The same furnace shut, as it stands in the yard: burner's face at the origin, and nothing inside drawn. */
export function standing(k: Kit) {
  const { long: L, gun } = FIRE;
  k.in(onX(), () => {
    k.use(SHELL).lathe([[1.476, -0.45], [1.476, L + 0.03]]);
    // Front plate, windbox and its cover, and the gun in its gland.
    k.use(P.steel).lathe([[0.96, -0.48], [1.6, -0.48], [1.6, -0.418], [1.476, -0.4]]);
    k.use(SHELL).lathe([[0.96, -1.18], [0.96, -0.48]]);
    k.use(P.steel).lathe([[gun[0] + 0.024, -1.225], [1.02, -1.225], [1.02, -1.18], [0.96, -1.18]]);
    k.use(P.brass).lathe([[gun[0] + 0.024, -1.29], [gun[0] + 0.075, -1.29], [gun[0] + 0.075, -1.262], [gun[0] + 0.05, -1.225]]);
    k.use(P.jacket).lathe([[gun[0] + 0.024, -1.56], [gun[0] + 0.024, -1.225]]);
    // The boiler's tube sheet between its two flanges.
    k.use(P.steel).lathe([[1.476, L + 0.0], [1.6, L + 0.03], [1.6, L + 0.13], [1.46, L + 0.15]]);
  });
  // The rain shield stops short of the foot, so that air can rise between it and the shell.
  k.in(onX(), () => {
    const over = { from: -2.05, to: 2.05 };
    k.use(P.heat).lathe([[1.5715, 0.45], [1.5715, L - 0.25]], over);
    for (let x = 1.45; x < L - 0.4; x += 0.95) k.use(P.band).lathe([[1.5715, x - 0.03], [1.584, x - 0.026], [1.584, x + 0.026], [1.5715, x + 0.03]], over);
    for (let x = 0.7; x < L - 0.3; x += 0.95) k.use(P.steel).lathe([[1.476, x], [1.568, x], [1.568, x + 0.03], [1.476, x + 0.03]], over);
  });
  k.use(SHELL).rod([-0.86, 0.9, 0], [-0.86, 1.64, 0], 0.26);
  flange(k, [-0.86, 1.66, 0], [0, 1, 0], 0.26);
  k.use(P.dark).rod([-0.86, 1.4, 0.26], [-0.86, 1.4, 0.44], 0.03, { ends: true });
  k.use(P.rail).box([-0.86, 1.48, 0.42], [0.05, 0.24, 0.025]);
  flange(k, [-1.58, 0, 0], [1, 0, 0], gun[0] + 0.024);
  for (const [y, z, r, long] of [[0.62, 0.4, 0.03, 0.24], [-0.02, 0.7, 0.038, 0.16], [-0.57, 0.45, 0.03, 0.2]] as const) k.use(STAINLESS).rod([-1.225, y, z], [-1.225 - long, y, z], r, { ends: true });
  for (const x of [1.45, 3.2, 5.2]) {
    k.use(P.steel).rod([x, 1.46, 0], [x, 1.62, 0], 0.036);
    flange(k, [x, 1.645, 0], [0, 1, 0], 0.036);
    k.use(IRON).in(at(x, 1.69, 0), () => k.lathe([[0.02, 0], [0.05, 0.07], [0.058, 0.09], [0.058, 0.15], [0, 0.17]]));
  }
}

type Span = { from: number; to: number; caps: boolean };
/** Two courses with staggered joints, insulating behind and high alumina at the fire, and the wedges of the choke ring. */
function bricks(k: Kit, keep: Span) {
  const { radius: R, long: L, choke, tile } = FIRE;
  const roll = dice(4177);
  const lay = (inner: number, outer: number, long: number, wide: number, from: number, to: number, hex: number) => {
    const round1 = Math.round((TAU * inner) / wide);
    const rows = Math.max(1, Math.round((to - from) / long));
    const step = (to - from) / rows;
    for (let i = 0; i < rows; i++) for (let j = 0; j < round1; j++) {
      // Mortar is 2 mm, and no bricklayer sets every face quite level.
      const gap = 0.0014;
      const a = ((j + (i % 2) * 0.5) / round1) * TAU;
      const [a0, a1] = [Math.max(keep.from, a + gap / inner), Math.min(keep.to, a + TAU / round1 - gap / inner)];
      const [v, w, proud] = [roll(), roll(), (roll() - 0.5) * 0.005];
      if (a1 - a0 < 0.012) continue;
      const shade = (c: number, warm: number) => Math.max(0, Math.min(255, Math.round(((hex >> c) & 255) * (0.84 + 0.2 * v - (v < 0.06 ? 0.16 : 0)) * (1 + warm * (w - 0.5)))));
      const [x0, x1] = [from + i * step + gap, from + (i + 1) * step - gap];
      k.use(paint((shade(16, 0.1) << 16) | (shade(8, -0.05) << 8) | shade(0, -0.3), 0.92, 0, { finish: "fired" }));
      k.lathe([[inner + proud, x0], [outer, x0], [outer, x1], [inner + proud, x1], [inner + proud, x0]], { from: a0, to: a1, caps: true, cuts: 96 });
    }
  };
  lay(R + 0.21, 1.418, 0.23, 0.23, 0, L, 0xb08f6c);
  lay(R, R + 0.206, 0.114, 0.165, tile[2], choke[0], 0xb79a78);
  lay(R, R + 0.206, 0.114, 0.165, choke[1], L, 0xb79a78);
  lay(choke[2], R + 0.206, choke[1] - choke[0], 0.13, choke[0], choke[1], 0xbea17d);
  // Mortar shows between them.
  k.use(paint(0x6d5b48, 0.98, 0, { finish: "fired" }));
  k.lathe([[R + 0.012, tile[2]], [R + 0.012, choke[0]]].reverse() as P2[], { from: keep.from, to: keep.to });
  k.lathe([[R + 0.012, choke[1]], [R + 0.012, L]].reverse() as P2[], { from: keep.from, to: keep.to });
}
/** Burner tile, throat, gun, and the windbox that feeds air to them, all round x. */
function burner(k: Kit, keep: Span) {
  const { radius: R, tile, gun } = FIRE;
  const steel = { ...keep, cut: CUT };
  const [gas, lip, air] = gun;
  k.use(CASTABLE).lathe([[tile[0], 0], [air + 0.014, -0.004], [air + 0.014, -0.45], [1.458, -0.45], [1.458, -0.022], [1.419, -0.022], [1.419, -0.004], [R + 0.206, -0.004], [R + 0.206, tile[2] - 0.002], [tile[1], tile[2] - 0.002], [tile[0], 0]], { ...keep, cut: CASTABLE });
  // Anchors hold the castable to the front plate.
  for (let i = 0; i < 7; i++) for (const r of [0.86, 1.16]) {
    k.use(STAINLESS).rod([r * Math.cos(0.3 + i * 0.42), -0.452, r * Math.sin(0.3 + i * 0.42)], [r * Math.cos(0.3 + i * 0.42), -0.3, r * Math.sin(0.3 + i * 0.42)], 0.005, { cuts: 8 });
  }
  k.use(SHELL).lathe([[1.476, -0.45], [1.6, -0.45], [1.6, -0.418], [1.5, -0.41], [1.476, -0.39]], steel);
  k.use(P.steel).lathe([[air + 0.012, -0.48], [1.6, -0.48], [1.6, -0.453], [air + 0.012, -0.453], [air + 0.012, -0.48]], steel);
  k.use(STAINLESS).lathe([[air, -0.62], [air + 0.01, -0.62], [air + 0.01, -0.002], [air, -0.002], [air, -0.62]], steel);
  k.lathe([[air, -0.62], [0.661, -0.665], [0.687, -0.7], [0.729, -0.722], [0.733, -0.713], [0.695, -0.692], [0.671, -0.658], [air + 0.01, -0.62]], steel);
  // Windbox. The air duct comes down into it from above, so its wall stops short there.
  const wall = (from: number, to: number, start: number) => k.lathe([[0.952, from], [0.96, from], [0.96, to], [0.952, to], [0.952, from]], { ...steel, from: start });
  k.use(SHELL);
  wall(-1.2, -1.12, keep.from);
  wall(-1.12, -0.6, 0.275);
  wall(-0.6, -0.48, keep.from);
  k.lathe([[0.96, -1.2], [1.02, -1.2], [1.02, -1.18], [0.96, -1.18]], steel);
  k.use(P.steel).lathe([[gas + 0.026, -1.225], [1.02, -1.225], [1.02, -1.2], [gas + 0.026, -1.2], [gas + 0.026, -1.225]], steel);
  k.use(SHELL).in([[0, 1, 0], [1, 0, 0], [0, 0, -1], [0, 0, 0]], () => {
    const half = { from: Math.PI + 0.02, to: TAU - 0.02, caps: true, cut: CUT };
    k.in(at(-0.86, 0, 0), () => {
      k.lathe([[0.25, 0.92], [0.26, 0.92], [0.26, 1.66], [0.25, 1.66], [0.25, 0.92]], half);
      k.lathe([[0.26, 1.625], [0.35, 1.64], [0.35, 1.66], [0.25, 1.66]], half);
      k.use(P.steel).lathe([[0.25, 1.664], [0.35, 1.664], [0.35, 1.684], [0.25, 1.684], [0.25, 1.664]], half);
      // The damper that trims the air: a disc on its spindle, partly open.
      k.use(P.steel).in([[0.8, 0.6, 0], [-0.6, 0.8, 0], [0, 0, 1], [0, 1.4, 0]], () => k.lathe([[0, -0.006], [0.244, -0.004], [0.244, 0.004], [0, 0.006]], { from: Math.PI + 0.03, to: TAU - 0.03 }));
      k.use(GROUND).rod([0, 1.4, 0.06], [0, 1.4, -0.4], 0.013, { cuts: 20, ends: true });
    });
    ringOf(k, [-0.86, 1.684, 0], [0, 1, 0], 0.305, 16, 0.014, 0.01, (d) => d[2] > -0.05);
  });
  // The gun: a steel tube with a ceramic tip, in a gland through the windbox's cover.
  k.use(STAINLESS).lathe([[gas, -1.58], [gas + 0.024, -1.58], [gas + 0.024, -0.12], [gas, -0.12], [gas, -1.58]], steel);
  k.use(CERAMIC).lathe([[gas, -0.12], [gas + 0.024, -0.12], [lip, -0.095], [lip, -0.012], [lip - 0.012, 0], [gas + 0.012, 0], [gas, -0.012], [gas, -0.12]], { ...keep, cut: CERAMIC });
  k.use(BRONZE).lathe([[gas + 0.024, -1.29], [gas + 0.075, -1.29], [gas + 0.075, -1.262], [gas + 0.05, -1.255], [gas + 0.05, -1.225], [gas + 0.024, -1.225], [gas + 0.024, -1.29]], steel);
  k.use(TURNED).lathe([[gas + 0.024, -0.34], [lip, -0.33], [lip, -0.095], [gas + 0.024, -0.095], [gas + 0.024, -0.34]], steel);
}
/** Twelve vanes in the air's throat. They take it in straight and let it go at 40 degrees. */
function vanes(k: Kit) {
  const [, lip, air] = FIRE.gun;
  const steps = 10;
  for (let i = 0; i < 12; i++) {
    const a = ((i + 0.5) / 12) * TAU;
    // Out from the axis, and the way the air is turned: toward the viewer over the top, as the physics has it.
    const spot = (s: number, r: number, side: number): V3 => {
      const b = a - 0.18 * Math.log(Math.cos(0.7 * s)) / 0.7 / 0.35 + (side * 0.0022) / r;
      return [-0.315 + 0.19 * s, Math.cos(b) * r, Math.sin(b) * r];
    };
    if (Math.sin(a) > 0.12) continue;
    k.use(STAINLESS);
    for (const side of [-1, 1]) {
      const rows = Array.from({ length: steps + 1 }, (_, s) => [lip, (lip + air) / 2, air - 0.002].map((r) => {
        const t = s / steps;
        const n = unit(cross(sub(spot(t + 0.02, r, 0), spot(t - 0.02, r, 0)), sub(spot(t, r + 0.01, 0), spot(t, r - 0.01, 0))));
        return k.vertex(spot(t, r, side), mul(n, -side));
      }));
      for (let s = 0; s < steps; s++) for (let j = 0; j < 2; j++) {
        const q = [rows[s]![j]!, rows[s + 1]![j]!, rows[s + 1]![j + 1]!, rows[s]![j + 1]!] as const;
        if (side > 0) k.quad(...q);
        else k.quad(q[3], q[2], q[1], q[0]);
      }
    }
    for (const t of [0, 1]) k.face([spot(t, lip, -1), spot(t, lip, 1), spot(t, air - 0.002, 1), spot(t, air - 0.002, -1)]);
  }
}
/** The boiler's tube sheet, a ceramic ferrule in the mouth of every tube, and the first of the tubes behind it. */
function sheetAndTubes(k: Kit, keep: Span) {
  const { long: L } = FIRE;
  k.in(onX(), () => {
    k.use(P.steel).lathe([[0, L + 0.06], [1.6, L + 0.06], [1.6, L + 0.1], [0, L + 0.1]], { ...keep, cut: CUT });
    k.use(SHELL).lathe([[1.476, L - 0.0], [1.6, L + 0.03], [1.6, L + 0.058], [1.476, L + 0.058]], keep);
    k.lathe([[1.44, L + 0.1], [1.46, L + 0.1], [1.46, L + 0.72], [1.44, L + 0.72], [1.44, L + 0.1]], { ...keep, cut: CUT });
    k.lathe([[1.46, L + 0.15], [1.5, L + 0.13], [1.6, L + 0.13], [1.6, L + 0.102], [1.46, L + 0.102]].reverse() as P2[], keep);
  });
  ringOf(k, [L + 0.03, 0, 0], [-1, 0, 0], 1.543, 44, 0.02, 0.012, (d) => d[2] > 0.06 && d[1] > -0.92);
  const pitch = 0.105;
  for (let i = -11; i <= 11; i++) for (let j = -12; j <= 12; j++) {
    const [y, z] = [j * pitch * 0.866, (i + (j & 1) / 2) * pitch];
    if (Math.hypot(y, z) > 1.05 || z > -0.05) continue;
    const x = L + 0.06;
    k.use(CERAMIC).in(along([x, y, z], [-1, 0, 0]), () => {
      k.lathe([[0.05, 0], [0.05, 0.05], [0.046, 0.055], [0.0275, 0.055]], { cuts: 6 });
      k.lathe([[0.0275, 0.055], [0.0225, 0.05], [0.0215, -0.03]], { cuts: 24 });
    });
    k.use(P.black).in(along([x + 0.03, y, z], [-1, 0, 0]), () => k.lathe([[0.022, 0], [0, 0.0002]], { cuts: 16 }));
    k.use(SCALED).rod([L + 0.1, y, z], [L + 0.62 + 0.05 * Math.sin(i * 7 + j * 3), y, z], 0.0255, { cuts: 18 });
  }
}
/** A saddle: wear plate, web, stiffeners and foot, on its own pier. */
function saddle(k: Kit, x: number) {
  const [radius, foot, wrap] = [1.478, -1.86, 1.02];
  k.in([[0, 0, 1], [0, 1, 0], [-1, 0, 0], [x, 0, 0]], () => {
    const bed = arc([0, 0], radius + 0.014, -Math.PI / 2 + wrap, -Math.PI / 2 - wrap, 40);
    k.use(SKID).plate([[-1.3, foot], [1.3, foot], [1.3, bed[0]![1]], ...bed, [-1.3, bed[0]![1]]], -0.012, 0.012);
    k.plate([...arc([0, 0], radius + 0.014, -Math.PI / 2 - wrap - 0.05, -Math.PI / 2 + wrap + 0.05, 40), ...arc([0, 0], radius, -Math.PI / 2 + wrap + 0.05, -Math.PI / 2 - wrap - 0.05, 40)], -0.19, 0.19, true);
    k.box([0, foot - 0.014, 0], [2.72, 0.028, 0.42]);
    for (const z of [-1.285, -0.77, -0.26, 0.26, 0.77, 1.285]) {
      const top = -Math.sqrt(Math.max(0, (radius + 0.014) ** 2 - z * z));
      for (const s of [-1, 1]) k.in([[0, 0, s], [0, 1, 0], [-s, 0, 0], [z, 0, 0]], () => k.plate([[0.012, foot], [0.195, foot], [0.15, top], [0.012, top]], -0.011, 0.011));
    }
    for (const z of [-1.03, 1.03]) for (const s of [-1, 1]) anchor(k, z, foot, s * 0.13, 0.026);
  });
  plinth(k, x, foot - 0.03, 0, 0.74, 0.3, 2.96);
}

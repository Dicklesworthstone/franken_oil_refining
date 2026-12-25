/**
 * An exchanger of a refinery's crude preheat: two shells, one over the other, with 880 tubes in each. Hot residue goes round the
 * tubes and crude goes through them, four times along each shell. How many tubes there are, how wide they and the shells are is
 * printed for the exchanger E05 (`data/exchanger.json`), and the tubes' length follows from the surface that FORL set on its
 * first period. How the tubes stand, the baffles, the heads, the nozzles and the supports are chosen here, in the usual way for
 * an exchanger whose bundle can be drawn out.
 *
 * The upper one is sawn through the middle of its tubes. The lower one has a window in its shell, and its cover is swung away.
 */
import data from "../../data/exchanger.json";
import type { Exchanger } from "../exchanger";
import { along, at, CUT, onX, type Kit, type P2, type V3 } from "./bits";
import { paint, type Frame } from "./kit";
import type { Machine } from "./machines";
import { flange, gauge, P, saddles, studs } from "./parts";
import { chord, HALF } from "./trayed";

export const CLOG = data as Exchanger;
export const INNER = CLOG.inside / 2;
export const OUTER = CLOG.outside / 2;
export const LONG = CLOG.length;
/** The shell's inner radius is printed, 1397 mm across. Its wall is chosen. */
export const R = 1.397 / 2;
const WALL = 0.014;

/* ---------- Chosen sizes ---------- */
/** Heights of the two shells' middles. */
export const LOW = 1.5;
export const HIGH = 3.35;
/** From one tube to the next, and the room that a plate between two passes takes. */
export const PITCH = 0.034;
export const LANE = 0.022;
/** Rows of tubes in each pass, from the middle of the shell outward. */
const BANDS = [6, 8];
const EACH = CLOG.tubes / CLOG.passes;

/** The rows of the upper half, from the middle up: how high each is over the middle, and whether it belongs to the outer pass. */
export const ROWS = (() => {
  const rows: { y: number; outer: boolean }[] = [];
  let y = LANE / 2 + PITCH / 2;
  BANDS.forEach((n, band) => {
    for (let i = 0; i < n; i++, y += PITCH) rows.push({ y, outer: band === 1 });
    y += LANE;
  });
  return rows;
})();
/** The plates between the passes stand here: one through the middle, and one between the inner and the outer pass of each half. */
export const SPLIT = (ROWS[BANDS[0]! - 1]!.y + ROWS[BANDS[0]!]!.y) / 2;

/** Where the tubes stand, seen along them: [z, y] from the shell's middle. In each pass, those nearest to the middle are taken. */
export const TUBES: P2[] = (() => {
  const half = BANDS.flatMap((_, band) => {
    const rows = ROWS.filter((r) => r.outer === (band === 1));
    const pairs = rows.flatMap(({ y }) => Array.from({ length: 24 }, (_, i): P2 => [(i + 1) * PITCH, y])).sort((a, b) => Math.hypot(...a) - Math.hypot(...b));
    return [...rows.map(({ y }): P2 => [0, y]), ...pairs.slice(0, (EACH - rows.length) / 2).flatMap(([z, y]): P2[] => [[z, y], [-z, y]])];
  });
  return [...half, ...half.map(([z, y]): P2 => [z, -y])];
})();
/** Those that the saw went through. */
export const SAWN = TUBES.filter(([z]) => z === 0).map(([, y]) => y).sort((a, b) => a - b);

/** The plates that hold the tubes' ends: the left one is clamped between two flanges, the right one floats as the tubes grow. */
export const SHEET = { left: [0, 0.065] as P2, right: [LONG - 0.06, LONG] as P2, r: R + 0.11, floats: 0.662 };
/** The baffles leave a window over or under them by turns, so the residue has to cross the tubes between any two of them. */
export const BAFFLES = 8;
export const EDGE = (ROWS[BANDS[0]! + 2]!.y + ROWS[BANDS[0]! + 3]!.y) / 2;
const THICK = 0.01;
export const ROOM = (SHEET.right[0] - SHEET.left[1]) / (BAFFLES + 1);
export const baffle = (i: number) => SHEET.left[1] + (i + 1) * ROOM;
/** The residue enters and leaves in the middle of the first and the last room. */
export const ENDS = [SHEET.left[1] + ROOM / 2, SHEET.right[0] - ROOM / 2] as P2;
/** Is the window of this baffle under it? The residue goes from right to left in the upper shell and back in the lower one. */
export const under = (i: number, upper: boolean) => (i % 2 === 1) === upper;

export const CHANNEL = 0.62;
export const NOZZLE = { crude: 0.137, residue: 0.11 };
export const MOUTH = -CHANNEL / 2;
const RIM = 0.07;
const COVER = R + 0.05;
const END = LONG + 0.02;
/** The dish that turns the crude round at the far end. It has to reach round the outermost tubes, and sits on the rim of their plate. */
export const DISH = { r: 0.65, x: LONG + 0.06, deep: 0.22 };

/* ---------- Paints ---------- */
const SHELL = paint(0x7f8b95, 0.5, 0.3, { finish: "cast" });
const RIMS = paint(0x6b757e, 0.45, 0.6, { finish: "forged" });
const TUBE = paint(0x7d7a74, 0.46, 0.72);
const DISC = paint(0x938d83, 0.42, 0.8, { finish: "forged" });
const SHEETS = paint(0xaaa59a, 0.35, 0.85, { finish: "turned" });
const POST = paint(0x5d6b78, 0.55, 0.2);

/** Plates that stand across the tubes: [toward the back, up] as they are seen from the left, and x toward the front of the plate. */
const across = (y: number): Frame => [[0, 0, -1], [0, 1, 0], [1, 0, 0], [0, y, 0]];
const bow = (r: number, from: number, to: number, n: number): P2[] => Array.from({ length: n + 1 }, (_, i) => [r * Math.cos(from + ((to - from) * i) / n), r * Math.sin(from + ((to - from) * i) / n)]);
/** Down along the saw's cut from `top` to `foot`, round each tube that it meets. */
function notched(top: number, foot: number): P2[] {
  const q = OUTER + 0.0002;
  const seen = SAWN.filter((y) => y < top - q && y > foot + q).reverse();
  return seen.flatMap((y) => Array.from({ length: 7 }, (_, i): P2 => [q * Math.sin((Math.PI * i) / 6), y + q * Math.cos((Math.PI * i) / 6)]));
}
/** The red of the saw's cut on a plate, between the tubes. */
function bared(k: Kit, x: P2, top: number, foot: number) {
  const seen = SAWN.filter((y) => y < top - OUTER && y > foot + OUTER);
  const marks = [foot, ...seen.flatMap((y) => [y - OUTER, y + OUTER]), top];
  k.use(CUT);
  for (let i = 0; i < marks.length; i += 2) k.box([(x[0] + x[1]) / 2, (marks[i]! + marks[i + 1]!) / 2, 0.0002], [x[1] - x[0], marks[i + 1]! - marks[i]!, 0.001]);
}
/** Closed rings about the shell's axis, half of them where the saw has been. */
const hoop = (k: Kit, m: ReturnType<typeof paint>, y: number, profile: P2[], half: boolean) =>
  k.use(m).in(onX([0, y, 0]), () => k.lathe([...profile, profile[0]!], half ? { from: 0, to: Math.PI, caps: true, cut: CUT } : {}));
const ring = (r0: number, r1: number, [a, b]: P2): P2[] => [[r1, a], [r1, b], [r0, b], [r0, a]];

/** The tubes with their baffles and end plates. */
function tubes(k: Kit, y: number, half: boolean) {
  const cuts = k.detail < 1.3 ? 10 : 14;
  k.use(TUBE);
  for (const [z, up] of TUBES) if (!half || z < 0) k.rod([-0.003, y + up, z], [LONG + 0.003, y + up, z], OUTER, { cuts, ends: false });
  if (half) for (const up of SAWN) {
    k.use(TUBE).in(onX([0, y + up, 0]), () => k.lathe([[OUTER, -0.003], [OUTER, LONG + 0.003]], { from: 0, to: Math.PI, cuts: 24 }));
    k.use(CUT);
    for (const s of [-1, 1]) k.box([LONG / 2, y + up + (s * (INNER + OUTER)) / 2, 0], [LONG + 0.006, OUTER - INNER, 0.0004]);
  }
  const rim = Math.max(18, Math.round(36 * k.detail));
  for (let i = 0; i < BAFFLES; i++) {
    const below = under(i, half);
    const r = R - 0.004;
    const turn = Math.asin(EDGE / r);
    const x: P2 = [baffle(i) - THICK / 2, baffle(i) + THICK / 2];
    k.use(DISC).in(across(y), () => {
      if (!half) k.plate(below ? bow(r, -turn, Math.PI + turn, rim) : bow(r, Math.PI - turn, 2 * Math.PI + turn, rim), x[0], x[1]);
      else if (below) k.plate([[0, -EDGE], ...bow(r, -turn, Math.PI / 2, rim >> 1), ...notched(r, -EDGE)], x[0], x[1]);
      else k.plate([...bow(r, -Math.PI / 2, turn, rim >> 1), [0, EDGE], ...notched(EDGE, -r)], x[0], x[1]);
    });
    if (half) k.in(at(0, y, 0), () => (below ? bared(k, x, r, -EDGE) : bared(k, x, EDGE, -r)));
  }
  for (const [x, r] of [[SHEET.left, SHEET.r], [SHEET.right, SHEET.floats]] as const) {
    k.use(SHEETS).in(across(y), () => k.plate(half ? [...bow(r, -Math.PI / 2, Math.PI / 2, rim), ...notched(r, -r)] : bow(r, 0, 2 * Math.PI, rim * 2).slice(0, -1), x[0], x[1], true));
    if (half) k.in(at(0, y, 0), () => bared(k, x, r, -r));
  }
  // Rods with sleeves on them hold the baffles apart. They stand where the outermost tubes would.
  for (const s of [-1, 1]) for (const z of half ? [-1] : [-1, 1]) for (const [u, v] of [[18, 5], [13, 13]] as const) {
    const p: P2 = [y + s * ROWS[v]!.y, z * u * PITCH];
    k.use(P.steel).rod([SHEET.left[1], ...p], [baffle(BAFFLES - 1) + 0.03, ...p], 0.0095, { cuts: 8 });
  }
}

/** The shell with its flanges, the channel on the left and the cover on the right. */
function shell(k: Kit, y: number, half: boolean) {
  const out = R + WALL;
  // The lower shell is open in front from a little over its cradle up to the top.
  const from = SHEET.left[1];
  /** Behind a flange of this kind comes its neck, and only then the shell. */
  const neck = from + RIM + 0.06;
  if (half) hoop(k, SHELL, y, ring(R, out, [neck, END - RIM]), true);
  else k.use(SHELL).in(onX([0, y, 0]), () => {
    const open: P2 = [neck + 0.03, END - RIM - 0.03];
    const line = ring(R, out, open);
    k.lathe([...line, line[0]!], { from: 0, to: 1.36 * Math.PI, caps: true, cut: CUT });
    for (const x of [[neck, open[0]], [open[1], END - RIM]] as P2[]) k.lathe([...ring(R, out, x), ring(R, out, x)[0]!]);
  });
  // Flanges in pairs: round the left end plate, and where the cover sits.
  const rim = R + 0.11;
  hoop(k, RIMS, y, [[rim, from], [rim, from + RIM], [out + 0.02, from + RIM + 0.02], [out, from + RIM + 0.06], [R, from + RIM + 0.06], [R, from]], half);
  hoop(k, RIMS, y, [[rim, -RIM], [rim, 0], [R, 0], [R, -RIM - 0.06], [out, -RIM - 0.06], [out + 0.02, -RIM - 0.02]], half);
  hoop(k, RIMS, y, ring(R, rim + 0.05, [END - RIM, END]), half);
  hoop(k, RIMS, y, ring(COVER, rim + 0.05, [END + 0.004, END + RIM]), half);
  const back = half ? (o: V3) => o[2] < -0.02 : undefined;
  for (const [x, d, r] of [[from + RIM, 1, rim], [-RIM, -1, rim], [END + RIM, 1, rim + 0.05], [END - RIM, -1, rim + 0.05]] as const) studs(k, [x, y, 0], [d, 0, 0], r - 0.035, 36, 0.02, 0.05, back);

  // The channel: a barrel with a plate over each lane that has to part two passes, and a flat cover.
  hoop(k, SHELL, y, ring(R, out, [-CHANNEL, -RIM - 0.06]), half);
  hoop(k, RIMS, y, ring(R, rim, [-CHANNEL - RIM, -CHANNEL]), half);
  for (const s of [-1, 1]) {
    const wide = chord(SPLIT, R);
    k.use(DISC).box([-CHANNEL / 2 - 0.02, y + s * SPLIT, half ? -wide / 2 : 0], [CHANNEL + 0.04, 0.012, half ? wide : wide * 2]);
    if (half) k.use(CUT).box([-CHANNEL / 2 - 0.02, y + s * SPLIT, 0.0002], [CHANNEL + 0.04, 0.012, 0.001]);
  }
  if (half) {
    hoop(k, RIMS, y, [[0, -CHANNEL - 2 * RIM], [0, -CHANNEL - RIM - 0.003], [rim, -CHANNEL - RIM - 0.003], [rim, -CHANNEL - 2 * RIM]].reverse() as P2[], true);
    studs(k, [-CHANNEL - 2 * RIM, y, 0], [-1, 0, 0], rim - 0.035, 36, 0.02, 0.05, back);
    studs(k, [-CHANNEL, y, 0], [1, 0, 0], rim - 0.035, 36, 0.02, 0.05, back);
  }

  // The shell's cover, and in it the dish that floats with the tubes' end.
  const cap = (r: number, off: number): P2[] => Array.from({ length: 13 }, (_, i): P2 => [r * Math.cos((i / 12) * (Math.PI / 2)), END + 0.34 + (0.36 + off) * Math.sin((i / 12) * (Math.PI / 2))]);
  hoop(k, SHELL, y, [[COVER + WALL, END + RIM], ...cap(COVER + WALL, WALL), ...cap(COVER, 0).reverse(), [COVER, END + RIM]], half);
  if (!half) return;
  hoop(k, RIMS, y, ring(DISH.r, 0.705, [LONG + 0.002, DISH.x]), true);
  const dish = (r: number, off: number): P2[] => Array.from({ length: 13 }, (_, i): P2 => [r * Math.cos((i / 12) * (Math.PI / 2)), DISH.x + (DISH.deep + off) * Math.sin((i / 12) * (Math.PI / 2))]);
  hoop(k, RIMS, y, [...dish(DISH.r + 0.016, 0.016), ...dish(DISH.r, 0).reverse()], true);
  studs(k, [DISH.x, y, 0], [1, 0, 0], 0.678, 32, 0.014, 0.03, back);
  // One plate in the dish keeps the first turn from the second.
  k.use(DISC).in([[1, 0, 0], [0, 0, -1], [0, 1, 0], [0, y, 0]], () => k.plate([[LONG, 0], ...Array.from({ length: 9 }, (_, i): P2 => [DISH.x + DISH.deep * Math.cos((i / 8) * (Math.PI / 2)), DISH.r * Math.sin((i / 8) * (Math.PI / 2))]), [LONG, DISH.r]], -0.006, 0.006));
  k.use(CUT).box([(LONG + DISH.x + DISH.deep) / 2, y, 0.0002], [DISH.x + DISH.deep - LONG, 0.012, 0.001]);
}

/** Half a pipe from one height to another, and half a pair of flanges on it. */
function sawnPipe(k: Kit, x: number, r: number, [foot, top]: P2, joint?: number) {
  const w = 0.011;
  k.in(at(x, 0, 0), () => {
    k.use(SHELL).lathe([...ring(r, r + w, [foot, top]), [r + w, foot]], HALF);
    if (joint === undefined) return;
    for (const [a, b] of [[joint - 0.045, joint - 0.002], [joint + 0.002, joint + 0.045]] as P2[]) k.use(RIMS).lathe([...ring(r, r + 0.085, [a, b]), [r + 0.085, a]], HALF);
  });
  if (joint !== undefined) for (const s of [-1, 1]) studs(k, [x, joint + s * 0.045, 0], [0, s, 0], r + 0.055, 12, 0.013, 0.03, (o) => o[2] < -0.02);
}

/** Pipes in and out, the lines between the shells, and a thermometer on each of the four. */
function pipes(k: Kit) {
  const [out, { crude, residue }] = [R + WALL, NOZZLE];
  const foot = (r: number) => Math.sqrt(out * out - r * r);
  // From shell to shell.
  for (const [x, r] of [[MOUTH, crude], [ENDS[0], residue]] as const) sawnPipe(k, x, r, [LOW + foot(r), HIGH - foot(r)], (LOW + HIGH) / 2);
  // Out of the top, and into it.
  for (const [x, r] of [[MOUTH, crude], [ENDS[1], residue]] as const) {
    const joint = HIGH + out + 0.24;
    sawnPipe(k, x, r, [HIGH + foot(r), joint + 0.12], joint);
    k.use(P.jacket).pipe([[x, joint + 0.12, 0], [x, joint + 0.7, 0], [x, joint + 0.7, -2.4]], r + 0.05, { bend: 0.36, ends: true });
    gauge(k, [x, joint + 0.72 + r, -0.9], [0, 0, 1]);
    // Under the foot, at the bottom of the lower shell, the other two.
    const other = x === MOUTH ? MOUTH : ENDS[1];
    const low = LOW - out - 0.2;
    k.use(SHELL).rod([other, LOW - foot(r), 0], [other, low, 0], r + 0.011);
    flange(k, [other, low, 0], [0, -1, 0], r);
    k.use(P.jacket).pipe([[other, low - 0.06, 0], [other, 0.3, 0], [other, 0.3, -2.4]], r + 0.05, { bend: 0.27, ends: true });
    gauge(k, [other, 0.32 + r, -1.5], [0, 0, 1]);
  }
  // The plate that keeps the entering residue off the first tubes.
  k.use(DISC).box([ENDS[1], HIGH + 0.572, -0.09], [0.34, 0.01, 0.18]);
  k.use(CUT).box([ENDS[1], HIGH + 0.572, 0.0002], [0.34, 0.01, 0.001]);
}

/** The lower one stands on two saddles, and the upper one on brackets over them. */
function supports(k: Kit) {
  const out = R + WALL;
  k.in(at(LONG / 2, LOW, 0), () => saddles(k, out, LONG, LOW));
  const wide = 0.5;
  const lift = (u: number) => Math.sqrt(out * out - u * u);
  const step = Array.from({ length: 9 }, (_, i) => (wide * i) / 8);
  const web: P2[] = [...step.map((u): P2 => [u, LOW + lift(u)]), ...[...step].reverse().map((u): P2 => [u, HIGH - lift(u)])];
  for (const s of [-1, 1]) {
    const x = LONG / 2 + s * 0.3 * LONG;
    k.use(POST).in(across(0), () => k.plate(web, x - 0.01, x + 0.01));
    k.use(CUT).box([x, (LOW + HIGH) / 2, 0.0002], [0.02, HIGH - LOW - 2 * out, 0.001]);
    k.use(POST);
    for (const u of [0.02, wide - 0.01]) k.box([x, (LOW + HIGH) / 2, -u], [0.24, HIGH - LOW - 2 * lift(u), 0.014]);
  }
}

/** The lower channel's cover hangs from its arm, swung out of the way. */
function cover(k: Kit) {
  const rim = R + 0.11;
  const [x, z] = [-CHANNEL - RIM, -(rim + 0.09)];
  const mid: V3 = [x - rim - 0.05, LOW, z];
  k.use(RIMS).in(along(mid, [0, 0, 1]), () => k.lathe([[0, -RIM / 2], [rim, -RIM / 2], [rim, RIM / 2], [0, RIM / 2]]));
  k.use(DISC).in(along(mid, [0, 0, 1]), () => k.lathe([[0, RIM / 2], [R - 0.01, RIM / 2], [R - 0.01, RIM / 2 + 0.006], [0, RIM / 2 + 0.006]]));
  const top = LOW + rim + 0.2;
  k.use(P.rail).pipe([[x + 0.03, LOW + 0.1, z], [x + 0.03, top, z], [mid[0], top, z]], 0.03, { bend: 0.14, ends: true });
  k.rod([mid[0], top, z], [mid[0], LOW + rim - 0.02, z], 0.014, { cuts: 8 });
  for (const y of [LOW + 0.14, LOW + rim - 0.08]) k.use(RIMS).box([x + 0.03, y, z + 0.05], [0.09, 0.05, 0.16]);
}

export const bundle: Machine = {
  still(k) {
    for (const [y, half] of [[HIGH, true], [LOW, false]] as const) {
      tubes(k, y, half);
      shell(k, y, half);
    }
    pipes(k);
    supports(k);
    cover(k);
  },
  parts: {},
};

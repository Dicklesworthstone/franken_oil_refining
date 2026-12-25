/**
 * The wheels of the refinery's steam turbine, as numbers. FORL gives what each part of it takes in and gives out, and
 * `data/turbine.json` the steam behind each wheel. From these follow here how long the blades have to be to let the steam
 * through, and how they have to be bent to take from it what they take: the triangles of speeds that every turbine's blades are
 * laid out with. The drawing, the steam's streaks and the tests all read the same rows.
 *
 * x runs along the shaft with the steam. The blades run toward +angle about it, from +y to +z.
 */
import data from "../../data/turbine.json";
import type { Turbine } from "../turbine";
import type { P2 } from "./bits";
import type { V3 } from "./kit";

export const SET = data as Turbine;
const TAU = Math.PI * 2;

/* ---------- Chosen ---------- */
/** How fast steam goes along the shaft behind each ring of nozzles, next to the speed of the blades' middle. */
const AXIAL = [0.4, 0.4, 0.4, 0.4, 0.4, 0.4, 0.42, 0.43, 0.44, 0.46, 0.48, 0.5, 0.46, 0.5, 0.54, 0.58, 0.64, 0.72, 0.82];
/** The least share of a stage's fall that is left for the blades' foot to turn into speed. */
const FOOT = 0.05;
/** The shaft from the first nozzles to the chamber behind the last part: where the first row stands, and the rooms with a tap in them [m]. */
export const FIRST = -2.0;
export const ROOMS = [0.34, 0.52];

export interface Row {
  n: number;
  part: number;
  /** Radius of the blades' middle, foot and tip [m]. */
  r: number;
  foot: number;
  tip: number;
  /** Speeds [m/s]: of the blades' middle, of the steam along the shaft, and round it before and behind the blades, at the middle. */
  u: number;
  axial: number;
  before: number;
  behind: number;
  /** How many blades there are on the wheel and in the ring of nozzles, and from where to where they stand [m]. */
  blades: number;
  vanes: number;
  wheel: P2;
  nozzle: P2;
}

export const ROWS: Row[] = (() => {
  let x = FIRST;
  return SET.stages.map((s, i): Row => {
    if (i && s.part !== SET.stages[i - 1]!.part) x += ROOMS[s.part - 2]!;
    const r = s.wide / 2;
    const u = TAU * SET.speed * r;
    const axial = AXIAL[i]! * u;
    // As long as the steam behind them needs, at the flow that the part is built for.
    const high = (SET.parts[s.part - 1]!.steam * s.behind.volume) / (TAU * r * axial);
    const [foot, tip] = [r - high / 2, r + high / 2];
    // The work fixes how much of the steam's turning the blades take away. The steam leaves them straight, unless that would
    // leave the blades' foot with nothing of the fall.
    const taken = s.work / u;
    const behind = Math.min(0, ((1 - FOOT) * 2 * u * (foot / r) ** 2 - taken) / 2);
    const [broad, deep] = [0.022 + 0.29 * high, 0.036 + 0.36 * high];
    const nozzle: P2 = [x, x + deep];
    const wheel: P2 = [nozzle[1] + 0.006 + 0.05 * high, 0];
    wheel[1] = wheel[0] + broad;
    x = wheel[1] + 0.012 + 0.12 * high;
    return { n: i + 1, part: s.part, r, foot, tip, u, axial, before: taken + behind, behind, blades: Math.round((TAU * r) / (0.66 * broad)), vanes: Math.round((TAU * r) / (0.7 * deep)), wheel, nozzle };
  });
})();
export const LAST = ROWS.at(-1)!;
export const ofPart = (part: number) => ROWS.filter((r) => r.part === part);
/** The rooms between the parts, from where to where. */
export const TAPS = ROOMS.map((_, i): P2 => [ofPart(i + 1).at(-1)!.wheel[1], ofPart(i + 2)[0]!.nozzle[0]]);

/** The two walls between which the steam runs: it narrows and widens in the nozzles, and past the blades both keep their radius. */
export function walls(x: number): P2 {
  const first = ROWS[0]!;
  if (x <= first.nozzle[0]) return [first.foot, first.tip];
  let was = first;
  for (const row of ROWS) {
    if (x < row.wheel[0]) {
      // Between two parts it keeps to the walls of the part behind until the next one's nozzles.
      const f = Math.max(0, Math.min(1, (x - row.nozzle[0]) / (row.nozzle[1] - row.nozzle[0])));
      return [was.foot + (row.foot - was.foot) * f, was.tip + (row.tip - was.tip) * f];
    }
    was = row;
  }
  return [LAST.foot, LAST.tip];
}

/* ---------- How the blades are bent ---------- */
/** Which way the steam runs as the blades see it [rad from the shaft], at a radius: as it comes to them, and as it leaves. */
export function relative(row: Row, r: number): P2 {
  // Round the shaft it goes the slower the further out it is, as any whirl does that nothing stirs.
  const by = row.r / r;
  const u = row.u * (r / row.r);
  return [Math.atan((row.before * by - u) / row.axial), Math.atan((row.behind * by - u) / row.axial)];
}
/** Which way it leaves the nozzles, as those see it. */
export const leaving = (row: Row, r: number) => Math.atan((row.before * row.r) / r / row.axial);

/** One cut through a blade: its line along the steam and how thick it is there, both for x from 0 to `wide`, and its height over the shaft. */
export interface Cut {
  r: number;
  wide: number;
  /** The way's direction [rad] at this share of the width. */
  way(t: number): number;
  thick: number;
}
export function bladeCut(row: Row, t: number): Cut {
  const r = row.foot + (row.tip - row.foot) * t;
  const [from, to] = relative(row, r);
  const high = row.tip - row.foot;
  const long = Math.min(1, high / 0.4);
  // A long blade stands flatter toward its tip and gets thinner, or it would tear off its wheel.
  const wide = (row.wheel[1] - row.wheel[0]) * (1 - 0.42 * long * t);
  return { r, wide, way: (s) => from + (to - from) * s, thick: wide * ((0.3 - 0.1 * long) * (1 - t) + (0.3 - 0.2 * long) * t) };
}
export function vaneCut(row: Row, t: number): Cut {
  const mid = (row.nozzle[0] + row.nozzle[1]) / 2;
  const [foot, tip] = walls(mid);
  const r = foot + (tip - foot) * t;
  const to = leaving(row, r);
  const wide = row.nozzle[1] - row.nozzle[0];
  // It turns while the steam is still slow, and its narrow end is straight: there the steam gets its speed.
  return { r, wide, way: (s) => to * Math.min(1, s / 0.92) ** 1.3, thick: wide * 0.13 };
}

/** How far a blade's line has gone round by this share of its width [m], against its middle. */
export function bend(cut: Cut, t: number, steps = 24) {
  const to = (end: number) => {
    let y = 0;
    for (let i = 0; i < steps; i++) y += (Math.tan(cut.way((end * (i + 0.5)) / steps)) * cut.wide * end) / steps;
    return y;
  };
  return to(t) - to(0.5);
}
/** The outline of the cut, from its tail over the side that lies ahead to its nose and back: [along the shaft from the middle, round it]. */
export function outline(cut: Cut, around: number): P2[] {
  return Array.from({ length: around }, (_, i): P2 => {
    const a = ((i + 0.5) / around) * TAU;
    const t = (1 + Math.cos(a)) / 2;
    const half = cut.thick * 5 * (0.2969 * Math.sqrt(t) - 0.126 * t - 0.3516 * t * t + 0.2843 * t ** 3 - 0.1036 * t ** 4) + 0.0002;
    const way = cut.way(t);
    const side = Math.sign(Math.sin(a)) * half;
    return [(t - 0.5) * cut.wide - side * Math.sin(way), bend(cut, t) + side * Math.cos(way)];
  });
}
/** A cut's outline on its cylinder, at the top of the machine. */
export const laid = (cut: Cut, mid: number, r: number, around: number): V3[] => outline(cut, around).map(([x, y]) => [mid + x, r * Math.cos(y / r), r * Math.sin(y / r)]);

/* ---------- The way of the steam ---------- */
/** One place on it: along the shaft [m], how fast it goes along it and how fast round it at this radius [m/s], and how hot and dry it is. */
export interface Place {
  x: number;
  r: number;
  axial: number;
  round: number;
  kelvin: number;
  dry: number;
}
/** Where steam comes in over the first nozzles, and where it leaves the drawing behind the last wheel [m]. */
export const COMES = FIRST - 0.2;
export const GOES = LAST.wheel[1] + 1.35;
/** The steam's way at this share of the height between both walls, through the parts up to `parts`. It gets its whirl in the nozzles and gives it to the blades. */
export function way(share: number, parts: number): Place[] {
  const all: Place[] = [];
  let now = SET.live;
  const between = (x: number) => walls(x)[0] + (walls(x)[1] - walls(x)[0]) * share;
  const first = ROWS[0]!;
  all.push({ x: COMES, r: first.r + 0.1, axial: first.axial * 0.6, round: 0, kelvin: now.kelvin, dry: now.dry });
  for (const row of ROWS) {
    if (row.part > parts) break;
    const then = SET.stages[row.n - 1]!.behind;
    const put = (x: number, round: number, f: number) => all.push({ x, r: between(x), axial: row.axial, round, kelvin: now.kelvin + (then.kelvin - now.kelvin) * f, dry: now.dry + (then.dry - now.dry) * f });
    const [guide, blade] = [vaneCut(row, share), bladeCut(row, share)];
    const steps = 6;
    for (let i = 0; i <= steps; i++) put(row.nozzle[0] + ((row.nozzle[1] - row.nozzle[0]) * i) / steps, row.axial * Math.tan(guide.way(i / steps)), (0.8 * i) / steps);
    for (let i = 0; i <= steps; i++) put(row.wheel[0] + ((row.wheel[1] - row.wheel[0]) * i) / steps, (row.u * blade.r) / row.r + row.axial * Math.tan(blade.way(i / steps)), 0.8 + (0.2 * i) / steps);
    now = then;
  }
  return all;
}

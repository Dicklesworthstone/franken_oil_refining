/**
 * The refinery's gas plant: four towers, the drum in front of them, and what heats, cools and pumps for them. Which stage
 * passes what to which comes from FORL, by way of `data/gas.json`. FORL calculates stages in equilibrium and no steel, so all
 * sizes here are chosen: one tray is drawn for each stage, and a tower is so wide that the vapor over its fullest tray has
 * about 80% of the speed at which it would carry the oil up with it. `gasplant.test.ts` holds every tray to that.
 */
import data from "../../data/gas.json";
import type { Ends, Gas, Shell, Tower } from "../gas";
import { add, CUT, mul, type Kit, type P2, type V3 } from "./bits";
import { at, type Frame } from "./kit";
import type { Machine } from "./machines";
import { drum, exchanger, flange, gallery, ladder, manway, nozzle, P, pump, round, saddles } from "./parts";
import { bay, bore, DECK, deckOf, dome, falls, flood, inward, JACKET, LEFT, line, mouth, plate, RIGHT, room, shell, skirt, STEEL, STEP, VALVES, WALL, wet, WOOL, type Body, type Wet } from "./trayed";

const plant = data as unknown as Gas;
const flows = new Map(plant.pipes.map((p) => [p.name, p]));
const flow = (name: string) => {
  const pipe = flows.get(name);
  if (!pipe) throw Error(`The gas plant has no pipe called ${name}`);
  return pipe.flow;
};

/* ---------- Sizes ---------- */
/** Room under a tray whose oil is all drawn off, and at a tray that a feed comes in over. */
export const DRAWN = 0.61;
const FED = 0.3;
/** From the last tray to the oil in the foot, and from there to the head below. */
const [GAP, POOL] = [1.55, 1.35];

export interface Standing extends Body {
  name: Shell;
  tower: Tower;
  /** Where the shell starts and ends, and the oil in its foot [m]. */
  foot: number;
  top: number;
  sump: number;
  decks: number[];
  /** Trays, counted from the top, whose oil all goes outside through a pan. */
  pans: number[];
  wet: Wet[];
}
function stand(name: Shell, x: number, foot: number, r: number, wing: number, middle: number, pans: number[] = [], fed: number[] = []): Standing {
  const tower = plant.towers.find((t) => t.name === name)!;
  const body = { x, r, wing, middle };
  const n = tower.trays.length;
  const sump = foot + POOL;
  const decks = Array<number>(n);
  decks[n - 1] = sump + GAP;
  for (let i = n - 2; i >= 0; i--) decks[i] = decks[i + 1]! + STEP + (pans.includes(i + 1) ? DRAWN : 0) + (fed.includes(i + 2) ? FED : 0);
  return { ...body, name, tower, foot, top: decks[0]! + 1.35, sump, decks, pans, wet: tower.trays.map((t, i) => wet(t, room(body, i + 1))) };
}
/** How fast the vapor over a tray is, as a share of the speed at which it would carry the oil up with it. */
export function flooded(s: Standing, i: number): number {
  const [t, r] = [s.tower.trays[i]!, room(s, i + 1)];
  return t.vapor / t.thin / (Math.PI * s.r ** 2 - r.down) / flood(t);
}
/** Which tray, counted from the top, a pipe of the plant starts or ends at. */
const trayOf = (name: string, end: "from" | "to") => {
  const [tower, stage] = flows.get(name)![end].split(".");
  return Number(stage) - plant.towers.find((t) => t.name === tower)!.first + 1;
};
export const PANS = [trayOf("side.1", "from"), trayOf("side.2", "from")];
export const FEED = trayOf("stripped.cooled", "to");
export const REABSORBER = stand("reabsorber", -12.6, 4.0, 0.62, 0.155, 0);
export const ABSORBER = stand("absorber", -7.6, 4.2, 1.3, 0.34, 0.34, PANS, [trayOf("raw-gasoline.cooled", "to")]);
export const DESORBER = stand("desorber", 1.0, 4.6, 1.6, 0.46, 0.48);
export const STABILIZER = stand("stabilizer", 8.8, 4.8, 2.2, 0.6, 0.62, [], [FEED]);
export const TOWERS = [REABSORBER, ABSORBER, DESORBER, STABILIZER];

/** A vessel that lies along the line of sight, sawn off at z = 0, and how high the oil stands in it. */
export interface Lying {
  x: number;
  y: number;
  r: number;
  long: number;
  level: number;
}
export const DRUM: Lying = { x: -3.4, y: 2.35, r: 1.2, long: 6.4, level: 2.25 };
/** Kettle reboilers: tubes of 25.4 mm on a square of 31.8 mm, as many as pass 40 kW through every square meter. */
export const TUBE = { r: 0.0127, wall: 0.0021, pitch: 0.03175, long: 5.6, watts: 40e3 };
export interface Kettle extends Lying {
  of: Standing;
  ends: Ends;
  /** The tubes' places, from the middle of the bundle, and that middle's height. */
  tubes: P2[];
  bundle: number;
}
function kettle(of: Standing, x: number, y: number, r: number): Kettle {
  const ends = of.tower.reboiler!;
  const holes = Math.round(ends.watts / TUBE.watts / (2 * Math.PI * TUBE.r * TUBE.long));
  const wide = Math.sqrt((holes * TUBE.pitch ** 2) / Math.PI);
  const n = Math.ceil(wide / TUBE.pitch) + 1;
  const spots: P2[] = [];
  for (let i = -n; i < n; i++) for (let j = -n; j < n; j++) spots.push([(i + 0.5) * TUBE.pitch, (j + 0.5) * TUBE.pitch]);
  const tubes = spots.sort((a, b) => Math.hypot(...a) - Math.hypot(...b)).slice(0, holes);
  const reach = Math.hypot(...tubes.at(-1)!) + TUBE.r;
  const bundle = y - r + reach + 0.07;
  return { of, ends, x, y, r, long: 6, tubes, bundle, level: bundle + reach + 0.1 };
}
export const KETTLES = [kettle(DESORBER, 4.6, 2.3, 0.9), kettle(STABILIZER, 13.4, 2.6, 1.2)];
/** The frame with the stabilizer's condensers, over the drum that they drain into. */
export const BAY = { x: 15.4, z: -3.9, wide: 7, deep: 4.2, floors: [5.2, 10] };
export const REFLUX = { x: BAY.x, y: BAY.floors[0]! + 1.35, z: BAY.z, r: 1.05, long: 5.6 };

/* ---------- Every stage that FORL calculates, in the order in which the page goes through them ---------- */
export interface Stop {
  of: Standing;
  /** FORL's number for it, counted from the top. */
  stage: number;
  x: number;
  y: number;
  kelvin: number;
  vapor: number;
  liquid: number;
}
const beside = (of: Standing, e: Ends, x: number, y: number): Stop => ({ of, stage: e.stage, x, y, kelvin: e.kelvin, vapor: e.vapor, liquid: e.liquid });
export const STOPS: Stop[] = TOWERS.flatMap((of) => {
  const { condenser, reboiler, trays, first } = of.tower;
  const pot = KETTLES.find((q) => q.of === of);
  return [
    ...(condenser ? [beside(of, condenser, REFLUX.x, REFLUX.y)] : []),
    ...trays.map((t, i): Stop => ({ of, stage: first + i, x: of.x, y: of.decks[i]! + STEP * 0.36, kelvin: t.kelvin, vapor: t.vapor, liquid: t.liquid })),
    ...(reboiler ? [beside(of, reboiler, pot!.x, pot!.y)] : []),
  ];
});
/** The number of a tray among all stops, from 1. */
export const stopOf = (of: Standing, stage: number) => STOPS.findIndex((s) => s.of === of && s.stage === stage) + 1;

/* ---------- Drawing ---------- */
/** Turns the lathe's axis toward the viewer. */
const facing = (v: Lying): Frame => [[1, 0, 0], [0, 0, 1], [0, -1, 0], [v.x, v.y, 0]];
function lying(k: Kit, v: Lying) {
  const { r, long } = v;
  k.in(facing(v), () => {
    const line = (s: number): P2[] => [...Array.from({ length: 13 }, (_, i): P2 => [s * Math.sin((i / 12) * (Math.PI / 2)), -long - dome(s, s * Math.sin((i / 12) * (Math.PI / 2)))]), [s, 0]];
    k.use(STEEL).lathe([...line(r + WALL), ...line(r).reverse()]);
    k.use(CUT).lathe([[r + WALL, 0.0008], [r, 0.0008]]);
    k.use(WOOL).lathe([[r + JACKET, 0.0008], [r + WALL, 0.0008]]);
    const s = r + JACKET;
    k.use(P.jacket).lathe(line(s));
    for (let y = -long + 0.5; y < -0.2; y += 1.2) k.use(P.band).lathe([[s + 0.002, y - 0.02], [s + 0.01, y - 0.016], [s + 0.01, y + 0.016], [s + 0.002, y + 0.02]]);
  });
  k.in(at(v.x, v.y, -long / 2, Math.PI / 2), () => saddles(k, r + JACKET, long, v.y));
}
function bundle(k: Kit, q: Kettle) {
  // Only their ends are cut: behind the saw cut, the boiling oil hides them.
  k.in([[1, 0, 0], [0, 0, 1], [0, -1, 0], [q.x, q.bundle, 0]], () => {
    const [out, bored] = [TUBE.r, TUBE.r - TUBE.wall];
    for (const [x, y] of q.tubes) k.use(P.bright).in(at(x, 0, -y), () => k.lathe([[out, -0.03], [out, 0], [bored, 0], [bored, -0.011]], { cuts: k.fine ? 9 : 5 }));
  });
}

/** Pipes lie on this rack. Those that go along it lie on its beams, each in a lane of its own, and those that cross run above. */
const RACK = { y: 5.4, over: 6.0, near: -7.8, far: -11.2, left: -16.4, right: 20.6 };
const LANE = { "raw-gas": -8.15, "given-back": -8.55, "raw-gasoline": -8.9, returned: -9.3, "dry-gas": -9.75, lpg: -10.15, "wash-oil": -10.5, "rich-oil": -10.8 };
function rack(k: Kit) {
  const n = 7;
  for (let i = 0; i <= n; i++) {
    const x = RACK.left + 0.5 + ((RACK.right - RACK.left - 1) * i) / n;
    for (const z of [RACK.near, RACK.far]) {
      k.use(P.grey).beam([x, 0, z], [x, RACK.y, z], 0.28, 0.28);
      k.use(P.concrete).box([x, 0.05, z], [0.7, 0.4, 0.7]);
    }
    k.use(P.grey).beam([x, RACK.y - 0.32, RACK.far], [x, RACK.y - 0.32, RACK.near], 0.3, 0.2);
  }
  for (const z of [RACK.near, RACK.far]) k.beam([RACK.left + 0.5, RACK.y - 0.55, z], [RACK.right - 0.5, RACK.y - 0.55, z], 0.26, 0.16);
}

const LIQUID = 1.6;
const GASEOUS = 16;
/** What a cubic meter weighs at a tray, by its number from the top. */
const thick = (of: Standing, n: number) => of.tower.trays[n - 1]!.thick;
const thin = (of: Standing, n: number) => of.tower.trays[n - 1]!.thin;
const oil = (name: string, density: number) => Math.max(0.05, bore(flow(name) / density, LIQUID));
const gas = (kgs: number, density: number) => Math.max(0.06, bore(kgs / density, GASEOUS));

/** Where a pipe stands that comes up to a tower at this angle, and how it goes in at this height. */
const AWAY = 0.75;
const riser = (b: Body, a: number): P2 => [b.x + Math.cos(a) * (b.r + JACKET + AWAY), Math.sin(a) * (b.r + JACKET + AWAY)];
function enter(k: Kit, b: Body, y: number, a: number, r: number, from: V3[], m = P.jacket) {
  const p = mouth(y, a, b.r, b.x);
  line(k, p, a, r, from, m);
  return p;
}
/** What comes in over a tray lands where the oil of the tray above does: at both sides, or in the middle. */
function spread(k: Kit, s: Standing, n: number, y: number, a: number, r: number, dip = 0.3) {
  const p = mouth(y, a, s.r - JACKET - 0.02, s.x);
  const z = -0.42 * s.r;
  k.use(DECK);
  if (!s.middle) {
    const x = s.x - s.r + s.wing * 0.9;
    k.pipe([p, [x, y, p[2]], [x, y - 0.34, p[2]]], r * 0.8, { bend: 0.05 });
    return;
  }
  if (inward(n)) {
    const x = s.r - s.wing / 2;
    k.pipe([[s.x - x, y - dip, z], [s.x - x, y, z], [s.x + x, y, z], [s.x + x, y - dip, z]], r * 0.7, { bend: 0.16 });
    k.rod(p, [p[0] + (s.x - p[0]) * 0.35, y, z], r * 0.75);
  } else k.pipe([p, [p[0], y, z], [s.x, y, z], [s.x, y, -0.16]].filter((q, i, all) => !i || Math.hypot(q[0]! - all[i - 1]![0]!, q[2]! - all[i - 1]![2]!) > 0.2) as V3[], r * 0.7, { bend: 0.12 });
}

function standing(k: Kit, s: Standing) {
  shell(k, s.x, s.r, s.foot, s.top);
  skirt(k, s.x, s.r, s.foot);
  s.decks.forEach((y, i) => {
    const [n, last] = [i + 1, i === s.decks.length - 1];
    const pan = s.pans.includes(n) ? y - DRAWN : undefined;
    deckOf(k, s, n, y, pan ?? (last ? s.sump - 0.35 : s.decks[i + 1]!), last || pan !== undefined);
    if (pan !== undefined) for (const [a, b] of falls(s, n)) plate(k, a, b, pan, s.r, s.x);
  });
}
/** Vapor that leaves over the top, up to where its pipe turns down. */
function crown(k: Kit, s: Standing, r: number) {
  const y = s.top + dome(s.r + JACKET, r);
  k.use(STEEL).rod([s.x, s.top + dome(s.r, r) - 0.05, 0], [s.x, y + 0.45, 0], r);
  flange(k, [s.x, y + 0.45, 0], [0, 1, 0], r);
  k.use(P.jacket);
  return y + 0.45;
}

/** The absorber's oil goes out from two of its trays, through a pump and a cooler, and back in over the tray below. */
function sideCoolers(k: Kit) {
  const s = ABSORBER;
  PANS.forEach((n, i) => {
    const watts = -plant.coolers.find((c) => c.name === `side.${i + 1}`)!.watts;
    const r = oil(`side.${i + 1}`, thick(s, n));
    // The upper loop runs outside the lower one, all the way down and back.
    const j = PANS.length - 1 - i;
    const [zp, zc] = [-3.75 - 2.5 * j, -4.95 - 2.5 * j];
    const pan = s.decks[n - 1]! - DRAWN + 0.17;
    const [x, z] = [s.x + 1.65 + 0.42 * j, -(s.r + JACKET + AWAY)];
    const { suction, discharge } = pump(k, s.x, zp, 0, 0.8);
    enter(k, s, pan, -Math.PI / 2, r, [[x, pan, z], [x, suction[1], z], [x, suction[1], zp], suction]);
    const cooler = { x: s.x, y: 1.2, r: 0.3 + 0.08 * (watts / 1e6), long: 4.4 };
    exchanger(k, cooler.x, cooler.y, zc, cooler.r, cooler.long);
    k.use(P.jacket).pipe([discharge, [discharge[0], 2.6, discharge[2]], [cooler.x - 1.2, 2.6, discharge[2]], [cooler.x - 1.2, 2.6, zc], [cooler.x - 1.2, cooler.y + cooler.r + 0.2, zc]], r, { bend: 0.26 });
    const a = j ? Math.PI + 0.62 : Math.PI + 0.9;
    const [up, away] = riser(s, a);
    const back = s.decks[n]! + 0.34;
    const run = s.x - 2.45 - 0.36 * j;
    enter(k, s, back, a, r, [[up, 0.34, away], [run, 0.34, away], [run, 0.34, zc], [cooler.x + 1.5, 0.34, zc], [cooler.x + 1.5, cooler.y - cooler.r - 0.16, zc]]);
    spread(k, s, n + 1, back, a, r);
  });
}
/** The drum, the cooler over it, and everything that meets there: gas from the compressor, gas from the desorber, oil from the absorber. */
function settling(k: Kit) {
  const { x, y, r, long } = DRUM;
  lying(k, DRUM);
  const frame = { x, z: -3.7, wide: 3.4, deep: 5, floors: [4.5] };
  bay(k, frame);
  const c = { y: 5.7, z: -3.7, r: 0.55, long: 5 };
  exchanger(k, x, c.y, c.z, c.r, c.long, Math.PI / 2, frame.floors[0]! + 0.12);
  const [first, last] = [c.z + c.long / 2 - 1, c.z - c.long / 2 + 0.7];
  // Down from the cooler through the floor into the drum.
  const down = bore(flow("raw-gas") / thin(ABSORBER, 20) + (flow("absorbed") + flow("desorbed")) / 700, 9);
  k.use(P.jacket).rod([x, c.y - c.r - 0.16, last], [x, y + r + JACKET + 0.2, last], down);
  nozzle(k, [x, y + r + JACKET - 0.03, last], [0, 1, 0], down, 0.28);
  // The compressed gas comes along the rack, and the rest joins it over the cooler.
  const raw = gas(flow("raw-gas"), thin(ABSORBER, 20));
  const high = 7.15;
  k.use(P.jacket).pipe([[RACK.left, RACK.y + raw, LANE["raw-gas"]], [x, RACK.y + raw, LANE["raw-gas"]], [x, high, LANE["raw-gas"]], [x, high, first], [x, c.y + c.r + 0.2, first]], raw, { bend: 0.34 });
  const small = gas(flow("given-back"), thin(REABSORBER, 7));
  k.pipe([[RACK.left, RACK.y + small, LANE["given-back"]], [x - 0.75, RACK.y + small, LANE["given-back"]], [x - 0.75, high, LANE["given-back"]], [x - 0.75, high, -7.2], [x, high, -7.2]], small, { bend: 0.16 });
  const off = gas(flow("desorbed"), thin(DESORBER, 1));
  const top = crown(k, DESORBER, off);
  k.pipe([[DESORBER.x, top, 0], [DESORBER.x, top + 0.8, 0], [DESORBER.x, top + 0.8, -3.9], [DESORBER.x - 2.6, top + 0.8, -3.9], [DESORBER.x - 2.6, high + 0.5, -3.9], [x, high + 0.5, -3.9], [x, high, -3.9]], off, { bend: 0.26 });
  // The absorber's oil is pumped up from its foot.
  const rich = oil("absorbed", thick(ABSORBER, 20));
  const s = ABSORBER;
  const { suction, discharge } = pump(k, s.x, -2.7, 0, 0.8);
  k.use(P.jacket).pipe([[s.x, s.foot - dome(s.r, 0) - 0.02, -0.02], [s.x, 2.5, -0.02], [s.x, 2.5, -2.7], [suction[0] + 0.3, 2.5, -2.7], [suction[0] + 0.3, suction[1], -2.7], suction], rich, { bend: 0.24 });
  const turn = x - 2.15;
  k.pipe([discharge, [discharge[0], 2.0, discharge[2]], [discharge[0], 2.0, -3.1], [turn, 2.0, -3.1], [turn, high + 0.5, -3.1], [x, high + 0.5, -3.1], [x, high, -3.1]], rich, { bend: 0.2 });
  // Gas goes from the drum to the absorber's lowest tray.
  const over = gas(flow("drum-gas"), thin(s, 20));
  const [up, away] = riser(s, RIGHT);
  enter(k, s, s.decks.at(-1)! - 0.75, RIGHT, over, [[up, y + r + 0.55, away], [x, y + r + 0.55, away], [x, y + r + JACKET, away]]);
  nozzle(k, [x, y + r + JACKET - 0.03, away], [0, 1, 0], over, 0.2);
  // Its oil goes to the desorber's top.
  const wash = oil("drum-liquid", thick(DESORBER, 1));
  const d = DESORBER;
  const feed = pump(k, d.x - 1.9, -8.9, Math.PI, 1);
  k.use(P.jacket).pipe([[x, y - r - 0.05, -long + 0.4], [x, feed.suction[1], -long + 0.4], [x, feed.suction[1], -8.9], feed.suction], wash, { bend: 0.24 });
  const [there, off2] = riser(d, LEFT);
  enter(k, d, d.decks[0]! + 0.85, LEFT, wash, [[there, 3.6, off2], [there, 3.6, feed.discharge[2]], [feed.discharge[0], 3.6, feed.discharge[2]], feed.discharge]);
  spread(k, d, 1, d.decks[0]! + 0.85, LEFT, wash, 0.42);
}
/** A kettle takes the oil of a tower's foot, sends vapor back under the lowest tray, and lets the rest run over at its far end. */
function reboiled(k: Kit, q: Kettle) {
  const s = q.of;
  const n = s.tower.trays.length;
  lying(k, q);
  bundle(k, q);
  const [, z] = riser(s, RIGHT);
  const liquid = bore(s.tower.trays.at(-1)!.liquid / thick(s, n), 1.2);
  k.use(P.jacket).pipe([[s.x, s.foot - dome(s.r, 0) - 0.02, -0.02], [s.x, 0.62, -0.02], [s.x, 0.62, z - 0.1], [q.x, 0.62, z - 0.1], [q.x, q.y - q.r - JACKET, z - 0.1]], liquid, { bend: liquid * 1.4 });
  const vapor = gas(q.ends.vapor, thin(s, n));
  const y = s.decks.at(-1)! - 0.72;
  enter(k, s, y, RIGHT, vapor, [[q.x, y, z], [q.x, q.y + q.r + JACKET + 0.2, z]]);
  nozzle(k, [q.x, q.y + q.r + JACKET - 0.03, z], [0, 1, 0], vapor, 0.26);
}
/** From the desorber's kettle through a cooler to the middle of the stabilizer. */
function between(k: Kit) {
  const [q, s] = [KETTLES[0]!, STABILIZER];
  const r = oil("stripped", thick(DESORBER, 19));
  const c = { x: 8.7, y: 1.3, z: -4.6, r: 0.42, long: 5 };
  exchanger(k, c.x, c.y, c.z, c.r, c.long);
  const x = q.x + 1.4;
  k.use(P.jacket).pipe([[q.x, q.y - q.r - 0.05, -5.4], [q.x, 0.5, -5.4], [x, 0.5, -5.4], [x, 2.7, -5.4], [c.x - 1.5, 2.7, -5.4], [c.x - 1.5, 2.7, c.z], [c.x - 1.5, c.y + c.r + 0.2, c.z]], r, { bend: 0.26 });
  const [up, away] = riser(s, LEFT);
  const y = s.decks[FEED - 1]! + 0.5;
  enter(k, s, y, LEFT, r, [[up, 0.34, away], [up, 0.34, -3.25], [c.x + 1.8, 0.34, -3.25], [c.x + 1.8, 0.34, c.z], [c.x + 1.8, c.y - c.r - 0.16, c.z]]);
  spread(k, s, FEED, y, LEFT, r, 0.16);
}
/** Vapor from the stabilizer's top condenses, and a pump sends part of it back down the tower. */
function overhead(k: Kit) {
  const s = STABILIZER;
  bay(k, BAY);
  const r = gas(s.tower.trays[0]!.vapor, thin(s, 1));
  const top = crown(k, s, r);
  const [floor, z] = [BAY.floors[1]!, BAY.z];
  const [x, y] = [BAY.x - BAY.wide / 2 - 0.55, floor + 3.3];
  const [inlet, outlet] = [BAY.x - 2.05, BAY.x + 2.35];
  k.pipe([[s.x, top, 0], [s.x, top + 1.3, 0], [x, top + 1.3, 0], [x, top + 1.3, z], [x, y, z], [inlet, y, z]], r, { bend: r * 1.7 });
  for (const e of [-1, 1]) {
    exchanger(k, BAY.x, floor + 1.35, z + e * 1.15, 0.8, 6.1, 0, floor + 0.12);
    k.use(P.jacket).pipe([[inlet, y, z], [inlet, y, z + e * 1.15], [inlet, floor + 2.3, z + e * 1.15]], r * 0.75, { bend: r });
    k.pipe([[outlet, floor + 0.4, z + e * 1.15], [outlet, REFLUX.y + 2.0, z + e * 1.15], [outlet, REFLUX.y + 2.0, z], [outlet, REFLUX.y + REFLUX.r + 0.2, z]], 0.18, { bend: 0.24 });
  }
  drum(k, { ...REFLUX, boot: 0.34, tops: [[-1.9, 0.14], [2.35, 0.2]], floor: BAY.floors[0]! + 0.12 });
  const reflux = Math.max(0.05, bore(s.tower.condenser!.liquid / thick(s, 1), LIQUID));
  const back = Math.max(0.05, bore((s.tower.condenser!.liquid - flow("lpg")) / thick(s, 1), LIQUID));
  const p = pump(k, 11.6, -9, 0, 1);
  const x1 = REFLUX.x - 1.2;
  k.use(P.jacket).pipe([[x1, REFLUX.y - REFLUX.r + 0.05, z], [x1, 4.65, z], [x1, 4.65, -7.3], [x1, p.suction[1], -7.3], [x1, p.suction[1], -9], p.suction], reflux, { bend: 0.24 });
  const a = RIGHT - 0.45;
  const [up, away] = riser(s, a);
  const high = s.decks[0]! + 0.85;
  enter(k, s, high, a, back, [[up, 3.9, away], [up, 3.9, p.discharge[2]], [p.discharge[0], 3.9, p.discharge[2]], p.discharge]);
  spread(k, s, 1, high, a, back, 0.42);
  const lpg = oil("lpg", thick(s, 1));
  k.use(P.jacket).pipe([[p.discharge[0], 3.9, p.discharge[2]], [p.discharge[0], 3.9, LANE.lpg], [p.discharge[0], RACK.y + lpg, LANE.lpg], [RACK.right, RACK.y + lpg, LANE.lpg]], lpg, { bend: 0.24 });
}
/** The finished gasoline gives off its heat in two shells. Half of it goes back to wash the gas. */
function gasoline(k: Kit) {
  const [q, s] = [KETTLES[1]!, ABSORBER];
  const r = oil("finished", thick(STABILIZER, 18));
  const c = { y: 1.5, z: -3.5, r: 0.58, long: 5.4 };
  const [inlet, outlet] = [c.z + c.long / 2 - 1, c.z - c.long / 2 + 0.7];
  const [first, second] = [16.05, 17.75];
  for (const x of [first, second]) exchanger(k, x, c.y, c.z, c.r, c.long, Math.PI / 2);
  k.use(P.jacket).pipe([[q.x, q.y - q.r - 0.05, -5.3], [q.x, 0.5, -5.3], [15.1, 0.5, -5.3], [15.1, 3.3, -5.3], [15.1, 3.3, inlet], [second, 3.3, inlet], [second, c.y + c.r + 0.2, inlet]], r, { bend: 0.26 });
  k.rod([first, 3.3, inlet], [first, c.y + c.r + 0.2, inlet], r * 0.8);
  const cold = oil("finished", 720);
  const p = pump(k, 16, -9, 0, 0.9);
  k.pipe([[first, c.y - c.r - 0.16, outlet], [first, 0.36, outlet], [first, 0.36, -7.2], [second, 0.36, -7.2]], cold, { bend: 0.24 });
  k.pipe([[second, c.y - c.r - 0.16, outlet], [second, 0.36, outlet], [second, 0.36, -7.2], [second, p.suction[1], -7.2], [second, p.suction[1], -9], p.suction], cold, { bend: 0.24 });
  k.pipe([[second, p.suction[1], -8.1], [RACK.right, p.suction[1], -8.1]], oil("gasoline", 720), { bend: 0.24 });
  const back = oil("returned", 720);
  const [up, away] = riser(s, LEFT);
  const y = s.decks[0]! + 0.8;
  enter(k, s, y, LEFT, back, [[up, RACK.over + 0.5, away], [up, RACK.over + 0.5, LANE.returned], [up, RACK.y + back, LANE.returned], [p.discharge[0], RACK.y + back, LANE.returned], [p.discharge[0], 2.6, LANE.returned], [p.discharge[0], 2.6, p.discharge[2]], p.discharge]);
  spread(k, s, 1, y, LEFT, back, 0.42);
  // Gasoline from the cracker is cooled a little, and washes the gas one tray further down.
  const raw = oil("raw-gasoline", 720);
  const e = { x: -13.2, y: 1.2, z: -5, r: 0.34, long: 4.4 };
  exchanger(k, e.x, e.y, e.z, e.r, e.long);
  k.use(P.jacket).pipe([[RACK.left, RACK.y + raw, LANE["raw-gasoline"]], [e.x - 1.2, RACK.y + raw, LANE["raw-gasoline"]], [e.x - 1.2, 2.6, LANE["raw-gasoline"]], [e.x - 1.2, 2.6, e.z], [e.x - 1.2, e.y + e.r + 0.2, e.z]], raw, { bend: 0.24 });
  const a = Math.PI + 1.18;
  const [x2, z2] = riser(s, a);
  const n = trayOf("raw-gasoline.cooled", "to");
  const over = s.decks[n - 1]! + 0.42;
  enter(k, s, over, a, raw, [[x2, 3.4, z2], [e.x + 2.3, 3.4, z2], [e.x + 2.3, 3.4, e.z], [e.x + 2.3, 0.45, e.z], [e.x + 1.5, 0.45, e.z], [e.x + 1.5, e.y - e.r - 0.16, e.z]]);
  spread(k, s, n, over, a, raw);
}
/** The last tower catches what gasoline still went off with the gas, in an oil from the cracker's own column. */
function washing(k: Kit) {
  const [s, from] = [REABSORBER, ABSORBER];
  const n = s.decks.length;
  const lean = gas(flow("lean-gas"), thin(from, 1));
  const top = crown(k, from, lean);
  const [up, away] = riser(s, RIGHT);
  enter(k, s, s.decks.at(-1)! - 0.72, RIGHT, lean, [[up, top + 0.8, away], [from.x, top + 0.8, away], [from.x, top + 0.8, 0], [from.x, top, 0]]);
  const dry = gas(flow("dry-gas"), thin(s, 1));
  const out = crown(k, s, dry);
  const x = s.x - 2.1;
  k.pipe([[s.x, out, 0], [s.x, out + 0.6, 0], [x, out + 0.6, 0], [x, RACK.over + 0.5, 0], [x, RACK.over + 0.5, LANE["dry-gas"]], [x, RACK.y + dry, LANE["dry-gas"]], [RACK.left, RACK.y + dry, LANE["dry-gas"]]], dry, { bend: 0.24 });
  const wash = oil("wash-oil", thick(s, 1));
  const [there, back] = riser(s, LEFT);
  const y = s.decks[0]! + 0.7;
  enter(k, s, y, LEFT, wash, [[there, RACK.over, back], [there, RACK.over, LANE["wash-oil"]], [there, RACK.y + wash, LANE["wash-oil"]], [RACK.left, RACK.y + wash, LANE["wash-oil"]]]);
  spread(k, s, 1, y, LEFT, wash);
  const rich = oil("rich-oil", thick(s, n));
  k.use(P.jacket).pipe([[s.x, s.foot - dome(s.r, 0) - 0.02, -0.02], [s.x, 2.9, -0.02], [s.x, 2.9, -2.2], [s.x, RACK.over, -2.2], [s.x, RACK.over, LANE["rich-oil"]], [s.x, RACK.y + rich, LANE["rich-oil"]], [RACK.left, RACK.y + rich, LANE["rich-oil"]]], rich, { bend: 0.2 });
}
/** Platforms and ladders on the side that is still whole, and the doors that they lead to. */
function climbing(k: Kit) {
  const yard = { k, lamps: [] };
  const where: [Standing, number, number, number][] = [
    [REABSORBER, 1.4, 1.74, 1.46], [ABSORBER, 1.6, 1.88, 1.79], [DESORBER, 1.3, 1.72, 1.4], [STABILIZER, 1.24, 1.6, 1.3],
  ];
  for (const [s, from, to, rung] of where) {
    const out = s.r + JACKET;
    const n = s.decks.length;
    const floors = [s.decks[n - 1]! - 1.0, ...(n > 10 ? [s.decks[Math.floor(n / 2)]! + 0.1] : []), s.top - 0.15];
    let foot = 0;
    for (const h of floors) {
      gallery(yard, s.x, 0, h, out + 0.06, out + 0.95, Math.PI * from, Math.PI * to);
      const a = Math.PI * rung;
      ladder(k, add([s.x, foot, 0], mul(round(a), out)), h, round(a));
      foot = h;
    }
    for (const h of floors.slice(0, -1)) manway(k, mouth(h + 0.85, Math.PI * (to - 0.08), s.r, s.x), round(Math.PI * (to - 0.08)), Math.min(0.31, s.r * 0.4));
  }
}

export const gasPlant: Machine = {
  still(k) {
    for (const s of TOWERS) standing(k, s);
    rack(k);
    settling(k);
    for (const q of KETTLES) reboiled(k, q);
    sideCoolers(k);
    between(k);
    overhead(k);
    gasoline(k);
    washing(k);
    climbing(k);
  },
  parts: {
    /** A valve: a disc on three legs that hang through its hole. */
    valve(k) {
      const { disc } = VALVES;
      k.use(DECK).lathe([[disc, 0], [disc, 0.0016], [disc * 0.86, 0.0022], [0, 0.0022]], { cuts: 10 });
    },
  },
};
export { plant as GAS };

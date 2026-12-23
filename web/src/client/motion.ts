/**
 * The page's side of the plant's worker. The worker draws the models and runs the physics crate (`web/motion`,
 * built on FrankenSim); the page asks for one step at a time and never waits for it.
 */
import type { Hour } from "../hours";
import type { Shape } from "../plant3d/kit";
import type { Yard } from "./draft";

declare const SHOP_URL: string;
declare const MOTION_WASM: string;
declare const PLANT_LIGHT: string;
/** The hour that the page opens with, which is also the one that the physics starts in. */
declare const OPENING: Moment;

/** Which machines are in view. The rest hold still and cost nothing. */
export const SHOWS = { site: 1, compressor: 2, blower: 4, cooler: 8, flame: 16, sulfur: 32 } as const;

/** Where each number of a pose is. The order is `Plant::pose` in `motion/src/lib.rs`. */
export const POSE = {
  sin: 0, cos: 1, rod: 2, pin: 3, crankSpeed: 4, crankTorque: 5, crankPower: 6, delivered: 7, rodLoad: 8, crank: 9,
  /** Four cylinder ends: pressure, suction lift, discharge lift. */
  ends: 10,
  wheel: 22, pinion: 23, wheelSpeed: 24, pinionSpeed: 25, vanes: 26, airFlow: 27, airRise: 28, toothForce: 29, blowerTorque: 30,
  /** Where the guide vanes' ring stands, and the angle that its links give the vanes. */
  ring: 31, vane: 32,
  /** Three fans: angle, speed, air speed, thrust, power. */
  fans: 33,
  pump: 48, pumpSpeed: 49, belt: 50, heap: 51, reach: 52, beltSpeed: 53, tonnes: 54, wind: 55,
  /** Five joints of the windsock: head x, y, z, then tail. */
  sock: 58,
  trees: 88,
} as const;

export interface Ask {
  dt: number;
  shows: number;
  /** Speed of the compressor, the blower and the fans against real time, and lattice steps for the flame. */
  slow: [compressor: number, blower: number, fans: number];
  flame: number;
}
export interface Moved {
  pose: Float32Array;
  plume?: Float32Array;
  lumps?: Float32Array;
  pile?: Float32Array;
  furnace?: Uint8Array;
  soot?: Float32Array;
  smoke?: Float32Array;
  indicator?: Float32Array;
  ms: number;
}
/**
 * The heap as it lies now: eight numbers for each place (x, y, z, kind plus radius, quaternion), and a log of the places
 * that changed, so that a view can catch up from wherever it last looked.
 */
export const PILE = { places: 10_400, at: new Float32Array(10_400 * 8), log: [] as number[] };
function settle(news: Float32Array) {
  for (let i = 0; i < news.length; i += 9) {
    PILE.at.set(news.subarray(i + 1, i + 9), news[i]! * 8);
    PILE.log.push(news[i]!);
  }
}

/** What the physics crate knows about its own machines: the page cuts its parts from these. */
export interface Facts {
  wheel: Float32Array;
  pinion: Float32Array;
  /** Centre distance, contact ratio, pressure angle, backlash, mesh stiffness, width of a row of teeth and of the groove, twist of wheel and pinion. */
  gears: Float64Array;
  /** The guide vanes' linkage: lever, its radius, the pins' place and radius, how far round they stand, and how the lever is keyed. */
  guides: Float64Array;
  blade: Float32Array;
  /** The furnace's box: cells along and across, the burner's face, the size of a cell [m], how many hold gas, and the temperatures at 0 and at full heat [K]. */
  furnace: Float64Array;
  /** 256 colours of a black body, from the coldest that the furnace's picture can show to the hottest [K]. */
  glow: Float32Array;
}
/** One cutaway machine: what stands still, and each part that moves, drawn about its own axis. */
export interface Drawn {
  still: Shape;
  parts: Record<string, Shape>;
}
/** An hour of the real year, and the two days of weather before it. */
export interface Moment {
  hour: Hour;
  before: number[];
}
/** What an hour looks like: its sky as `sky_of` gives it, and how much rain still stands on the slab [mm]. */
export interface Weathered {
  sky: Float32Array;
  wet: number;
}
export type Order =
  | { id: number; kind: "yard"; light: string }
  | { id: number; kind: "facts"; wasm: string }
  | { id: number; kind: "hour"; wasm: string; of: Moment }
  | { id: number; kind: "balance" }
  /** Answered once the wind and the steam have taken on the last hour's air. */
  | { id: number; kind: "aired" }
  | { id: number; kind: "machine"; name: string; detail: number; known: Facts }
  /** Blows air through the cooler for so many milliseconds, or, with none, in the time that is left over. Answers whether more is to do. */
  | { id: number; kind: "fill"; ms: number }
  | { id: number; kind: "set"; to: number[]; running: boolean }
  | { id: number; kind: "step"; ask: Ask };

type Part<T> = T extends unknown ? Omit<T, "id"> : never;
/** A worker that starts with its first order. */
function shop() {
  let worker: Worker | undefined;
  let last = 0;
  const waiting = new Map<number, { done(v: any): void; fail(e: Error): void }>();
  return <T>(order: Part<Order>): Promise<T> => {
    if (!worker) {
      worker = new Worker(SHOP_URL, { type: "module" });
      worker.onmessage = ({ data }: MessageEvent<{ id: number; value?: unknown; failed?: string }>) => {
        const w = waiting.get(data.id);
        waiting.delete(data.id);
        if (data.failed !== undefined) w?.fail(Error(data.failed));
        else w?.done(data.value);
      };
      worker.onerror = (e) => {
        for (const w of waiting.values()) w.fail(Error(e.message || "the plant's worker stopped"));
        waiting.clear();
      };
    }
    const id = ++last;
    return new Promise((done, fail) => {
      waiting.set(id, { done, fail });
      worker!.postMessage({ ...order, id });
    });
  };
}
/** One worker keeps the physics going, and the other draws up the plant and its machines, so that neither waits for the other. */
const [send, drawing] = [shop(), shop()];

export const yard = () => drawing<Yard>({ kind: "yard", light: PLANT_LIGHT });
let known: Promise<Facts> | undefined;
/** Starts the physics. Asking twice starts it once. */
export const facts = () => (known ??= send<Facts>({ kind: "facts", wasm: MOTION_WASM }));

/** The hour that is on show. */
let shown: Moment | undefined;
export const moment = () => shown ?? OPENING;
/** Puts the plant into an hour of the year: its air, its wind, its sky, and what stands on its slab. */
export function under(of: Moment): Promise<Weathered> {
  shown = of;
  return send<Weathered>({ kind: "hour", wasm: MOTION_WASM, of });
}
export const opening = () => OPENING;
/** Settles once the wind and the steam have taken on the last hour's air. */
export const aired = () => send<void>({ kind: "aired" });
/** The plant's heat and mass balance at its present load and weather. The order is that of `Plant::balance` in `motion/src/lib.rs`. */
export const balance = () => facts().then(() => send<Float64Array>({ kind: "balance" }));

/** Draws up a cutaway machine. Its gears and blades are cut from the physics' own facts, so those come first. */
export async function machine(name: string, detail: number): Promise<Drawn> {
  return drawing<Drawn>({ kind: "machine", name, detail, known: await facts() });
}
/** Has the cooler's air blown through in the time that is left over. */
export const fill = () => send<boolean>({ kind: "fill", ms: 0 });
/** The same now, for a visitor who waits for it, but in short pieces: what is on the screen moves on in between. */
export async function filled() {
  for (const until = performance.now() + 1200; performance.now() < until && (await send<boolean>({ kind: "fill", ms: 20 })); );
}

/** What each view on the page needs moved, and who hears of it. One step serves them all. */
interface Viewer {
  ask(): Omit<Ask, "dt"> | undefined;
  /** `shows` is what was asked for. An answer on its way when a view changes its mind is not the one it waits for. */
  moved(m: Moved, dt: number, shows: number): void;
}
const viewers = new Set<Viewer>();
let busy = false;
let owed = 0;
export function watch(viewer: Viewer) {
  viewers.add(viewer);
  return () => void viewers.delete(viewer);
}
/** Called by each view on every frame it draws, with the time since that view's last one. */
let clock = 0;
export function turn(now: number) {
  owed = Math.min(0.05, owed + Math.min(0.05, Math.max(0, (now - clock) / 1000)));
  clock = now;
  if (busy || owed < 0.004) return;
  const all = [...viewers].map((v) => v.ask()).filter((a) => a !== undefined);
  if (!all.length) return;
  const ask: Ask = { dt: owed, shows: 0, slow: [0, 0, 0], flame: 0 };
  for (const a of all) {
    ask.shows |= a.shows;
    // A close-up runs its machine slowly, and says so. The yard's view behind it then keeps to that pace.
    a.slow.forEach((s, i) => (ask.slow[i] = s && ask.slow[i] ? Math.min(ask.slow[i]!, s) : ask.slow[i]! || s));
    ask.flame = Math.max(ask.flame, a.flame);
  }
  busy = true;
  const dt = owed;
  owed = 0;
  send<Moved>({ kind: "step", ask }).then(
    (m) => {
      busy = false;
      if (m.pile) settle(m.pile);
      for (const v of viewers) v.moved(m, dt, ask.shows);
    },
    (e) => console.info("The plant's physics stopped:", e),
  );
}
interface Load {
  /** Shares of full supply. */
  hydrogen: number;
  steam: number;
  air: number;
  /** Share of the sulfur charged that is recovered. */
  recovered: number;
}
let plant: Load = { hydrogen: 0.6, steam: 0.6, air: 0.5, recovered: 0.6 };
let running = true;
let hand: Partial<Load> = {};
const tell = () => {
  const { hydrogen, steam, air, recovered } = { ...plant, ...hand };
  void send({ kind: "set", to: [hydrogen, steam, air, recovered], running: running || !!Object.keys(hand).length }).catch(() => {});
};
/** What the engine says the plant is doing. */
export function set(to: Load, runs: boolean) {
  [plant, running] = [to, runs];
  tell();
}
/** A load set by hand on one machine. It holds until the machine is let go. */
export function override(to: Partial<Load>) {
  hand = to;
  tell();
}

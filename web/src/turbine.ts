/**
 * Cuts the refinery's steam turbine out of the file that `turbine_state` of the page's engine writes: the steam behind each of
 * its wheels, and what FORL's day sends through its three parts every hour. `bun run state FILE` puts it into
 * `data/turbine.json`, for the page to draw.
 */
import type { State } from "./state";

/** Steam at one place: [Pa], [K], the share of it that is vapor, and the room that a kilogram takes [m3]. */
export interface Steam {
  pascal: number;
  kelvin: number;
  dry: number;
  volume: number;
}
/** A ring of nozzles and the wheel behind it. */
export interface Stage {
  /** Which part it belongs to, from 1: high main to middle main, on to the low main, on to the condenser. */
  part: number;
  /** Across the middle of its blades [m]. */
  wide: number;
  /** What it takes from each kilogram [J]. */
  work: number;
  behind: Steam;
}
export interface Part {
  /** The steam that it is built for [kg/s], what it gives then [W], and the share of what that steam could give. */
  steam: number;
  power: number;
  kept: number;
}
/** One hour of the refinery's day. */
export interface Hour {
  /** [W] */
  power: number;
  /** Through each part, and past it through the valve beside it [kg/s]. */
  through: number[];
  around: number[];
  /** The share of the condenser's steam that is still vapor. */
  dry: number;
}
export interface Turbine {
  about: string;
  /** Turns a second. */
  speed: number;
  parts: Part[];
  /** The steam before the first nozzles. */
  live: Steam;
  stages: Stage[];
  hours: Hour[];
}

const UNITS: Record<string, string> = {
  speed: "1/s", steam: "kg/s", greatest_steam: "kg/s", power: "W", kept: "1", part: "1", diameter: "m", work: "J/kg", pressure: "Pa", temperature: "K", dryness: "kg/kg", volume: "m3/kg",
};

export function turbine({ head, rows }: State): Turbine {
  const step = Number(head.get("step_s")?.[0]?.[0]);
  const all = new Map(rows.map((r) => [`${r.time} ${r.object} ${r.quantity}`, r]));
  const get = (object: string, quantity: string, digits: number, time = 0, unit = UNITS[quantity]) => {
    const row = all.get(`${time} ${object} ${quantity}`);
    if (row?.value === undefined) throw Error(`${object} has no ${quantity} at ${time} s`);
    if (row.unit !== unit) throw Error(`${object}: ${quantity} is in ${row.unit}, not in ${unit}`);
    return Number(row.value.toPrecision(digits));
  };
  const steam = (place: string): Steam => ({ pascal: get(place, "pressure", 6), kelvin: get(place, "temperature", 6), dry: get(place, "dryness", 5), volume: get(place, "volume", 5) });
  const count = (start: string) => new Set(rows.filter((r) => r.object.startsWith(start) && !r.object.slice(start.length).includes("/")).map((r) => r.object)).size;
  const parts = Array.from({ length: count("BLADES/part.") }, (_, i) => `BLADES/part.${i + 1}`);
  const times = [...new Set(rows.filter((r) => r.object === "TURBINE").map((r) => r.time))].sort((a, b) => a - b);
  if (times.length !== 24 || times.some((t, i) => t !== i * step)) throw Error("the turbine's day is not 24 hours long");
  return {
    about: "Written by `bun run state` from the file of the engine's turbine_state. `parts` and `hours` are FORL's turbine at level 1; the stages between are split from them for this scene.",
    speed: get("BLADES", "speed", 6),
    parts: parts.map((p) => ({ steam: get(p, "steam", 6), power: get(p, "power", 6), kept: get(p, "kept", 4) })),
    live: steam("BLADES/stage.1/before"),
    stages: Array.from({ length: count("BLADES/stage.") }, (_, i): Stage => {
      const s = `BLADES/stage.${i + 1}`;
      return { part: get(s, "part", 3), wide: get(s, "diameter", 6), work: get(s, "work", 6), behind: steam(`${s}/behind`) };
    }),
    hours: times.map((t): Hour => {
      const each = (quantity: string) => parts.map((_, i) => Number((get(`TURBINE/part.${i + 1}`, quantity, 12, t, "kg") / step).toFixed(3)));
      return { power: get("TURBINE", "power", 6, t), through: each("steam"), around: each("steam_around"), dry: get("TURBINE/condenser", "dryness", 4, t) };
    }),
  };
}

/**
 * Cuts the cracker's riser out of the file that `riser_state` of the page's engine writes: four runs of one plant as they were
 * measured, and what FORL makes of each on the way up. `bun run state FILE` puts it into `data/riser.json`, for the page to draw.
 */
import type { State } from "./state";

/** One height above the foot, where the oil meets the catalyst. */
export interface Height {
  up: number;
  kelvin: number;
  /** Shares of the oil that came in, by weight. The rest of it is still gas oil. */
  gasoline: number;
  gas: number;
  coke: number;
  /** How fast the vapor goes [m/s], and how long the catalyst has been in the pipe [s]. */
  speed: number;
  seconds: number;
}
/** What the plant measured at the top, or what FORL has there. */
export interface Top {
  kelvin: number;
  gasoline: number;
  coke: number;
}
export interface Run {
  number: number;
  /** What comes in [kg/s, K], and the pressure at the foot [Pa]. */
  oil: number;
  oilKelvin: number;
  steam: number;
  steamKelvin: number;
  catalyst: number;
  catalystKelvin: number;
  pascal: number;
  measured: Top;
  solved: Top;
}
export interface Riser {
  about: string;
  diameter: number;
  height: number;
  runs: Run[];
  /** The run that the page draws, and its heights from the foot to the top. */
  shown: number;
  heights: Height[];
}

const UNITS: Record<string, string> = {
  diameter: "m", height: "m", oil: "kg/s", steam: "kg/s", catalyst: "kg/s", pressure: "Pa", gas_speed: "m/s", seconds: "s",
  gasoline: "kg/kg", gas: "kg/kg", coke: "kg/kg", gas_oil: "kg/kg",
};

export function riser({ rows }: State): Riser {
  const all = new Map(rows.map((r) => [`${r.object} ${r.quantity}`, r]));
  const get = (object: string, quantity: string, digits: number) => {
    const row = all.get(`${object} ${quantity}`);
    if (row?.value === undefined) throw Error(`${object} has no ${quantity}`);
    const unit = UNITS[quantity] ?? (quantity.endsWith("temperature") ? "K" : "1");
    if (row.unit !== unit) throw Error(`${object}: ${quantity} is in ${row.unit}, not in ${unit}`);
    return Number(row.value.toFixed(digits));
  };
  const heights = (run: string): Height[] =>
    rows.filter((r) => r.object.startsWith(`${run}@`) && r.quantity === "temperature").map(({ object: at }) => {
      const height = {
        up: Number(at.split("@")[1]), kelvin: get(at, "temperature", 2), gasoline: get(at, "gasoline", 5), gas: get(at, "gas", 5), coke: get(at, "coke", 5),
        speed: get(at, "gas_speed", 3), seconds: get(at, "seconds", 4),
      };
      const whole = get(at, "gas_oil", 5) + height.gasoline + height.gas + height.coke;
      if (Math.abs(whole - 1) > 3e-5) throw Error(`${at} holds ${whole} of its oil`);
      return height;
    });
  const top = ({ kelvin, gasoline, coke }: Top): Top => ({ kelvin, gasoline, coke });
  const names = [...new Set(rows.filter((r) => r.object.startsWith("RISER/run.")).map((r) => r.object.split("@")[0]!))];
  const runs = names.map((run): Run => ({
    number: Number(run.split(".")[1]),
    oil: get(run, "oil", 3), oilKelvin: get(run, "oil_temperature", 2), steam: get(run, "steam", 3), steamKelvin: get(run, "steam_temperature", 2),
    catalyst: get(run, "catalyst", 2), catalystKelvin: get(run, "catalyst_temperature", 2), pascal: get(run, "pressure", 0),
    measured: { kelvin: get(run, "temperature", 2), gasoline: get(run, "gasoline", 4), coke: get(run, "coke", 4) },
    solved: top(heights(run).at(-1)!),
  }));
  // The page draws the run that took the most oil, whichever FORL comes nearest to.
  const shown = runs.reduce((a, b) => (b.oil > a.oil ? b : a)).number;
  return {
    about: "Written by `bun run state` from the file of the engine's riser_state. `measured` is the plant's own, from tests/fixtures/plant/figures.tsv.",
    diameter: get("RISER", "diameter", 3), height: get("RISER", "height", 3), runs, shown, heights: heights(`RISER/run.${shown}`),
  };
}

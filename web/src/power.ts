/**
 * What the steam turbine gives over the day and what the machines take that move the refinery's gas, from a state file that
 * `crude_state` of `forl-flowsheet` writes. `bun run state FILE` puts it into `data/power.json`.
 */
import type { State } from "./state";

export interface Mover {
  /** As the file names it, and the streams that it pushes. */
  id: string;
  moves: string[];
  /** Pistons, or wheels. */
  pistons: boolean;
  /** How often the gas is pressed and cooled again, and its pressure ahead of the first step and behind the last [Pa]. */
  steps: number;
  pascal: [number, number];
}
export interface PowerHour {
  /** What the turbine gives [W]. */
  turbine: number;
  /** What each machine takes [W], and the gas that goes through it [kg/s], in the order of the machines. */
  takes: number[];
  gas: number[];
  /** The refinery's own gas for its heaters and boilers [kg/s]. The boilers burn what the heaters leave, so it sets the steam. */
  fuel: number;
}
export interface Power {
  about: string;
  movers: Mover[];
  hours: PowerHour[];
}

/** The published share of its work that a machine with pistons keeps. The others lose more, and not the same in every step. */
const PISTONS = 0.88;

export function power({ head, rows }: State): Power {
  const times = [...new Set(rows.map((r) => r.time))];
  const table = new Map<string, number>();
  for (const r of rows) if (/^(MACHINES|TURBINE|FUELGAS\.0$)/.test(r.object) && r.value !== undefined) table.set(`${r.time} ${r.object} ${r.quantity} ${r.unit}`, r.value);
  const get = (time: number, object: string, quantity: string, unit: string) => {
    const value = table.get(`${time} ${object} ${quantity} ${unit}`);
    if (value === undefined) throw Error(`${object} has no ${quantity} in ${unit} at ${time} s`);
    return value;
  };
  const pushes = head.get("pushes")!.map(([machine, stream]) => [machine!, stream!] as const);
  const names = [...new Set(pushes.map(([machine]) => machine))];
  const stepsOf = (name: string) => {
    let n = 0;
    while (table.has(`${times[0]} ${name}.${n + 1} power W`)) n++;
    if (!n) throw Error(`${name} has no step`);
    return Array.from({ length: n }, (_, i) => `${name}.${i + 1}`);
  };
  const movers = names.map((name): Mover => {
    const steps = stepsOf(name);
    const kept = steps.map((s) => get(times[0]!, s, "ideal_power", "W") / get(times[0]!, s, "power", "W"));
    const pascal = (time: number): [number, number] => [Math.round(get(time, steps[0]!, "pressure_before", "Pa")), Math.round(get(time, steps.at(-1)!, "pressure_behind", "Pa"))];
    if (times.some((t) => String(pascal(t)) !== String(pascal(times[0]!)))) throw Error(`${name} has other pressures at another hour`);
    return { id: name.replace("MACHINES/", ""), moves: pushes.filter(([m]) => m === name).map(([, s]) => s), pistons: kept.every((k) => Math.abs(k - PISTONS) < 1e-6), steps: steps.length, pascal: pascal(times[0]!) };
  });
  const hours = times.map((time): PowerHour => {
    const takes = names.map((name) => stepsOf(name).reduce((n, s) => n + get(time, s, "power", "W"), 0));
    const [all, turbine] = [takes.reduce((n, w) => n + w, 0), get(time, "TURBINE", "power", "W")];
    // The file adds the machines up itself, and says what the turbine has left beyond them.
    if (Math.abs(all - get(time, "MACHINES", "power", "W")) > 1 || Math.abs(turbine - all - get(time, "TURBINE", "power_left", "W")) > 1) throw Error(`The powers at ${time} s don't add up`);
    return { turbine: Math.round(turbine), takes: takes.map(Math.round), gas: names.map((name) => Number(get(time, `${name}.1`, "mass_flow", "kg/s").toFixed(4))), fuel: Number(get(time, "FUELGAS.0", "mass_flow", "kg/s").toFixed(4)) };
  });
  return { about: "Written by `bun run state` from FORL's plant state: the day of the refinery from crude, hour by hour.", movers, hours };
}

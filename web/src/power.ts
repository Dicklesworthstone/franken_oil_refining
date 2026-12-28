/**
 * What the steam turbine gives over the day, and what the machines for the refinery's gas, the pumps for its liquids and all that cools it take, from a state file that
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
/** Something that carries heat away: what it takes [W], the heat [W], and what it moves for that, how much [kg/s] and how warm [K] when it comes. */
export interface Cooler {
  takes: number;
  heat: number;
  moves: number;
  kelvin: number;
}
export interface PowerHour {
  /** What the turbine gives [W]. */
  turbine: number;
  /** What each machine takes [W], and the gas that goes through it [kg/s], in the order of the machines. */
  takes: number[];
  gas: number[];
  /** The refinery's own gas for its heaters and boilers [kg/s]. The boilers burn what the heaters leave, so it sets the steam. */
  fuel: number;
  /** What each pump's motor takes [W], in the order of the pumps. */
  lifts: number[];
  /** The cooling tower's fans, which move air, and the refrigeration machine, which moves propane. */
  fans: Cooler;
  cold: Cooler;
}
export interface Power {
  about: string;
  movers: Mover[];
  /** The pumps, as the file names them. */
  pumps: string[];
  hours: PowerHour[];
}

/** The published share of its work that a machine with pistons keeps. The others lose more, and not the same in every step. */
const PISTONS = 0.88;

export function power({ head, rows }: State): Power {
  const times = [...new Set(rows.map((r) => r.time))];
  const table = new Map<string, number>();
  for (const r of rows) if (/^(MACHINES|PUMPS|TURBINE|FUELGAS\.0$|COOLING$|COOLING\/(fans|air)$|COLD$|COLD\/(machine|propane|before)$)/.test(r.object) && r.value !== undefined) table.set(`${r.time} ${r.object} ${r.quantity} ${r.unit}`, r.value);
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
  const pumps = [...new Set(head.get("lifts")!.map(([pump]) => pump!))];
  // Water has pumps too, and no stream that they lift.
  for (const r of rows) if (r.object.startsWith("PUMPS/") && r.quantity === "power" && !pumps.includes(r.object)) pumps.push(r.object);
  const hours = times.map((time): PowerHour => {
    const takes = names.map((name) => stepsOf(name).reduce((n, s) => n + get(time, s, "power", "W"), 0));
    const [all, turbine] = [takes.reduce((n, w) => n + w, 0), get(time, "TURBINE", "power", "W")];
    // The file adds the machines up itself, and says what the turbine has left beyond them.
    if (Math.abs(all - get(time, "MACHINES", "power", "W")) > 1 || Math.abs(turbine - all - get(time, "TURBINE", "power_left", "W")) > 1) throw Error(`The powers at ${time} s don't add up`);
    const lifts = pumps.map((name) => get(time, name, "power", "W"));
    if (Math.abs(lifts.reduce((n, w) => n + w, 0) - get(time, "PUMPS", "power", "W")) > 1) throw Error(`The pumps at ${time} s don't add up`);
    const cooler = (all: string, motor: string, moved: string, comes: string): Cooler => ({
      takes: Math.round(get(time, motor, "power", "W")),
      heat: Math.round(get(time, all, "cooled", "W")),
      moves: Number(get(time, moved, "mass_flow", "kg/s").toFixed(3)),
      kelvin: Number(get(time, comes, "temperature", "K").toFixed(2)),
    });
    const [fans, cold] = [cooler("COOLING", "COOLING/fans", "COOLING/air", "COOLING/air"), cooler("COLD", "COLD/machine", "COLD/propane", "COLD/before")];
    const rest = turbine - all - lifts.reduce((n, w) => n + w, 0) - fans.takes - cold.takes;
    if (Math.abs(rest - get(time, "TURBINE", "power_after_cold", "W")) > 3) throw Error(`What is left at ${time} s is not what the file says`);
    return { turbine: Math.round(turbine), takes: takes.map(Math.round), gas: names.map((name) => Number(get(time, `${name}.1`, "mass_flow", "kg/s").toFixed(4))), fuel: Number(get(time, "FUELGAS.0", "mass_flow", "kg/s").toFixed(4)), lifts: lifts.map(Math.round), fans, cold };
  });
  return { about: "Written by `bun run state` from FORL's plant state: the day of the refinery from crude, hour by hour.", movers, pumps: pumps.map((name) => name.replace("PUMPS/", "")), hours };
}

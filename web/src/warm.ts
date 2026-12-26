/**
 * How the crude warms up on its way to its heater, in the first hour of a state file that `crude_state` of `forl-flowsheet`
 * writes: every exchanger with the hot oil that it cools, in the order in which the crude meets them. `bun run state FILE`
 * puts it into `data/warm.json`.
 */
import type { State } from "./state";

export interface Exchanger {
  /** The hot oil, as the file names it, and the tray it was drawn from or the stripper it left. */
  hot: string;
  from: string;
  /** What it gives to the crude [W]. */
  gives: number;
  /** The hot oil and the crude, each ahead of the exchanger and behind it [K]. */
  cools: [number, number];
  warms: [number, number];
}
export interface Warm {
  about: string;
  exchangers: Exchanger[];
  /** The desalter stands behind this many of them. */
  desalted: number;
  /** The heater: what it gives [W], and the crude ahead of it and behind it [K]. */
  fire: { gives: number; warms: [number, number] };
}

export function warm({ head, rows }: State): Warm {
  const step = Number(head.get("step_s")![0]![0]);
  const first = rows.filter((r) => r.time === rows[0]!.time);
  const get = (object: string, quantity: string, unit: string) => {
    const row = first.find((r) => r.object === object && r.quantity === quantity);
    if (row?.value === undefined || row.unit !== unit) throw Error(`${object} has no ${quantity} in ${unit}`);
    return row.value;
  };
  const kelvin = (object: string) => Number(get(object, "temperature", "K").toFixed(2));
  const pipes = head.get("inside")!.map(([id, from, to]) => ({ id: id!, from: from!, to: to! }));
  const one = (what: string, has: (p: (typeof pipes)[number]) => boolean) => {
    const found = pipes.filter(has);
    if (found.length !== 1) throw Error(`${found.length} pipes are ${what}`);
    return found[0]!;
  };
  const exchangers: Exchanger[] = [];
  let desalted = 0;
  let crude = one("the crude's first", (p) => p.id === "PREHEAT/crude");
  while (crude.to !== "TOWER/heater") {
    const at = crude.to;
    const next = one(`crude out of ${at}`, (p) => p.from === at && p.id.startsWith("PREHEAT/"));
    if (at === "PREHEAT/desalter") desalted = exchangers.length;
    else {
      const hot = one(`hot into ${at}`, (p) => p.to === at && p !== crude);
      const warm = one(`hot out of ${at}`, (p) => p.from === at && p !== next);
      exchangers.push({
        hot: hot.id.replace(/\.hot$/, ""),
        from: hot.from,
        gives: Math.round(get(at, "heat_passed", "J") / step),
        cools: [kelvin(hot.id), kelvin(warm.id)],
        warms: [kelvin(crude.id), kelvin(next.id)],
      });
    }
    crude = next;
  }
  const behind = one("crude out of the heater", (p) => p.from === "TOWER/heater");
  return {
    about: "Written by `bun run state` from FORL's plant state: the first hour of the refinery from crude.",
    exchangers,
    desalted,
    fire: { gives: Math.round(get("TOWER/heater", "heat", "J") / step), warms: [kelvin(crude.id), kelvin(behind.id)] },
  };
}

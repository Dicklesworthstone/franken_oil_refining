/**
 * Cuts the crude tower out of the state that the example `crude_tower_state` of `forl-unitops` writes. `bun run state FILE`
 * puts it into `data/crude.json`, for the page to draw. Every stream's ends and every flow come from the file.
 */
import type { State } from "./state";

/** What a tray hands on: oil falls to the tray under it, and oil and steam rise to the one above. Flows in kg/s. */
export interface Tray {
  kelvin: number;
  pascal: number;
  liquid: number;
  vapor: number;
  steam: number;
  /** Densities of the liquid and of the vapor at the tray's own heat [kg/m3]. */
  thick: number;
  thin: number;
  /** What the refinery's thermometer on this tray read [K]. */
  measured?: number;
}
/** A small tower at the side that gives a product its last cleaning with steam. */
export interface Side {
  name: string;
  /** The tray that its oil comes from, and the one that its vapor goes back to. */
  from: number;
  back: number;
  draw: number;
  trays: Tray[];
}
/** Oil that is led out of the tower, cooled, and put back higher up. */
export interface Round {
  name: string;
  from: number;
  back: number;
  flow: number;
  hot: number;
  cold: number;
  watts: number;
}
export interface Product {
  name: string;
  /** The tray that it leaves by, if it goes straight from the tower to its pump. */
  tray?: number;
  flow: number;
  kelvin: number;
  measured?: number;
}
export interface Column {
  about: string;
  feed: { tray: number; flow: number; kelvin: number; vapor: number };
  /** Steam that enters under the lowest tray [kg/s]. */
  steam: number;
  trays: Tray[];
  sides: Side[];
  rounds: Round[];
  products: Product[];
  condenser: { watts: number; kelvin: number; reflux: number };
}

const UNITS: Record<string, string> = {
  temperature: "K", pressure: "Pa", heat: "J", gas_share: "kg/kg", liquid_density: "kg/m3", vapor_density: "kg/m3",
  liquid_flow: "kg/s", vapor_flow: "kg/s", steam_flow: "kg/s", mass_flow: "kg/s",
};

/** The tower in the first hour of the file, which is the tower as its refinery ran it. */
export function crude({ head, rows }: State): Column {
  const step = Number(head.get("step_s")![0]![0]);
  const first = new Map(rows.filter((r) => r.time === rows[0]!.time).map((r) => [`${r.object} ${r.quantity}`, r]));
  const get = (object: string, quantity: string, digits: number) => {
    const row = first.get(`${object} ${quantity}`);
    if (row?.value === undefined) throw Error(`${object} has no ${quantity}`);
    if (row.unit !== UNITS[quantity]) throw Error(`${object}: ${quantity} is in ${row.unit}, not in ${UNITS[quantity]}`);
    return Number(row.value.toFixed(digits));
  };
  const measured = (object: string) => {
    const line = head.get("measured")!.find((l) => l[0] === object && l[1] === "temperature");
    if (line && line[3] !== "K") throw Error(`${object} was measured in ${line[3]}, not in K`);
    return line && { measured: Number(line[2]) };
  };
  const tray = (object: string): Tray => ({
    kelvin: get(object, "temperature", 2),
    pascal: get(object, "pressure", 0),
    liquid: get(object, "liquid_flow", 2),
    vapor: get(object, "vapor_flow", 2),
    steam: get(object, "steam_flow", 3),
    thick: get(object, "liquid_density", 1),
    thin: get(object, "vapor_density", 3),
    ...measured(object),
  });
  const stack = (object: string) => Array.from({ length: Number(head.get("column")!.find((l) => l[0] === object)![1]) }, (_, i) => tray(`${object}.${i + 1}`));
  /** The number of the tray that a stream inside the tower leaves (1) or enters (2). */
  const end = (stream: string, side: 1 | 2) => {
    const place = head.get("inside")!.find((l) => l[0] === stream)?.[side] ?? "";
    if (!place.startsWith("CDU/tray.")) throw Error(`${stream} does not say which tray it ${side === 1 ? "leaves" : "enters"}`);
    return Number(place.slice("CDU/tray.".length));
  };
  const straight = (stream: string) => {
    const place = head.get("inside")!.find((l) => l[0] === stream)?.[1] ?? "";
    return place.startsWith("CDU/tray.") && { tray: end(stream, 1) };
  };
  /** The names that stand between two given pieces of text, in the lines under one key. */
  const between = (key: string, ahead: string, behind = "") => head.get(key)!.map((l) => l[0]!).filter((n) => n.startsWith(ahead) && n.endsWith(behind)).map((n) => n.slice(ahead.length, n.length - behind.length));
  return {
    about: "Written by `bun run state` from FORL's crude tower. `measured` is what the refinery's own thermometers read, from tests/fixtures/plant/figures.tsv.",
    feed: { tray: end("feed.crude", 2), flow: get("feed.crude", "mass_flow", 2), kelvin: get("feed.crude", "temperature", 2), vapor: get("feed.crude", "gas_share", 4) },
    steam: get("feed.steam", "mass_flow", 4),
    trays: stack("CDU/tray"),
    sides: between("column", "CDU/stripper.").map((name) => ({
      name,
      from: end(`CDU.draw.${name}`, 1),
      back: end(`CDU.vapors.${name}`, 2),
      draw: get(`CDU.draw.${name}`, "mass_flow", 2),
      trays: stack(`CDU/stripper.${name}`),
    })),
    rounds: between("inside", "CDU.pump.", ".hot").map((name) => ({
      name,
      from: end(`CDU.pump.${name}.hot`, 1),
      back: end(`CDU.pump.${name}.cold`, 2),
      flow: get(`CDU.pump.${name}.hot`, "mass_flow", 2),
      hot: get(`CDU.pump.${name}.hot`, "temperature", 2),
      cold: get(`CDU.pump.${name}.cold`, "temperature", 2),
      watts: Math.round(-get(`CDU/cooler.${name}`, "heat", 0) / step),
    })),
    products: head.get("connect")!.filter((l) => l[2] === "-").map(([stream]) => ({ name: stream!.replace("CDU.", ""), ...straight(stream!), flow: get(stream!, "mass_flow", 2), kelvin: get(stream!, "temperature", 2), ...measured(stream!) })),
    condenser: { watts: Math.round(-get("CDU/condenser", "heat", 0) / step), kelvin: get("CDU/condenser", "temperature", 2), reflux: get("CDU.reflux", "mass_flow", 2) },
  };
}

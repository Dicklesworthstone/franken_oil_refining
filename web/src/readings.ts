/** What the plant does in the hour that is on show, in a line: a few of the numbers that `Plant::balance` in `motion/src/lib.rs` gives, in its order. */
import { group } from "./format";

export function reads(facts: ArrayLike<number>): string {
  const at = (i: number) => facts[i]!;
  const items: [string, string][] = [
    ["Furnace", `${group(Math.round(at(1)))} °C`],
    ["Air drawn in", `${group(Math.round(at(3) / 10) * 10)} m³/h`],
    ["Steam raised", `${(at(9) / 1e6).toFixed(1)} MW`],
    ["Cooling water", `${at(12).toFixed(1)} °C`],
    ["Evaporating", `${(at(16) * 3.6).toFixed(1)} t/h`],
  ];
  return items.map(([name, value]) => `<span>${name} <b>${value}</b></span>`).join("");
}

/**
 * What the build asks the twin's physics for: the table of checks against real plants, the table of inputs with their
 * sources, how high the sun stood in every hour of the year, and the plant's balance at the hour that the page opens
 * with. All of it comes out of the same module that the page runs, so a number here is the page's own.
 */
import { readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { check_table, given_table, initSync, Plant, sun_height } from "../motion/dist/forl_web_motion.js";
import { hourAt, HOURS, indexOf, type Hour, type Year } from "./hours";
import type { Supplies } from "./figures/plant";

const root = resolve(import.meta.dir, "..");
initSync({ module: readFileSync(join(root, "motion/dist/forl_web_motion_bg.wasm")) });

export interface Check {
  what: string;
  ours: string;
  theirs: string;
  unit: string;
  /** How far ours is from theirs, as a share of theirs. */
  off: number;
  how: string;
  source: string;
  url: string;
}
export const checks: Check[] = check_table().split("\n").map((l) => {
  const [what, ours, theirs, unit, off, how, source, url] = l.split("\t") as [string, string, string, string, string, string, string, string];
  return { what, ours, theirs, unit, off: Number(off), how, source, url };
});
if (checks.length < 5) throw Error("The twin's checks did not run");

export interface Input {
  what: string;
  value: string;
  unit: string;
  source: string;
  url: string;
  at: string;
}
export const inputs: Input[] = given_table().split("\n").map((l) => {
  const [what, value, unit, source, url, at] = l.split("\t") as [string, string, string, string, string, string];
  return { what, value, unit, source, url, at };
});
/** The inputs under the source that each comes from: those with the most first, and this plant's own choices last. */
export const sources: [source: string, url: string, inputs: Input[]][] = (() => {
  const by = new Map<string, Input[]>();
  for (const i of inputs) by.set(i.source, [...(by.get(i.source) ?? []), i]);
  return [...by]
    .map(([source, all]): [string, string, Input[]] => [source, all[0]!.url, all])
    .sort((a, b) => Number(!a[1]) - Number(!b[1]) || b[2].length - a[2].length);
})();

export const year = JSON.parse(readFileSync(join(root, "data/weather.json"), "utf8")) as Year;
/** The year as the page loads it: with the height of the sun in each hour, to the nearest degree. */
year.year.sun = Array.from({ length: HOURS }, (_, i) => Math.round(sun_height(hourAt(year, i).unix)));
export const opened = indexOf(year, year.opening.utc);

/** The year's own extremes, and the two hours round the opening one. */
export const landmarks: [name: string, i: number][] = (() => {
  const all = Array.from({ length: HOURS }, (_, i) => hourAt(year, i));
  const most = (f: (h: Hour) => number) => all.reduce((best, h, i) => (f(h) > f(all[best]!) ? i : best), 0);
  return [
    ["New Year’s dawn", opened],
    ["Sunrise", opened + 1],
    ["Hottest hour", most((h) => h.celsius)],
    ["Hardest rain", most((h) => h.rain)],
    ["Strongest wind", most((h) => h.wind)],
    ["Coldest hour", most((h) => -h.celsius)],
  ];
})();

/** What `Plant::balance` says at these supplies, in the weather of an hour, or of the hour that the page opens with. */
export function balanceAt(s: Supplies, h?: Hour): Float64Array {
  const p = new Plant(1, new Float64Array([0, 13, -36, 40.5, 11, -9]));
  if (h) p.weather(h.celsius, h.dew, h.hpa, h.wind, h.from);
  p.set(s.hydrogen_umol / 5_000_000, s.steam_umol / 7_500_000, s.oxygen_umol / 4_000_000, 0.8, true);
  const b = p.balance();
  p.free();
  return b;
}

/** What the page maps. The build solves both; the browser can solve the first one again for itself. */
import type { Reply } from "../figure";

const steps = (from: number, to: number, by: number) => Array.from({ length: Math.round((to - from) / by) + 1 }, (_, i) => from + i * by);

/** Hydrogen against air for the eleven-unit train. Shares are kept in tenths of a percent. */
export const oil = {
  hydrogen: steps(0, 5_000_000, 200_000),
  air: steps(0, 600_000, 40_000),
  tenths: (part: bigint, whole: bigint) => Number((part * 1000n + whole / 2n) / whole),
};
export interface OilMap {
  steam_umol: number;
  sulfur: number[];
  nitrogen: number[];
}

/** Hydrogen against the cost of storage for the two-hour plan. The first two are ranges: tenths of a mole, millionths of a dollar. */
export const storage = {
  hydrogen: [15, 30] as const,
  carry: [0, 60_000] as const,
  choose: (r: Reply): "pass" | "deep" | "hold" | "buy" => (!r.buy_heavy ? "pass" : r.deep ? "deep" : BigInt(r.held_mg) > 0n ? "hold" : "buy"),
};
export interface StorageEdges {
  hydrogen: number;
  carry: number;
}

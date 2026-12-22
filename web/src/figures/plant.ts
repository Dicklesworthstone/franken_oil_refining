/** The console under the headline: three supplies, one number, and where the sulfur goes. */
import type { Fate } from "../client/plant";
import type { Figure, Reply } from "../figure";
import { group, html, percent, share } from "../format";
import { presets, range } from "../parts";
import { ledger } from "./fates";

export interface Supplies {
  [k: string]: number | string;
  hydrogen_umol: number;
  steam_umol: number;
  oxygen_umol: number;
}
export const normal = { hydrogen_umol: 2_500_000, steam_umol: 4_500_000, oxygen_umol: 1_500_000 };

const fig: Figure<Supplies, Reply> = {
  start: normal,
  load: (s, call) => call("sulfur", s),
  controls: (s) =>
    presets("Try a disruption", [
      ["Normal run", normal],
      ["Lose the air", { ...normal, oxygen_umol: 0 }],
      ["Run short of steam", { ...normal, steam_umol: 1_000_000 }],
      ["Starve the hydrogen", { ...normal, hydrogen_umol: 500_000 }],
    ]) +
    `<div class="dials">${range({ k: "hydrogen_umol", label: "Hydrogen", min: 0, max: 5_000_000, step: 50_000, value: s.hydrogen_umol, as: "umol", hue: "hydro" })}${range({ k: "steam_umol", label: "Steam", min: 0, max: 7_500_000, step: 50_000, value: s.steam_umol, as: "umol", hue: "steam" })}${range({ k: "oxygen_umol", label: "Air (O₂)", min: 0, max: 4_000_000, step: 50_000, value: s.oxygen_umol, as: "umol", hue: "air" })}</div>`,
  view(_, r) {
    if (r.refused) return `<p class="aside">${html(r.refused.why)}</p>`;
    const { charged, out, gap } = ledger(r);
    const bar = (id: Fate, n: bigint) => `<i class="${id}" style="flex-grow:${share(n, charged) * 1000}"></i>`;
    const cell = (id: Fate, n: bigint, label: string) => `<li class="${id}"><b>${percent(n, charged)}</b><span>${label}</span></li>`;
    return `<p class="big"><b>${percent(out.sulfur, charged)}</b><span>of the sulfur recovered as a product<small><i>${group(gap)}</i> of ${group(charged)} nanomoles missing</small></span></p><div class="spread" aria-hidden="true">${bar("sulfur", out.sulfur)}${bar("oil", out.oil)}${bar("gas", out.water + out.gas)}${bar("stack", out.stack)}</div><ul class="tally">${cell("oil", out.oil, "still in the oil")}${cell("gas", out.water + out.gas, "in water and gas")}${cell("stack", out.stack, "up the stack")}</ul>`;
  },
};
export default fig;

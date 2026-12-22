/** Two periods, one storage decision, one cargo on offer. `refinery_plan`, unchanged, and the map of its choices. */
import type { Figure, Reply } from "../figure";
import { cents, group, usd } from "../format";
import { choose, pad, range } from "../parts";
import { read } from "../store";
import { storage, type StorageEdges } from "./grids";

type S = { hydrogen_tenths_mol: number; carry_micro_usd: number; port: string };
interface D {
  plan: Reply;
  port: Reply | null;
}
const FEE = 50_000;
const [H0, H1] = storage.hydrogen;
const [C0, C1] = storage.carry;
const fig: Figure<S, D> = {
  start: { hydrogen_tenths_mol: 18, carry_micro_usd: 10_000, port: "open" },
  async load(s, call) {
    const base = { hydrogen_tenths_mol: s.hydrogen_tenths_mol, carry_micro_usd: s.carry_micro_usd };
    const [plan, port] = await Promise.all([
      call("plan", base),
      s.port === "open" ? null : call("port", { ...base, high_water: s.port !== "low", fee_micro_usd: s.port === "wait" ? FEE : 0 }),
    ]);
    return { plan, port };
  },
  controls: (s) =>
    choose({ k: "port", label: "At the dock", value: s.port, options: [["open", "Clear"], ["low", "Low tide"], ["wait", "5¢ wait fee"]] }) +
    range({ k: "hydrogen_tenths_mol", label: "Hydrogen for the heavy crude", min: H0, max: H1, step: 1, value: s.hydrogen_tenths_mol, as: "tenths", hue: "hydro" }) +
    range({ k: "carry_micro_usd", label: "Cost of storing clean oil", min: C0, max: C1, step: 2_500, value: s.carry_micro_usd, as: "cents", hue: "straw" }),
  say(s, { plan: p, port }) {
    const bought = port ? port.landed : p.buy_heavy;
    if (bought) return p.deep ? `Enough hydrogen to clean the heavy oil by itself. The plan earns <em class="g">${usd(p.contribution, 3)}</em>.` : `<em class="g">Hold light oil</em>, then blend it with the heavy crude to sell more at premium.`;
    if (port && p.buy_heavy) return s.port === "low" ? `At low tide the ship can’t reach the berth, so the plan <em class="g">never pays for it</em>.` : `The 5¢ waiting fee is more than the cargo would earn. <em class="g">Let it go.</em>`;
    return `At ${cents(s.carry_micro_usd)} a kilogram, storage eats the profit. <em class="g">Let the cargo go.</em>`;
  },
  view(s, { plan: p, port }) {
    const edge = read<StorageEdges>("storage");
    const bought = port ? port.landed : p.buy_heavy;
    const contribution = port ? port.contribution : p.contribution;
    const held = bought ? BigInt(p.held_mg) : 0n;
    const x = ((edge.hydrogen - 0.5 - H0) / (H1 - H0)) * 100;
    const y = 100 - ((edge.carry - C0) / (C1 - C0)) * 100;
    const plot = pad({
      x: ["hydrogen_tenths_mol", H0, H1, 1],
      y: ["carry_micro_usd", C0, C1, 2_500],
      at: [s.hydrogen_tenths_mol, s.carry_micro_usd],
      label: `Map of the plan’s choice by hydrogen and storage cost. It changes at ${edge.hydrogen / 10} mol of hydrogen and ${cents(edge.carry)} a kilogram.`,
      under: `<svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true"><rect class="r-hold" y="${y}" width="${x}" height="${100 - y}"/><rect class="r-pass" width="${x}" height="${y}"/><rect class="r-deep" x="${x}" width="${100 - x}" height="100"/></svg>`,
      over: `<span class="zone hold" style="left:3%;top:93%">Hold and blend</span><span class="zone pass" style="left:3%;top:5%">Let the cargo go</span><span class="zone deep" style="left:97%;top:5%">Clean it alone</span>`,
      xs: [15, 20, 25, 30].map((n) => [n, (n / 10).toFixed(1)]),
      ys: [0, 2, 4, 6].map((n) => [n * 1e4, `${n}¢`]),
      xName: "Hydrogen for the heavy crude, moles",
      yName: "Storage cost per kilogram",
    });
    const grams = (mg: bigint) => `${group(mg / 1000n)} g`;
    const step = (when: string, name: string, body: string, fill: number, cls: string) =>
      `<li class="${cls}"><span class="micro">${when}</span><i class="can"><u style="height:${fill}%"></u></i><b>${name}</b><p>${body}</p></li>`;
    const phantom = BigInt(p.fractional_gain);
    const premium = BigInt(p.late_premium_mg);
    return `<div class="split map-first">${plot}<div class="side"><ol class="hours">${step("Hour 1", "Run light", held ? `Sell most, keep ${grams(held)}.` : "Sell all of it now.", held ? 62 : 6, "on light")}${step("Between", held ? "Store" : "Empty tank", held ? `${cents(s.carry_micro_usd)} a kilogram.` : "Nothing held over.", held ? 62 : 6, held ? "on light" : "")}${step("Hour 2", bought ? "Run heavy" : "No second run", bought ? (p.deep ? "Deep-clean it, sell it alone." : `Blend ${grams(premium)} to premium.`) : "The offer is declined.", bought ? 88 : 4, bought ? "on heavy" : "")}</ol><dl class="sums"><div><dt>Plan earns</dt><dd>${usd(contribution, 3)}</dd></div><div><dt>Heavy cargo is worth</dt><dd>${usd(p.break_even, 3)}</dd></div><div><dt>It costs</dt><dd>${usd(p.quote, 3)}</dd></div></dl>${
      phantom > 0n
        ? `<p class="aside">A looser model that ran part of a charge would promise <b>${usd(phantom, 3)} more</b>. Nobody can run part of a charge, so FORL leaves it out.</p>`
        : ""
    }</div></div>`;
  },
};
export default fig;

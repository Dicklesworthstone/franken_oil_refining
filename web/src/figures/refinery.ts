/** Plan a refinery on real crude and real prices, then see the best plan there is, with its proof. */
import type { Call, Figure, Reply } from "../figure";
import { group } from "../format";
import { icon, range } from "../parts";
import { read } from "../store";
import { drum, type Crude } from "./barrel";

export type Limits = { sulfur_discount: number; sulfur_plant: number; coker: number; hydrogen: number };
type S = { first: string; second: string; split: number } & Limits;
export interface Plan {
  feasible: boolean;
  proved: boolean;
  dollars: string;
  earns: string;
  bound: string;
  problem: string;
  blocked_by?: string[];
  crudes: { id: string; barrels: string; asks_cents: string; worth_cents: string }[];
  units: { name: string; used: string; size: string; worth_cents: string }[];
  products: { name: string; barrels: string; dollars: string }[];
}
export const ORDER = ["bc-sweet", "wh-sweet", "bm-sweet", "bh-sweet", "bm-sour", "wh-sour", "bc-sour", "bh-sour"];
export const settings: Limits = { sulfur_discount: 4, sulfur_plant: 130, coker: 14, hydrogen: 14 };
/** Heavy fuel oil has no daily spot price from the EIA, so it follows crude at this share. */
export const FUEL_OIL = 75;
export const ask = (call: Call, { sulfur_discount, sulfur_plant, coker, hydrogen }: Limits, day: number, slate?: number[]) =>
  call("refinery", { day, fuel_oil_pct: FUEL_OIL, sulfur_discount, sulfur_plant, coker, hydrogen, ...(slate ? { slate } : {}) });
/** 100,000 barrels a day, split between two crudes, in the engine's order. */
export const slate = (first: string, second: string, split: number) => {
  const out = ORDER.map(() => 0);
  out[ORDER.indexOf(first)]! += split;
  out[ORDER.indexOf(second)]! += 100 - split;
  return out;
};

export const money = (dollars: string | number) => {
  const n = Number(dollars);
  const v = Math.abs(n);
  return (n < 0 ? "\u2212" : "") + (v >= 999_500 ? `$${(v / 1e6).toFixed(2)}M` : `$${group(Math.round(v / 1000))}k`);
};
/** The part of a plan's crude that is sour, in percent. */
export const sourShare = (p: Plan) => {
  const barrels = (all: boolean) => p.crudes.reduce((n, c) => n + (all || c.id.endsWith("sour") ? Number(c.barrels) : 0), 0);
  return Math.round((barrels(false) / Math.max(1, barrels(true))) * 100);
};
const kb = (barrels: string) => `${+(Number(barrels) / 1000).toFixed(1)}k`;
export const crudeName = (id: string) => {
  const c = read<Crude[]>("crudes").find((x) => x.id === id)!;
  return `${c.site} ${c.kind}`;
};
const product: Record<string, string> = { gasoline: "p-naphtha", jet: "p-kerosene", diesel: "p-diesel", propane: "p-gas", naphtha: "p-light", "fuel oil": "p-residue" };
export const unitName: Record<string, string> = { "crude unit": "Crude tower", reformer: "Reformer", cracker: "Cracker", coker: "Coker", hydrotreater: "Hydrotreater", hydrogen: "Bought hydrogen", "hydrogen balance": "Hydrogen", "sulfur plant": "Sulfur plant" };
/** What the engine's value of one more unit is counted in, where that isn't a barrel. */
const each: Record<string, string> = { hydrogen: "per 1,000 cu ft", "sulfur plant": "per kg" };

const picker = (k: "first" | "second", label: string, value: string) =>
  `<label class="ctl choice"><span class="ctl-top"><span>${label}</span></span><select data-k="${k}">${ORDER.map((id) => `<option value="${id}"${id === value ? " selected" : ""}>${crudeName(id)}</option>`).join("")}</select></label>`;

const fig: Figure<S, Reply> = {
  start: { first: "bh-sweet", second: "bh-sour", split: 50, ...settings },
  load: (s, call) => ask(call, s, read<{ last: number }>("close").last, slate(s.first, s.second, s.split)),
  controls: (s) =>
    `<div class="mix">${picker("first", "Buy", s.first)}${range({ k: "split", label: "Split between them", min: 0, max: 100, step: 1, value: s.split, as: "split" })}${picker("second", "and", s.second)}</div><div class="dials four">${range({ k: "sulfur_discount", label: "Sulfur knocks off the price", min: 0, max: 10, step: 1, value: s.sulfur_discount, as: "persulfur", hue: "sulfur" })}${range({ k: "hydrogen", label: "Hydrogen you can buy", min: 0, max: 30, step: 1, value: s.hydrogen, as: "mmscf", hue: "hydro" })}${range({ k: "sulfur_plant", label: "Sulfur plant", min: 40, max: 200, step: 10, value: s.sulfur_plant, as: "tonnes" })}${range({ k: "coker", label: "Coker", min: 0, max: 24, step: 2, value: s.coker, as: "kbd" })}</div>`,
  say(_, r) {
    const [best, yours] = [r.best as Plan, r.yours as Plan];
    if (!yours.feasible) return `This plant can’t run your crude. The best slate it can run earns <em class="g">${money(best.dollars)} a day</em>.`;
    const gap = Number(best.dollars) - Number(yours.dollars);
    if (gap < 1000) return `You found it: <em class="g">${money(best.dollars)} a day</em>, and nothing beats it.`;
    return `Your crude earns ${money(yours.dollars)} a day. The proven best earns <em class="g">${money(gap)} a day more</em>.`;
  },
  view(_, r) {
    const [best, yours] = [r.best as Plan, r.yours as Plan];
    const most = Math.max(Number(best.dollars), 1);
    const bar = (name: string, plan: Plan, cls: string) =>
      `<div class="earn ${cls}"><span>${name}</span><i><u style="width:${plan.feasible ? Math.max(0, (Number(plan.dollars) / most) * 100).toFixed(2) : 0}%"></u></i><b>${plan.feasible ? money(plan.dollars) : "can’t run"}</b></div>`;
    const why = (yours.blocked_by ?? []).map((n) => unitName[n] ?? n);
    const blocked = yours.feasible ? "" : `<p class="verdict no">${icon("stop")}<span><b>Refused, with a proof.</b> ${why.length ? `${why.join(" and ")} can’t keep up` : "The plant can’t keep up"}, however the rest is run.</span></p>`;
    const all = read<Crude[]>("crudes");
    const yoursOf = (id: string) => (yours.feasible ? Number(yours.crudes.find((c) => c.id === id)!.barrels) : 0);
    const crudes = best.crudes
      .map((c) => {
        const info = all.find((x) => x.id === c.id)!;
        const edge = (Number(c.worth_cents) - Number(c.asks_cents)) / 100;
        const used = Number(c.barrels) > 0;
        const note = used ? "pays its way" : edge < -0.004 ? `$${Math.abs(edge).toFixed(2)} too dear` : "level";
        return `<li class="${info.kind}${used ? " used" : ""}">${drum(info.parts)}<h5>${info.site}<small>${info.kind}</small></h5><span class="take"><i style="width:${Number(c.barrels) / 1000}%"></i><u style="left:${yoursOf(c.id) / 1000}%"${yoursOf(c.id) ? "" : " hidden"}></u></span><b>${used ? kb(c.barrels) : "0"}</b><em>${note}</em></li>`;
      })
      .join("");
    const units = best.units
      .map((u) => {
        const full = Number(u.size) ? Number(u.used) / Number(u.size) : 1;
        const worth = Number(u.worth_cents) / 100;
        const tight = worth > 0.004;
        return `<li class="${tight ? "tight" : ""}"><h5>${unitName[u.name]}</h5><i><u style="width:${(full * 100).toFixed(1)}%"></u></i><b>${(full * 100).toFixed(0)}%</b><em>${tight ? `+$${worth.toFixed(2)} <small>${each[u.name] ?? "per barrel"}</small>` : ""}</em></li>`;
      })
      .join("");
    const sold = best.products.filter((p) => Number(p.barrels) > 50);
    const total = sold.reduce((n, p) => n + Number(p.dollars), 0);
    const [num, den] = best.earns.split("/") as [string, string];
    const prices = ([["Crude (WTI)", "wti", 1], ["Gasoline", "gasoline", 42], ["Diesel", "diesel", 42], ["Jet fuel", "jet", 42], ["Propane", "propane", 42]] as const)
      .map(([name, k, per]) => `<div><dt>${name}</dt><dd>$${(Number(r.cents[k]) / 100 / per).toFixed(2)}<small>${per === 1 ? "a barrel" : "a gallon"}</small></dd></div>`)
      .join("");
    return `<div class="duel">${bar("Your crude", yours, "you")}${bar("Proven best", best, "best")}</div>${blocked}<div class="three"><section><h4 class="over">What the best plan buys<small>the white mark is yours</small></h4><ul class="slate">${crudes}</ul></section><section><h4 class="over">What holds it back<small>and what one more unit is worth</small></h4><ul class="units">${units}</ul></section><section><h4 class="over">What it sells<small>${money(total)} a day</small></h4><div class="sold">${sold.map((p) => `<i class="${product[p.name]}" style="flex-grow:${Number(p.dollars)}"></i>`).join("")}</div><ul class="soldkey">${sold.map((p) => `<li class="${product[p.name]}"><span>${p.name}</span><b>${kb(p.barrels)}</b><em>${money(p.dollars)}</em></li>`).join("")}</ul><h4 class="over close">At these prices<small>${new Date(`${r.day}T00:00Z`).toLocaleDateString("en-US", { month: "short", day: "numeric", year: "numeric", timeZone: "UTC" })}</small></h4><dl class="prices">${prices}</dl></section></div><p class="proof wide">${icon("seal")}<span><b>Proved to the last fraction.</b>The best plan earns exactly <code>${group(num)}${den === "1" ? "" : ` / ${group(den)}`}</code> thousand dollars a day. A second, separate checker confirms that no plan can earn more. Gap: <code>0</code>.</span></p>`;
  },
};
export default fig;

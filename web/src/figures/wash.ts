/** When does washing a heat exchanger pay? `wash_day` on a real refinery's own thermometers, with the day and the prices set by the visitor. */
import type { Figure, Reply } from "../figure";
import { group } from "../format";
import { icon, choose, range } from "../parts";

type S = { campaign: string; day: number; wash_usd: number; fuel_cents_gj: number };
interface Reading {
  day: number;
  kw: number;
  clean_kw: number;
  crude_out_tenths_c: number;
  loss_usd: number;
  average_usd: number;
}
export interface Wash extends Reply {
  days: Reading[];
  /** Dollars a day of a run that ends on day 1, 2, 3 and so on. */
  ends: number[];
  wash_on: number | null;
  best: number;
  last: number;
  days_out: number;
}

/** The three runs that began with a clean exchanger, by the names that the paper gives them. */
export const runs: [string, string, string][] = [
  ["E05-P1", "First exchanger", "first run"],
  ["E05-P3", "The same", "after a full cleaning"],
  ["E02-P2", "Second exchanger", "second run"],
];
/** The slider ends here, so that each of its days is one that every run has. */
export const LAST = 270;
const usd = (n: number) => `$${group(Math.round(n))}`;
/** What a run costs a day if it ends on this day. */
export const costs = (r: Wash, day: number) => r.ends[day - 1]!;
/** A reading holds until the next one. */
const on = (r: Wash, day: number) => r.days.findLast((d) => d.day <= day)!;
const W = 1000;
const H = 260;

const fig: Figure<S, Wash> = {
  start: { campaign: "E05-P3", day: 60, wash_usd: 55_300, fuel_cents_gj: 400 },
  load: async (s, call) => {
    const r = await call("wash", { campaign: s.campaign, wash_usd: s.wash_usd, fuel_cents_gj: s.fuel_cents_gj });
    if (!r.ok) throw Error(r.error);
    return r as Wash;
  },
  controls: (s) =>
    choose({ k: "campaign", label: "Whose thermometers", value: s.campaign, options: runs }) +
    range({ k: "day", label: "You wash it on", min: 5, max: LAST, step: 1, value: s.day, as: "dayof" }) +
    range({ k: "wash_usd", label: "A wash costs", min: 15_300, max: 205_300, step: 5_000, value: s.wash_usd, as: "dollars" }) +
    range({ k: "fuel_cents_gj", label: "Fuel gas costs", min: 200, max: 1600, step: 50, value: s.fuel_cents_gj, as: "gigajoule" }),
  say({ day }, r) {
    const yours = costs(r, day);
    if (r.wash_on === null) return `At these prices FORL would <em class="g">keep it running</em> to the end of the readings. A wash on day ${day} costs ${usd(yours)} a day, dirt included.`;
    const forl = costs(r, r.wash_on);
    const year = (yours - forl) * 365;
    if (Math.abs(year) < 0.01 * forl * 365) return `Good eye. Day ${day} costs what FORL’s day ${r.wash_on} does, <em class="g">${usd(forl)} a day</em>.`;
    const about = `${usd(Math.round(Math.abs(year) / 1000) * 1000)} a year`;
    if (year < 0) return `Day ${day} beats FORL’s day ${r.wash_on} by <em class="g">about ${about}</em>. You know what came after, and FORL didn’t.`;
    return `Day ${day} is ${day < r.wash_on ? "too early" : "too late"}. FORL washes on day ${r.wash_on} and saves <em class="g">about ${about}</em>.`;
  },
  view({ day }, r) {
    const now = on(r, day);
    const least = costs(r, r.best);
    const top = Math.ceil((Math.max(least * 2.2, ...r.days.map((d) => d.loss_usd)) * 1.06) / 200) * 200;
    const x = (d: number) => (d / r.last) * W;
    const y = (v: number) => H - (Math.min(v, top * 1.2) / top) * H;
    const left = (d: number) => `${((d / r.last) * 100).toFixed(2)}%`;
    // The dirt's cost goes in steps, because a reading is all that anybody knows until the next one.
    const steps = r.days.map((d, i) => `${i ? "H" : "M"}${x(d.day).toFixed(1)}${i ? "V" : " "}${y(d.loss_usd).toFixed(1)}`).join("") + `H${W}`;
    const run = r.ends.map((v, i) => `${i ? "L" : "M"}${x(i + 1).toFixed(1)} ${y(v).toFixed(1)}`).join("");
    const months = [50, 100, 150, 200, 250, 300].filter((d) => d < r.last - 8);
    const marks = r.days
      .map((d, i) => {
        const wash = d.loss_usd >= d.average_usd;
        const until = r.days[i + 1]?.day ?? r.last;
        return `<i class="${wash ? "wash" : "wait"}${d === now ? " on" : ""}" style="flex-grow:${until - d.day}" title="Day ${d.day}: ${wash ? "wash" : "wait"}"></i>`;
      })
      .join("");
    const cell = (label: string, value: string) => `<div><dt>${label}</dt><dd>${value}</dd></div>`;
    const each = (at: number) => `${usd(costs(r, at))} a day`;
    return `<div class="yearplot washplot"><p class="axis-top">${usd(top)} a day</p><div class="trace"><svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="What the crust costs on each day, and what a run costs a day if it ends then"><path class="grid" d="M0 ${H / 2}H${W}M0 ${H / 4}H${W}M0 ${(H * 3) / 4}H${W}"/><path class="fill" d="${steps}V${H}H0Z"/><path class="ridge" d="${steps}"/><path class="whole-run" d="${run}"/>${r.wash_on === null ? "" : `<path class="said" d="M${x(r.wash_on).toFixed(1)} 0V${H}"/>`}<path class="at" d="M${x(day).toFixed(1)} 0V${H}"/></svg><b class="dot" style="left:${left(day)};top:${((Math.max(0, y(costs(r, day))) / H) * 100).toFixed(2)}%"></b></div><div class="washstrip" aria-hidden="true">${marks}</div><ol class="xs" aria-hidden="true">${months.map((d, i) => `<li style="left:${left(d)}">${i ? "" : "day "}${d}</li>`).join("")}</ol></div><p class="key"><span><i class="k-fill"></i>What the crust costs that day</span><span><i class="k-run"></i>What the whole run costs a day, wash included</span><span><i class="k-wait"></i>FORL says wait</span><span><i class="k-wash"></i>FORL says wash</span></p><dl class="sums">${cell(`You, on day ${day}`, each(day))}${r.wash_on === null ? cell("FORL, on no day yet", "keep it running") : cell(`FORL, on day ${r.wash_on}`, each(r.wash_on))}${cell(`Best of all, day ${r.best}, seen afterwards`, each(r.best))}${cell(`Heat passed on, day ${now.day}`, `${(now.kw / 1e3).toFixed(1)} MW, clean ${(now.clean_kw / 1e3).toFixed(1)} MW`)}${cell("Crude leaves it at", `${(now.crude_out_tenths_c / 10).toFixed(0)} °C`)}${cell(`At the readings’ end, day ${r.last}`, each(r.last))}</dl><p class="verdict ok">${icon("check")}The rule needs no forecast: wash on the first day whose crust costs more than the run has cost a day so far</p>`;
  },
};
export default fig;

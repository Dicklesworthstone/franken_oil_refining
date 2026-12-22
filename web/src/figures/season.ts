/** A year of real trading days: the refinery replanned for each one, and each plan proved. */
import type { Call, Figure } from "../figure";
import { group } from "../format";
import { icon } from "../parts";
import { read } from "../store";
import { FUEL_OIL, money, settings, slate } from "./refinery";

export interface Day {
  day: string;
  dollars: string;
  sour: string;
  crude: string;
  gasoline: string;
  diesel: string;
  jet: string;
  proved: boolean;
  /** What one half-and-half recipe, never changed, would have earned that day. */
  fixed: string;
}
export const replanning = (days: Day[]) => days.reduce((n, q) => n + Number(q.dollars) - Number(q.fixed), 0);
type S = { at: number; again: number };
interface D {
  days: Day[];
  ms?: number;
}
/** Days solved in one request, so the count can move while it works. */
const RUN = 10;
const solved = new Map<number, Promise<D>>();
export async function year(call: Call, total: number, again = 0, note?: (text: string) => void): Promise<D> {
  const start = performance.now();
  const days: Day[] = [];
  for (let from = 0; from < total; from += RUN) {
    const r = await call("season", { from, to: Math.min(total, from + RUN), fuel_oil_pct: FUEL_OIL, ...settings, slate: slate("wh-sweet", "bm-sour", 50), ...(again ? { again } : {}) });
    if (!r.ok) throw Error(r.error);
    days.push(...r.plans);
    note?.(`Planned ${days.length} of ${total} days…`);
  }
  return { days, ms: performance.now() - start };
}
const nice = (iso: string, long = false) => new Date(`${iso}T00:00Z`).toLocaleDateString("en-US", { month: long ? "long" : "short", day: "numeric", ...(long ? { year: "numeric" } : {}), timeZone: "UTC" });
const W = 1000;
const H = 250;

const fig: Figure<S, D> = {
  start: { at: 249, again: 0 },
  load(s, call, note) {
    const kept = read<Day[]>("season");
    if (!s.again) return Promise.resolve({ days: kept });
    let job = solved.get(s.again);
    if (!job) solved.set(s.again, (job = year(call, kept.length, s.again, note)));
    return job;
  },
  controls: (s) => {
    const days = read<Day[]>("season");
    return `<label class="ctl range day"><span class="ctl-top"><span>Trading day</span></span><input type="range" data-k="at" data-num min="0" max="${days.length - 1}" step="1" value="${s.at}" style="--at:${(s.at / (days.length - 1)) * 100}%"></label>`;
  },
  say(s, { days }) {
    const d = days[s.at]!;
    const sour = Math.round((Number(d.sour) / Math.max(1, Number(d.crude))) * 100);
    return `On ${nice(d.day, true)}, the best plan ran <em class="g">${sour}% sour crude</em> and cleared ${money(d.dollars)}.`;
  },
  view(s, { days, ms }) {
    const top = Math.max(...days.map((d) => Number(d.dollars))) * 1.08;
    const n = days.length;
    const x = (i: number) => (i / (n - 1)) * W;
    const y = (v: number) => H - (v / top) * H;
    const d = days[s.at]!;
    const share = (q: Day) => Number(q.sour) / Math.max(1, Number(q.crude));
    const area = days.map((q, i) => `${i ? "L" : "M"}${x(i).toFixed(1)} ${y(Number(q.dollars)).toFixed(1)}`).join("");
    let strip = "";
    for (let i = 0; i < n; ) {
      let k = 1;
      while (i + k < n && Math.abs(share(days[i + k]!) - share(days[i]!)) < 0.02) k++;
      strip += `<i style="flex-grow:${k};--sour:${(share(days[i]!) * 100).toFixed(0)}%"></i>`;
      i += k;
    }
    const months = days.flatMap((q, i) => (i > 6 && i < n - 8 && q.day.slice(5, 7) !== days[i - 1]!.day.slice(5, 7) && Number(q.day.slice(5, 7)) % 2 === 1 ? [`<li style="left:${((i / (n - 1)) * 100).toFixed(2)}%">${nice(q.day).split(" ")[0]}</li>`] : []));
    const best = days.reduce((a, b) => (Number(b.dollars) > Number(a.dollars) ? b : a));
    const plans = new Set(days.map((q) => Math.round(share(q) * 100))).size;
    const cell = (label: string, value: string) => `<div><dt>${label}</dt><dd>${value}</dd></div>`;
    return `<div class="yearplot"><p class="axis-top">${money(top)} a day</p><div class="trace"><svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="What the best plan earned on each of ${n} trading days"><path class="grid" d="M0 ${H / 2}H${W}M0 ${H / 4}H${W}M0 ${(H * 3) / 4}H${W}"/><path class="fill" d="${area}L${W} ${H}L0 ${H}Z"/><path class="ridge" d="${area}"/><path class="at" d="M${x(s.at).toFixed(1)} 0V${H}"/></svg><b class="dot" style="left:${((s.at / (n - 1)) * 100).toFixed(2)}%;top:${((y(Number(d.dollars)) / H) * 100).toFixed(2)}%"></b></div><div class="sourstrip" aria-hidden="true">${strip}</div><ol class="xs" aria-hidden="true">${months.join("")}</ol></div><p class="key"><span><i class="k-fill"></i>What the best plan earns</span><span><i class="k-sweet"></i>All sweet crude</span><span><i class="k-sour"></i>All sour</span></p><div class="year-foot"><dl class="sums">${cell("That day’s best plan", money(d.dollars))}${cell("Gasoline", `${group(Math.round(Number(d.gasoline) / 100) * 100)} bbl`)}${cell("Diesel", `${group(Math.round(Number(d.diesel) / 100) * 100)} bbl`)}${cell("Best day of the year", `${nice(best.day)}, ${money(best.dollars)}`)}${cell("Replanning every day adds", `${money(replanning(days))} a year`)}${cell("Compared with", "one fixed 50/50 recipe")}</dl><div class="again"><button type="button" class="btn sm" data-add="again:1">Plan all ${n} days on this device</button><p class="micro" role="status" data-note>${ms ? `${n} days planned and proved in ${(ms / 1000).toFixed(1)} s, on your machine` : `${icon("check")}${days.every((q) => q.proved) ? `All ${n} plans proved, ${plans} different crude mixes` : ""}`}</p></div></div>`;
  },
};
export default fig;

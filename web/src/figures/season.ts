/** Twenty-eight years of real monthly prices: the refinery replanned for each month, and each plan proved. */
import type { Call, Figure } from "../figure";
import { group, nice } from "../format";
import { icon } from "../parts";
import { read } from "../store";
import { money, settings, slate } from "./refinery";

/** Amounts are for one day at that month's prices. */
export interface Month {
  month: string;
  dollars: string;
  sour: string;
  crude: string;
  gasoline: string;
  diesel: string;
  jet: string;
  proved: boolean;
  /** What one half-and-half recipe, never changed, would have earned. */
  fixed: string;
}
/** Dollars a year, on the average of all the months. */
export const replanning = (months: Month[]) => (months.reduce((n, q) => n + Number(q.dollars) - Number(q.fixed), 0) / months.length) * 365;
type S = { at: number; again: number };
interface D {
  months: Month[];
  ms?: number;
}
/** Months solved in one request, so the count can move while it works. */
const RUN = 10;
const solved = new Map<number, Promise<D>>();
export async function planned(call: Call, total: number, again = 0, note?: (text: string) => void): Promise<D> {
  const start = performance.now();
  // Without a discount for sulfur in the request, each month has its own.
  const { sulfur_discount: _, ...plant } = settings;
  const months: Month[] = [];
  for (let from = 0; from < total; from += RUN) {
    const r = await call("season", { from, to: Math.min(total, from + RUN), ...plant, slate: slate("wh-sweet", "bm-sour", 50), ...(again ? { again } : {}) });
    if (!r.ok) throw Error(r.error);
    months.push(...r.plans);
    note?.(`Planned ${months.length} of ${total} months…`);
  }
  return { months, ms: performance.now() - start };
}
const W = 1000;
const H = 250;

const fig: Figure<S, D> = {
  start: { at: 217, again: 0 },
  load(s, call, note) {
    const kept = read<Month[]>("season");
    if (!s.again) return Promise.resolve({ months: kept });
    let job = solved.get(s.again);
    if (!job) solved.set(s.again, (job = planned(call, kept.length, s.again, note)));
    return job;
  },
  controls: (s) => {
    const months = read<Month[]>("season");
    return `<label class="ctl range day"><span class="ctl-top"><span>Month</span></span><input type="range" data-k="at" data-num min="0" max="${months.length - 1}" step="1" value="${s.at}" style="--at:${(s.at / (months.length - 1)) * 100}%"></label>`;
  },
  say(s, { months }) {
    const d = months[s.at]!;
    const sour = Math.round((Number(d.sour) / Math.max(1, Number(d.crude))) * 100);
    return `At the prices of ${nice(d.month)}, the best plan ran <em class="g">${sour}% sour crude</em> and cleared ${money(d.dollars)} a day.`;
  },
  view(s, { months, ms }) {
    const top = Math.max(...months.map((d) => Number(d.dollars))) * 1.08;
    const n = months.length;
    const x = (i: number) => (i / (n - 1)) * W;
    const y = (v: number) => H - (v / top) * H;
    const d = months[s.at]!;
    const share = (q: Month) => Number(q.sour) / Math.max(1, Number(q.crude));
    const area = months.map((q, i) => `${i ? "L" : "M"}${x(i).toFixed(1)} ${y(Number(q.dollars)).toFixed(1)}`).join("");
    let strip = "";
    for (let i = 0; i < n; ) {
      let k = 1;
      while (i + k < n && Math.abs(share(months[i + k]!) - share(months[i]!)) < 0.02) k++;
      strip += `<i style="flex-grow:${k};--sour:${(share(months[i]!) * 100).toFixed(0)}%"></i>`;
      i += k;
    }
    const year = (q: Month) => Number(q.month.slice(0, 4));
    const years = months.flatMap((q, i) => (i && year(q) !== year(months[i - 1]!) && year(q) % 5 === 0 ? [`<li style="left:${((i / (n - 1)) * 100).toFixed(2)}%">${year(q)}</li>`] : []));
    const best = months.reduce((a, b) => (Number(b.dollars) > Number(a.dollars) ? b : a));
    const plans = new Set(months.map((q) => Math.round(share(q) * 100))).size;
    const cell = (label: string, value: string) => `<div><dt>${label}</dt><dd>${value}</dd></div>`;
    return `<div class="yearplot"><p class="axis-top">${money(top)} a day</p><div class="trace"><svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="What the best plan earned at the prices of each of ${n} months"><path class="grid" d="M0 ${H / 2}H${W}M0 ${H / 4}H${W}M0 ${(H * 3) / 4}H${W}"/><path class="fill" d="${area}L${W} ${H}L0 ${H}Z"/><path class="ridge" d="${area}"/><path class="at" d="M${x(s.at).toFixed(1)} 0V${H}"/></svg><b class="dot" style="left:${((s.at / (n - 1)) * 100).toFixed(2)}%;top:${((y(Number(d.dollars)) / H) * 100).toFixed(2)}%"></b></div><div class="sourstrip" aria-hidden="true">${strip}</div><ol class="xs" aria-hidden="true">${years.join("")}</ol></div><p class="key"><span><i class="k-fill"></i>What the best plan earns</span><span><i class="k-sweet"></i>All sweet crude</span><span><i class="k-sour"></i>All sour</span></p><div class="year-foot"><dl class="sums">${cell("That month’s best plan", `${money(d.dollars)} a day`)}${cell("Gasoline", `${group(Math.round(Number(d.gasoline) / 100) * 100)} bbl`)}${cell("Diesel", `${group(Math.round(Number(d.diesel) / 100) * 100)} bbl`)}${cell("Best month of all", `${nice(best.month, false)}, ${money(best.dollars)}`)}${cell("Replanning every month adds", `${money(replanning(months))} a year`)}${cell("Compared with", "one fixed 50/50 recipe")}</dl><div class="again"><button type="button" class="btn sm" data-add="again:1">Plan all ${n} months on this device</button><p class="micro" role="status" data-note>${ms ? `${n} months planned and proved in ${(ms / 1000).toFixed(1)} s, on your machine` : `${icon("check")}${months.every((q) => q.proved) ? `All ${n} plans proved, ${plans} different crude mixes` : ""}`}</p></div></div>`;
  },
};
export default fig;

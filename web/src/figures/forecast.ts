/** The 14 forecasts in forecasts/wk0, as registered. Every number is read from the registration files at build time. */
import type { Question } from "../data";
import type { Figure } from "../figure";
import { read } from "../store";

const day = (iso: string, year = true) => new Date(iso).toLocaleDateString("en-US", { day: "numeric", month: "long", ...(year ? { year: "numeric" } : {}), timeZone: "UTC" });
/** Quantiles run from 5% to 95% in steps of 5. */
const q = (v: number[], level: number) => v[Math.round(level / 5) - 1]!;
export const say = (x: Question, v: number) => (x.unit === "percent" ? `${v.toFixed(1)}%` : `${(v / 1000).toFixed(1)}M`);

/** One axis for all fourteen: how far above or below the baseline's middle value, in percent of it. */
const SPAN = 32;
const from = (x: Question, v: number) => (v / q(x.baseline.values, 50) - 1) * 100;
const at = (p: number) => 50 + (Math.max(-SPAN, Math.min(SPAN, p)) / SPAN) * 50;
export function bands(x: Question): string {
  const band = (v: number[], cls: string) => {
    const [a, b, c, d] = [5, 25, 75, 95].map((l) => at(from(x, q(v, l)))) as [number, number, number, number];
    return `<i class="${cls} wide" style="left:${a.toFixed(2)}%;width:${(d - a).toFixed(2)}%"></i><i class="${cls} half" style="left:${b.toFixed(2)}%;width:${(c - b).toFixed(2)}%"></i><u class="${cls}" style="left:${at(from(x, q(v, 50))).toFixed(2)}%"></u>`;
  };
  return band(x.baseline.values, "base") + band(x.forecast, "ours");
}

/** Each registered level carries the same weight; a smooth bump on every one adds up to the shape. */
export function bump(v: number[], xs: number[], least: number): number[] {
  const wide = 0.42 * (q(v, 75) - q(v, 25)) + least;
  return xs.map((x) => v.reduce((n, m) => n + Math.exp(-0.5 * ((x - m) / wide) ** 2), 0) / wide);
}

/** The picked forecast as a curve of its quantiles: how the chance is spread between them. */
function curve(x: Question): string {
  const all = [...x.forecast, ...x.baseline.values];
  const [lo, hi] = [Math.min(...all), Math.max(...all)];
  const room = (hi - lo) * 0.12 || 1;
  const px = (v: number) => ((v - lo + room) / (hi - lo + 2 * room)) * 600;
  const xs = Array.from({ length: 73 }, (_, i) => lo - room + (i / 72) * (hi - lo + 2 * room));
  const [ours, base] = [x.forecast, x.baseline.values].map((v) => bump(v, xs, (hi - lo) * 0.012)) as [number[], number[]];
  const top = Math.max(...ours, ...base);
  const path = (ys: number[]) => `M0 150L${ys.map((y, i) => `${px(xs[i]!).toFixed(1)} ${(150 - (y / top) * 134).toFixed(1)}`).join("L")}L600 150Z`;
  const rough = (hi - lo) / 4;
  const mag = 10 ** Math.floor(Math.log10(rough));
  const step = [1, 2, 5, 10].map((m) => m * mag).find((m) => m >= rough)!;
  const ticks: number[] = [];
  for (let t = Math.ceil(lo / step) * step; t <= hi; t += step) ticks.push(t);
  return `<div class="curve"><svg viewBox="0 0 600 152" preserveAspectRatio="none" aria-hidden="true"><path class="base" d="${path(base)}"/><path class="ours" d="${path(ours)}"/><path class="mid base" d="M${px(q(x.baseline.values, 50)).toFixed(1)} 8V150"/><path class="mid ours" d="M${px(q(x.forecast, 50)).toFixed(1)} 8V150"/></svg><ol class="xs" aria-hidden="true">${ticks.map((t) => `<li style="left:${((px(t) / 600) * 100).toFixed(2)}%">${x.unit === "percent" ? `${+t.toFixed(1)}%` : `${+(t / 1000).toFixed(1)}M`}</li>`).join("")}</ol></div>`;
}

type S = { q: number };
const fig: Figure<S, Question[]> = {
  start: { q: 2 },
  load: async () => read<Question[]>("questions"),
  say(s, all) {
    const x = all[s.q]!;
    const gap = from(x, q(x.forecast, 50));
    const near = Math.abs(gap) < 0.05;
    return `${x.region}, ${x.name}: FORL’s middle value is ${near ? "<em class=\"g\">level with</em> the baseline" : `<em class="g">${Math.abs(gap).toFixed(1)}% ${gap > 0 ? "above" : "below"}</em> the baseline`}.`;
  },
  view(s, all) {
    const now = all[s.q]!;
    const row = (x: Question, i: number) =>
      `<li><button type="button" class="${i === s.q ? "on" : ""}" data-set='{"q":${i}}' aria-pressed="${i === s.q}" aria-label="${x.region}, ${x.name}"><span>${x.region}<small>${x.name}</small></span><span class="band">${bands(x)}</span><b>${say(x, q(x.forecast, 50))}</b></button></li>`;
    const group = (name: string, unit: (x: Question) => boolean) => `<li class="group"><h4 class="micro">${name}</h4><ul>${all.map((x, i) => (unit(x) ? row(x, i) : "")).join("")}</ul></li>`;
    const cell = (name: string, value: string) => `<div><dt>${name}</dt><dd>${value}</dd></div>`;
    return `<div class="split board-split"><div class="board"><ul>${group("How hard refineries ran, share of capacity", (x) => x.unit === "percent")}${group("Barrels in storage, millions", (x) => x.unit !== "percent")}</ul><p class="axis" aria-hidden="true"><span>${SPAN}% below the baseline’s middle</span><span>level</span><span>${SPAN}% above</span></p></div><div class="side"><h4 class="question">${now.measure}</h4>${curve(now)}<p class="key" aria-hidden="true"><span><i class="ours"></i>FORL</span><span><i class="base"></i>${now.baseline.kind}</span></p><dl class="sums">${cell("FORL’s middle", say(now, q(now.forecast, 50)))}${cell("Its 90% range", `${say(now, q(now.forecast, 5))} to ${say(now, q(now.forecast, 95))}`)}${cell("Baseline’s middle", say(now, q(now.baseline.values, 50)))}${cell("Registered", day(now.recorded, false))}${cell("Answer due", day(now.due, false))}${cell("Fingerprint", `<code title="${now.digest}">${now.digest.slice(7, 15)}…</code>`)}</dl></div></div>`;
  },
};
export default fig;
export { day };

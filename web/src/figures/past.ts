/** Forty years of real prices at FORL's refinery: what each year would have left over the price of its crude, for as long as the visitor runs it. */
import type { Figure } from "../figure";
import { group } from "../format";
import { choose, range } from "../parts";

export interface Year {
  year: number;
  /** Months of the year that have all their prices. */
  months: number;
  crude_usd_a_barrel: number;
  usual_usd_a_barrel: number;
  best_usd_a_barrel: number;
}
export interface Past {
  years: Year[];
  barrels_a_day: number;
  /** The setting that is best over all the years. */
  one: string;
}
type S = { from: number; to: number; run: "usual" | "best" };

export const FIRST = 1983;
export const LAST = 2022;
/** What happened to the price of crude. */
export const events: [number, string][] = [
  [1986, "Crude falls by half"],
  [1990, "War in the Gulf"],
  [1998, "Asia’s crisis"],
  [2008, "The peak, then the crash"],
  [2015, "Shale floods the market"],
  [2020, "Lockdowns"],
];
const DAYS_A_MONTH = 365.25 / 12;
const margin = (y: Year, run: S["run"]) => (run === "best" ? y.best_usd_a_barrel : y.usual_usd_a_barrel);
/** Dollars over so many years. A month without all its prices counts nothing. */
export const earned = (past: Past, from: number, to: number, run: S["run"]) =>
  past.years.filter((y) => y.year >= from && y.year <= to).reduce((sum, y) => sum + margin(y, run) * y.months * DAYS_A_MONTH * past.barrels_a_day, 0);
export const big = (usd: number) => (Math.abs(usd) >= 1e9 ? `$${(usd / 1e9).toFixed(1)} billion` : `$${group(Math.round(usd / 1e6))} million`);
const barrel = (usd: number) => `${usd < 0 ? "\u2212" : ""}$${Math.abs(usd).toFixed(2)}`;

/** The two sliders may cross, and then they mean the same years. */
const span = ({ from, to }: S): [number, number] => (from <= to ? [from, to] : [to, from]);
const W = 1000;
const H = 250;
const STRIP = 90;

const fig: Figure<S, Past> = {
  start: { from: 1999, to: 2008, run: "usual" },
  async load(_, call) {
    const r = await call("history");
    if (!r.ok) throw Error(r.error);
    const all = r.lines.at(-1);
    return { years: r.lines.slice(0, -1), barrels_a_day: all.barrels_a_day, one: all.one };
  },
  controls: (s) =>
    range({ k: "from", label: "Take over in", min: FIRST, max: LAST, step: 1, value: s.from, as: "year" }) +
    range({ k: "to", label: "Leave after", min: FIRST, max: LAST, step: 1, value: s.to, as: "year" }) +
    choose({
      k: "run",
      label: "How it runs",
      value: s.run,
      options: [
        ["usual", "As usual", "never changed"],
        ["best", "With FORL’s pick", "best of eight, each month"],
      ],
    }),
  say(s, past) {
    const [from, to] = span(s);
    const [sum, more] = [earned(past, from, to, s.run), earned(past, from, to, "best") - earned(past, from, to, "usual")];
    const when = from === to ? `In ${from}` : `From ${from} to ${to}`;
    if (sum < 0) return `${when} its products would have brought <em class="g">${big(-sum)} less</em> than its crude cost.`;
    const kept = `${when} its products would have brought <em class="g">${big(sum)}</em> more than its crude cost`;
    return s.run === "best" ? `${kept}, ${big(more)} of it from FORL’s pick of the crude tower’s settings.` : `${kept}.`;
  },
  view(s, past) {
    const [from, to] = span(s);
    const { years } = past;
    const top = Math.ceil(Math.max(...years.map((y) => y.best_usd_a_barrel)) / 5) * 5;
    const dear = Math.ceil(Math.max(...years.map((y) => y.crude_usd_a_barrel)) / 25) * 25;
    const wide = W / (LAST - FIRST + 1);
    const x = (year: number) => (year - FIRST) * wide;
    const y = (usd: number) => H - (Math.max(0, usd) / top) * H;
    const mine = (year: number) => year >= from && year <= to;
    const bars = years
      .map((one) => {
        const tall = y(margin(one, s.run));
        return `<rect class="${mine(one.year) ? "mine" : ""}" x="${(x(one.year) + 2).toFixed(1)}" y="${tall.toFixed(1)}" width="${(wide - 4).toFixed(1)}" height="${(H - tall).toFixed(1)}"><title>${one.year}: ${barrel(margin(one, s.run))} a barrel, crude ${barrel(one.crude_usd_a_barrel)}</title></rect>`;
      })
      .join("");
    const crude = years.map((one, i) => `${i ? "V" : "M0 "}${(STRIP - (one.crude_usd_a_barrel / dear) * STRIP).toFixed(1)}H${(x(one.year) + wide).toFixed(1)}`).join("");
    const left = (year: number) => `${(((x(year) + wide / 2) / W) * 100).toFixed(2)}%`;
    const ticks = [1985, 1990, 1995, 2000, 2005, 2010, 2015, 2020].map((year) => `<li style="left:${left(year)}">${year}</li>`).join("");
    const yours = years.filter((one) => mine(one.year));
    const best = yours.reduce((a, b) => (margin(b, s.run) > margin(a, s.run) ? b : a));
    const worst = yours.reduce((a, b) => (margin(b, s.run) < margin(a, s.run) ? b : a));
    const months = yours.reduce((n, one) => n + one.months, 0);
    const mean = yours.reduce((sum, one) => sum + margin(one, s.run) * one.months, 0) / months;
    const cell = (label: string, value: string) => `<div><dt>${label}</dt><dd>${value}</dd></div>`;
    const seen = events.filter(([year]) => mine(year)).map(([year, what]) => `<li><b>${year}</b> ${what}</li>`);
    return (
      `<div class="yearplot pastplot"><p class="axis-top">$${top} a barrel</p><div class="trace"><svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="What a barrel left over the price of its crude in each year from ${FIRST} to ${LAST}">` +
      `<path class="grid" d="M0 ${H / 2}H${W}M0 ${H / 4}H${W}M0 ${(H * 3) / 4}H${W}"/>${bars}</svg></div>` +
      `<p class="axis-top">What a barrel of its crude cost, up to $${dear}</p><div class="trace crude"><svg viewBox="0 0 ${W} ${STRIP}" preserveAspectRatio="none" role="img" aria-label="What a barrel of its crude cost in each year"><path class="ridge" d="${crude}"/></svg></div>` +
      `<ol class="xs" aria-hidden="true">${ticks}</ol></div>` +
      `<dl class="sums">${cell("A barrel left", barrel(mean))}${cell("Best year", `${best.year}, ${barrel(margin(best, s.run))}`)}${cell("Worst year", `${worst.year}, ${barrel(margin(worst, s.run))}`)}</dl>` +
      (seen.length ? `<ul class="pastnews">${seen.join("")}</ul>` : "")
    );
  },
};
export default fig;

/**
 * What a faster lab result is worth. The program takes no settings, so the build runs `assay_value` once and
 * the page keeps its three answers. The lab's rush fee is the reader's, and is taken off the rushed answer here.
 */
import type { Figure } from "../figure";
import { group } from "../format";
import { range } from "../parts";
import { read } from "../store";

export interface Release {
  day: number;
  expected: number;
  phantom: number;
  outcomes: { grade: string; buy: boolean; polish: number; export: number }[];
}
/** Reads the program's own printout. */
export function parse(stdout: string): Release[] {
  const out: Release[] = [];
  for (const line of stdout.split("\n")) {
    const release = line.match(/^release_day=(\d+) expected=(-?\d+) fractional_gain=(-?\d+)/);
    if (release) out.push({ day: +release[1]!, expected: +release[2]!, phantom: +release[3]!, outcomes: [] });
    const real = line.match(/^\s+realized=(\w+) buy=(\d+) polish_pct=(\d+) export_pct=(\d+)/);
    if (real) out.at(-1)!.outcomes.push({ grade: real[1]!, buy: real[2] !== "0", polish: +real[3]!, export: +real[4]! });
  }
  return out;
}
/** The example's own prices: a $1,000 cargo, $1,400 if polished, $600 if exported as it is. */
export const result = (o: Release["outcomes"][number]) => (o.buy ? o.polish * 14 + o.export * 6 - 1000 : 0);
const money = (n: number) => `${n < 0 ? "\u2212" : ""}$${group(Math.abs(n))}`;

const lanes: [day: number, name: string, tells: string][] = [
  [1, "Rush it", "You know before you buy, so you skip the bad cargo."],
  [2, "Routine", "Too late to stop the purchase, in time to choose how to run it."],
  [4, "No hurry", "Too late for both decisions, so you don’t buy."],
];

type S = { fee: number };
const fig: Figure<S, Release[]> = {
  start: { fee: 80 },
  load: async () => read<Release[]>("assay"),
  controls: (s) => range({ k: "fee", label: "The lab charges this to rush it", min: 0, max: 200, step: 5, value: s.fee, as: "dollar" }),
  say(s, all) {
    const at = (day: number) => all.find((r) => r.day === day)!.expected;
    const worth = at(1) - at(2);
    if (s.fee === worth) return `At $${s.fee}, rushing and waiting come out the same.`;
    return s.fee < worth
      ? `Pay the $${s.fee}. Rushing clears <em class="g">$${at(1) - s.fee}</em>, against $${at(2)} for waiting.`
      : `Don’t pay $${s.fee}. A day’s head start is worth <em class="g">$${worth}</em> to this plan, and no more.`;
  },
  view(s, all) {
    const net = (r: Release) => r.expected - (r.day === 1 ? s.fee : 0);
    const best = Math.max(...all.map(net));
    const lane = ([day, name, tells]: (typeof lanes)[number]) => {
      const r = all.find((x) => x.day === day)!;
      const dot = (d: number, cls: string, label: string) => `<li class="${cls}" style="left:${(d / 4) * 100}%"><i></i><span>${label}</span></li>`;
      const leaf = (o: Release["outcomes"][number]) => {
        const v = result(o);
        const how = !o.buy ? "skip it" : o.polish === 100 ? "buy, polish it all" : `buy, polish ${o.polish}%`;
        return `<li class="${o.grade}"><span><b>${o.grade}</b>${how}</span><i class="${v < 0 ? "down" : "up"}"><u style="width:${(Math.abs(v) / 400) * 50}%"></u></i><em>${money(v)}</em></li>`;
      };
      return `<li class="lane${net(r) === best && best > 0 ? " best" : ""}"><h4>${name}<span>result on day ${day}</span></h4><ol class="rail" aria-label="Commit on day 1, choose how to run it on day 3, result on day ${day}">${dot(1, "act", "buy")}${dot(3, "act", "run")}${dot(day, "news", "result")}</ol><p>${tells}</p><ul class="leaves">${r.outcomes.map(leaf).join("")}</ul><p class="net"><span>Average${r.day === 1 && s.fee ? `, less the $${s.fee} fee` : ""}</span><b>${money(net(r))}</b></p></li>`;
    };
    return `<ol class="lanes">${lanes.map(lane).join("")}</ol>`;
  },
};
export default fig;

/** One cracking reactor at the edge of its heater. `l0_conversion`, unchanged. */
import type { Figure, Reply } from "../figure";
import { group, html } from "../format";
import { choose, icon } from "../parts";

type S = { mode: string; heat_j: number; hydrogen_umol: number };
export const need: Record<string, number> = { naphtha: 225_125, distillate: 233_675 };

const fig: Figure<S, Reply> = {
  start: { mode: "naphtha", heat_j: 225_124, hydrogen_umol: 2_500_000 },
  load: (s, call) => call("convert", { mode: s.mode, severity_pct: 0, hydrogen_umol: s.hydrogen_umol, heat_j: s.heat_j }),
  controls: (s) =>
    choose({ k: "mode", label: "Make mostly", value: s.mode, options: [["naphtha", "Naphtha", "for gasoline"], ["distillate", "Distillate", "for diesel"]] }) +
    `<div class="ctl stepper"><span class="ctl-top"><label for="heat">Heater can supply</label><span class="unit-of">joules</span></span><div class="step-row"><button type="button" class="chip" data-add="heat_j:-1000" aria-label="1,000 joules less">−1,000</button><button type="button" class="chip" data-add="heat_j:-1" aria-label="1 joule less">−1</button><input id="heat" type="number" inputmode="numeric" data-k="heat_j" data-num min="0" max="400000" step="1" value="${s.heat_j}"><button type="button" class="chip" data-add="heat_j:1" aria-label="1 joule more">+1</button><button type="button" class="chip" data-add="heat_j:1000" aria-label="1,000 joules more">+1,000</button></div></div>`,
  say(s, r) {
    const short = need[s.mode]! - s.heat_j;
    if (r.refused) return short > 0 ? `<em class="g">Refused.</em> The heater is ${group(short)} ${short === 1 ? "joule" : "joules"} short of ${group(need[s.mode]!)}.` : `<em class="g">Refused.</em> Another limit stops this run.`;
    const spare = s.heat_j - Number(r.heat_used_j);
    return `It runs, using <em class="g">${group(r.heat_used_j)} J</em>${spare > 0 ? ` with ${group(spare)} to spare` : ", every joule there is"}.`;
  },
  view(s, r) {
    const asks = need[s.mode]!;
    const off = s.heat_j - asks;
    /** Percent across for a distance in joules, on a log scale so that one joule can be seen. */
    const across = (j: number) => (j === 0 ? 50 : 50 + Math.sign(j) * Math.min(48, 7 + 8 * Math.log10(Math.abs(j))));
    const pos = across(off);
    const marks = [-10000, -100, -1, 1, 100, 10000].map((j) => `<span style="left:${across(j)}%">${j < 0 ? "−" : "+"}${group(Math.abs(j))}</span>`).join("");
    const no = !!r.refused;
    const bar = (name: string, j: number, cls: string) => `<li class="${cls}"><span>${name}</span><i><u style="width:${Math.min(100, (j / 260_000) * 100).toFixed(3)}%"></u></i><b>${group(j)} J</b></li>`;
    const code = r.refused?.code;
    return `<div class="split even"><div class="scales"><p class="micro">At full size, the two look the same</p><ul class="heat">${bar("Reactor needs", asks, "want")}${bar("Heater gives", s.heat_j, no ? "no" : "go")}</ul><p class="micro">The gap between them, in joules, magnified</p><div class="lens"><div class="edge" role="img" aria-label="The heater is ${group(Math.abs(off))} joules ${off < 0 ? "short of" : "over"} what the reactor needs"><i class="want"></i><i class="gap ${no ? "no" : "go"}" style="left:${Math.min(50, pos)}%;width:${Math.abs(pos - 50)}%"></i><i class="have ${no ? "no" : "go"}" style="left:${pos}%"></i></div><p class="edge-marks" aria-hidden="true">${marks}</p></div></div><div class="ticket ${no ? "no" : "go"}"><p class="micro">What the engine returned</p><p class="code">${icon(no ? "stop" : "check")}<b>${no ? (code ?? "Refused") : "Ok"}</b><span>${no ? (code === 111 ? "offsite capacity exceeded" : "") : "the run balances"}</span></p><code>${html(r.refused ? r.refused.why : `used_j: ${r.heat_used_j}, energy_residual_j: ${r.energy_residual_j}`)}</code></div></div>`;
  },
};
export default fig;

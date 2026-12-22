/** Four coke drums, one pit and a crane. `coker_campaign`, with the crane's calls set by the visitor. */
import type { Figure, Reply } from "../figure";
import { icon, range } from "../parts";

type S = { crane_every_h: number; pit_g: number };
interface Step {
  hour_tenths: number;
  cut: number;
  pit: number;
  crane: boolean;
  held: number[];
}
export const HOURS = 120;
/** One cut of one drum, so a pit is sized in drums and not in the sample's grams. */
export const CUT = 192;
const pct = (h: number) => `${((h / HOURS) * 100).toFixed(2)}%`;

const fig: Figure<S, Reply> = {
  start: { crane_every_h: 32, pit_g: 4 * CUT },
  load: (s, call) => call("coke", { hours: HOURS, pit_g: s.pit_g, crane_every_h: s.crane_every_h, crane_first_h: s.crane_every_h }),
  controls: (s) =>
    range({ k: "crane_every_h", label: "The crane empties the pit", min: 8, max: 64, step: 4, value: s.crane_every_h, as: "every" }) +
    range({ k: "pit_g", label: "The pit holds", min: 2 * CUT, max: 8 * CUT, step: CUT, value: s.pit_g, as: "drums" }),
  say(s, r) {
    const hour = r.reached_tenths / 10;
    if (r.complete) return `The crane keeps up. All ${HOURS} hours run, and the pit <em class="g">never overflows</em>.`;
    return `The next cut won’t fit. The run stops at hour ${hour}, <em class="g">before anything spills</em>.`;
  },
  view(s, r) {
    const reached = r.reached_tenths / 10;
    const steps = r.steps as Step[];
    const lanes = (r.drums as [number, string][][])
      .map((runs, i) => {
        const bars = runs
          .map(([from, phase], k) => {
            const to = runs[k + 1]?.[0] ?? HOURS;
            return `<i class="${phase}${from >= reached ? " unrun" : ""}" style="left:${pct(from)};width:calc(${pct(to - from)} - 2px)">${phase === "fill" && to - from > 10 ? "fill" : phase === "cut" && to - from > 2 ? "cut" : ""}</i>`;
          })
          .join("");
        return `<li><span>Drum ${i + 1}</span><div>${bars}</div></li>`;
      })
      .join("");
    // The pit's level holds between cuts and drops when the crane comes.
    const [W, H] = [1000, 120];
    const y = (g: number) => H - (g / (s.pit_g * 1.18)) * H;
    let d = `M0 ${H}`;
    let level = 0;
    for (const step of steps) {
      const x = ((step.hour_tenths / 10 / HOURS) * W).toFixed(1);
      if (step.cut) d += `L${x} ${y(level).toFixed(1)}L${x} ${y(step.pit).toFixed(1)}`;
      level = step.pit;
      if (step.crane) {
        d += `L${x} ${y(level).toFixed(1)}L${x} ${H}`;
        level = 0;
      }
    }
    const end = ((reached / HOURS) * W).toFixed(1);
    d += `L${end} ${y(level).toFixed(1)}L${end} ${H}Z`;
    const cranes = steps.filter((q) => q.crane).map((q) => `<b style="left:${pct(q.hour_tenths / 10)}"></b>`).join("");
    const cuts = steps.filter((q) => q.cut).length;
    const halt = r.complete ? "" : `<div class="halts"><span class="halt" style="left:${pct(reached)}"><em>stopped at hour ${reached}</em></span></div>`;
    return `<div class="shift"><ol class="drums">${lanes}</ol><div class="pitrow"><span>Coke pit</span><div class="pit"><svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="Coke in the pit over ${HOURS} hours"><path class="limit" d="M0 ${y(s.pit_g).toFixed(1)}H${W}"/><path class="level" d="${d}"/></svg><span class="brim" style="top:${((y(s.pit_g) / H) * 100).toFixed(1)}%">full</span>${cranes}</div></div>${halt}<ol class="xs" aria-hidden="true">${[0, 24, 48, 72, 96, 120].map((h) => `<li style="left:${pct(h)}">${h ? `${h} h` : "0"}</li>`).join("")}</ol></div><div class="shift-foot"><p class="key"><span><i class="k-fill"></i>Filling</span><span><i class="k-turn"></i>Steamed, quenched, warmed</span><span><i class="k-cut"></i>Cutting coke</span><span><i class="k-crane"></i>Crane</span></p>${
      r.complete
        ? `<p class="verdict ok">${icon("check")}${cuts} cuts made, ${steps.filter((q) => q.crane).length} crane calls, nothing over the brim</p>`
        : `<p class="verdict no">${icon("stop")}The cut at hour ${reached} never happened: drum, pit, clock and books all stay at the last good moment</p>`
    }</div>`;
  },
};
export default fig;

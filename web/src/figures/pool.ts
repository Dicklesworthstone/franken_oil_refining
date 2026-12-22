/** One tank, two peaks: the blending puzzle that has caught planning software since 1978, solved and bounded by FORL. */
import type { Figure, Reply } from "../figure";
import { group } from "../format";
import { icon, range } from "../parts";

type S = { x_demand: number; cost_b: number; mix: number };
export const STEPS = 40;
const W = 640;
const H = 280;

/** A planner who only ever looks one step to either side, starting from the visitor's recipe. */
export function climb(recipes: number[], from: number) {
  const path = [from];
  for (let i = from; ; ) {
    const [l, r] = [recipes[i - 1] ?? -Infinity, recipes[i + 1] ?? -Infinity];
    if (Math.max(l, r) <= recipes[i]!) return path;
    i += r > l ? 1 : -1;
    path.push(i);
  }
}
const cash = (cents: number) => `$${group(Math.round(cents / 100))}`;

const fig: Figure<S, Reply> = {
  start: { x_demand: 100, cost_b: 16, mix: 30 },
  load: (s, call) => call("pool", { x_demand: s.x_demand, cost_b: s.cost_b, steps: STEPS }),
  controls: (s) =>
    range({ k: "mix", label: "Your recipe for the shared tank", min: 0, max: STEPS, step: 1, value: s.mix, as: "recipe" }) +
    range({ k: "cost_b", label: "Clean stock costs", min: 11, max: 19, step: 1, value: s.cost_b, as: "each" }) +
    range({ k: "x_demand", label: "Orders for the dirtier product", min: 50, max: 700, step: 50, value: s.x_demand, as: "barrels" }),
  say(s, r) {
    const recipes = (r.recipes as string[]).map(Number);
    const end = climb(recipes, s.mix).at(-1)!;
    const best = Number(r.best);
    if (recipes[end] === best) return `From here, a step-by-step search does reach the top: <em class="g">${cash(best)}</em>. Try starting on the other side.`;
    return `A step-by-step search stops at ${cash(recipes[end]!)}. FORL finds <em class="g">${cash(best)}</em>, and proves nothing beats it.`;
  },
  view(s, r) {
    const recipes = (r.recipes as string[]).map(Number);
    const ceilings = (r.ceilings as string[]).map(Number);
    const top = Number(r.two_tanks) * 1.08 || 1;
    const x = (i: number) => (i / STEPS) * W;
    const y = (v: number) => H - (v / top) * H;
    const at = (i: number, v: number) => `left:${((i / STEPS) * 100).toFixed(2)}%;top:${((y(v) / H) * 100).toFixed(2)}%`;
    const path = climb(recipes, s.mix);
    const end = path.at(-1)!;
    const best = Number(r.best);
    const stuck = recipes[end] !== best;
    const area = `M0 ${H}${recipes.map((v, i) => `L${x(i).toFixed(1)} ${y(v).toFixed(1)}`).join("")}L${W} ${H}Z`;
    const roof = ceilings.map((v, i) => `${i ? "" : "M0 "}${i ? "V" : ""}${y(v).toFixed(1)}H${x(i + 1).toFixed(1)}`).join("");
    const walk = path.map((i, k) => `${k ? "L" : "M"}${x(i).toFixed(1)} ${(y(recipes[i]!) - 7).toFixed(1)}`).join("");
    const chart = `<div class="plot hills"><svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="Profit for each recipe. The best is ${cash(best)}; a step-by-step search from your recipe stops at ${cash(recipes[end]!)}."><path class="grid" d="${[0.25, 0.5, 0.75].map((v) => `M0 ${(H * v).toFixed(1)}H${W}`).join("")}"/><path class="hill" d="${area}"/><path class="roof" d="${roof}"/><path class="walk" d="${walk}"/></svg><b class="dot you" style="${at(s.mix, recipes[s.mix]!)}"></b><b class="dot ${stuck ? "stuck" : "crest"}" style="${at(end, recipes[end]!)}"></b><b class="dot crest" style="${at(r.at, best)}"></b><span class="peak" style="${at(r.at, best)}">${cash(best)}<small>proven best</small></span>${stuck ? `<span class="peak low" style="${at(end, recipes[end]!)}">${cash(recipes[end]!)}<small>search stops here</small></span>` : ""}<ol class="xs" aria-hidden="true">${[0, 25, 50, 75, 100].map((v) => `<li style="left:${v}%">${v}%</li>`).join("")}</ol></div><p class="map-x">Share of sour stock in the shared tank. The line above the hill is a ceiling no recipe can pass.</p>`;
    const lost = best - recipes[end]!;
    return `<div class="split map-first"><div>${chart}</div><div class="side"><svg class="tankmap" viewBox="0 0 320 150" role="img" aria-label="Sour and clean stock share one tank, a third stock goes round it, and two customers take the blends."><g class="pipes"><path d="M74 30H112V54H140"/><path d="M74 82H112V62H140"/><path d="M190 58H222V34H246"/><path d="M190 58H222V96H246"/><path d="M74 132H212V40H246M212 102H246"/></g><g class="node a"><rect x="4" y="16" width="70" height="28" rx="7"/><text x="39" y="34">Sour $6</text></g><g class="node b"><rect x="4" y="68" width="70" height="28" rx="7"/><text x="39" y="86">Clean $${s.cost_b}</text></g><g class="node c"><rect x="4" y="118" width="70" height="28" rx="7"/><text x="39" y="136">Mid $10</text></g><g class="node tank"><rect x="140" y="38" width="50" height="40" rx="9"/><text x="165" y="62">1 tank</text></g><g class="node x"><rect x="246" y="20" width="70" height="28" rx="7"/><text x="281" y="38">Sells $9</text></g><g class="node y"><rect x="246" y="84" width="70" height="28" rx="7"/><text x="281" y="102">Sells $15</text></g></svg><dl class="sums"><div><dt>Search from your recipe</dt><dd>${cash(recipes[end]!)}</dd></div><div><dt>FORL</dt><dd>${cash(best)}</dd></div><div><dt>Left behind</dt><dd class="${lost ? "bad" : ""}">${cash(lost)}</dd></div></dl><p class="proof">${icon("check")}<span><b>${r.proved ? "Proved, with no gap" : `Within ${cash(Number(r.ceiling) - best)} of the ceiling`}</b>${2 * STEPS + 1} exact plans, one for each recipe and one for the ground between them.</span></p></div></div>`;
  },
};
export default fig;

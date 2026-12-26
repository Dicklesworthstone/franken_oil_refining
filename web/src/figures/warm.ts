/** How the crude warms up before its heater: its temperature against the heat it has taken up, and above it the oils that gave it. */
import type { Figure } from "../figure";
import { choose } from "../parts";
import { read } from "../store";
import type { Exchanger, Warm } from "../warm";

type S = { at: number; by: "oils" | "fire" };

/** What the hot oils are called, and whose color they wear. */
export const oils: Record<string, [name: string, color: string]> = {
  "TOWER/pump.naphtha": ["Naphtha pumparound", "naphtha"],
  "TOWER/kerosene": ["Kerosene", "kerosene"],
  "VACUUM/light_gas_oil": ["Light vacuum gas oil", "gasoil"],
  "TOWER/pump.kerosene": ["Kerosene pumparound", "kerosene"],
  "TOWER/light_diesel": ["Light diesel", "diesel"],
  "TOWER/diesel": ["Diesel", "diesel"],
  "TOWER/pump.diesel": ["Diesel pumparound", "diesel"],
  "VACUUM/heavy_gas_oil": ["Heavy vacuum gas oil", "gasoil"],
  "VACUUM/pump.heavy_gas_oil": ["Gas oil pumparound", "gasoil"],
  "TOWER/gas_oil": ["Gas oil", "gasoil"],
  "VACUUM/residue": ["Vacuum residue", "residue"],
};
const W = 1000;
const H = 400;
/** The top of the chart [°C]. */
const TOP = 400;
const celsius = (k: number) => k - 273.15;
const y = (k: number) => H - (celsius(k) / TOP) * H;
const mega = (w: number) => `${(w / 1e6).toFixed(w < 9.95e6 ? 1 : 0)}\u00a0MW`;
const whole = (k: number) => celsius(k).toFixed(0);

/** What the exchangers give to the crude, all together [W]. */
export const given = (w: Warm) => w.exchangers.reduce((n, e) => n + e.gives, 0);

/** Where a pumparound comes from, or where a product goes. */
function story(e: Exchanger): string {
  const tower = e.hot.startsWith("TOWER") ? "crude tower" : "vacuum tower";
  const tray = e.from.match(/\/tray\.(\d+)$/)?.[1];
  if (!e.hot.includes("/pump.")) return `On its way from the ${tower} to the next plant.`;
  return `Drawn from tray ${tray} of the ${tower}, cooled here and pumped back in, where it condenses vapor.`;
}

const fig: Figure<S, Warm> = {
  start: { at: 10, by: "oils" },
  load: async () => read<Warm>("warm"),
  controls: (s) => choose({ k: "by", label: "The crude takes its heat from", value: s.by, options: [["oils", "Hot oils, then the heater"], ["fire", "The heater alone"]] }),
  say(s, w) {
    const [oil, fire] = [given(w), w.fire.gives];
    if (s.by === "fire") return `Cold crude would take <em class="g">${mega(oil + fire)}</em> from the heater, ${((oil + fire) / fire).toFixed(1)} times as much.`;
    return `Hot oils give the crude <em class="g">${mega(oil)}</em>, and leave the heater ${mega(fire)} to give.`;
  },
  view(s, w) {
    const all = given(w) + w.fire.gives;
    const x = (heat: number) => (heat / all) * W;
    let heat = 0;
    const spans = w.exchangers.map((e): [number, number] => [x(heat), x((heat += e.gives))]);
    const edge = x(heat);
    const now = w.exchangers[s.at]!;
    const alone = s.by === "fire";
    const n = (v: number) => v.toFixed(1);
    const crude = `M0 ${n(y(w.exchangers[0]!.warms[0]))}${w.exchangers.map((e, i) => `L${n(spans[i]![1])} ${n(y(e.warms[1]))}`).join("")}`;
    const rest = `L${W} ${n(y(w.fire.warms[1]))}`;
    const fire = alone ? `${crude}${rest}V${H}H0Z` : `M${n(edge)} ${n(y(w.fire.warms[0]))}${rest}V${H}H${n(edge)}Z`;
    const gaps = w.exchangers
      .map((e, i) => {
        const [a, b] = spans[i]!;
        const cls = `k-${oils[e.hot]![1]}${i === s.at ? " on" : ""}`;
        // The two flow against each other, so the crude leaves where the hot oil comes in.
        return `<path class="gap ${cls}" d="M${n(a)} ${n(y(e.warms[0]))}L${n(a)} ${n(y(e.cools[1]))}L${n(b)} ${n(y(e.cools[0]))}L${n(b)} ${n(y(e.warms[1]))}Z"/><path class="hot ${cls}" d="M${n(a)} ${n(y(e.cools[1]))}L${n(b)} ${n(y(e.cools[0]))}"/>`;
      })
      .join("");
    const marks = [100, 200, 300];
    const chart = `<div class="plot"><svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="The crude's temperature against the heat it has taken up. It warms from ${whole(w.exchangers[0]!.warms[0])} to ${whole(w.fire.warms[0])} °C on hot oils and to ${whole(w.fire.warms[1])} °C in the heater."><path class="grid" d="${marks.map((t) => `M0 ${n(y(t + 273.15))}H${W}`).join("")}"/><path class="fire" d="${fire}"/>${alone ? "" : gaps}<path class="real" d="${crude}${rest}"/></svg>${
      alone
        ? ""
        : w.exchangers.map((e, i) => `<button type="button" tabindex="-1" aria-hidden="true" data-peek data-set='{"at":${i}}' style="left:${n(spans[i]![0] / 10)}%;width:${n((spans[i]![1] - spans[i]![0]) / 10)}%"></button>`).join("")
    }<b class="tag" style="left:${n((alone ? W / 2 : (edge + W) / 2) / 10)}%">Heater<span>${mega(alone ? all : w.fire.gives)}</span></b><ul class="ys" aria-hidden="true">${marks.map((t) => `<li style="top:${n((y(t + 273.15) / H) * 100)}%">${t}°</li>`).join("")}</ul><ul class="xs" aria-hidden="true">${[0, 50, 100, 150].map((m) => `<li style="left:${n(x(m * 1e6) / 10)}%">${m}</li>`).join("")}</ul></div><p class="map-x">Heat the crude has taken up, MW</p>`;
    const cell = (label: string, [a, b]: [number, number]) => `<div><dt>${label}</dt><dd>${whole(a)} to ${whole(b)} °C</dd></div>`;
    const most = Math.max(...w.exchangers.map((e) => e.gives));
    // Pointing is enough in the chart, but not in the list: on a narrow page it stands below words that change with it, and would move under the mouse.
    const row = (e: Exchanger, i: number) =>
      `<li><button type="button" class="${i === s.at && !alone ? "on" : ""}" aria-pressed="${i === s.at && !alone}" data-set='{"at":${i},"by":"oils"}'><span>${oils[e.hot]![0]}</span><i class="k-${oils[e.hot]![1]}"><u style="width:${n((e.gives / most) * 100)}%"></u></i><b>${mega(e.gives)}</b></button></li>${i + 1 === w.desalted ? `<li class="stop">The crude’s salt is washed out here, at ${whole(e.warms[1])} °C</li>` : ""}`;
    const sums = alone
      ? `${cell("Crude", [w.exchangers[0]!.warms[0], w.fire.warms[1]])}<div><dt>From the heater</dt><dd>${mega(all)}</dd></div><div><dt>From hot oils</dt><dd>None</dd></div>`
      : `${cell(oils[now.hot]![0], now.cools)}${cell("Crude", now.warms)}<div><dt>Heat passed</dt><dd>${mega(now.gives)}</dd></div>`;
    const tale = alone ? "The oils that leave the towers would give their heat to water and air." : story(now);
    return `<div class="split board-split warm${alone ? " alone" : ""}"><div>${chart}<dl class="sums">${sums}</dl><p class="tale">${tale}</p><a class="chip" href="#machines" data-exhibit="exchanger">See a real exchanger in 3D</a></div><ol class="board">${w.exchangers.map(row).join("")}</ol></div>`;
  },
};
export default fig;

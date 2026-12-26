/** The refinery's own power over a day: what the steam turbine gives, and in layers under it what eight machines take to move the gas. */
import type { Figure } from "../figure";
import type { Mover, Power, PowerHour } from "../power";
import { read } from "../store";

type S = { at: number; pick: number };

/** What the machines are called, whose color they wear on the sheet of the refinery, and what each is there for. */
export const named: Record<string, [name: string, color: string, does: string]> = {
  "air-blower": ["Air for the cracker", "air", "Blows the air that burns the coke off the cracker’s catalyst."],
  "rich-gas": ["Cracked gas", "gas", "Presses the gas of the cracker and the coker into the gas plant."],
  "reformer-recycle": ["Reformer’s recycle", "naphtha", "Sends the reformer’s gas around through its four beds again."],
  "net-gas-1": ["Reformer’s new gas, low", "naphtha", "Takes the gas that the reformer makes to its first washing drum."],
  "net-gas-2": ["Reformer’s new gas, high", "naphtha", "Takes the same gas on to the second drum, where it gives up the last of its oil."],
  "gas-oil-recycle": ["Diesel treater’s recycle", "hydro", "Sends the hydrogen around the diesel’s hydrotreater again."],
  "gas-oil-hydrogen": ["Hydrogen for diesel", "hydro", "Brings fresh hydrogen to the pressure of the diesel’s hydrotreater."],
  "naphtha-hydrogen": ["Hydrogen for naphtha", "hydro", "Brings fresh hydrogen to the pressure of the naphtha’s hydrotreater."],
};
const W = 1000;
const H = 400;
/** The top of the chart [W]. */
const TOP = 32e6;
const y = (w: number) => H - (w / TOP) * H;
const n = (v: number) => v.toFixed(1);
const says = (w: number) => (w < 995e3 ? `${(w / 1e3).toFixed(0)}\u00a0kW` : `${(w / 1e6).toFixed(1)}\u00a0MW`);
const clock = (hour: number) => `${String(hour).padStart(2, "0")}:00`;
/** What all the machines take in an hour [W]. */
export const taken = (h: PowerHour) => h.takes.reduce((sum, w) => sum + w, 0);
const bar = (p: number) => (p / 1e5).toFixed(p < 9.95e5 ? 1 : 0);
const often = ["", "one step", "two steps", "three steps"];
const kind = (m: Mover) => `${m.pistons ? "Pistons" : "Wheels"}, ${often[m.steps]}`;

const fig: Figure<S, Power> = {
  start: { at: 16, pick: 0 },
  load: async () => read<Power>("power"),
  controls: (s) => {
    const last = read<Power>("power").hours.length - 1;
    return `<label class="ctl range day"><span class="ctl-top"><span>Hour of the day</span></span><input type="range" data-k="at" data-num min="0" max="${last}" step="1" value="${s.at}" style="--at:${(s.at / last) * 100}%"></label>`;
  },
  say(s, p) {
    const h = p.hours[s.at]!;
    return `At ${clock(s.at)} steam gives <em class="g">${says(h.turbine)}</em>. Moving the gas takes ${says(taken(h))} of it.`;
  },
  view(s, p) {
    const wide = W / p.hours.length;
    const x = (i: number) => i * wide;
    const now = p.hours[s.at]!;
    const colors = [...new Set(p.movers.map((m) => named[m.id]![1]))];
    /** How high the layers of the first colors stand in an hour. */
    const under = (h: PowerHour, layers: number) => h.takes.reduce((sum, w, i) => sum + (colors.indexOf(named[p.movers[i]!.id]![1]) < layers ? w : 0), 0);
    const along = (to: (h: PowerHour) => number) => p.hours.map((h, i) => `${n(x(i))} ${n(y(to(h)))}H${n(x(i + 1))}`).join("L");
    const back = (to: (h: PowerHour) => number) => p.hours.map((h, i) => `L${n(x(i + 1))} ${n(y(to(h)))}H${n(x(i))}`).reverse().join("");
    const layers = colors.map((c, k) => `<path class="layer k-${c}${named[p.movers[s.pick]!.id]![1] === c ? " on" : ""}" d="M${along((h) => under(h, k + 1))}${back((h) => under(h, k))}Z"/>`).join("");
    const spare = `<path class="spare" d="M${along((h) => h.turbine)}${back(taken)}Z"/>`;
    const marks = [0, 10e6, 20e6, 30e6];
    const least = Math.min(...p.hours.map((h) => h.turbine - taken(h)));
    const chart = `<div class="plot"><svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="The turbine’s power over ${p.hours.length} hours, and under it what the machines take that move the gas. At least ${says(least)} are left over in every hour."><path class="grid" d="${marks.map((m) => `M0 ${n(y(m))}H${W}`).join("")}"/>${spare}${layers}<path class="real" d="M${along((h) => h.turbine)}"/><rect class="picked" x="${n(x(s.at))}" y="0" width="${n(wide)}" height="${H}"/></svg>${p.hours
      .map((_, i) => `<button type="button" tabindex="-1" aria-hidden="true" data-peek data-set='{"at":${i}}' style="left:${n(x(i) / 10)}%;width:${n(wide / 10)}%"></button>`)
      .join("")}<ul class="ys" aria-hidden="true">${marks.map((m) => `<li style="top:${n((y(m) / H) * 100)}%">${m / 1e6}</li>`).join("")}</ul><ul class="xs" aria-hidden="true">${[0, 6, 12, 18].map((i) => `<li style="left:${n((x(i) + wide / 2) / 10)}%">${clock(i)}</li>`).join("")}</ul></div><p class="map-x">Power in each hour, MW</p>`;
    const m = p.movers[s.pick]!;
    const [name, , does] = named[m.id]!;
    const cell = (label: string, value: string) => `<div><dt>${label}</dt><dd>${value}</dd></div>`;
    const most = Math.max(...now.takes);
    const row = (o: Mover, i: number) =>
      `<li><button type="button" class="${i === s.pick ? "on" : ""}" aria-pressed="${i === s.pick}" data-set='{"pick":${i}}'><span>${named[o.id]![0]}</span><i class="k-${named[o.id]![1]}"><u style="width:${n((now.takes[i]! / most) * 100)}%"></u></i><b>${says(now.takes[i]!)}</b></button></li>`;
    return `<div class="split board-split warm power"><div>${chart}<dl class="sums">${cell(name, `${bar(m.pascal[0])} to ${bar(m.pascal[1])} bar`)}${cell("Gas in an hour", `${(now.gas[s.pick]! * 3.6).toFixed(now.gas[s.pick]! < 2.7 ? 1 : 0)} t`)}${cell("Built with", kind(m))}</dl><p class="tale">${does}</p></div><div><ol class="board">${p.movers.map(row).join("")}</ol><dl class="left">${cell(`Its own gas to burn at ${clock(s.at)}`, `${(now.fuel * 3.6).toFixed(1)} t`)}${cell(`Power left over at ${clock(s.at)}`, says(now.turbine - taken(now)))}</dl><a class="chip" href="#machines" data-exhibit="turbine">See the turbine cut open in 3D</a></div></div>`;
  },
};
export default fig;

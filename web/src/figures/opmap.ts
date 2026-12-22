/** The operating map: 416 whole plants, one for each square, solved by the engine. The browser can solve them again. */
import type { Call, Figure, Reply } from "../figure";
import { mol, ramp } from "../format";
import { choose, pad, range, stat } from "../parts";
import { read } from "../store";
import { ledger } from "./fates";
import { oil, type OilMap } from "./grids";
import { normal } from "./plant";

type S = { hydrogen_umol: number; oxygen_umol: number; steam_umol: number; show: string; again: number };
interface D {
  map: OilMap;
  at: Reply;
  /** Set when this browser solved the map itself. */
  solved?: number;
}
const W = oil.hydrogen.length;
const H = oil.air.length;
export const plants = W * H;

const solved = new Map<string, Promise<{ map: OilMap; ms: number }>>();
/** Solves the whole map in the worker, one plant at a time. */
function solve(steam_umol: number, again: number, call: Call, note?: (text: string) => void) {
  const key = `${steam_umol}/${again}`;
  let job = solved.get(key);
  if (!job) {
    job = (async () => {
      const start = performance.now();
      // A nonce the engine ignores keeps a second solve from being answered out of the page's memory.
      let done = 0;
      const one = async (hydrogen_umol: number, oxygen_umol: number) => {
        const r = await call("sulfur", { hydrogen_umol, steam_umol, oxygen_umol, again });
        if (++done % 8 === 0) note?.(`Solving plant ${done} of ${plants}…`);
        return r;
      };
      const runs = oil.air.flatMap((oxygen_umol) => oil.hydrogen.map((hydrogen_umol) => one(hydrogen_umol, oxygen_umol)));
      const replies = await Promise.all(runs);
      return {
        ms: performance.now() - start,
        map: {
          steam_umol,
          sulfur: replies.map((r) => oil.tenths(ledger(r).out.sulfur, BigInt(r.charged_s_nmol))),
          nitrogen: replies.map((r) => oil.tenths(BigInt(r.charged_n_nmol) - BigInt(r.oil_n_nmol), BigInt(r.charged_n_nmol))),
        },
      };
    })();
    job.catch(() => solved.delete(key));
    solved.set(key, job);
  }
  return job;
}

const RAMP = ["#15101d", "#4a2a22", "#93501f", "#d18a1c", "#ffc933", "#fff0b8"];
const NITRO = ["#15101d", "#1d3040", "#1e6673", "#2fae9f", "#7fe0c6", "#e2fff4"];
/** Most plants recover nearly as much as the best, so the colours are spent near the top. The legend bends the same way. */
const tone = (t: number) => t ** 2.6;
export function cells(values: number[], stops = RAMP, top = Math.max(...values)): string {
  const paint = (v: number) => ramp(stops, Math.round(tone(v / top) * 40) / 40);
  let out = "";
  for (let j = 0; j < H; j++)
    for (let i = 0; i < W; ) {
      const fill = paint(values[j * W + i]!);
      let n = 1;
      while (i + n < W && paint(values[j * W + i + n]!) === fill) n++;
      out += `<path fill="${fill}" d="M${i} ${H - 1 - j}h${n + 0.04}v1.04h-${n + 0.04}z"/>`;
      i += n;
    }
  // Squares are centred on their settings, so the outer half-squares fall outside the plot.
  return `<svg viewBox="0.5 0.5 ${W - 1} ${H - 1}" preserveAspectRatio="none" aria-hidden="true">${out}</svg>`;
}
const best = (map: OilMap) => {
  const i = map.sulfur.indexOf(Math.max(...map.sulfur));
  return { share: map.sulfur[i]!, nitrogen: map.nitrogen[i]!, hydrogen: oil.hydrogen[i % W]!, air: oil.air[Math.floor(i / W)]! };
};

const fig: Figure<S, D> = {
  start: { hydrogen_umol: normal.hydrogen_umol, oxygen_umol: 440_000, steam_umol: normal.steam_umol, show: "sulfur", again: 0 },
  async load(s, call, note) {
    const point = call("sulfur", { hydrogen_umol: s.hydrogen_umol, steam_umol: s.steam_umol, oxygen_umol: s.oxygen_umol });
    if (s.steam_umol === normal.steam_umol && !s.again) return { map: read<OilMap>("oil"), at: await point };
    const { map, ms } = await solve(s.steam_umol, s.again, call, note);
    return { map, at: await point, solved: ms };
  },
  controls: (s) =>
    choose({ k: "show", label: "Color the map by", value: s.show, options: [["sulfur", "Sulfur recovered"], ["nitrogen", "Nitrogen removed"]] }) +
    choose({ k: "steam_umol", label: "Steam to the stripper", value: s.steam_umol, options: [[4_500_000, "4.5 mol"], [3_000_000, "3 mol"], [1_500_000, "1.5 mol"]] }) +
    range({ k: "hydrogen_umol", label: "Hydrogen", min: 0, max: 5_000_000, step: 50_000, value: s.hydrogen_umol, as: "umol", hue: "hydro" }) +
    range({ k: "oxygen_umol", label: "Oxygen in the air", min: 0, max: 600_000, step: 10_000, value: s.oxygen_umol, as: "umol", hue: "air" }),
  say(s, { map }) {
    const top = best(map);
    if (s.show === "nitrogen") return `At the sulfur peak, on ${mol(BigInt(top.hydrogen) * 1000n)} mol of hydrogen, <em class="g">${top.nitrogen ? `${(top.nitrogen / 10).toFixed(1)}%` : "none"}</em> of the nitrogen has left the oil.`;
    return `The most sulfur this plant can recover here is <em class="g">${(top.share / 10).toFixed(1)}%</em>, on ${mol(BigInt(top.hydrogen) * 1000n)} mol of hydrogen.`;
  },
  view(s, { map, at, solved }) {
    const top = best(map);
    const { charged, out } = ledger(at);
    const sulfur = oil.tenths(out.sulfur, charged) / 10;
    const nitrogen = oil.tenths(BigInt(at.charged_n_nmol) - BigInt(at.oil_n_nmol), BigInt(at.charged_n_nmol)) / 10;
    const [x1, y1] = [oil.hydrogen.at(-1)!, oil.air.at(-1)!];
    const values = s.show === "nitrogen" ? map.nitrogen : map.sulfur;
    const stops = s.show === "nitrogen" ? NITRO : RAMP;
    const star = `<span class="flag" style="left:${(top.hydrogen / x1) * 100}%;top:${100 - (top.air / y1) * 100}%"><i></i>best</span>`;
    const plot = pad({
      x: ["hydrogen_umol", 0, x1, 50_000],
      y: ["oxygen_umol", 0, y1, 10_000],
      at: [s.hydrogen_umol, s.oxygen_umol],
      label: `Map of ${plants} plants by hydrogen and air. At ${s.hydrogen_umol / 1e6} mol of hydrogen and ${s.oxygen_umol / 1e6} mol of oxygen, ${sulfur}% of the sulfur is recovered.`,
      under: cells(values, stops),
      over: star,
      xs: [0, 1, 2, 3, 4, 5].map((n) => [n * 1e6, String(n)]),
      ys: [0, 0.2, 0.4, 0.6].map((n) => [n * 1e6, n.toFixed(1)]),
      xName: "Hydrogen, moles",
      yName: "Oxygen, moles",
    });
    const high = Math.max(...values) / 10;
    return `<div class="split map-first">${plot}<div class="side"><div class="pair">${stat(`${sulfur.toFixed(1)}%`, "of the sulfur recovered", "s")}${stat(`${nitrogen.toFixed(1)}%`, "of the nitrogen out of the oil", "n")}</div><p class="legend" aria-hidden="true"><span>0%</span><i style="background:linear-gradient(90deg,${Array.from({ length: 13 }, (_, i) => ramp(stops, tone(i / 12))).join(",")})"></i><span>${high.toFixed(0)}%</span></p><ul class="points"><li>Past 1 mol, extra hydrogen stops helping sulfur and starts making ammonia.</li><li>Ammonia burns first, so more hydrogen needs more air. Short of it, recovery falls off a cliff.</li></ul><button type="button" class="btn sm" data-add="again:1">Solve all ${plants} plants here</button><p class="micro" role="status" data-note>${solved ? `${plants} plants solved in ${(solved / 1000).toFixed(1)} s, on your machine` : "Solved when this page was built"}</p></div></div>`;
  },
};
export default fig;

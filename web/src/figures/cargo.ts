/** Two cargo offers, one plant with a crude already committed. `crude_bids`, unchanged, and the map its answers draw. */
import type { Figure, Reply } from "../figure";
import { usd } from "../format";
import { choose, pad, range } from "../parts";
import { read } from "../store";

interface Offer {
  cargo: "light" | "heavy";
  period: number;
  displaced_micro_usd: string;
  quote: string;
  break_even: string;
  headroom: string;
  quantity_micro_bbl: string;
  wins_at: string;
  binding: string[];
}
const limits: Record<string, string> = {
  "hydrogen-nmol": "hydrogen",
  "sru-sulfur-nmol": "sulfur recovery",
  "amine-nmol": "amine solvent",
  "coker-feed-fg": "coker space",
  "fuel-oil-fg": "fuel oil outlet",
  "fcc-feed-fg": "cracker feed",
};
export const names = { light: "Light sweet", heavy: "Heavy sour" } as const;
/** The map's edges, in millionths of a dollar a barrel. */
export const X = [60e6, 105e6] as const;
export const Y = [40e6, 100e6] as const;
/** The engine names a winner only when it leads by more than this: 25 cents a barrel. */
export const LEAD = 250_000;

type P = [number, number];
/** The part of a polygon where a·x + b·y ≤ c. */
function cut(shape: P[], a: number, b: number, c: number): P[] {
  const out: P[] = [];
  shape.forEach((p, i) => {
    const q = shape[(i + 1) % shape.length]!;
    const [dp, dq] = [a * p[0] + b * p[1] - c, a * q[0] + b * q[1] - c];
    if (dp <= 0) out.push(p);
    if (dp < 0 !== dq < 0 && dp !== dq) out.push([p[0] + ((q[0] - p[0]) * dp) / (dp - dq), p[1] + ((q[1] - p[1]) * dp) / (dp - dq)]);
  });
  return out;
}
/** Which cargo the plan buys at a pair of asking prices, from what each is worth to it. */
export function choice(worth: [light: number, heavy: number], light: number, heavy: number): "light" | "heavy" | "neither" | null {
  const [l, h] = [worth[0] - light, worth[1] - heavy];
  if (l > Math.max(0, h) + LEAD) return "light";
  if (h > Math.max(0, l) + LEAD) return "heavy";
  return Math.max(l, h) < -LEAD ? "neither" : null;
}
/** The whole decision, drawn: what each cargo is worth splits the map in three. */
export function regions([wl, wh]: [number, number]): string {
  const all: P[] = [[X[0], Y[0]], [X[1], Y[0]], [X[1], Y[1]], [X[0], Y[1]]];
  const shape = (cls: string, ps: P[]) =>
    `<polygon class="${cls}" points="${ps.map(([x, y]) => `${(((x - X[0]) / (X[1] - X[0])) * 100).toFixed(2)},${(100 - ((y - Y[0]) / (Y[1] - Y[0])) * 100).toFixed(2)}`).join(" ")}"/>`;
  const light = cut(cut(all, 1, 0, wl), 1, -1, wl - wh);
  const heavy = cut(cut(all, 0, 1, wh), -1, 1, wh - wl);
  const none = cut(cut(all, -1, 0, -wl), 0, -1, -wh);
  return `<svg viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true">${shape("r-light", light)}${shape("r-heavy", heavy)}${shape("r-none", none)}</svg>`;
}

const HYDROGEN: [number, string, string][] = [
  [4e9, "4 mol", "plenty"],
  [3e9, "3 mol", "tight"],
  [1.5e9, "1.5 mol", "scarce"],
];
export type Corners = Record<string, [light: number, heavy: number]>;
const px = (v: number) => ((v - X[0]) / (X[1] - X[0])) * 100;
const py = (v: number) => 100 - ((v - Y[0]) / (Y[1] - Y[0])) * 100;

type S = { light_quote: number; heavy_quote: number; hydrogen_nmol: number };
const fig: Figure<S, Reply> = {
  start: { light_quote: 82e6, heavy_quote: 75e6, hydrogen_nmol: 4e9 },
  load: (s, call) => call("bids", s),
  controls: (s) =>
    choose({ k: "hydrogen_nmol", label: "Hydrogen on hand in the first hour", value: s.hydrogen_nmol, options: HYDROGEN }) +
    range({ k: "light_quote", label: "Light sweet asks", min: X[0], max: X[1], step: 250_000, value: s.light_quote, as: "usd", hue: "light" }) +
    range({ k: "heavy_quote", label: "Heavy sour asks", min: Y[0], max: Y[1], step: 250_000, value: s.heavy_quote, as: "usd", hue: "heavy" }),
  say(_, r) {
    const pick = (r.offers as Offer[]).find((o) => o.cargo === r.buy);
    if (r.buy === null) return `Too close to call. The leader is ahead by <em class="g">25¢ a barrel or less</em>, so the engine won’t pick.`;
    if (!pick) return `<em class="g">Buy neither.</em> Each one costs more than it adds to the plan.`;
    return `Buy the <em class="g">${pick.cargo} crude</em>. It adds ${usd(pick.headroom)} a barrel more than it costs.`;
  },
  view(s, r) {
    const offers: Offer[] = [...r.offers].sort((a: Offer, b: Offer) => (a.cargo < b.cargo ? 1 : -1));
    const worth = [Number(offers[0]!.break_even), Number(offers[1]!.break_even)] as [number, number];
    const corners = read<Corners>("corners");
    const trail = HYDROGEN.map(([h]) => corners[h]!);
    const ghosts =
      `<svg class="trail" viewBox="0 0 100 100" preserveAspectRatio="none" aria-hidden="true"><polyline points="${trail.map(([l, h]) => `${px(l).toFixed(2)},${py(h).toFixed(2)}`).join(" ")}"/></svg>` +
      HYDROGEN.map(([h, name], i) => `<span class="corner${h === s.hydrogen_nmol ? " on" : ""}" style="left:${px(trail[i]![0]).toFixed(2)}%;top:${py(trail[i]![1]).toFixed(2)}%"><i></i>${name}</span>`).join("");
    const label = (cls: string, x: number, y: number, text: string) => `<span class="zone ${cls}" style="left:${x}%;top:${y}%">${text}</span>`;
    const plot = pad({
      x: ["light_quote", X[0], X[1], 250_000],
      y: ["heavy_quote", Y[0], Y[1], 250_000],
      at: [s.light_quote, s.heavy_quote],
      label: `Decision map. With light sweet at ${usd(s.light_quote)} and heavy sour at ${usd(s.heavy_quote)}, the plan buys ${r.buy ?? "neither yet: it is too close to call"}.`,
      under: regions(worth),
      over: label("light", 3, 5, "Buy light") + label("heavy", 3, 90, "Buy heavy") + label("none", 97, 5, "Buy neither") + ghosts,
      xs: [60, 70, 80, 90, 100].map((n) => [n * 1e6, `$${n}`]),
      ys: [40, 60, 80, 100].map((n) => [n * 1e6, `$${n}`]),
      xName: "Light sweet asks, per barrel",
      yName: "Heavy sour asks, per barrel",
    });
    const card = (o: Offer) => {
      const gain = BigInt(o.headroom) > 0n;
      const [quote, value] = [Number(o.quote), Number(o.break_even)];
      const at = (v: number) => (Math.max(0, Math.min(1, (v - 40e6) / 65e6)) * 100).toFixed(2);
      const pushed = (BigInt(o.displaced_micro_usd) * 1_000_000n) / BigInt(o.quantity_micro_bbl);
      const chips = [...o.binding.map((x) => limits[x] ?? x), ...(o.period === 1 ? ["waits an hour in a tank"] : []), ...(pushed > 0n ? [`costs the other crude ${usd(pushed)} a barrel`] : [])];
      return `<div class="offer ${o.cargo}${o.cargo === r.buy ? " picked" : ""}"><div class="offer-top"><h4>${names[o.cargo]}</h4><p class="${gain ? "up" : "down"}"><b>${gain ? "+" : "\u2212"}${usd(o.headroom.replace("-", ""))}</b></p></div><dl><div><dt>Asks</dt><dd>${usd(o.quote)}</dd></div><div><dt>Worth to the plan</dt><dd>${usd(o.break_even)}</dd></div></dl><div class="ruler" aria-hidden="true"><i class="${gain ? "up" : "down"}" style="left:${at(Math.min(quote, value))}%;width:${(Number(at(Math.max(quote, value))) - Number(at(Math.min(quote, value)))).toFixed(2)}%"></i><u style="left:${at(quote)}%"></u><u class="worth" style="left:${at(value)}%"></u></div>${chips.length ? `<ul class="chips" aria-label="What holds it back">${chips.map((c) => `<li>${c}</li>`).join("")}</ul>` : ""}</div>`;
    };
    const out = (r.excluded as { cargo: "light" | "heavy" }[]).map((e) => `<div class="offer out"><div class="offer-top"><h4>${names[e.cargo]}</h4><p class="down">can’t run at all</p></div></div>`);
    return `<div class="split map-first">${plot}<div class="side offers">${offers.map(card).join("")}${out.join("")}</div></div>`;
  },
};
export default fig;

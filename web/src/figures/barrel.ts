/** One barrel of real crude, boiled into products by FORL's own assay and distillation code. */
import type { Figure, Reply } from "../figure";
import { group, html } from "../format";
import { icon, range } from "../parts";
import { read } from "../store";

export interface Crude {
  id: string;
  site: string;
  kind: "sweet" | "sour";
  api: number;
  sulfur: number;
  /** When the laboratory reported it. */
  year: string;
  /** Shares of the barrel by volume at the standard cutpoints, in thousandths, lightest first. */
  parts: number[];
}
type S = { crude: string; naphtha_c: number; kerosene_c: number; diesel_c: number; gasoil_c: number };
export const standard = { naphtha_c: 190, kerosene_c: 275, diesel_c: 345, gasoil_c: 565 };

/** The six streams off the tower, lightest first: engine name, plain name, and what it turns into. */
export const streams: [id: string, name: string, becomes: string][] = [
  ["gas", "Gas", "propane and butane"],
  ["naphtha", "Naphtha", "becomes gasoline"],
  ["kerosene", "Kerosene", "becomes jet fuel"],
  ["diesel", "Diesel", "trucks, trains, tractors"],
  ["gasoil", "Gas oil", "cracked into more gasoline"],
  ["residue", "Residue", "coke, asphalt, ship fuel"],
];
export const gallons = (p: any) => (p.microbarrels * 42) / 1e6;
/** Micromoles of S, at 32.06 g/mol, against femtograms of everything. */
export const ppm = (p: any) => (Number(p.mass_fg) ? (Number(p.umol[2]) * 32.06 * 1e9 * 1e6) / Number(p.mass_fg) : 0);
export const sulfurSays = (v: number) => (v >= 10_000 ? `${(v / 10_000).toFixed(1)}%` : v >= 10 ? `${group(Math.round(v))} ppm` : v > 0 ? `${v.toFixed(0)} ppm` : "none");

/** A barrel with its layers, for the picker and the main drawing. */
export const drum = (parts: number[], label = "") =>
  `<span class="drum"${label ? ` role="img" aria-label="${html(label)}"` : ' aria-hidden="true"'}>${parts.map((p, i) => `<i class="p-${streams[i]![0]}" style="flex-grow:${p}"></i>`).join("")}</span>`;

const crude = (id: string) => read<Crude[]>("crudes").find((c) => c.id === id)!;
/** Cutpoints have to climb, so a slider pushed past its neighbour carries it along. */
const climb = (s: S): S => {
  const kerosene_c = Math.max(s.kerosene_c, s.naphtha_c);
  const diesel_c = Math.max(s.diesel_c, kerosene_c);
  return { ...s, kerosene_c, diesel_c, gasoil_c: Math.max(s.gasoil_c, diesel_c) };
};

const W = 620;
const H = 230;
const LOW = -50;
const HIGH = 565;
/** The unboiled end has no temperatures of its own, so it is drawn as a block this many degrees wide. */
const REST = 95;
const x = (c: number) => ((c - LOW) / (HIGH - LOW + REST)) * W;
function curve(s: S, r: Reply) {
  const cuts = [20, s.naphtha_c, s.kerosene_c, s.diesel_c, s.gasoil_c];
  const whole = Number(r.mass_fg) / 1e9;
  const rest = whole - (r.curve_ug as [number, number][]).reduce((n, [, ug]) => n + ug, 0);
  const slots = (r.curve_ug as [number, number][]).map(([c, ug]) => ({ c, per: ug / 5 }));
  const top = Math.max(...slots.map((q) => q.per), rest / REST) * 1.06;
  const y = (v: number) => H - (v / top) * (H - 26);
  let bars = "";
  let from = 0;
  // Neighbouring slots of one colour and height are one shape.
  const paint = (c: number) => streams[cuts.filter((edge) => c >= edge).length]![0];
  for (let i = 1; i <= slots.length; i++) {
    const [a, b] = [slots[from]!, slots[i]];
    if (b && paint(b.c) === paint(a.c) && Math.abs(b.per - a.per) < a.per * 0.01) continue;
    bars += `<rect class="p-${paint(a.c)}" x="${x(a.c).toFixed(1)}" y="${y(a.per).toFixed(1)}" width="${(x(slots[i - 1]!.c + 5) - x(a.c) + 0.3).toFixed(1)}" height="${(H - y(a.per)).toFixed(1)}"/>`;
    from = i;
  }
  const block = `<rect class="p-residue" x="${(x(HIGH) + 3).toFixed(1)}" y="${y(rest / REST).toFixed(1)}" width="${(W - x(HIGH) - 3).toFixed(1)}" height="${(H - y(rest / REST)).toFixed(1)}"/>`;
  const lines = cuts.slice(1).map((c) => `<path class="cutline" d="M${x(c).toFixed(1)} 4V${H}"/>`).join("");
  // Two cuts can sit close together, so their labels take turns on two lines.
  const names = cuts.slice(1).map((c, i) => `<span style="left:${((x(c) / W) * 100).toFixed(2)}%;top:${(i % 2) * 17}px">${c}°</span>`).join("");
  const ticks = [0, 100, 200, 300, 400, 500].map((c) => `<li style="left:${((x(c) / W) * 100).toFixed(2)}%">${c}°C</li>`).join("");
  return `<div class="boil"><svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="How much of the barrel boils off at each temperature">${bars}${block}${lines}</svg>${names}<ol class="xs" aria-hidden="true">${ticks}<li class="never">never boils</li></ol></div>`;
}

const fig: Figure<S, Reply> = {
  start: { crude: "bh-sour", ...standard },
  load: (s, call) => call("barrel", { ...climb(s) }),
  controls: (s) =>
    `<fieldset class="ctl crudes"><legend>Pick a crude from the US emergency reserve</legend><div>${read<Crude[]>("crudes")
      .map((c) => `<label class="${c.kind}"><input type="radio" name="barrel-crude" data-k="crude" value="${c.id}"${c.id === s.crude ? " checked" : ""}>${drum(c.parts)}<span><b>${c.site}</b><small>${c.kind}, ${c.sulfur.toFixed(2)}% S</small></span></label>`)
      .join("")}</div></fieldset><div class="dials four">${range({ k: "naphtha_c", label: "Naphtha ends", min: 100, max: 230, step: 5, value: s.naphtha_c, as: "celsius", hue: "p-naphtha" })}${range({ k: "kerosene_c", label: "Kerosene ends", min: 200, max: 320, step: 5, value: s.kerosene_c, as: "celsius", hue: "p-kerosene" })}${range({ k: "diesel_c", label: "Diesel ends", min: 280, max: 420, step: 5, value: s.diesel_c, as: "celsius", hue: "p-diesel" })}${range({ k: "gasoil_c", label: "Gas oil ends", min: 400, max: 600, step: 5, value: s.gasoil_c, as: "celsius", hue: "p-gasoil" })}</div>`,
  say(s, r) {
    const c = crude(s.crude);
    if (r.refused) return `The lab stopped measuring at 565°C, so the engine <em class="g">won’t cut past it</em>.`;
    const fuel = r.products.slice(1, 4).reduce((n: number, p: any) => n + gallons(p), 0);
    return `One barrel of ${c.site} ${c.kind} gives <em class="g">${fuel.toFixed(1)} gallons</em> of gasoline, jet and diesel stock, straight off the tower.`;
  },
  view(state, r) {
    const s = climb(state);
    const c = crude(s.crude);
    if (r.refused)
      return `<div class="split refused-cut"><div>${curve({ ...s, gasoil_c: HIGH }, r)}</div><div class="ticket no"><div class="code">${icon("stop")}<b>${r.refused.code}</b><span>refused: past the measured end of the assay</span></div><p>You asked for a cut at ${s.gasoil_c}°C. The Energy Department’s last reading is at ${r.endpoint_c}°C, so that’s as far as the engine will cut.</p><button type="button" class="btn sm" data-set='{"gasoil_c":565}'>Go back to 565°C</button></div></div>`;
    const products = r.products as any[];
    const kg = Number(BigInt(r.mass_fg) / 10n ** 15n) / 1000;
    const atoms = (r.charge_umol as string[]).reduce((n, v) => n + BigInt(v), 0n);
    const out = products.reduce((n, p) => n + p.umol.reduce((m: bigint, v: string) => m + BigInt(v), 0n), 0n);
    const sulfur = (Number(r.charge_umol[2]) * 32.06) / 1e9;
    const rows = products
      .map((p, i) => {
        const [id, name, becomes] = streams[i]!;
        const g = gallons(p);
        const v = ppm(p);
        return `<li class="p-${id}"><i></i><h4>${name}<small>${becomes}</small></h4><b>${g.toFixed(1)}<small>gal</small></b><span class="sulf"><u style="width:${Math.min(100, (Math.log10(1 + v) / Math.log10(60_000)) * 100).toFixed(1)}%"></u><em>${sulfurSays(v)}</em></span></li>`;
      })
      .join("");
    return `<div class="barrel"><div class="bigdrum">${drum(products.map((p) => p.microbarrels), `The barrel by volume: ${products.map((p, i) => `${streams[i]![1]} ${gallons(p).toFixed(1)} gallons`).join(", ")}`)}<p><b>42</b> gallons</p></div><ul class="draws"><li class="head" aria-hidden="true"><span></span><span>Cut</span><span>Per barrel</span><span>Sulfur in it</span></li>${rows}</ul><div class="side"><h4 class="over">What boils off, by temperature</h4>${curve(s, r)}<dl class="sums"><div><dt>One barrel weighs</dt><dd>${kg.toFixed(1)} kg</dd></div><div><dt>Sulfur inside</dt><dd>${sulfur.toFixed(2)} kg</dd></div><div><dt>Assay reported</dt><dd>${c.year}</dd></div></dl></div></div><p class="balance"><span>In<b>${group(atoms)}</b></span><i>=</i><span>Out<b>${group(out)}</b></span><small>micromoles of atoms, and ${r.exact ? "every one is in a product" : "some are missing"}</small></p>`;
  },
};
export default fig;

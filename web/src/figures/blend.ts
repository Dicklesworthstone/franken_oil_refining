/** Thinning a heavy residue into ship fuel. FORL mixes the atoms exactly and estimates how thick the blend runs. */
import type { Figure, Reply } from "../figure";
import { group } from "../format";
import { icon, range } from "../parts";
import { read } from "../store";
import type { Crude } from "./barrel";

type S = { crude: string; cutter_thousandths: number; sulfur_ppm: number; cst: number };
interface Trial {
  cutter: number;
  cst_milli: number;
  sulfur_ppm: string;
  thin: boolean;
  clean: boolean;
}
const W = 640;
const H = 300;
/** The chart runs from 2 to 4,000 cSt, by tens. */
const [LO, HI] = [2, 4000];
const x = (thousandths: number) => (thousandths / 1000) * W;
const y = (cst: number) => H - ((Math.log10(Math.min(HI, Math.max(LO, cst))) - Math.log10(LO)) / (Math.log10(HI) - Math.log10(LO))) * H;
const line = (points: [number, number][]) => points.map(([a, b], i) => `${i ? "L" : "M"}${a.toFixed(1)} ${b.toFixed(1)}`).join("");
/** What refiners got for a barrel of diesel in the last month on file, in dollars. */
const barrelOfDiesel = () => read<{ diesel: number }>("market").diesel;

/** Where a straight average would say the blend first runs thin enough. */
export const averaged = (r: Reply, cst: number) => {
  const [thick, thin] = [r.residue_cst_milli / 1000, r.cutter_cst_milli / 1000];
  return Math.max(0, Math.ceil(((thick - cst) / (thick - thin)) * 1000));
};

const fig: Figure<S, Reply> = {
  start: { crude: "bh-sour", cutter_thousandths: 150, sulfur_ppm: 35_000, cst: 380 },
  load: (s, call) => call("blend", s),
  controls: (s) =>
    `<label class="ctl choice"><span class="ctl-top"><span>Residue from</span></span><select data-k="crude">${read<Crude[]>("crudes").map((c) => `<option value="${c.id}"${c.id === s.crude ? " selected" : ""}>${c.site} ${c.kind}</option>`).join("")}</select></label>` +
    range({ k: "cutter_thousandths", label: "Diesel blended in", min: 0, max: 1000, step: 5, value: s.cutter_thousandths, as: "permille", hue: "p-diesel" }) +
    range({ k: "cst", label: "Thickest allowed", min: 80, max: 700, step: 20, value: s.cst, as: "cst" }) +
    `<fieldset class="ctl choose"><legend>Most sulfur allowed</legend><div class="seg">${(
      [
        [35_000, "3.5%", "with a scrubber"],
        [5_000, "0.5%", "at sea"],
        [1_000, "0.1%", "near shore"],
      ] as const
    )
      .map(([v, a, b]) => `<label><input type="radio" name="blend-sulfur" data-k="sulfur_ppm" data-num value="${v}"${v === s.sulfur_ppm ? " checked" : ""}><span>${a}<small>${b}</small></span></label>`)
      .join("")}</div></fieldset>`,
  say(s, r) {
    const need = r.least_both as number | null;
    if (need === null) return `No amount of diesel gets this residue under the limit.`;
    if (need === 0) return `This residue already meets the specification <em class="g">with no diesel at all</em>.`;
    const why = (r.least_clean ?? 0) > (r.least_thin ?? 0) ? "sulfur" : "thickness";
    return `<em class="g">${(need / 10).toFixed(1)}% diesel</em> is the least that passes, and ${why} is what sets it.`;
  },
  view(s, r) {
    const sweep = r.sweep as Trial[];
    const real: [number, number][] = sweep.map((t) => [x(t.cutter), y(t.cst_milli / 1000)]);
    const [thick, thin] = [r.residue_cst_milli / 1000, r.cutter_cst_milli / 1000];
    const straight: [number, number][] = sweep.map((t) => [x(t.cutter), y(thick + (thin - thick) * (t.cutter / 1000))]);
    const you = r.yours as Trial;
    const flat = thick + (thin - thick) * (s.cutter_thousandths / 1000);
    const need = r.least_both as number | null;
    const guess = averaged(r, s.cst);
    const passed = you.thin && you.clean;
    const pass = need === null ? "" : `<rect class="okzone" x="${x(need).toFixed(1)}" y="0" width="${(W - x(need)).toFixed(1)}" height="${H}"/>`;
    const chart = `<div class="plot"><svg viewBox="0 0 ${W} ${H}" preserveAspectRatio="none" role="img" aria-label="Thickness of the blend against the share of diesel. At ${s.cutter_thousandths / 10}% diesel it is ${group(Math.round(you.cst_milli / 1000))} centistokes.">${pass}<path class="grid" d="${[10, 100, 1000].map((v) => `M0 ${y(v).toFixed(1)}H${W}`).join("")}"/><path class="limit" d="M0 ${y(s.cst).toFixed(1)}H${W}"/><path class="gapfill" d="${line(straight)}${line([...real].reverse()).replace("M", "L")}Z"/><path class="naive" d="${line(straight)}"/><path class="real" d="${line(real)}"/><path class="at" d="M${x(s.cutter_thousandths).toFixed(1)} 0V${H}"/></svg><b class="dot" style="left:${s.cutter_thousandths / 10}%;top:${((y(you.cst_milli / 1000) / H) * 100).toFixed(2)}%"></b><b class="dot ghost" style="left:${s.cutter_thousandths / 10}%;top:${((y(flat) / H) * 100).toFixed(2)}%"></b><span class="on-limit" style="top:${((y(s.cst) / H) * 100).toFixed(2)}%">limit ${s.cst}</span><span class="tagline naive" style="left:52%;top:${((y(thick + (thin - thick) * 0.52) / H) * 100 - 6).toFixed(1)}%">a straight average</span><span class="tagline real" style="right:62%;top:${((y(sweep[20]!.cst_milli / 1000) / H) * 100 + 3).toFixed(1)}%">how it really blends</span><ol class="ys" aria-hidden="true">${[10, 100, 1000].map((v) => `<li style="top:${((y(v) / H) * 100).toFixed(2)}%">${group(v)}</li>`).join("")}</ol><ol class="xs" aria-hidden="true">${[0, 25, 50, 75, 100].map((v) => `<li style="left:${v}%">${v}%</li>`).join("")}</ol></div><p class="map-x">Share of diesel in the blend. Thickness is in centistokes at 50°C.</p>`;
    const wasted = need !== null && guess > need ? guess - need : 0;
    const row = (name: string, value: string, limit: string, ok: boolean) => `<li class="${ok ? "ok" : "no"}">${icon(ok ? "check" : "stop")}<span>${name}<small>limit ${limit}</small></span><b>${value}</b></li>`;
    return `<div class="split map-first"><div>${chart}</div><div class="side"><ul class="spec">${row("Thickness", `${group(Math.round(you.cst_milli / 1000))} cSt`, `${s.cst} cSt`, you.thin)}${row("Sulfur", `${(Number(you.sulfur_ppm) / 10_000).toFixed(2)}%`, `${s.sulfur_ppm / 10_000}%`, you.clean)}</ul><p class="verdict ${passed ? "ok" : "no"}">${passed ? (need !== null && s.cutter_thousandths - need > 4 ? `Passes, with ${((s.cutter_thousandths - need) / 10).toFixed(1)} points more diesel than it needs.` : "Passes, with nothing to spare.") : "This blend is refused."}</p>${need !== null && need !== s.cutter_thousandths ? `<button type="button" class="btn sm" data-set='{"cutter_thousandths":${need}}'>Find the least that passes</button>` : ""}<div class="callout"><b>${wasted ? `$${group(Math.round((wasted / 1000) * barrelOfDiesel() * 1000))}` : "$0"}</b><p>${wasted ? `of diesel saved in every 1,000 barrels of blend, against a straight average that asks for ${(guess / 10).toFixed(0)}%.` : "between the two rules here, because sulfur decides this one."}</p></div></div></div>`;
  },
};
export default fig;

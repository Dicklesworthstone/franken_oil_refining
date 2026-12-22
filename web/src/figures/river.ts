/** The sulfur river: one charge of sulfur through the train, losing a branch at each unit. Width is atoms. */
import type { Fate } from "../client/plant";
import type { Figure, Reply } from "../figure";
import { group, html, percent, share } from "../format";
import { presets, range } from "../parts";
import { ledger, ways } from "./fates";
import { normal, type Supplies } from "./plant";

/** The order in which a sulfur atom meets the ways out, and the unit it is in at the time. */
const course: { id: Fate; at: string }[] = [
  { id: "oil", at: "Reactors" },
  { id: "gas", at: "Water wash" },
  { id: "water", at: "Steam stripper" },
  { id: "stack", at: "Furnace and Claus" },
];

/**
 * The river as ribbons. Wide screens see it run left to right; phones see the same river run down the page, so
 * every coordinate is written along the flow and across it, and turned at the end.
 */
export function drawing(r: Reply, tall = false, reach = 330): string {
  const { charged, out } = ledger(r);
  const [step, full, top, exit] = tall ? [100, 150, 10, 216] : [272, 188, 64, reach];
  /** Atoms as pixels. A trace still gets a visible thread. */
  const thick = (n: bigint) => (n === 0n ? 0 : Math.max(2, share(n, charged) * full));
  const p = (along: number, across: number) => (tall ? `${across.toFixed(1)} ${along.toFixed(1)}` : `${along.toFixed(1)} ${across.toFixed(1)}`);
  const text = (along: number, across: number, cls: string, s: string, anchor = "middle") => {
    const [x, y] = tall ? [across, along] : [along, across];
    return `<text class="${cls}" x="${x.toFixed(1)}" y="${y.toFixed(1)}" text-anchor="${anchor}">${s}</text>`;
  };
  let left = charged;
  let ribbons = "";
  let notes = "";
  course.forEach((c, i) => {
    const from = 8 + i * step;
    const cut = thick(out[c.id]);
    const before = thick(left);
    left -= out[c.id];
    const after = thick(left);
    const turn = from + step * 0.5;
    const edge = top + before;
    const r1 = 26;
    const r2 = r1 + cut;
    // The branch keeps its width around the bend: two arcs about one centre.
    if (cut)
      ribbons += `<path class="branch ${c.id}" fill="url(#to-${c.id}${tall ? "-t" : ""})" d="M${p(from, edge - cut)}L${p(turn - r1, edge - cut)}A${r2} ${r2} 0 0 ${tall ? 0 : 1} ${p(turn - r1 + r2, edge + r1)}L${p(turn - r1 + r2, exit)}L${p(turn - r1 + r2 - cut, exit)}L${p(turn - r1 + r2 - cut, edge + r1)}A${r1} ${r1} 0 0 ${tall ? 1 : 0} ${p(turn - r1, edge)}L${p(from, edge)}Z"/>`;
    ribbons += `<path class="flow" d="M${p(from - 0.5, top)}L${p(from + step + 0.5, top)}L${p(from + step + 0.5, top + after)}L${p(from - 0.5, top + after)}Z"/>`;
    const way = ways.find((q) => q.id === c.id)!;
    const mid = turn - r1 + r2 - cut / 2;
    notes += tall
      ? text(mid - 2, exit + 12, "pct", percent(out[c.id], charged), "start") + text(mid + 15, exit + 12, "nm", way.name, "start")
      : `<path class="gate" d="M${from} ${top - 36}V${top - 6}"/>${text(from + 10, top - 22, "unit", c.at, "start")}${text(mid, exit + 34, "pct", percent(out[c.id], charged))}${text(mid, exit + 56, "nm", way.name)}`;
  });
  const end = 8 + course.length * step;
  const got = thick(out.sulfur);
  notes += tall
    ? text(end + 2, top + got + 14, "pct won", percent(out.sulfur, charged), "start") + text(end + 20, top + got + 14, "nm", "recovered as sulfur", "start")
    : text(end + 18, top + 32, "pct won", percent(out.sulfur, charged), "start") + text(end + 18, top + 56, "nm", "recovered", "start");
  const fade = ways
    .filter((w) => w.id !== "sulfur")
    .map((w) => `<linearGradient id="to-${w.id}${tall ? "-t" : ""}" gradientUnits="userSpaceOnUse" ${tall ? `x1="${top}" x2="${exit}" y1="0" y2="0"` : `x1="0" x2="0" y1="${top}" y2="${exit}"`}><stop offset=".25" stop-color="var(--f-${w.id})"/><stop offset="1" stop-color="var(--f-${w.id})" stop-opacity=".18"/></linearGradient>`)
    .join("");
  const box = tall ? `0 0 380 ${end + 28}` : `0 0 ${end + 132} ${exit + 70}`;
  return `<svg class="river ${tall ? "tall" : "long"}" viewBox="${box}" aria-hidden="true"><defs>${fade}<linearGradient id="gold${tall ? "-t" : ""}" gradientUnits="userSpaceOnUse" ${tall ? `x1="0" x2="0" y1="0" y2="${end}"` : `x1="0" x2="${end}" y1="0" y2="0"`}><stop offset="0" stop-color="#8c6a1c"/><stop offset="1" stop-color="#ffd24d"/></linearGradient></defs><g fill="url(#gold${tall ? "-t" : ""})">${ribbons}${got ? `<path class="flow" d="M${p(end, top)}L${p(end + 6, top)}L${p(end + 6, top + got)}L${p(end, top + got)}Z"/>` : ""}</g>${notes}</svg>`;
}

const fig: Figure<Supplies, Reply> = {
  start: normal,
  load: (s, call) => call("sulfur", s),
  controls: (s) =>
    presets("Settings to try", [
      ["Normal run", normal],
      ["Best recovery", { ...normal, hydrogen_umol: 1_000_000 }],
      ["Too much hydrogen", { ...normal, hydrogen_umol: 5_000_000 }],
      ["Too little steam", { ...normal, steam_umol: 1_000_000 }],
      ["No air", { ...normal, oxygen_umol: 0 }],
    ]) +
    `<div class="dials">${range({ k: "hydrogen_umol", label: "Hydrogen", min: 0, max: 5_000_000, step: 50_000, value: s.hydrogen_umol, as: "umol", hue: "hydro" })}${range({ k: "steam_umol", label: "Steam", min: 0, max: 7_500_000, step: 50_000, value: s.steam_umol, as: "umol", hue: "steam" })}${range({ k: "oxygen_umol", label: "Oxygen in the air", min: 0, max: 4_000_000, step: 50_000, value: s.oxygen_umol, as: "umol", hue: "air" })}</div>`,
  say(_, r) {
    if (r.refused) return html(r.refused.why);
    const { charged, out } = ledger(r);
    const lost = ways.filter((w) => w.id !== "oil" && w.id !== "sulfur").reduce((a, b) => (out[b.id] > out[a.id] ? b : a));
    const where: Record<string, string> = { gas: "slips past the water wash", water: "stays in the water", stack: "goes up the stack" };
    return `<em class="g">${percent(out.sulfur, charged)}</em> recovered. The biggest loss, ${percent(out[lost.id], charged)}, ${where[lost.id]}.`;
  },
  view(_, r) {
    if (r.refused) return `<p class="aside">${html(r.refused.why)}</p>`;
    const { charged, out, gap } = ledger(r);
    const cell = (name: string, value: string, cls = "", unit = "nmol") => `<div class="${cls}"><dt>${name}</dt><dd>${value}<small>${unit}</small></dd></div>`;
    return `${drawing(r)}${drawing(r, true)}<dl class="tie">${cell("In with the oil", group(charged))}${ways.map((w) => cell(w.name, group(out[w.id]), `way ${w.id}`)).join("")}${cell("Unaccounted for", group(gap), "zero")}${cell("Energy left over", group(r.energy_residual_j), "zero", "J")}</dl>`;
  },
};
export default fig;

/** The process diagram: eleven units, every stream between them, and the books of whichever unit is picked. */
import type { Figure, Reply } from "../figure";
import { html, mol, percent, share } from "../format";
import { icon, presets, range } from "../parts";
import { normal, type Supplies } from "./plant";

interface Unit {
  id: string;
  name: string;
  does: string;
  /** Centre, and where its number sits. */
  x: number;
  y: number;
  tag: number;
  draw: string;
}
const vessel = (x: number, y: number, w: number, h: number, trays = 0) =>
  `<rect class="body" x="${x - w / 2}" y="${y - h / 2}" width="${w}" height="${h}" rx="${Math.min(w, h) / 2}"/>${Array.from({ length: trays }, (_, i) => `<path class="tray" d="M${x - w / 2 + 6} ${y - h / 2 + 30 + i * 20}h${w - 12}"/>`).join("")}`;
const mixer = (x: number, y: number) => `<circle class="body" cx="${x}" cy="${y}" r="17"/><path class="tray" d="M${x - 7} ${y - 7}l14 14M${x + 7} ${y - 7}l-14 14"/>`;
export const units: Unit[] = [
  { id: "HDS", name: "Sulfur reactor", does: "Hydrogen pulls sulfur out of the oil and leaves as H₂S.", x: 150, y: 205, tag: 108, draw: vessel(150, 205, 56, 146) + '<rect class="bed" x="130" y="165" width="40" height="86" rx="5"/>' },
  { id: "HDN", name: "Nitrogen reactor", does: "What hydrogen is left pulls nitrogen out as ammonia.", x: 262, y: 205, tag: 108, draw: vessel(262, 205, 56, 146) + '<rect class="bed" x="242" y="165" width="40" height="86" rx="5"/>' },
  { id: "SEP", name: "Separator", does: "Clean oil drops out of the bottom. The gas goes on.", x: 382, y: 236, tag: 186, draw: vessel(382, 236, 106, 52) + '<path class="level" d="M335 246h94"/>' },
  { id: "WASH", name: "Water wash", does: "Water picks up H₂S and ammonia. A little H₂S slips past.", x: 500, y: 190, tag: 78, draw: vessel(500, 190, 46, 196, 8) },
  { id: "FLASH", name: "Flash drum", does: "The pressure drops and dissolved hydrogen bubbles off.", x: 606, y: 286, tag: 238, draw: vessel(606, 286, 88, 46) + '<path class="level" d="M568 294h76"/>' },
  { id: "SWS", name: "Steam stripper", does: "Steam drives the H₂S and ammonia back out of the water.", x: 712, y: 190, tag: 78, draw: vessel(712, 190, 46, 196, 8) },
  { id: "AIR", name: "Air control", does: "Measures out the oxygen the furnace needs and sends the rest on.", x: 812, y: 210, tag: 172, draw: mixer(812, 210) },
  { id: "FURNACE", name: "Furnace", does: "Burns about a third of the H₂S to SO₂.", x: 902, y: 210, tag: 160, draw: vessel(902, 210, 104, 54) + '<path class="fire" d="M868 226c-6-10 3-14 3-24 8 5 9 12 7 17 4-1 6-4 6-8 6 8 3 15-3 17z"/>' },
  { id: "CLAUS", name: "Claus reactor", does: "Joins the rest of the H₂S with that SO₂ to make sulfur.", x: 1022, y: 210, tag: 160, draw: [990, 1022, 1054].map((x) => vessel(x, 210, 28, 58)).join("") },
  { id: "STACKAIR", name: "Leftover air", does: "Adds the air the furnace didn’t need.", x: 1118, y: 210, tag: 172, draw: mixer(1118, 210) },
  { id: "INCINERATOR", name: "Incinerator", does: "Burns the last of the H₂S before the stack.", x: 1192, y: 178, tag: 44, draw: '<path class="body" d="M1178 268 1184 66h16l6 202z"/><path class="tray" d="M1183 110h18M1181 160h22M1180 210h24"/>' },
];

interface Stream {
  id: string;
  name: string;
  /** Leaves this unit (or "" for a supply) and enters that one (or "" for the outside). */
  from: string;
  to: string;
  outlet?: number;
  d: string;
  /** Colour of what the sulfur in it is. */
  kind: string;
  end?: [x: number, y: number, anchor: string];
}
export const streams: Stream[] = [
  { id: "feed", name: "Oil with sulfur in it", from: "", to: "HDS", d: "M10 236H122", kind: "oil", end: [10, 262, "start"] },
  { id: "h2", name: "Hydrogen", from: "", to: "HDS", d: "M150 40V132", kind: "none", end: [162, 48, "start"] },
  { id: "HDS0", name: "Treated oil and gas", from: "HDS", to: "HDN", outlet: 0, d: "M178 205H234", kind: "mix" },
  { id: "HDN0", name: "Treated oil and gas", from: "HDN", to: "SEP", outlet: 0, d: "M290 236H329", kind: "mix" },
  { id: "oil", name: "Clean oil", from: "SEP", to: "", d: "M382 262V392", kind: "oil", end: [394, 390, "start"] },
  { id: "SEP1", name: "Sour gas", from: "SEP", to: "WASH", outlet: 1, d: "M382 210V150H444V262H477", kind: "gas" },
  { id: "water", name: "Wash water", from: "", to: "WASH", d: "M548 40V112H523", kind: "none", end: [560, 48, "start"] },
  { id: "WASH0", name: "Washed gas", from: "WASH", to: "", outlet: 0, d: "M500 92V28", kind: "gas", end: [488, 34, "end"] },
  { id: "WASH1", name: "Sour water", from: "WASH", to: "FLASH", outlet: 1, d: "M500 288V330H546V286H562", kind: "gas" },
  { id: "FLASH1", name: "Flash gas", from: "FLASH", to: "", outlet: 1, d: "M606 263V196H640V28", kind: "gas", end: [652, 34, "start"] },
  { id: "FLASH0", name: "Sour water", from: "FLASH", to: "SWS", outlet: 0, d: "M606 309V336H668V126H689", kind: "gas" },
  { id: "steam", name: "Steam", from: "", to: "SWS", d: "M760 392V262H735", kind: "none", end: [772, 390, "start"] },
  { id: "SWS0", name: "Stripped water", from: "SWS", to: "", outlet: 0, d: "M712 288V392", kind: "water", end: [700, 390, "end"] },
  { id: "SWS1", name: "Acid gas", from: "SWS", to: "AIR", outlet: 1, d: "M712 92V48H812V193", kind: "gas" },
  { id: "air", name: "Air", from: "", to: "AIR", d: "M812 392V227", kind: "none", end: [824, 390, "start"] },
  { id: "AIR0", name: "Acid gas and air", from: "AIR", to: "FURNACE", outlet: 0, d: "M829 210H850", kind: "gas" },
  { id: "AIR1", name: "Spare air", from: "AIR", to: "STACKAIR", outlet: 1, d: "M824 222V338H1118V227", kind: "none" },
  { id: "FURNACE0", name: "Burned gas", from: "FURNACE", to: "CLAUS", outlet: 0, d: "M954 210H976", kind: "stack" },
  { id: "CLAUS1", name: "Liquid sulfur", from: "CLAUS", to: "", outlet: 1, d: "M1022 239V392", kind: "sulfur", end: [1034, 390, "start"] },
  { id: "CLAUS0", name: "Tail gas", from: "CLAUS", to: "STACKAIR", outlet: 0, d: "M1068 210H1101", kind: "stack" },
  { id: "STACKAIR0", name: "Tail gas and air", from: "STACKAIR", to: "INCINERATOR", outlet: 0, d: "M1135 210H1182", kind: "stack" },
  { id: "INCINERATOR0", name: "Stack gas", from: "INCINERATOR", to: "", outlet: 0, d: "M1192 66V24", kind: "stack", end: [1180, 34, "end"] },
];

const species: [key: string, name: string, cls: string][] = [
  ["oilS", "sulfur in the oil", "oil"],
  ["oilN", "nitrogen in the oil", "nitro"],
  ["h2", "H₂", "hydro"],
  ["h2s", "H₂S", "gas"],
  ["nh3", "NH₃", "nitro"],
  ["o2", "O₂", "air"],
  ["so2", "SO₂", "stack"],
  ["s", "sulfur", "sulfur"],
  ["n2", "N₂", "dim"],
];
/** What a stream carries, in nanomoles. Sulfur and nitrogen still bound in the oil are counted beside the gases. */
export function contents(id: string, r: Reply, s: Supplies): Record<string, bigint> {
  const oil = { oilS: BigInt(r.oil_s_nmol), oilN: BigInt(r.oil_n_nmol) };
  if (id === "feed") return { oilS: BigInt(r.charged_s_nmol), oilN: BigInt(r.charged_n_nmol) };
  if (id === "h2") return { h2: BigInt(s.hydrogen_umol) * 1000n };
  if (id === "air") return { o2: BigInt(s.oxygen_umol) * 1000n };
  if (id === "steam") return { steam: BigInt(s.steam_umol) * 1000n };
  if (id === "water") return {};
  if (id === "oil") return oil;
  const at = streams.find((x) => x.id === id)!;
  const row = r.streams.find((x: any) => x.unit === at.from && x.outlet === at.outlet);
  const gases = Object.fromEntries(["h2", "h2s", "nh3", "o2", "so2", "s", "n2"].map((k) => [k, BigInt(row[k])]));
  // The first reactor only takes sulfur, so the nitrogen in its oil is all still there.
  if (id === "HDS0") return { oilS: oil.oilS, oilN: BigInt(r.charged_n_nmol), ...gases };
  if (id === "HDN0") return { ...oil, ...gases };
  return gases;
}
export const sulfur = (c: Record<string, bigint>) => (c.oilS ?? 0n) + (c.h2s ?? 0n) + (c.so2 ?? 0n) + (c.s ?? 0n);

type S = Supplies & { unit: string };
export function diagram(r: Reply, s: S): string {
  const all = BigInt(r.charged_s_nmol);
  const width = (n: bigint) => (n === 0n ? 0 : 1.6 + share(n, all) * 7.400);
  const near = new Set(streams.filter((x) => x.from === s.unit || x.to === s.unit).map((x) => x.id));
  const pipes = streams.map((x) => `<path class="pipe${near.has(x.id) ? " near" : ""}" d="${x.d}"/>`).join("");
  const loads = streams
    .map((x) => {
      const c = contents(x.id, r, s);
      const oilPart = x.kind === "mix" ? (c.oilS ?? 0n) : 0n;
      const n = sulfur(c) - oilPart;
      const mixed = oilPart ? `<path class="load oil" stroke-width="${width(sulfur(c)).toFixed(2)}" d="${x.d}"/>` : "";
      const kind = x.kind === "mix" ? "gas" : x.kind;
      return kind === "none" ? "" : `${mixed}<path class="load ${kind}" stroke-width="${width(n).toFixed(2)}" d="${x.d}"/>`;
    })
    .join("");
  const moving = streams.map((x) => `<path class="move ${x.kind}" d="${x.d}"/>`).join("");
  const ends = streams
    .filter((x) => x.end)
    .map((x) => {
      const [ex, ey, anchor] = x.end!;
      const out = x.to === "" ? percent(sulfur(contents(x.id, r, s)), all) : "";
      const tiny = x.to === "" && x.id !== "FLASH1";
      return `<g class="end${x.to ? " supply" : ""}"><text x="${ex}" y="${ey}" text-anchor="${anchor}">${x.name}</text>${tiny ? `<text class="pct ${x.kind}" x="${ex}" y="${ey - 19}" text-anchor="${anchor}">${out}</text>` : ""}</g>`;
    })
    .join("");
  const glyphs = units
    .map((u, i) => {
      const on = u.id === s.unit;
      return `<g class="unit${on ? " on" : ""}" role="button" tabindex="0" aria-pressed="${on}" aria-label="${i + 1}, ${u.name}" data-set='{"unit":"${u.id}"}'><rect class="hit" x="${u.x - 52}" y="${u.tag - 26}" width="104" height="${Math.max(120, 2 * (u.y - u.tag) + 30)}"/>${u.draw}<g class="no"><circle cx="${u.x}" cy="${u.tag}" r="12"/><text x="${u.x}" y="${u.tag + 4.500}" text-anchor="middle">${i + 1}</text></g></g>`;
    })
    .join("");
  return `<svg class="pfd" viewBox="0 0 1240 412" role="group" aria-label="Process diagram. Pick a unit to open its books."><defs><linearGradient id="steel" x1="0" x2="1" y1="0" y2="0"><stop offset="0" stop-color="#241e33"/><stop offset=".32" stop-color="#7d7393"/><stop offset=".5" stop-color="#5a516f"/><stop offset="1" stop-color="#1d1829"/></linearGradient></defs>${pipes}${loads}${moving}${glyphs}${ends}</svg>`;
}

const fig: Figure<S, Reply> = {
  start: { ...normal, unit: "CLAUS" },
  load: ({ hydrogen_umol, steam_umol, oxygen_umol }, call) => call("sulfur", { hydrogen_umol, steam_umol, oxygen_umol }),
  controls: (s) =>
    presets("Settings to try", [
      ["Normal run", normal],
      ["Double the hydrogen", { ...normal, hydrogen_umol: 5_000_000 }],
      ["Short of steam", { ...normal, steam_umol: 1_000_000 }],
      ["Lose the air", { ...normal, oxygen_umol: 0 }],
    ]) +
    `<div class="dials">${range({ k: "hydrogen_umol", label: "Hydrogen", min: 0, max: 5_000_000, step: 50_000, value: s.hydrogen_umol, as: "umol", hue: "hydro" })}${range({ k: "steam_umol", label: "Steam", min: 0, max: 7_500_000, step: 50_000, value: s.steam_umol, as: "umol", hue: "steam" })}${range({ k: "oxygen_umol", label: "Oxygen in the air", min: 0, max: 4_000_000, step: 50_000, value: s.oxygen_umol, as: "umol", hue: "air" })}</div>`,
  say(s, r) {
    if (r.refused) return `Refused. ${html(r.refused.why)}`;
    const u = units.find((x) => x.id === s.unit)!;
    const into = streams.filter((x) => x.to === u.id).reduce((n, x) => n + sulfur(contents(x.id, r, s)), 0n);
    const out = streams.filter((x) => x.from === u.id).reduce((n, x) => n + sulfur(contents(x.id, r, s)), 0n);
    return `${u.name}: <em class="g">${mol(into)} mol</em> of sulfur in, ${into === out ? "the same" : mol(out)} out.`;
  },
  view(s, r) {
    if (r.refused) return `<p class="aside">${html(r.refused.why)}</p>`;
    const i = units.findIndex((x) => x.id === s.unit);
    const u = units[i]!;
    const step = (by: number, name: string, label: string) =>
      `<button type="button" class="chip round" aria-label="${label}" data-set='{"unit":"${units[(i + by + units.length) % units.length]!.id}"}'>${icon(name)}</button>`;
    const inside = streams.filter((x) => x.to === u.id || x.from === u.id);
    const most = inside.reduce((m, x) => Object.entries(contents(x.id, r, s)).reduce((a, [k, n]) => (k !== "n2" && k !== "steam" && n > a ? n : a), m), 1n);
    const book = (x: Stream) => {
      const c = contents(x.id, r, s);
      const rows = species
        .filter(([k]) => (c[k] ?? 0n) > 0n && k !== "n2")
        .map(([k, name, cls]) => `<li><span>${name}</span><i class="${cls}"><u style="width:${(share(c[k]!, most) * 100).toFixed(2)}%"></u></i><b>${mol(c[k]!)}</b></li>`)
        .join("");
      const plain = x.id === "water" ? "30 mol of water" : x.id === "steam" ? `${mol(c.steam!)} mol of steam` : "Nothing in it";
      return `<div class="stream"><h5>${x.name}</h5>${rows ? `<ul>${rows}</ul>` : `<p>${plain}</p>`}</div>`;
    };
    return `<div class="scroller" tabindex="0" role="region" aria-label="Process diagram, scrolls sideways on small screens">${diagram(r, s)}</div><div class="books"><div class="book-unit"><p class="micro">Unit ${i + 1} of ${units.length}</p><h4>${u.name}</h4><p>${u.does}</p><div class="steps">${step(-1, "left", "Previous unit")}${step(1, "right", "Next unit")}</div></div><div class="book in"><p class="micro">In, moles</p>${inside.filter((x) => x.to === u.id).map(book).join("")}</div><div class="book out"><p class="micro">Out, moles</p>${inside.filter((x) => x.from === u.id).map(book).join("")}</div></div>`;
  },
};
export default fig;
/** Used by the tests: a unit's sulfur in, less its sulfur out. */
export const imbalance = (id: string, r: Reply, s: Supplies) =>
  streams.reduce((n, x) => n + (x.to === id ? sulfur(contents(x.id, r, s)) : 0n) - (x.from === id ? sulfur(contents(x.id, r, s)) : 0n), 0n);

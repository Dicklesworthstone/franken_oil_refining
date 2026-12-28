/**
 * The whole refinery on one sheet: every stream of FORL's network from the crude to the last product, as wide as what
 * it carries. The network's units are drawn as eleven plants, and a stream inside one of them is not drawn.
 */
import type { Figure } from "../figure";
import { html } from "../format";
import { choose, icon } from "../parts";
import { read } from "../store";
import type { Stream, Whole } from "../whole";

type Follow = "weight" | "C" | "H" | "S" | "metals";
type S = { follow: Follow; unit: string };

const follows: [Follow, string, string][] = [
  ["weight", "Weight", "material"],
  ["C", "Carbon", "carbon"],
  ["H", "Hydrogen", "hydrogen"],
  ["S", "Sulfur", "sulfur"],
  ["metals", "Metals", "nickel and vanadium"],
];

export interface Plant {
  id: string;
  name: [string, string?];
  /** The network's units in it. */
  holds: string[];
  does: string;
  /** The exhibit that shows this very plant cut open, from the same hour of the same file. */
  cut?: string;
  /** The exhibit that shows another plant of its kind, which FORL solved by itself. */
  like?: string;
  /** Another exhibit that belongs to it, and what its link says. */
  also?: [string, string];
}
export const plants: Plant[] = [
  { id: "tower", name: ["Crude", "tower"], holds: ["TOWER", "OVERHEAD"], like: "crude", also: ["exchanger", "See a crude preheater clog"], does: "Boils the crude and sorts it on 42 trays. The lightest oil leaves at the top, and a tar that won’t boil leaves at the bottom." },
  { id: "splitter", name: ["Naphtha", "column"], holds: ["DEHEXANIZER"], does: "Takes the lightest gasoline off the top, so the reformer gets only what it can use." },
  { id: "vacuum", name: ["Vacuum", "tower"], holds: ["VACUUM", "GASOILS"], does: "Boils the tar again at a fiftieth of the air’s pressure or less, where it gives up oil without breaking apart." },
  { id: "cracker", name: ["Catalytic", "cracker"], holds: ["CRACKER"], like: "cracker", does: "Breaks heavy oil into gasoline and gas on hot catalyst, then burns the coke off the catalyst to heat the next round." },
  { id: "coker", name: ["Coker"], holds: ["COKER"], does: "Cooks what is left of the barrel until it falls apart into gas, liquids and solid coke." },
  { id: "gasplant", name: ["Gas", "plant"], holds: ["GASPLANT"], cut: "gas", does: "Washes the gas of the cracker and the coker with oil, then boils the oil, until all of it has parted into dry gas, LPG and gasoline." },
  { id: "reformer", name: ["Reformer"], holds: ["NAPHTHA", "REFORMER", "REFSEP", "REFSPLIT", "RECONTACT1", "RECONTACT2", "REFOIL"], like: "reformer", does: "Four beds of platinum catalyst turn naphtha into high-octane gasoline. Hydrogen comes off, and most of its gas goes around again." },
  { id: "columns", name: ["Reformate", "columns"], holds: ["STABILIZER", "SPLITTER", "LIGHTCOOLER", "HEAVYCOOLER"], does: "Two columns take the propane and butane out of the reformer’s oil, then split it into a light and a heavy half. Both leave cooled to 38 °C, and the heavy half’s heat warms the first column’s feed." },
  { id: "hydrogen", name: ["Hydrogen", "plant"], holds: ["SMR", "SHIFT", "KNOCKOUT", "PURIFIER", "FURNACE", "PSA", "HEADER", "NAPHTHATREATER"], like: "steam", does: "Makes hydrogen from natural gas and steam, and cleans what the reformer sends over. The naphtha’s treater takes its share before the rest is sold." },
  { id: "fuel", name: ["Fuel and", "steam"], holds: ["OILVAPOR", "GASABSORBER", "GASREGENERATOR", "FUELGAS", "BURNERS", "TOWERFIRE", "VACUUMFIRE", "REFORMERFIRE1", "REFORMERFIRE2", "REFORMERFIRE3", "REFORMERFIRE4", "TREATERFIRE", "COKERFIRE", "CRACKERFIRE", "NAPHTHAFIRE", "STRIPPERFIRE", "BOILERS"], also: ["turbine", "See the steam turbine cut open in 3D"], does: "Washes the sulfide out of the refinery’s own gas and burns it. Eleven heaters come first, and boilers raise steam with the rest." },
  { id: "treater", name: ["Hydrotreater"], holds: ["DIESELS", "HTGAS", "HYDROTREATER", "HTSEP", "ABSORBER", "REGENERATOR", "PURGE"], does: "Hydrogen pulls the sulfur out of the diesel. An amine wash takes it from the gas, and the hydrogen goes around again." },
];
const plant = (id: string) => plants.some((p) => p.id === id);
const home = new Map(plants.flatMap((p) => p.holds.map((u) => [u, p.id] as const)));

/** What a stream between two plants, or into or out of the refinery, is called and which color it has. */
const names: Record<string, [name: string, kind: string]> = {
  "feed.crude": ["Crude oil", "crude"],
  "feed.tower-steam": ["steam", "steam"],
  "feed.vacuum-steam": ["steam", "steam"],
  "feed.cracker-air": ["air", "air"],
  "feed.cracker-steam": ["steam", "steam"],
  "feed.natural-gas-and-steam": ["natural gas, steam", "gas"],
  "feed.furnace-gas": ["natural gas for the fire", "gas"],
  "feed.air": ["air", "air"],
  "OVERHEAD.0": ["Naphtha", "naphtha"],
  "OVERHEAD.1": ["Crude tower gas", "gas"],
  "TOWER.2": ["Kerosene", "kerosene"],
  "TOWER.3": ["Light diesel", "diesel"],
  "TOWER.4": ["Diesel", "diesel"],
  "TOWER.5": ["Heavy diesel", "diesel"],
  "TOWER.6": ["Tar", "residue"],
  "TOWER.7": ["water", "steam"],
  "DEHEXANIZER.0": ["Heavy naphtha", "naphtha"],
  "DEHEXANIZER.1": ["Light naphtha", "naphtha"],
  "VACUUM.0": ["Vacuum gas", "gas"],
  "VACUUM.1": ["Vacuum naphtha", "naphtha"],
  "VACUUM.4": ["Vacuum residue", "residue"],
  "VACUUM.5": ["water", "steam"],
  "GASOILS.0": ["Gas oil", "gasoil"],
  "CRACKER.0": ["Cracker gas", "gas"],
  "CRACKER.1": ["Raw gasoline", "naphtha"],
  "CRACKER.2": ["Raw cycle oils", "gasoil"],
  "CRACKER.3": ["flue gas", "stack"],
  "CRACKER.4": ["water", "steam"],
  "CRACKER.5": ["Metals on catalyst", "residue"],
  "COKER.0": ["Coke", "coke"],
  "COKER.1": ["Coker gas", "gas"],
  "COKER.2": ["Coker naphtha", "naphtha"],
  "COKER.3": ["Coker gas oil", "gasoil"],
  "GASPLANT.0": ["Dry gas", "gas"],
  "GASPLANT.1": ["Cracked LPG", "gas"],
  "GASPLANT.2": ["Cracked gasoline", "naphtha"],
  "GASPLANT.3": ["Cycle oils", "gasoil"],
  "REFOIL.0": ["Reformate", "naphtha"],
  "RECONTACT2.1": ["Hydrogen-rich gas", "hydro"],
  "STABILIZER.1": ["LPG", "gas"],
  "STABILIZER.2": ["Reformer’s vapor", "gas"],
  "HEAVYCOOLER.0": ["Heavy reformate", "naphtha"],
  "LIGHTCOOLER.0": ["Light reformate", "naphtha"],
  "KNOCKOUT.0": ["Water", "water"],
  "FURNACE.0": ["flue gas", "stack"],
  "PSA.1": ["Tail gas", "gas"],
  "HEADER.0": ["Hydrogen", "hydro"],
  "NAPHTHATREATER.2": ["Hydrogen for sale", "hydro"],
  "NAPHTHATREATER.taken": ["Naphtha hydrogen", "hydro"],
  "HEADER.2": ["Hydrogen flared", "hydro"],
  "HEADER.3": ["Hydrogen vented", "hydro"],
  "HTSEP.0": ["Clean diesel", "diesel"],
  "REGENERATOR.1": ["Hydrogen sulfide", "sulfur"],
  "PURGE.1": ["purge gas", "gas"],
  "GASREGENERATOR.1": ["Hydrogen sulfide", "sulfur"],
};
/** Each of the twelve fires has air and flue gas of its own. */
const called = (id: string): [name: string, kind: string] | undefined =>
  names[id] ?? (/^feed\.([A-Z]+FIRE\d?|BOILERS)-air$/.test(id) ? ["air", "air"] : /^([A-Z]+FIRE\d?|BOILERS)\.0$/.test(id) ? ["flue gas", "stack"] : undefined);

export interface Link {
  id: string;
  name: string;
  kind: string;
  /** A plant, or empty for the world outside. */
  from: string;
  to: string;
  stream: Omit<Stream, "id" | "from" | "to">;
  /** How many of the network's streams it stands for. */
  count: number;
}
/** The streams that cross a plant's fence. Those with one name from one plant to another are one, under the id of the first. */
export function links(w: Whole): Link[] {
  const found: Link[] = [];
  for (const { id, from: left, to: right, ...stream } of w.streams) {
    const at = (unit: string) => {
      if (unit && !home.has(unit)) throw Error(`No plant holds ${unit}`);
      return unit ? home.get(unit)! : "";
    };
    const [from, to] = [at(left), at(right)];
    if (from === to) continue;
    const name = called(id);
    if (!name) throw Error(`${id} has no name`);
    const same = found.find((l) => l.from === from && l.to === to && l.name === name[0]);
    if (same) {
      for (const f of ["weight", "C", "H", "S", "metals"] as const) same.stream[f] += stream[f];
      same.count++;
    } else found.push({ id, name: name[0], kind: name[1], from, to, stream, count: 1 });
  }
  return found;
}

/** Grams an hour to three digits, in the unit that suits them. */
export function heavy(grams: number): string {
  const three = (v: number) => v.toFixed(v >= 99.95 ? 0 : v >= 9.995 ? 1 : 2);
  return grams >= 999_500 ? `${three(grams / 1e6)}\u00a0t` : grams >= 999.5 ? `${three(grams / 1e3)}\u00a0kg` : `${Math.round(grams)}\u00a0g`;
}

/* ---------- Where everything stands ---------- */
const W = 1240;
const BOX = 96;
/** The least height of a plant's box, and of a product's line of text. */
const LOW = 46;
const LINE = 21;
/** The height of the crude, or of whatever is followed, without gaps. Only the weight has to leave room for the fires' air. */
const TALL: Record<Follow, number> = { weight: 340, C: 470, H: 470, S: 470, metals: 470 };
/** The left edges of the columns; the last is where the products' ribbons end. */
const COLUMNS = [0, 112, 290, 512, 734, 914, 1066];
const LAST = COLUMNS.length - 1;
/** What passes under the reformer's side of the sheet on its way to the right. */
const BURNED = ["CRACKER.5"];
const CRACKED = ["GASPLANT.2", "GASPLANT.1", "GASPLANT.3"];
const COKED = ["COKER.2", "COKER.3", "COKER.0"];
const DIESELS = ["TOWER.3", "TOWER.4", "TOWER.5"];
const REFORMED = ["DEHEXANIZER.1", "STABILIZER.1", "LIGHTCOOLER.0", "HEAVYCOOLER.0", "NAPHTHATREATER.2", "NAPHTHATREATER.taken", "KNOCKOUT.0", "TOWER.2"];
/** From top to bottom. What isn't a plant is a stream that passes this column. */
const ORDER: string[][] = [
  [],
  ["tower"],
  ["splitter", "TOWER.2", ...DIESELS, "vacuum"],
  ["DEHEXANIZER.1", "reformer", "TOWER.2", ...DIESELS, "cracker", "coker"],
  ["DEHEXANIZER.1", "columns", "hydrogen", "TOWER.2", ...DIESELS, ...BURNED, "gasplant", ...COKED],
  [...REFORMED, "treater", ...BURNED, ...CRACKED, ...COKED, "fuel"],
  [...REFORMED, "HTSEP.0", "REGENERATOR.1", ...BURNED, ...CRACKED, ...COKED, "GASREGENERATOR.1"],
];
const column = (id: string) => ORDER.findIndex((c) => c.includes(id));

/** What is written under a plant's box: its steam, which leaves as water and is not drawn, and all that the hydrogen plant buys. */
const supplies = (all: Link[], id: string) => all.filter((l) => l.to === id && !l.from && (l.kind === "steam" || id === "hydrogen"));
const gap = (id: string, c: number) => (c === LAST ? 5 : id === "TOWER.3" || id === "TOWER.4" ? 3 : 16);

/** Puts things that have an order as close as possible to where each would like its top. */
function settle(want: number[], room: number[]): number[] {
  const before = room.map((_, i) => room.slice(0, i).reduce((n, h) => n + h, 0));
  const pools: { sum: number; n: number }[] = [];
  for (const [i, y] of want.entries()) {
    pools.push({ sum: y - before[i]!, n: 1 });
    while (pools.length > 1 && pools.at(-2)!.sum / pools.at(-2)!.n > pools.at(-1)!.sum / pools.at(-1)!.n) {
      const last = pools.pop()!;
      pools.at(-1)!.sum += last.sum;
      pools.at(-1)!.n += last.n;
    }
  }
  return pools.flatMap((p) => Array<number>(p.n).fill(p.sum / p.n)).map((z, i) => z + before[i]!);
}

interface Place {
  y: number;
  h: number;
}
interface Sheet {
  /** By plant, and by `stream@column` where a stream passes a column or ends. */
  at: Map<string, Place>;
  /** Where each stream leaves its plant and where it enters the next one. */
  out: Map<string, Place>;
  into: Map<string, Place>;
  height: number;
}
export function sheet(all: Link[], follow: Follow): Sheet {
  const drawn = all.filter((l) => l.kind !== "steam");
  const on = (id: string, way: "from" | "to") => drawn.filter((l) => l[way] === id).sort((a, b) => rank(a, way) - rank(b, way));
  const total = Math.max(...plants.flatMap((p) => (["from", "to"] as const).map((way) => on(p.id, way).reduce((n, l) => n + l.stream[follow], 0))));
  const wide = (l: Link) => (l.stream[follow] ? Math.max(1.4, (l.stream[follow] / total) * TALL[follow]) : 0);
  const tall = (list: Link[]) => list.reduce((n, l) => n + wide(l), 0);
  const [at, out, into] = [new Map<string, Place>(), new Map<string, Place>(), new Map<string, Place>()];
  const pile = (list: Link[], box: Place, to: Map<string, Place>) => {
    let y = box.y + (box.h - tall(list)) / 2;
    for (const l of list) {
      to.set(l.id, { y, h: wide(l) });
      y += wide(l);
    }
  };
  for (let c = 1; c <= LAST; c++) {
    const here = ORDER[c]!.filter((id) => plant(id) || wide(drawn.find((l) => l.id === id)!) > 0);
    const high = here.map((id) => {
      if (plant(id)) return Math.max(LOW, tall(on(id, "from")), tall(on(id, "to")));
      const h = wide(drawn.find((l) => l.id === id)!);
      return c === LAST ? Math.max(LINE, h) : h;
    });
    /** The top that would let a thing's streams run straight on. */
    const want = here.map((id, i) => {
      const box = { y: 0, h: high[i]! };
      const mine = new Map<string, Place>();
      const list = plant(id) ? on(id, "to") : drawn.filter((l) => l.id === id);
      if (plant(id)) pile(list, box, mine);
      const known = list.filter((l) => l.from && column(l.from) < c);
      const weights = known.map((l) => Math.max(wide(l), 0.01));
      const tops = known.map((l) => {
        const before = at.get(`${l.id}@${c - 1}`) ?? out.get(l.id)!;
        return before.y + before.h / 2 - (plant(id) ? mine.get(l.id)!.y + mine.get(l.id)!.h / 2 : box.h / 2);
      });
      const sum = weights.reduce((a, b) => a + b, 0);
      return sum ? tops.reduce((n, y, k) => n + y * weights[k]!, 0) / sum : 0;
    });
    const ys = settle(want, here.map((id, i) => high[i]! + gap(id, c) + (supplies(all, id).length ? 16 : 0)));
    here.forEach((id, i) => {
      const box = { y: ys[i]!, h: high[i]! };
      at.set(plant(id) ? id : `${id}@${c}`, box);
      if (plant(id)) {
        pile(on(id, "from"), box, out);
        pile(on(id, "to"), box, into);
      }
    });
  }
  const top = Math.min(...[...at.values()].map((p) => p.y));
  for (const p of [...at.values(), ...out.values(), ...into.values()]) p.y -= top;
  return { at, out, into, height: Math.max(...[...at.values()].map((p) => p.y + p.h)) };
}
/** The order of a plant's streams along its box, by where they go to or come from. */
function rank(l: Link, way: "from" | "to"): number {
  if (way === "from") {
    // Flue gas goes up a chimney beside its plant: below what else leaves it, but at the cracker, whose oils go down from here, above.
    if (l.kind === "stack") return l.from === "cracker" ? -1 : 1e4;
    const next = ORDER[column(l.from) + 1]!;
    return next.includes(l.id) ? next.indexOf(l.id) : l.to && column(l.to) > column(l.from) ? next.indexOf(l.to) : -1;
  }
  // The cracker's air goes in above its oil, and what the hydrogen plant buys below the reformer's gas.
  if (!l.from) return l.to === "cracker" ? -1 : 1e4;
  return column(l.from) * 100 + ORDER[column(l.from)]!.indexOf(l.from);
}

/** A ribbon through its places, each with a left and a right edge: along the tops, and back along the bottoms. */
function ribbon(places: (Place & { x: number; to: number })[]): string {
  const p = (x: number, y: number) => `${x.toFixed(1)} ${y.toFixed(1)}`;
  const bend = (x: number, y: number, x1: number, y1: number) => `C${p((x + x1) / 2, y)} ${p((x + x1) / 2, y1)} ${p(x1, y1)}`;
  const [first, last] = [places[0]!, places.at(-1)!];
  let [over, under] = ["", ""];
  for (const [i, b] of places.slice(1).entries()) {
    const a = places[i]!;
    over += `${bend(a.to, a.y, b.x, b.y)}L${p(b.to, b.y)}`;
    under = `L${p(b.x, b.y + b.h)}${bend(b.x, b.y + b.h, a.to, a.y + a.h)}${under}`;
  }
  return `M${p(first.to, first.y)}${over}L${p(last.to, last.y + last.h)}${under}Z`;
}

export function drawing(w: Whole, s: S): string {
  const all = links(w);
  const { at, out, into } = sheet(all, s.follow);
  // As tall as the tallest of the five, so that the page stays where it is when one follows something else.
  const most = Math.max(...follows.map(([f]) => sheet(all, f).height));
  const down = 24;
  const move = (p: Place) => ({ y: p.y + down, h: p.h });
  const word = (x: number, y: number, anchor: string, cls: string, name: string, grams: number) =>
    `<text class="${cls}" x="${x.toFixed(1)}" y="${y.toFixed(1)}" text-anchor="${anchor}">${html(name)} <tspan>${heavy(grams)}</tspan></text>`;
  let ribbons = "";
  let words = "";
  for (const l of all.filter((x) => x.kind !== "steam")) {
    const grams = l.stream[s.follow];
    const near = l.from === s.unit || l.to === s.unit ? " near" : "";
    let d = "";
    if (grams && !l.from) {
      const end = move(into.get(l.id)!);
      const box = COLUMNS[column(l.to)]!;
      const from = l.kind === "crude" ? 0 : box - 22;
      d = ribbon([{ ...end, x: from, to: from }, { ...end, x: box, to: box }]);
      if (l.kind === "crude") words += word(0, end.y - 12, "start", `end${near}`, l.name, grams);
    } else if (grams && l.kind === "stack") {
      const start = move(out.get(l.id)!);
      const box = COLUMNS[column(l.from)]! + BOX;
      d = ribbon([{ ...start, x: box, to: box }, { ...start, x: box + 22, to: box + 22 }]);
      // Beside a thin one other streams pass, so its words stand below the plant, or below and beside what the plant is supplied with.
      const plant = move(at.get(l.from)!);
      const supplied = supplies(all, l.from).some((x) => x.stream[s.follow]);
      if (start.h >= 20) words += word(box + 28, start.y + start.h / 2 + 4, "start", `side${near}`, l.name, grams);
      else words += word(supplied ? box + 16 : box, plant.y + plant.h + 15, supplied ? "start" : "end", `side${near}`, l.name, grams);
    } else if (grams && l.to && column(l.to) < column(l.from)) {
      // The one stream that goes back: up from the hydrotreater and left into the hydrogen plant.
      const [a, b] = [move(at.get(l.from)!), move(at.get(l.to)!)];
      const [x, right, y, h] = [COLUMNS[column(l.from)]! + 74, COLUMNS[column(l.to)]! + BOX, b.y + 7, out.get(l.id)!.h];
      d = `M${x} ${a.y.toFixed(1)}V${(y + 8).toFixed(1)}Q${x} ${y.toFixed(1)} ${x - 8} ${y.toFixed(1)}H${right}v${h.toFixed(1)}H${x - 8}Q${(x - h).toFixed(1)} ${(y + h).toFixed(1)} ${(x - h).toFixed(1)} ${(y + 8).toFixed(1)}V${a.y.toFixed(1)}Z`;
    } else if (grams) {
      const [a, b] = [column(l.from), l.to ? column(l.to) : LAST];
      const start = move(out.get(l.id)!);
      const passes = Array.from({ length: b - a - 1 }, (_, i) => ({ ...move(at.get(`${l.id}@${a + 1 + i}`)!), x: COLUMNS[a + 1 + i]!, to: COLUMNS[a + 1 + i]! + BOX }));
      const last = move(l.to ? into.get(l.id)! : at.get(`${l.id}@${LAST}`)!);
      d = ribbon([{ ...start, x: 0, to: COLUMNS[a]! + BOX }, ...passes, { y: last.y + (last.h - start.h) / 2, h: start.h, x: COLUMNS[b]!, to: COLUMNS[b]! }]);
      if (!l.to) words += word(COLUMNS[LAST]! + 9, last.y + last.h / 2 + 4.5, "start", `end${near}`, l.name, grams);
    }
    ribbons += `<path class="${l.kind}${near}${grams ? "" : " none"}"${d ? ` d="${d}"` : ""}/>`;
  }
  const boxes = plants
    .map((q) => {
      const { y, h } = move(at.get(q.id)!);
      const x = COLUMNS[column(q.id)]!;
      const on = q.id === s.unit;
      const lines = q.name.filter(Boolean);
      const idle = !crossing(all, q.id, "to", s.follow).length;
      const text = lines.map((t, i) => `<text x="${x + BOX / 2}" y="${(y + h / 2 + 5 + (i - (lines.length - 1) / 2) * 17).toFixed(1)}" text-anchor="middle">${t}</text>`).join("");
      const side = `side${on ? " near" : ""}`;
      const under = supplies(all, q.id).filter((l) => l.stream[s.follow]);
      const what = [...new Set(under.flatMap((l) => l.name.replace(" for the fire", "").replace("natural ", "").split(", ")))].join(", ");
      if (under.length) words += word(x + BOX, y + h + 15, "end", side, what, sum(under, s.follow));
      const air = all.find((l) => l.kind === "air" && l.to === q.id && !under.includes(l) && l.stream[s.follow]);
      if (air) words += word(x - 28, move(into.get(air.id)!).y + 14, "end", side, air.name, air.stream[s.follow]);
      return `<g class="box${on ? " on" : ""}${idle ? " idle" : ""}" role="button" tabindex="0" aria-pressed="${on}" aria-label="${lines.join(" ")}" data-set='{"unit":"${q.id}"}'><rect x="${x}" y="${y.toFixed(1)}" width="${BOX}" height="${h.toFixed(1)}" rx="9"/>${text}</g>`;
    })
    .join("");
  return `<svg class="whole" viewBox="0 0 ${W} ${(most + 48).toFixed(0)}" role="group" aria-label="The refinery from crude to products. Pick a plant to open its books."><g>${ribbons}</g><g>${words}</g>${heated(w, s.unit, most + 24)}${boxes}</svg>`;
}

/** What the refinery's own gas heats, largest first, in the corner that the ribbons leave free. The last line stands at `foot`. */
function heated(w: Whole, unit: string, foot: number): string {
  const fires = [...w.fires].sort((a, b) => b.gives - a.gives);
  const [step, left] = [25, COLUMNS[1]! + 112];
  const top = foot - fires.length * step;
  const lines = fires.map((f, i) => {
    const id = home.get(f.unit)!;
    const y = top + (i + 1) * step - 6;
    const wide = (f.gives / fires[0]!.gives) * 300;
    const name = f.unit === "BOILERS" ? "Steam" : f.unit === "NAPHTHATREATER" ? "Naphtha treater" : plants.find((p) => p.id === id)!.name.filter(Boolean).join(" ");
    const says = `${(f.gives / 1e6).toFixed(f.gives < 99.95e6 ? 1 : 0)}\u00a0MW`;
    return `<g class="heat${id === unit ? " near" : ""}"><text x="${left - 12}" y="${y}" text-anchor="end">${name}</text><rect x="${left}" y="${y - 10}" width="${wide.toFixed(1)}" height="11" rx="2"/><text x="${(left + wide + 9).toFixed(1)}" y="${y}"><tspan>${says}</tspan></text></g>`;
  });
  return `<g><text class="heat-title" x="${COLUMNS[1]}" y="${top - 8}">The refinery’s own gas gives its heat to</text>${lines.join("")}</g>`;
}

/** What crosses a plant's fence, largest first. */
export const crossing = (all: Link[], plant: string, way: "from" | "to", follow: Follow) =>
  all.filter((l) => l[way] === plant && l.stream[follow] > 0).sort((a, b) => b.stream[follow] - a.stream[follow]);
const sum = (list: Link[], follow: Follow) => list.reduce((n, l) => n + l.stream[follow], 0);

const fig: Figure<S, Whole> = {
  start: { follow: "weight", unit: "tower" },
  load: async () => read<Whole>("whole"),
  controls: (s) => choose({ k: "follow", label: "Follow", value: s.follow, options: follows.map(([v, label]) => [v, label]) }),
  say(s, w) {
    const all = links(w);
    const word = follows.find(([v]) => v === s.follow)![2];
    const out = crossing(all, "", "to", s.follow);
    const get = (id: string) => heavy(all.find((l) => l.id === id)!.stream.weight);
    if (s.follow === "weight") return `<em class="g">${get("feed.crude")}</em> of crude an hour becomes ${get("HTSEP.0")} of clean diesel, ${get("GASPLANT.2")} of cracked gasoline and ${get("TOWER.2")} of kerosene.`;
    const first = out[0]!;
    return `<em class="g">${heavy(sum(out, s.follow))}</em> of ${word} an hour. The biggest share, ${heavy(first.stream[s.follow])}, leaves in the ${html(first.name.toLowerCase())}.`;
  },
  view(s, w) {
    const all = links(w);
    const i = plants.findIndex((q) => q.id === s.unit);
    const q = plants[i]!;
    const word = follows.find(([v]) => v === s.follow)![2];
    const step = (by: number, name: string, label: string) =>
      `<button type="button" class="chip round" aria-label="${label}" data-set='{"unit":"${plants[(i + by + plants.length) % plants.length]!.id}"}'>${icon(name)}</button>`;
    const link = (id: string, says: string) => `<a class="chip" href="#machines" data-exhibit="${id}">${says}</a>`;
    const shown = (q.cut ? link(q.cut, "See it cut open in 3D") : q.like ? link(q.like, "See one like it cut open in 3D") : "") + (q.also ? link(...q.also) : "");
    const [into, out] = [crossing(all, q.id, "to", s.follow), crossing(all, q.id, "from", s.follow)];
    const most = Math.max(...[...into, ...out].map((l) => l.stream[s.follow]), 1);
    const book = (title: string, list: Link[]) =>
      `<div class="book"><p class="micro">${title}, ${heavy(sum(list, s.follow))} an hour</p><div class="stream">${
        list.length
          ? `<ul>${list.map((l) => `<li><span>${html(l.name[0]!.toUpperCase() + l.name.slice(1))}</span><i class="k-${l.kind}"><u style="width:${((l.stream[s.follow] / most) * 100).toFixed(2)}%"></u></i><b>${heavy(l.stream[s.follow])}</b></li>`).join("")}</ul>`
          : `<p>No ${word}</p>`
      }</div></div>`;
    return `<div class="scroller" tabindex="0" role="region" aria-label="The refinery, scrolls sideways on small screens">${drawing(w, s)}</div><div class="books"><div class="book-unit"><p class="micro">Plant ${i + 1} of ${plants.length}</p><h4>${q.name.filter(Boolean).join(" ")}</h4><p>${q.does}</p><div class="steps">${step(-1, "left", "Previous plant")}${step(1, "right", "Next plant")}${shown}</div></div>${book("In", into)}${book("Out", out)}</div>`;
  },
};
export default fig;

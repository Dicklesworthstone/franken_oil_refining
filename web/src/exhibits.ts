/** The machines that stand open on the page: what each is, what it reads out, and where to look at it from. */
import tower from "../data/crude.json";
import train from "../data/reformer.json";
import { deck, R, SIDE_R, SIDE_X, SIDES } from "./plant3d/column";
import { ABSORBER, BAY, DESORBER, DRUM, GAS, KETTLES, REABSORBER, STABILIZER, STOPS } from "./plant3d/gasplant";
import { LAST, ROWS, SET } from "./plant3d/blading";
import { CLOG, DISH, EDGE, ENDS, HIGH, LONG, LOW, MOUTH, baffle, SAWN } from "./plant3d/bundle";
import { BED, FOOT, HOT, PIPE, REACTOR, RISER, RUN, SPENT } from "./plant3d/cracker";
import { AFTER, FLOOR, HEADER, lane, MANIFOLD, ROOF, row, SHOWN, STACK, TUBES } from "./plant3d/fired";
import { CHANNEL, levels, OPEN, RINGS } from "./plant3d/reactor";
import { MOUTH as CONE, PIPES, VALVES } from "./plant3d/turbine";
import type { V3 } from "./plant3d/kit";

export interface View {
  name: string;
  /** Where the eye looks [m], from which side and height [rad], and from how far [m]. */
  at: V3;
  yaw: number;
  pitch: number;
  far: number;
  /** Goes along with the slider. */
  rides?: boolean;
}
export type Name = "compressor" | "blower" | "flame" | "cooler" | "sulfur" | "crude" | "cracker" | "gas" | "reformer" | "steam" | "exchanger" | "turbine";
export interface Exhibit {
  id: Name;
  tag: string;
  name: string;
  heading: string;
  says: string;
  /** What the slider under it changes, and where it starts. */
  load: { label: string; low: string; high: string; at: number };
  reads: [label: string, unit: string][];
  /** How the page's clock runs for it. */
  pace: string;
  /** Width over height of the frame that holds it, where that is less than a wide screen's: a narrow screen then shows it from closer by. */
  slim?: number;
  views: View[];
  /** Part names, and where they hang in the first view. */
  parts: [string, V3][];
  /** What is solved, in one line, and where the code is. */
  solved: string;
}

const celsius = train.beds.flatMap((b) => b.places.map((p) => Math.round(p.kelvin - 273.15)));
const [firstBed, lastBed] = [train.beds[0]!, train.beds.at(-1)!];
/** A point of reactor `i`: this far from its axis, this high, and at this angle round it. */
const spot = (i: number, r: number, y: number, a = Math.PI / 2) => [RINGS[i]!.x + Math.cos(a) * r, y, Math.sin(a) * r].map((v) => Number(v.toFixed(2))) as [number, number, number];
const middle = (i: number) => (RINGS[i]!.bottom + RINGS[i]!.top) / 2;
/** The share of a molecule that the gas plant keeps out of the fuel [%]. */
const kept = (name: string) => {
  const s = GAS.split.find((m) => m.name === name)!;
  return Math.round(((s.enters - s.fuel) / s.enters) * 100);
};
const [heat, percent] = [(kelvin: number) => Math.round(kelvin - 273.15), (share: number) => Math.round(share * 100)];
const stageCelsius = [GAS.drum, ...STOPS].map((s) => Math.round(s.kelvin - 273.15));
const [hotter, cooler] = TUBES.walls as [(typeof TUBES.walls)[number], (typeof TUBES.walls)[number]];
const trayCelsius = tower.trays.map((t) => Math.round(t.kelvin - 273.15));
/** How far FORL is from each of the refinery's thermometers on average [K]. */
const gauges = [...tower.trays, ...tower.products].flatMap((t) => ("measured" in t && t.measured ? [t.kelvin - t.measured] : []));
export const missed = gauges.reduce((sum, d) => sum + Math.abs(d), 0) / gauges.length;
/** The exchanger's last day before it is cleaned, and how far FORL is from the thermometer in its crude over all the days [K]. */
const dirty = CLOG.days.at(-1)!;
export const strayed = CLOG.meters.reduce((sum, m) => sum + Math.abs(CLOG.days.find((d) => d.day === m.day)!.crude - m.crudeOut), 0) / CLOG.meters.length;

/** The steam behind the turbine's last wheel. */
const LAST_STEAM = SET.stages.at(-1)!.behind;

export const exhibits: Exhibit[] = [
  {
    id: "compressor",
    tag: "K-101",
    name: "Hydrogen compressor",
    heading: "Two pistons, 20 bar in, 60 bar out",
    says: "Hydrogen strips sulfur out of oil only under pressure, and this is where the pressure comes from. The motor turns the crank, the crank drives two pistons into the gas, and each valve plate lifts when the pressure under it wins.",
    load: { label: "Hydrogen the plant asks for", low: "Idle", high: "Full", at: 0.7 },
    reads: [["Crankshaft", "rpm"], ["Delivered", "kg/h"], ["Shaft power", "kW"], ["Peak load on a rod", "kN"]],
    pace: "Slowed 8 times",
    views: [
      { name: "Whole machine", at: [0.04, -0.15, 0.05], yaw: 0.34, pitch: 0.27, far: 6.0 },
      { name: "Valves", at: [1.47, 0.03, 0.1], yaw: 0.2, pitch: 0.1, far: 1.75 },
      { name: "Crank", at: [0.12, 0.0, 0.08], yaw: 0.36, pitch: 0.62, far: 1.9 },
    ],
    parts: [["Suction valve", [1.62, 0.32, 0.2]], ["Discharge valve", [1.62, -0.34, 0.2]], ["Crosshead", [0.62, 0.17, 0.22]], ["Flywheel", [0, 0.42, -0.6]], ["Pulsation bottle", [-1.5, 0.88, -0.1]]],
    solved: "Jointed-body dynamics for crank, rods and crossheads, with the first law of thermodynamics in all four cylinder ends",
  },
  {
    id: "blower",
    tag: "K-201",
    name: "Air blower",
    heading: "One tooth pushes the next, 4,200 times a second",
    says: "The sulfur furnace needs a steady draught of air. A 71-tooth wheel drives a 23-tooth pinion, and the pinion spins an impeller whose rim outruns a jet airliner. The teeth are cut in two slants, so their side thrusts cancel, and every flank is a true involute, so they roll on each other and never cut in.",
    load: { label: "Air the furnace asks for", low: "Vanes shut", high: "Vanes open", at: 0.6 },
    reads: [["Motor", "rpm"], ["Impeller", "rpm"], ["Air", "m³/h"], ["Force on the teeth", "N"]],
    pace: "Slowed 60 times",
    views: [
      { name: "Whole machine", at: [0.06, -0.14, 0.1], yaw: 0.52, pitch: 0.28, far: 4.1 },
      { name: "Gear teeth", at: [0.0, 0.01, 0.125], yaw: -0.92, pitch: 0.42, far: 0.5 },
      { name: "Impeller", at: [0.52, 0.0, 0.17], yaw: 0.86, pitch: 0.2, far: 1.7 },
    ],
    parts: [["71-tooth wheel", [0, 0.14, 0]], ["Impeller", [0.46, 0.27, 0.16]], ["Guide vanes", [0.74, 0.19, 0.16]], ["Motor", [-1.1, 0.33, 0]], ["To the furnace", [0.47, 0.6, -0.2]]],
    solved: "Two shafts joined by the bending stiffness of real gear teeth, with eleven guide vanes setting the impeller’s head against the furnace’s back pressure",
  },
  {
    id: "flame",
    tag: "F-201",
    name: "Sulfur furnace",
    heading: "A flame solved cell by cell",
    says: "Burn a third of the gas that comes off the oil, and the rest can turn into solid sulfur. Too much air or too little spoils it. The flame is a real flow of gas, and its colour is the light a body at that temperature gives off.",
    load: { label: "Air to the burner", low: "Low fire", high: "High fire", at: 0.6 },
    reads: [["Hottest gas", "°C"], ["At the tube sheet", "°C"], ["Cells of gas", ""], ["Specks of soot", ""]],
    pace: "Slowed 25 times",
    views: [
      { name: "Whole machine", at: [-0.36, -0.2, 0], yaw: 0.1, pitch: 0.12, far: 10.4 },
      { name: "Burner", at: [-2.2, 0.0, -0.2], yaw: 0.42, pitch: 0.1, far: 4.0 },
      { name: "Tube sheet", at: [2.3, 0, -0.35], yaw: -0.62, pitch: 0.06, far: 4.2 },
    ],
    parts: [["Acid gas", [-3.9, 0.2, 0]], ["Air, round it", [-3.5, 0.5, 0]], ["Choke ring", [1.14, 0.83, 0]], ["Tubes to the boiler", [3.08, 0.86, -0.1]], ["Thermocouple", [0.3, 1.58, -0.06]]],
    solved: "Turbulent flow and mixing in three dimensions, with fast combustion chemistry in every cell and Planck’s law for the glow",
  },
  {
    id: "cooler",
    tag: "E-101",
    name: "Air cooler",
    heading: "Five blades, 160 tubes, no cooling water",
    says: "The gas off the reactors is condensed by moving air. The fan drives it up through finned tubes, and each blade meets the air at the angle its own twist gives it. A toothed belt gears the motor down four to one.",
    load: { label: "Cooling the plant asks for", low: "Mild day", high: "Hot day", at: 0.75 },
    reads: [["Fan", "rpm"], ["Air through the tubes", "m/s"], ["Thrust", "N"], ["Shaft power", "kW"]],
    pace: "Slowed 8 times",
    views: [
      { name: "Whole machine", at: [0.12, 0.12, -0.5], yaw: 0.2, pitch: -0.17, far: 10.2 },
      { name: "Belt and blades", at: [0.45, -0.16, 0], yaw: 0.22, pitch: 0.13, far: 3.0 },
      { name: "Fins", at: [-1.55, 1.12, 0.4], yaw: -0.42, pitch: 0.12, far: 1.2 },
    ],
    parts: [["Finned tubes", [-1.2, 1.26, 0.45]], ["Fan ring", [-1.8, 0.05, 0.2]], ["Toothed belt", [0.55, -0.1, 0.2]], ["Motor", [1.0, -0.72, 0.2]], ["Header", [2.24, 1.3, 0.4]]],
    solved: "Lift and drag on ten sections of every blade push the air through a 3D flow of 60,800 cells. Smoke shows where it goes",
  },
  {
    id: "sulfur",
    tag: "V-301",
    name: "Sulfur stockpile",
    heading: "Every lump finds its own place",
    says: "This is where the sulfur ends up: out of the fuel, out of the air, and sold to make fertilizer. Each lump rides the belt, falls, spins, knocks into its neighbours and rolls until friction stops it. That is why the heap keeps its slope.",
    load: { label: "Sulfur the plant recovers", low: "A trickle", high: "Nearly all", at: 0.75 },
    reads: [["Belt", "m/s"], ["Heap", "m high"], ["Lumps in motion", ""], ["In the heap", "tonnes"]],
    pace: "Real time",
    views: [
      { name: "Whole machine", at: [-0.9, 2.35, 0], yaw: 0.3, pitch: 0.1, far: 21 },
      { name: "Belt head", at: [0.1, 5.3, 0], yaw: 0.62, pitch: 0.16, far: 5.2 },
      { name: "Heap", at: [1.4, 2.2, 1.6], yaw: 0.36, pitch: 0.2, far: 8.2 },
    ],
    parts: [["Head pulley", [0, 6.0, 0.4]], ["Troughed belt", [-4.6, 5.0, 0.3]], ["Loose lumps", [1.4, 3.6, 1.0]]],
    solved: "Contact, friction and spin for up to 460 lumps in motion, against the 9,700 that already lie there",
  },
  {
    id: "crude",
    tag: "C-101",
    name: "Crude tower",
    heading: "Forty-two trays sort a crude oil by boiling point",
    says: `Every barrel starts here. Crude at ${Math.round(tower.feed.kelvin - 273.15)} °C flashes in near the foot. Its vapor climbs from tray to tray through a layer of froth and leaves its heaviest part behind on each, so gasoline comes off the top, kerosene and diesel from the sides, and what never boiled from the bottom. A refinery that runs ${Math.round((tower.feed.flow * 86.4) / 100) / 10} thousand tonnes a day has published what its thermometers read. FORL’s own temperatures are ${Math.round(missed)} °C from those ${gauges.length} readings on average, and nothing in the model was fitted to them.`,
    load: { label: "The tray you look at", low: "Top", high: "Bottom", at: 0.3 },
    reads: [["Tray", ""], ["FORL", "°C"], ["Refinery", "°C"], ["Vapor up", "t/h"], ["Oil down", "t/h"]],
    pace: `Oil and vapor at real speed. Violet ${Math.min(...trayCelsius)} °C, cream ${Math.max(...trayCelsius)} °C`,
    slim: 0.9,
    views: [
      { name: "Whole tower", at: [-1.2, 21.4, 0], yaw: 0.12, pitch: 0.03, far: 92 },
      { name: "One tray", at: [-1.55, 0, 0], yaw: 0.16, pitch: 0.1, far: 4.4, rides: true },
      { name: "Across the tower", at: [0, 0, 0], yaw: -0.08, pitch: 0.09, far: 15, rides: true },
      { name: "Side strippers", at: [SIDE_X - 1.2, (SIDES[0]!.top + SIDES.at(-1)!.foot) / 2, 0], yaw: -0.2, pitch: 0.05, far: 42 },
    ],
    parts: [
      ["Gasoline and gas", [-(R + 1.9), 36.5, -3.4]],
      ["Kerosene", [SIDE_X + SIDE_R, SIDES[0]!.foot + 0.6, 0]],
      ["Light diesel", [Number((R * 0.8).toFixed(2)), Number((deck(tower.products.find((p) => p.name === "light_diesel")!.tray!) - 0.3).toFixed(2)), -2.1]],
      ["Diesel", [SIDE_X + SIDE_R, SIDES[1]!.foot + 0.6, 0]],
      ["Gas oil", [SIDE_X + SIDE_R, SIDES[2]!.foot + 0.6, 0]],
      ["Hot crude", [-R, Number((deck(tower.feed.tray) + 1.5).toFixed(2)), 0]],
      ["Residue", [0, 7.2, 0]],
      ["Condensers", [-12.2, 12.4, -3]],
    ],
    solved: "Mass and heat balanced on every tray for 41 slices of the crude, with published vapor pressures and heats. Froth and downcomers follow from those flows",
  },
  {
    id: "exchanger",
    tag: "E-105",
    name: "Crude preheater",
    heading: `${(dirty.thick * 1e3).toFixed(0)} millimeters of crust keep back ${percent(1 - dirty.heat / dirty.clean)}% of the heat`,
    says: `Residue from the crude tower warms fresh crude on its way in, and whatever it gives, the furnace needn’t burn fuel for. But where crude touches hot metal it leaves a crust. This is a real refinery’s exchanger, ${CLOG.shells} shells with ${CLOG.tubes} tubes in each, over the ${dirty.day} days after a cleaning. FORL works out how the crust grows and how warm the crude still gets. On average its crude is ${strayed.toFixed(0)} °C off the refinery’s own thermometer.`,
    load: { label: "Days since it was cleaned", low: "Clean", high: `${dirty.day} days`, at: 0.5 },
    reads: [["Crust", "mm"], ["Heat passed on", "MW"], ["Without the crust", "MW"], ["Crude leaves, FORL", "°C"], ["Refinery", "°C"]],
    pace: "Crude and residue slowed 10 times",
    slim: 1.42,
    views: [
      { name: "Both shells", at: [1.75, 2.55, 0], yaw: -0.44, pitch: 0.1, far: 11.8 },
      { name: "Inside the tubes", at: [baffle(3) + 0.035, HIGH + SAWN[15]!, 0], yaw: 0.3, pitch: 0.14, far: 0.14 },
      { name: "Tube ends", at: [0, LOW + 0.03, 0.02], yaw: -1.24, pitch: 0.05, far: 0.95 },
      { name: "Baffles", at: [baffle(3), HIGH, 0], yaw: 0.2, pitch: 0.08, far: 2.9 },
      { name: "Turning round", at: [LONG - 0.02, HIGH, 0], yaw: 0.34, pitch: 0.08, far: 3 },
    ],
    parts: [
      ["Hot residue in", [ENDS[1], HIGH + 1.05, 0]],
      ["Warm crude out", [MOUTH, HIGH + 1.05, 0]],
      ["Baffle", [baffle(2), HIGH - EDGE, 0]],
      ["Crude turns round", [DISH.x + 0.08, HIGH - 0.42, 0]],
      [`${CLOG.tubes} tubes`, [1.5, LOW + 0.2, 0.55]],
      ["Crude in", [MOUTH, LOW - 1.05, 0]],
      ["Residue out", [ENDS[1], LOW - 1.05, 0]],
    ],
    solved: `Heat through film, crust and steel, day by day, with a published law for how crust grows on hot metal. Its speed was set on this exchanger’s run before`,
  },
  {
    id: "cracker",
    tag: "R-201",
    name: "Catalytic cracker",
    heading: "Heavy oil turns into gasoline in two seconds",
    says: `At the foot of this pipe, oil meets more than five times its weight of catalyst at ${heat(RUN.catalystKelvin)} °C. It is vapor at once, and the catalyst breaks its long molecules on the way up. ${RISER.height} meters higher, FORL finds ${percent(RUN.solved.gasoline)}% of it turned into gasoline at ${heat(RUN.solved.kelvin)} °C. The working plant whose run this is measured ${percent(RUN.measured.gasoline)}% and ${heat(RUN.measured.kelvin)} °C. Carbon stays behind on the grains. It burns off in the big vessel and heats the catalyst for its next round.`,
    load: { label: "How far the oil has come", low: "Meets the catalyst", high: "Top of the riser", at: 0.35 },
    reads: [["Oil and catalyst", "°C"], ["Gasoline", "% of the oil"], ["Vapor", "m/s"], ["Since it came in", "s"]],
    pace: `At real speed. Catalyst: red ${heat(RUN.solved.kelvin)} °C, cream ${heat(RUN.catalystKelvin)} °C. The more gasoline, the greener the riser`,
    slim: 1.0,
    views: [
      { name: "Whole unit", at: [-1.2, 22.6, 0], yaw: 0.14, pitch: 0.05, far: 92 },
      { name: "Up the riser", at: [0, 0, 0], yaw: 0.16, pitch: 0.08, far: 9, rides: true },
      { name: "Burning bed", at: [BED.x, 14.4, 0], yaw: 0.12, pitch: 0.12, far: 25 },
      { name: "Stripper", at: [PIPE.x - 0.4, 22.6, 0], yaw: 0.12, pitch: 0.1, far: 17 },
      { name: "Cyclones", at: [REACTOR.x, PIPE.top - 2.2, 0], yaw: -0.1, pitch: 0.08, far: 20 },
      { name: "Where the oil comes in", at: [PIPE.x - 0.6, FOOT, 0], yaw: 0.2, pitch: 0.12, far: 10 },
    ],
    parts: [
      ["Riser", [PIPE.x, 14.5, 0]],
      ["Oil", [PIPE.x + 1.4, FOOT - 0.9, -0.8]],
      ["Stripper", [PIPE.x + 1.2, 23.4, 0]],
      ["Cyclones", [PIPE.x + 1.2, PIPE.top - 5.2, 0]],
      ["Regenerator", [BED.x, 13.4, 0]],
      ["Hot catalyst", [Number(((HOT[0][0] + HOT[1][0]) / 2).toFixed(2)), Number(((HOT[0][1] + HOT[1][1]) / 2).toFixed(2)), 0]],
      ["Spent catalyst", [Number(((SPENT[0][0] + SPENT[1][0]) / 2).toFixed(2)), Number(((SPENT[0][1] + SPENT[1][1]) / 2).toFixed(2)), 0]],
      ["Vapor out", [REACTOR.x + 6, 33.5, -0.4]],
    ],
    solved: "Cracking, coke and heat from the riser’s foot to its top, with two constants set to four measured runs of the same plant. The way round follows from its flows",
  },
  {
    id: "gas",
    tag: "C-301 to 304",
    name: "Gas plant",
    heading: "Four towers save the best of the gas from the fire",
    says: `Splitting heavy oil makes ${Math.round(GAS.pipes.find((p) => p.name === "raw-gas")!.flow * 3.6)} tonnes of gas an hour, and much of it is worth far more than its heat. The absorber washes that part out with cold gasoline, the desorber boils out what is too light, and the stabilizer parts LPG from finished gasoline. So ${kept("propylene")}% of the propylene is saved for sale, while hydrogen and methane go on to fire the refinery’s furnaces.`,
    load: { label: "The stage you look at", low: "Reabsorber", high: "Stabilizer", at: 0.3 },
    reads: [["Tower", ""], ["Stage", ""], ["Temperature", "°C"], ["Vapor up", "t/h"], ["Oil down", "t/h"]],
    pace: `Oil and vapor at real speed. Violet ${Math.min(...stageCelsius)} °C, cream ${Math.max(...stageCelsius)} °C`,
    slim: 1.56,
    views: [
      { name: "Whole plant", at: [1.6, 10.6, -2], yaw: 0.16, pitch: 0.05, far: 52 },
      { name: "One stage", at: [-0.2, 0, 0], yaw: 0.16, pitch: 0.1, far: 4.2, rides: true },
      { name: "Across the tower", at: [0, 0, 0], yaw: -0.08, pitch: 0.09, far: 10, rides: true },
      { name: "Drum and kettles", at: [4.6, 3.2, -1], yaw: 0.2, pitch: 0.1, far: 27 },
    ],
    parts: [
      ["Reabsorber", [REABSORBER.x, 12.3, 0]],
      ["Absorber", [ABSORBER.x, 22, 0]],
      ["Drum", [DRUM.x, DRUM.y, 0]],
      ["Desorber", [DESORBER.x, 20.3, 0]],
      ["Stabilizer", [STABILIZER.x, 20.4, 0]],
      ["Kettle", [KETTLES[1]!.x, KETTLES[1]!.y, 0]],
      ["Condensers", [BAY.x, 11.6, BAY.z]],
    ],
    solved: `Mass and heat balanced on all ${STOPS.length} stages for every kind of molecule, with FrankenSim’s equation of state. Froth and downcomers follow from those flows`,
  },
  {
    id: "reformer",
    tag: "R-101 to 104",
    name: "Reforming reactors",
    heading: "Four beds, and each one chills the gas",
    says: `On a platinum catalyst, naphtha turns into high-octane aromatics and gives up hydrogen for the rest of the refinery. That takes so much heat that a furnace has to warm the gas again before every bed. In a working plant the first bed cooled the gas by ${Math.round(firstBed.measured)} °C, and the last, with ${(lastBed.catalyst / firstBed.catalyst).toFixed(0).replace("5", "five")} times the catalyst, by only ${Math.round(lastBed.measured)}. Follow the gas and hold FORL’s answer against that plant’s thermometers.`,
    load: { label: "How far the gas has come", low: "Into the first bed", high: "Out of the last", at: 0.05 },
    reads: [["Gas", "°C"], ["Aromatics in it", "%"], ["This bed cools it by", "°C"], ["The plant measured", "°C"]],
    pace: `Gas at real speed. Violet ${Math.min(...celsius)} °C, cream ${Math.max(...celsius)} °C`,
    slim: 1.3,
    views: [
      { name: "All four", at: [0, 9.9, 0], yaw: -0.1, pitch: 0.06, far: 41 },
      { name: "First bed", at: spot(0, 0, middle(0)), yaw: 0.06, pitch: 0.08, far: 13 },
      { name: "Last bed", at: spot(3, 0, middle(3) + 0.6), yaw: -0.05, pitch: 0.08, far: 19 },
    ],
    parts: [
      ["Catalyst", spot(0, (RINGS[0]!.inner + RINGS[0]!.outer) / 2, middle(0) + 1.4, OPEN[1])],
      ["Gas out", spot(1, RINGS[1]!.inner, middle(1) - 1.6)],
      ["Gas in", spot(2, RINGS[2]!.outer + CHANNEL / 2, middle(2) + 2.4, OPEN[1])],
      ["Fresh catalyst", spot(0, 0.42, levels(RINGS[0]!).hopper + 0.7)],
    ],
    solved: "Published reaction rates for each family of molecules in naphtha, followed through the plant’s own masses of catalyst. Three factors were set on this plant",
  },
  {
    id: "steam",
    tag: "F-301",
    name: "Steam reformer",
    heading: `${TUBES.count} tubes of catalyst hang in the fire and make hydrogen`,
    says: `Natural gas and steam go down through hot nickel and come out as hydrogen, which strips sulfur out of fuel elsewhere in the refinery. That takes heat all the way down, so the tubes hang between rows of flames. A furnace of this size was measured at Kutina in Croatia. When its tube walls were kept ${Math.round(hotter.wall - cooler.wall)} °C cooler, its gas left ${(hotter.measured - cooler.measured).toFixed(1)} °C cooler. FORL says ${(hotter.solved - cooler.solved).toFixed(1)} °C, with nothing fitted.`,
    load: { label: "Depth in the tube", low: "Top", high: `${TUBES.length} m`, at: 0.3 },
    reads: [["Gas", "°C"], ["Methane turned", "%"], ["Hydrogen, dry gas", "%"], ["Heat through the wall", "kW/m²"]],
    pace: "Flames at real speed. Gas between the rings slowed 10 times",
    slim: 1.3,
    views: [
      { name: "Whole furnace", at: [2.2, 9.6, -3], yaw: 0.24, pitch: 0.07, far: 47 },
      { name: "Inside one tube", at: [row(SHOWN), 0, 0], yaw: 0.12, pitch: 0.1, far: 0.62, rides: true },
      { name: "Tubes in the fire", at: [row(SHOWN), 0, 0], yaw: 0.16, pitch: 0.06, far: 7, rides: true },
      { name: "Burners", at: [lane(5), ROOF + 0.5, 0], yaw: 0.2, pitch: 0.12, far: 11 },
      { name: "Smoke tunnels", at: [lane(5), FLOOR + 0.9, 0], yaw: 0.18, pitch: 0.12, far: 10 },
    ],
    parts: [
      ["Gas and steam in", [row(2), HEADER.y, 0]],
      ["Burners", [lane(7), ROOF + 0.55, 0]],
      ["Tubes", [row(7), FLOOR + 5.2, 0]],
      ["Smoke tunnels", [lane(3), FLOOR + 1, 0]],
      ["Hydrogen out", [row(6), MANIFOLD.y, 0]],
      ["Steam from spare heat", [(AFTER.x[0] + AFTER.x[1]) / 2, 9.5, AFTER.z[1]]],
      ["Stack", [STACK.x, 17, STACK.z]],
    ],
    solved: `Published reaction rates, and heat through wall and catalyst, from the top of a tube to its foot. The rings were poured in one by one. The plant’s gas leaves at ${heat(TUBES.measured.kelvin)} °C, FORL’s at ${heat(TUBES.solved.kelvin)} °C`,
  },
  {
    id: "turbine",
    tag: "T-601",
    name: "Steam turbine",
    heading: `On its way to the heaters, the refinery’s steam makes ${Math.round(SET.hours.reduce((sum, h) => sum + h.power, 0) / SET.hours.length / 1e6)} megawatts`,
    says: `Boilers raise steam at ${(SET.live.pascal / 1e5).toFixed(1)} bar, and most of the refinery’s heaters need far less. So the steam first turns ${ROWS.length} wheels on one shaft. Part of it leaves half way through two taps to heat towers, and the rest runs on until it is wet at ${heat(LAST_STEAM.kelvin)} °C. By then a kilogram takes up ${Math.round(LAST_STEAM.volume / SET.live.volume / 10) * 10} times the room, so the blades grow from ${Math.round((ROWS[0]!.tip - ROWS[0]!.foot) * 100)} to ${Math.round((LAST.tip - LAST.foot) * 100)} centimeters. Go through FORL’s day and watch how much steam the heaters leave for power.`,
    load: { label: "Hour of the day", low: "0:00", high: "23:00", at: 0.7 },
    reads: [["Hour", ""], ["Power", "MW"], ["Live steam", "t/h"], ["To the heaters", "t/h"], ["To the condenser", "t/h"]],
    pace: `Blades and steam slowed 500 times. Orange ${heat(SET.live.kelvin)} °C, blue ${heat(LAST_STEAM.kelvin)} °C, white where drops form`,
    slim: 1.42,
    views: [
      { name: "Whole machine", at: [-0.45, -0.1, 0], yaw: -0.36, pitch: 0.2, far: 10.6 },
      { name: "First wheels", at: [ROWS[1]!.wheel[0], 0.4, 0], yaw: -0.3, pitch: 0.24, far: 1.5 },
      { name: "Last wheels", at: [LAST.nozzle[0], 0.62, 0], yaw: -0.3, pitch: 0.16, far: 3.6 },
      { name: "Valves", at: [VALVES.x, VALVES.y + 0.02, -0.2], yaw: -0.24, pitch: 0.12, far: 2.7 },
      { name: "Front bearing", at: [-3.02, 0.02, 0], yaw: -0.3, pitch: 0.42, far: 2.1 },
    ],
    parts: [
      ["Live steam", [VALVES.x, VALVES.y + 0.24, 0]],
      ["High to middle main", [ROWS[3]!.wheel[0], 0.56, 0]],
      ["Middle to low main", [ROWS[9]!.wheel[0], 0.62, 0]],
      ["Low main to condenser", [ROWS[16]!.wheel[0], 0.9, 0]],
      ["First tap", [Number(PIPES.taps[0]!.x.toFixed(2)), -1.02, 0]],
      ["Second tap", [Number(PIPES.taps[1]!.x.toFixed(2)), -1.12, 0]],
      ["To the condenser", [CONE[0], 0.75, 0]],
      ["To the generator", [-3.86, 0.17, 0]],
    ],
    solved: "Power by a published law for each part’s steam, and the steam from wheel to wheel by FrankenSim’s steam tables. The blades are as long and as bent as that steam asks for",
  },
];

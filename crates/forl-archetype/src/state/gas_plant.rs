//! What a gas plant holds inside, in the rows of `crude_state.rs` (RC-33.68): every stage of its four towers, and each stream between them.
//!
//! - **Stages count from the top.** The stabilizer's first one is its condenser. Its last one and the desorber's are the reboilers.
//! - **`heat_content`, `liquid_enthalpy` and `vapor_enthalpy`** are J above the same molecules as ideal gases at 25 °C: the zero of the equation of state.
//!   The oils of the two crude towers have another zero.
//! - **The drum's `heat`** is what the drum's streams ask for: the compressor's work, its coolers and the drum in one number. The raw gas comes to it as the
//!   refinery knows it, a gas of 38 °C.
//! - **The fractionator** is the cracker's. Nobody calculates it: it stands for whatever takes the gasoline out of the wash oil again. What it hands back
//!   goes to the drum like the raw gas, and its `heat` closes its balance.

use super::STEP_S;
use super::rows::{JOINTS, Origin, Rows};
use super::site::{self, Whole, refinery::joints};
use forl_flowsheet::gas_plant::kernel::GasPlantRun;
use forl_flowsheet::network::ComponentIx;
use forl_flowsheet::network::hydrocarbons::{Hydrocarbons, Side};
use forl_flowsheet::staged::Settled;
use forl_thermo_bridge::records::GAS_CONSTANT;

pub const PLANT: Origin<'static> = (Some(1), "model:forl_flowsheet::gas_plant");
const TOWERS: [&str; 4] = ["absorber", "reabsorber", "desorber", "stabilizer"];
pub const PRESSURES: [Origin<'static>; 4] = [
    (None, "figure:gas-plant/sun-2023/absorber_pressure"),
    (None, "figure:gas-plant/sun-2023/reabsorber_pressure"),
    (None, "figure:gas-plant/sun-2023/desorber_pressure"),
    (None, "figure:gas-plant/sun-2023/stabilizer_pressure"),
];
const DRUM: [Origin<'static>; 2] = [
    (
        Some(0),
        "invented:40 °C, as in the stamped forecast of RC-33.67",
    ),
    (
        Some(0),
        "invented:the absorber's pressure, as in the stamped forecast of RC-33.67",
    ),
];
const SIDE_COOLED: Origin<'static> = (
    Some(0),
    "invented:the temperature of the gasoline that comes back",
);
pub const COOL: [Origin<'static>; 3] = [
    (None, "figure:gas-plant/sun-2023/naphtha_temperature"),
    (None, "figure:gas-plant/sun-2023/stabilized_gasoline_cooled"),
    (None, "figure:gas-plant/sun-2023/lean_oil_temperature"),
];

/// Everything but the stages and the side coolers.
const PLACES: [&str; 5] = [
    "drum",
    "fractionator",
    "cooler.raw-gasoline",
    "cooler.stabilizer-feed",
    "cooler.gasoline",
];

/// A stream between two places of the plant. Moles and joules of an hour.
struct Flow {
    name: String,
    ends: [String; 2],
    moles: Vec<f64>,
    joules: f64,
    side: Side,
    kelvin: (f64, Origin<'static>),
    pascal: Option<(f64, Origin<'static>)>,
}

/// How many stages each tower has, for the header.
pub fn columns() -> [(String, usize); 4] {
    let duty = site::gas_plant::duty();
    let stages = [
        duty.absorber.stages,
        duty.wash.stages,
        duty.desorber.stages,
        duty.stabilizer.stages,
    ];
    std::array::from_fn(|i| (at(TOWERS[i]), stages[i]))
}

fn at(place: impl std::fmt::Display) -> String {
    format!("GASPLANT/{place}")
}

/// Only the reabsorber knows the wash oil's cuts, which are the last substances. Everywhere else there are none of them.
fn wide(oils: &Hydrocarbons, moles: &[f64]) -> Vec<f64> {
    let mut all = moles.to_vec();
    all.resize(oils.kg_mol().len(), 0.0);
    all
}

/// J in these moles of one phase.
fn joules(oils: &Hydrocarbons, [kelvin, pascal]: [f64; 2], moles: &[f64], side: Side) -> f64 {
    let all: f64 = moles.iter().sum();
    if all == 0.0 {
        return 0.0;
    }
    all * oils.phase(kelvin, pascal, moles, side).unwrap().j_mol
}

fn weigh(oils: &Hydrocarbons, moles: &[f64]) -> f64 {
    let each = moles.iter().zip(oils.kg_mol());
    each.map(|(n, kg)| n * kg).sum()
}

/// Writes all rows of the plant's inside, and says from where to where each stream runs.
pub fn write(
    rows: &mut Rows<'_>,
    whole: &Whole<'_>,
    done: &GasPlantRun,
) -> Vec<(String, [String; 2])> {
    let kernel = whole.front.gas_plant.inner();
    let (duty, oils) = (kernel.duty(), kernel.oils());
    let settled = [
        &done.run.absorber,
        &done.washed,
        &done.run.desorber,
        &done.run.stabilizer,
    ];
    let pascals = [
        duty.absorber.pascal,
        duty.wash.pascal,
        duty.desorber.pascal,
        duty.stabilizer.pascal,
    ];
    for (i, tower) in settled.into_iter().enumerate() {
        stages(rows, oils, TOWERS[i], tower, (pascals[i], PRESSURES[i]));
    }
    let (drum, meets) = (&done.run.drum, done.run.drum_mol_s.iter().sum::<f64>());
    let place = at("drum");
    rows.row(&place, "temperature", drum.kelvin, "K", DRUM[0]);
    rows.row(&place, "pressure", duty.drum_pa, "Pa", DRUM[1]);
    let phases = [
        ("gas_amount", drum.vapor),
        ("liquid_amount", 1.0 - drum.vapor),
    ];
    for (quantity, part) in phases {
        rows.row(&place, quantity, part * meets, "mol", PLANT);
    }

    // What the towers' stages do not say: the heat of everything between them.
    let flows = flows(whole, done, pascals);
    let sides = (1..=duty.absorber.coolers.len()).map(|n| format!("cooler.side.{n}"));
    for place in PLACES.map(str::to_owned).into_iter().chain(sides) {
        let place = at(place);
        let through = |end: usize| -> f64 {
            let here = flows.iter().filter(|flow| flow.ends[end] == place);
            here.map(|flow| flow.joules).sum()
        };
        rows.row(&place, "heat", through(0) - through(1), "J", PLANT);
    }
    for flow in &flows {
        written(rows, oils, flow);
    }
    flows.into_iter().map(|f| (f.name, f.ends)).collect()
}

/// Every stage of a tower: what falls and rises from it, and the heat that it gets from outside.
fn stages(
    rows: &mut Rows<'_>,
    oils: &Hydrocarbons,
    name: &str,
    tower: &Settled,
    (pascal, of): (f64, Origin<'static>),
) {
    let ideal_m3_pa = |mol: f64, kelvin: f64| mol * GAS_CONSTANT * kelvin;
    for (i, &kelvin) in tower.kelvin.iter().enumerate() {
        let place = at(format!("{name}.{}", i + 1));
        rows.row(&place, "temperature", kelvin, "K", PLANT);
        rows.row(&place, "pressure", pascal, "Pa", of);
        for (what, side, moles, density) in [
            ("liquid", Side::Liquid, &tower.liquid[i], "liquid_density"),
            ("vapor", Side::Vapor, &tower.vapor[i], "vapor_density"),
        ] {
            let moles = wide(oils, moles);
            let (all, kilograms): (f64, f64) = (moles.iter().sum(), weigh(oils, &moles));
            let found = (all > 0.0).then(|| oils.phase(kelvin, pascal, &moles, side).unwrap());
            let flow = kilograms / STEP_S as f64;
            rows.row(&place, &format!("{what}_flow"), flow, "kg/s", PLANT);
            let holds = found.as_ref().map_or(0.0, |phase| all * phase.j_mol);
            rows.row(&place, &format!("{what}_enthalpy"), holds, "J", PLANT);
            let dense = found.as_ref().map(|phase| {
                kilograms * pascal / (phase.compressibility * ideal_m3_pa(all, kelvin))
            });
            rows.known(&place, density, dense, "kg/m3", PLANT);
            if side == Side::Vapor {
                rows.row(&place, "gas_amount", all, "mol", PLANT);
                let part = found.map(|phase| phase.compressibility);
                rows.known(&place, "compressibility", part, "1", PLANT);
            }
        }
        // The others need none, up to what the solver leaves.
        let last = i + 1 == tower.kelvin.len();
        if (i == 0 && name == "stabilizer") || (last && matches!(name, "stabilizer" | "desorber")) {
            rows.row(&place, "heat", tower.given_w[i], "J", PLANT);
        }
    }
}

fn flows(
    whole: &Whole<'_>,
    done: &GasPlantRun,
    [absorber, reabsorber, desorber, stabilizer]: [f64; 4],
) -> Vec<Flow> {
    let kernel = whole.front.gas_plant.inner();
    let (duty, oils, run) = (kernel.duty(), kernel.oils(), &done.run);
    let many = run.gas.len();
    let wide = |moles: &[f64]| wide(oils, moles);
    let part = |shares: &[f64], all: f64| -> Vec<f64> {
        wide(&shares.iter().map(|x| x * all).collect::<Vec<_>>())
    };
    let came = whole.inlets("GASPLANT");
    let came = came.iter().map(|s| kernel.moles(&s.inventory).unwrap());
    let [cracked, coked, gasoline, cycle]: [Vec<f64>; 4] =
        came.collect::<Vec<_>>().try_into().unwrap();
    let raw = cracked.iter().zip(&coked).map(|(a, b)| a + b).collect();
    let last = |name: &str, tower: &Settled| format!("{name}.{}", tower.kelvin.len());
    let ends = |tower: &Settled| [0, tower.kelvin.len() - 1].map(|i| (tower.kelvin[i], PLANT));
    let printed = |i: usize, pascal: f64| Some((pascal, PRESSURES[i]));
    let [at_a, at_r] = [printed(0, absorber), printed(1, reabsorber)];
    let [at_d, at_s] = [printed(2, desorber), printed(3, stabilizer)];

    let mut all: Vec<Flow> = Vec::new();
    // Without a pressure it is as the refinery's books have it: a gas as an ideal one, a liquid at 1 bar.
    let mut runs = |name: &str,
                    ends: [&str; 2],
                    moles: Vec<f64>,
                    side: Side,
                    kelvin: (f64, Origin<'static>),
                    pascal: Option<(f64, Origin<'static>)>| {
        let joules = match (pascal, side) {
            (None, Side::Vapor) => {
                moles.iter().sum::<f64>() * oils.ideal_j_mol(kelvin.0, &moles).unwrap()
            }
            (known, _) => {
                let pascal = known.map_or(1e5, |known| known.0);
                joules(oils, [kelvin.0, pascal], &moles, side)
            }
        };
        all.push(Flow {
            name: at(name),
            ends: ends.map(|end| if end == "-" { end.to_owned() } else { at(end) }),
            moles,
            joules,
            side,
            kelvin,
            pascal,
        });
    };
    use Side::{Liquid, Vapor};
    let cold = (joints::COOLED_K, JOINTS);

    // What meets in the drum, and the two phases that it parts them into.
    runs("raw-gas", ["-", "drum"], raw, Vapor, cold, None);
    let taken = wide(&done.washed.bottoms()[..many]);
    let back = ["fractionator", "drum"];
    runs("given-back", back, taken, Vapor, cold, None);
    let (tower, [top, bottom]) = (&run.absorber, ends(&run.absorber));
    let falls = wide(tower.bottoms());
    let to = [&last("absorber", tower), "drum"];
    runs("absorbed", to, falls, Liquid, bottom, at_a);
    let (off, over) = (ends(&run.desorber), wide(&run.desorber.vapor[0]));
    runs(
        "desorbed",
        ["desorber.1", "drum"],
        over,
        Vapor,
        off[0],
        at_d,
    );
    let (drum, meets) = (&run.drum, run.drum_mol_s.iter().sum::<f64>());
    let (kelvin, pascal) = ((drum.kelvin, DRUM[0]), Some((duty.drum_pa, DRUM[1])));
    let gas = part(&drum.vapor_shares, drum.vapor * meets);
    let to = ["drum", &last("absorber", tower)];
    runs("drum-gas", to, gas, Vapor, kelvin, pascal);
    let falls = part(&drum.liquid_shares, (1.0 - drum.vapor) * meets);
    runs(
        "drum-liquid",
        ["drum", "desorber.1"],
        falls,
        Liquid,
        kelvin,
        pascal,
    );

    // Around the absorber. A side cooler takes all that falls from its stage and lets it go on the next one.
    let cooler = "cooler.raw-gasoline";
    runs(
        "raw-gasoline",
        ["-", cooler],
        gasoline.clone(),
        Liquid,
        cold,
        None,
    );
    let to = [
        cooler,
        &format!("absorber.{}", duty.absorber.gasoline_stage),
    ];
    let kelvin = (duty.gasoline_k, COOL[0]);
    runs("raw-gasoline.cooled", to, gasoline, Liquid, kelvin, at_a);
    for (i, (stage, cooled_k)) in duty.absorber.coolers.iter().enumerate() {
        let falls = wide(&tower.liquid[stage - 1]);
        let hot = (tower.kelvin[stage - 1], PLANT);
        let name = format!("side.{}", i + 1);
        let cooler = format!("cooler.{name}");
        let [from, to] = [*stage, stage + 1].map(|n| format!("absorber.{n}"));
        runs(&name, [&from, &cooler], falls.clone(), Liquid, hot, at_a);
        let name = format!("{name}.cooled");
        let kelvin = (*cooled_k, SIDE_COOLED);
        runs(&name, [&cooler, &to], falls, Liquid, kelvin, at_a);
    }
    let to = ["absorber.1", &last("reabsorber", &done.washed)];
    runs("lean-gas", to, wide(&run.gas), Vapor, top, at_a);

    // Around the desorber and the stabilizer.
    let falls = wide(run.desorber.bottoms());
    let cooler = "cooler.stabilizer-feed";
    let from = [&last("desorber", &run.desorber), cooler];
    runs("stripped", from, falls.clone(), Liquid, off[1], at_d);
    let to = [
        cooler,
        &format!("stabilizer.{}", duty.stabilizer.feed_stage),
    ];
    runs(
        "stripped.cooled",
        to,
        falls,
        Liquid,
        (run.feed_k, PLANT),
        at_s,
    );
    let (tower, [top, bottom]) = (&run.stabilizer, ends(&run.stabilizer));
    runs(
        "lpg",
        ["stabilizer.1", "-"],
        wide(&run.lpg),
        Liquid,
        top,
        at_s,
    );
    let (falls, cooler) = (wide(tower.bottoms()), "cooler.gasoline");
    let from = [&last("stabilizer", tower), cooler];
    runs("finished", from, falls, Liquid, bottom, at_s);
    let kelvin = (duty.absorber.returns_k, COOL[1]);
    runs(
        "gasoline",
        [cooler, "-"],
        wide(&run.gasoline),
        Liquid,
        kelvin,
        at_s,
    );
    let returns = wide(&run.returns_mol_s);
    runs(
        "returned",
        [cooler, "absorber.1"],
        returns,
        Liquid,
        kelvin,
        at_a,
    );

    // Around the reabsorber.
    let (tower, [top, bottom]) = (&done.washed, ends(&done.washed));
    let dry = tower.vapor[0].clone();
    let up = |(i, n): (usize, &f64)| if i < many { 0.0 } else { n - dry[i] };
    let left = cycle.iter().enumerate().map(up).collect();
    runs(
        "cycle-oils",
        ["-", "fractionator"],
        cycle,
        Liquid,
        cold,
        None,
    );
    let kelvin = (duty.wash.oil_k, COOL[2]);
    let to = ["fractionator", "reabsorber.1"];
    runs("wash-oil", to, done.oil_mol.clone(), Liquid, kelvin, at_r);
    let from = [&last("reabsorber", tower), "fractionator"];
    runs(
        "rich-oil",
        from,
        tower.bottoms().to_vec(),
        Liquid,
        bottom,
        at_r,
    );
    let out = ["fractionator", "-"];
    runs("cycle-oils.cooled", out, left, Liquid, cold, at_r);
    runs("dry-gas", ["reabsorber.1", "-"], dry, Vapor, top, at_r);
    all
}

/// A stream's rows: its weight, its state, and what it holds in the refinery's own components.
fn written(rows: &mut Rows<'_>, oils: &Hydrocarbons, flow: &Flow) {
    let name = &flow.name;
    let mass = weigh(oils, &flow.moles) / STEP_S as f64;
    rows.row(name, "mass_flow", mass, "kg/s", PLANT);
    let gas = if flow.side == Side::Vapor { 1.0 } else { 0.0 };
    rows.row(name, "gas_share", gas, "kg/kg", PLANT);
    rows.row(name, "temperature", flow.kelvin.0, "K", flow.kelvin.1);
    let (pascal, of) = flow.pascal.map_or((None, PLANT), |(p, of)| (Some(p), of));
    rows.known(name, "pressure", pascal, "Pa", of);
    rows.row(name, "heat_content", flow.joules, "J", PLANT);
    let gases = site::gas_plant::gases();
    for ((ix, _), moles) in gases.iter().zip(&flow.moles) {
        let quantity = format!("amount.{}", rows.parts.molecule(*ix));
        rows.row(name, &quantity, moles, "mol", PLANT);
    }
    let mut first = gases.len();
    for (ix, cuts, _) in site::gas_plant::oils().unwrap() {
        let here = first..first + cuts.len();
        let kilograms: f64 = here.clone().map(|i| flow.moles[i] * oils.kg_mol()[i]).sum();
        let quantity = format!("oil_mass.{}", oil_name(rows, ix));
        rows.row(name, &quantity, kilograms, "kg", PLANT);
        first = here.end;
    }
}

fn oil_name(rows: &Rows<'_>, ix: ComponentIx) -> String {
    let found = rows.parts.oils.iter().find(|part| part.ix == ix);
    found.unwrap().name.clone()
}

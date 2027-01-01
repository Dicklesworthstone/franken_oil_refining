//! What becomes of the refinery's own gas, in the rows of `crude_state.rs` (RC-33.70): the wash, the burners, every fire, the boilers and the steam.
//!
//! - **Every fire is a unit of its own** with gas, air and flue gas: `TOWERFIRE` burns what `TOWER/heater` needs. The unit's `heat` is what the refinery's
//!   books find, less than nothing because a fire gives heat. The rows of `TOWER/heater` say where that heat goes.
//! - **`fuel_warmth`** is what the gas and the vapor of oils in it bring above 300 K. It is in the books, and in neither `heat` nor `gross_heat`.
//! - **`fuel_share`** is a fire's part of the gas. The boilers take what the eleven heaters and the sulfur plant's burner leave.
//! - **`GASABSORBER` and `GASREGENERATOR`** have the rows of `ABSORBER` and `REGENERATOR`.
//! - **`OILVAPOR`** is no vessel. The wash knows molecules only, so the vapor of gasoline and cycle oil goes around it.
//! - **`STEAM/from.…` and `STEAM/to.…`** are kg of steam in one step. The steam is counted and not piped: no stream carries it. `STEAM` is the high main,
//!   `STEAM/middle` and `STEAM/low` are the other two, and `main_pressure` says which of them a unit takes its steam from. `left_over` goes to the condenser.
//! - **`superheat`** is what steam takes from its main's temperature to the one at which its unit is fed. `TOWER/steam-coil` in the crude heater gives it to
//!   the steam of both towers and of the cracker, `FURNACE/feed-coil` to that of the hydrogen plant together with its natural gas (RC-33.89).
//! - **`WARMTH/diesel-to-STABILIZER-feed`** and its like are exchangers in which a hot product warms what goes into a unit. Where the product cannot give
//!   enough, steam does: `STEAM/to.STABILIZER-feed`. It is 0 in an hour that needs none.
//! - **`DEAERATOR`** mixes the water that comes back with make-up and boils it with steam from the low main, so that its pump hands it on as warm as the boilers
//!   want it. `STEAM left_over` is what goes on to the condenser, less that steam.
//! - **`TURBINE/part.1`** stands between the high main and the middle one, `.2` between that and the low one, `.3` before the condenser. `steam` goes through
//!   and gives `power`, `steam_around` goes through a valve beside it, because no more than `greatest_steam` fits. `ideal_power` is what `steam` would give without friction.
//! - **`TURBINE/condenser`** has the pressure at which its tubes take what the steam brings. `TURBINE/condenser-water` is its share of the cooling water,
//!   and `speed` is that in the tubes.
//! - **`CRACKER/heater`** warms the gas oils from where the preheat train leaves them. `CRACKER/preheater` counts from 38 °C, as the books do.

use super::rows::{Circuit, JOINTS, Origin, Phases, Rows, feed_name};
use super::site::condensing::{self, Condensed};
use super::site::deaerator::MAKE_UP_K;
use super::site::own_gas::HOUR_S;
use super::site::own_gas::{self, FIRES, GASES, LINKS, OwnGas, PRODUCTS};
use super::site::sulfur::{self, Plant};
use super::site::tail_gas;
use super::site::warmth::{EXCHANGERS, TAKERS};
use super::site::{Whole, refinery};
use forl_flowsheet::gas_plant::kernel::GasPlantRun;
use forl_flowsheet::hydrogen_plant::STACK_PA;
use forl_flowsheet::own_gas::{FEED_WATER_K, STEAM_K, STEAM_PA};
use forl_flowsheet::steam_turbine::{BEHIND_PA, Fall};
use forl_thermo_bridge::sulfur::GASES as GASES_OF_SULFUR;
use refinery::{amine_system, id};

const OWN: Origin<'static> = (Some(1), "model:forl_flowsheet::own_gas");
const FIRED: &str = "model:forl_flowsheet::own_gas";
const CLAUS: Origin<'static> = (Some(2), "model:forl_thermo_bridge::sulfur");
const CHOSEN: Origin<'static> = (Some(0), "invented:the sulfur plant's beds and condensers");
const TAILED: Origin<'static> = (Some(1), "model:forl_archetype::site::tail_gas");
const SIZED: Origin<'static> = (Some(0), "invented:the unit behind the sulfur plant");
const TURNED: Origin<'static> = (Some(1), "model:forl_flowsheet::steam_turbine");
const BEHIND: [Origin<'static>; 3] = [
    (None, "figure:steam/taranto/middle_pressure"),
    (None, "figure:steam/taranto/low_pressure"),
    CONDENSED,
];
/// No better than the steam that the turbine gives it.
pub const CONDENSED: Origin<'static> = (Some(1), "model:forl_flowsheet::condenser");
const WARMED: Origin<'static> = (
    Some(1),
    "model:crates/forl-flowsheet/examples/warmth/mod.rs",
);
const COILS: Origin<'static> = (Some(1), "model:crates/forl-flowsheet/examples/coils/mod.rs");
const WATER: Origin<'static> = (
    Some(1),
    "model:crates/forl-flowsheet/examples/deaerator/mod.rs",
);
const COLD: Origin<'static> = (Some(0), "invented:15 °C");
const WASHED: [Origin<'static>; 2] = [
    (Some(1), "model:forl_unitops::amine::contactor"),
    (Some(1), "model:forl_unitops::amine::stripper"),
];
const ATMOSPHERE: Origin<'static> = (Some(0), "invented:one atmosphere");
const OUTDOORS: Origin<'static> = (Some(0), "invented:20 °C");
const PLANT: Origin<'static> = (None, "figure:gas-plant/sun-2023/reabsorber_pressure");
const TRECATE: [Origin<'static>; 3] = [
    (None, "figure:cracker/trecate/steam_pressure"),
    (None, "figure:cracker/trecate/steam_temperature"),
    (
        None,
        "figure:cogeneration/trecate-frost/feed_water_temperature",
    ),
];

/// The units in the order in which the file names them, their level in `docs/twin.md` and what computes them.
pub fn units() -> Vec<(&'static str, Origin<'static>)> {
    let wash = [
        ("OILVAPOR", JOINTS),
        ("GASABSORBER", WASHED[0]),
        ("GASREGENERATOR", WASHED[1]),
        ("FUELGAS", JOINTS),
        ("BURNERS", JOINTS),
    ];
    let fires = FIRES.iter().map(|fire| match fire.0 {
        sulfur::UNIT => (fire.0, CLAUS),
        name => (name, (Some(1), FIRED)),
    });
    wash.into_iter().chain(fires).collect()
}

fn air(unit: &str) -> String {
    feed_name(&format!("{unit} air"))
}

/// Where a gas of the refinery goes that no other unit takes.
pub fn burnt(from: &str, index: usize) -> Option<&'static str> {
    let mut gases = GASES.iter();
    gases.find(|gas| gas.0 == (from, index)).map(|gas| gas.2.0)
}

/// Every stream here and its two ends, for the header.
pub fn connects() -> Vec<(String, &'static str, &'static str)> {
    let mut all: Vec<_> = FIRES.iter().map(|f| (air(f.0), "-", f.0)).collect();
    for (from, index, to) in outlets() {
        all.push((format!("{from}.{index}"), from, to));
    }
    all
}

fn outlets() -> Vec<(&'static str, usize, &'static str)> {
    let links = LINKS.iter().map(|link| (link.0, link.1, link.2));
    let products = PRODUCTS.iter().map(|p| (p.1, p.2, "-"));
    let mut all: Vec<_> = links.chain(products).collect();
    let units = units();
    all.sort_by_key(|outlet| (units.iter().position(|unit| unit.0 == outlet.0), outlet.1));
    all
}

pub fn write(rows: &mut Rows<'_>, whole: &Whole<'_>, dry: &GasPlantRun, own: &OwnGas) {
    let basis = rows.basis;
    let pascal = whole.front.gas_plant.inner().duty().wash.pascal;
    let (absorber, regenerator) = own_gas::circuit(basis, pascal).unwrap();
    let mut inlets = vec![own.outlet("OILVAPOR", 0).clone()];
    inlets.push(own.outlet("GASREGENERATOR", 0).clone());
    let washed = absorber.evaluate_with_report(&basis.layout, &inlets, &[]);
    let rich_k = washed.unwrap().absorption.rich_k;
    let dry_k = dry.washed.kelvin[0];
    let mixed_k = own_gas::mixed_k(basis, own, dry_k).unwrap();
    let top = Some((pascal, PLANT));
    let open = Some((STACK_PA, ATMOSPHERE));

    for (unit, stream) in own.comes() {
        let phases = Phases::KnownGas(forl_flowsheet::heaters::AIR_K);
        rows.stream(&air(unit), stream, phases, OUTDOORS, open, OWN);
    }
    let units = units();
    for (from, index, _) in outlets() {
        let of = units.iter().find(|unit| unit.0 == from).unwrap().1;
        let (phases, pressure) = match (from, index) {
            ("OILVAPOR", _) => (Phases::KnownGas(dry_k), top),
            ("GASABSORBER", 0) => (Phases::Gas, top),
            ("GASABSORBER", _) => (Phases::Known(rich_k), top),
            ("GASREGENERATOR", 0) => (Phases::Known(refinery::joints::LEAN_K), None),
            ("GASREGENERATOR", _) => (Phases::Gas, None),
            ("FUELGAS" | "BURNERS", _) => (Phases::KnownGas(mixed_k), None),
            (sulfur::UNIT, 1 | 2) => (Phases::Known(own.sulfur.kept[index - 1].kelvin), None),
            _ => {
                let fire = FIRES.iter().find(|fire| fire.0 == from).unwrap();
                (Phases::KnownGas(fire.2.kelvin), open)
            }
        };
        let stream = own.outlet(from, index);
        rows.stream(&format!("{from}.{index}"), stream, phases, of, pressure, of);
    }
    for (name, of) in &units {
        let mut parts = [&own.washed, &own.burnt].into_iter();
        let found = parts.find_map(|part| part.units.get(&id(name))).unwrap();
        rows.row(name, "heat", found.heat_into_unit_j, "J", *of);
        rows.row(name, "work", found.shaft_work_by_unit_j, "J", *of);
    }
    rows.amine(&Circuit {
        names: ["GASABSORBER", "GASREGENERATOR"],
        from: WASHED,
        pressure: (pascal, PLANT),
        absorber: &absorber,
        inlets: &inlets,
        regenerator: &regenerator,
    });
    let amine = amine_system().amine;
    let load = refinery::kmol(own.outlet("GASABSORBER", 1), refinery::H2S)
        / refinery::kmol(own.outlet("GASABSORBER", 1), amine);
    rows.row("GASABSORBER", "loading.H2S", load, "mol/mol", WASHED[0]);

    fires(rows, own);
    sulfur_plant(rows, &own.sulfur);
    rows.passes("HYDROTREATER/exchanger", &own.exchanged);
    steam(rows, own);
    closed(rows, own);
}

/// Who warms what nobody warmed before RC-33.89, and the boilers' water on its way back.
fn closed(rows: &mut Rows<'_>, own: &OwnGas) {
    for ([giver, taker], one) in EXCHANGERS.iter().zip(&own.warmth.passed) {
        let place = format!(
            "WARMTH/{}-to-{}",
            giver.replace('_', "-"),
            taker.replace('/', "-")
        );
        rows.row(&place, "heat_passed", one.heat_w * HOUR_S, "J", WARMED);
        for (quantity, kelvin) in [
            ("giver_in_temperature", one.hot_k[0]),
            ("giver_out_temperature", one.hot_k[1]),
            ("taker_in_temperature", one.cold_k[0]),
            ("taker_out_temperature", one.cold_k[1]),
            ("closest_approach", one.closest_k),
        ] {
            rows.row(&place, quantity, kelvin, "K", WARMED);
        }
    }
    let (before, furnace) = &own.coils;
    for (place, coil) in [
        ("TOWER/steam-coil", &before.coil),
        ("FURNACE/feed-coil", furnace),
    ] {
        rows.row(place, "heat_passed", coil.heat_w * HOUR_S, "J", COILS);
        for (quantity, kelvin) in [
            ("flue_gas_before", coil.gas_k[0]),
            ("flue_gas_behind", coil.gas_k[1]),
            ("temperature_before", coil.warmed_k[0]),
            ("temperature_warmed", coil.warmed_k[1]),
        ] {
            rows.row(place, quantity, kelvin, "K", COILS);
        }
    }
    let place = "TOWER/last-tubes";
    rows.row(place, "heat_passed", before.crude_w * HOUR_S, "J", COILS);
    for (quantity, kelvin) in [
        ("flue_gas_before", before.coil.gas_k[1]),
        ("flue_gas_behind", before.gas_k),
        ("temperature_before", before.crude_k[0]),
        ("temperature_warmed", before.crude_k[1]),
    ] {
        rows.row(place, quantity, kelvin, "K", COILS);
    }
    let deaerated = &own.steam.deaerated;
    let water = &deaerated.water;
    let place = "DEAERATOR";
    for (quantity, value, unit) in [
        ("temperature", deaerated.kelvin, "K"),
        ("steam", deaerated.steam_kg_s * HOUR_S, "kg"),
        ("mass_flow", water.feed_kg_s(), "kg/s"),
        ("condensate_of_the_reboilers", water.back_kg_s, "kg/s"),
        (
            "condensate_of_the_reboilers_heat",
            water.back_w * HOUR_S,
            "J",
        ),
        ("condensate_of_the_turbine", deaerated.turned_kg_s, "kg/s"),
        ("make_up", water.make_up_kg_s(), "kg/s"),
        ("let_out_by_the_boilers", water.let_out_kg_s, "kg/s"),
    ] {
        rows.row(place, quantity, value, unit, WATER);
    }
    rows.row(place, "make_up_temperature", MAKE_UP_K, "K", COLD);
}

/// The fires. Those of both towers and of the reformer have most of their rows where the file speaks of these units.
fn fires(rows: &mut Rows<'_>, own: &OwnGas) {
    let all: f64 = own.fired.iter().map(|one| one.gross_j).sum();
    let gas_kg = 1e3 * super::site::tonnes(rows.basis, own.mixed());
    for (i, ((unit, place, stack), one)) in FIRES.into_iter().zip(&own.fired).enumerate() {
        let written = ["TOWER/", "VACUUM/", "REFORMER/"];
        if !written.iter().any(|start| place.starts_with(start)) {
            // A column's rows have the heat of its reboiler already.
            if !place.ends_with("/reboiler") {
                rows.row(place, "heat", one.given_j, "J", OWN);
            }
            rows.burns(place, stack, one.given_j);
        }
        let share = one.gross_j / all;
        rows.row(place, "fuel_share", share, "1", OWN);
        rows.row(place, "fuel", share * gas_kg, "kg", OWN);
        let found = -own.burnt.units[&id(unit)].heat_into_unit_j as f64;
        let warmth = found - own.given_j(i) - one.walls_j;
        rows.row(place, "fuel_warmth", warmth, "J", OWN);
    }
}

/// Its furnace, its beds and its condensers. What its burner takes stands among the fires.
fn sulfur_plant(rows: &mut Rows<'_>, plant: &Plant) {
    let train = &plant.train;
    let kilograms = |atoms: f64| atoms * 32.06 / 1e3; // numbers: exact
    for (place, quantity, value, unit) in [
        ("SULFUR/furnace", "temperature", train.furnace_k, "K"),
        ("SULFUR/furnace", "air", plant.air[0], "mol"),
        ("SULFUR/burner", "air_for_the_tail_gas", plant.air[1], "mol"),
        ("SULFUR", "recovered_by_the_beds", train.recovered(), "1"),
        ("SULFUR", "heat_into_steam", plant.gives_j, "J"),
    ] {
        rows.row(place, quantity, value, unit, CLAUS);
    }
    rows.row("SULFUR", "recovered", plant.recovered(), "1", TAILED);
    rows.row(
        "SULFUR/furnace",
        "pressure",
        sulfur::PASCAL[0],
        "Pa",
        CHOSEN,
    );
    for (i, (inlet, outlet)) in sulfur::BEDS_K.into_iter().zip(train.beds_k).enumerate() {
        let place = format!("SULFUR/bed.{}", i + 1);
        rows.row(&place, "pressure", sulfur::PASCAL[2 + 2 * i], "Pa", CHOSEN);
        rows.row(&place, "inlet_temperature", inlet, "K", CHOSEN);
        rows.row(&place, "outlet_temperature", outlet, "K", CLAUS);
    }
    for (i, (joule, atoms)) in train.cooled_j.into_iter().zip(train.liquid).enumerate() {
        let place = format!("SULFUR/condenser.{}", i + 1);
        rows.row(&place, "pressure", sulfur::PASCAL[1 + 2 * i], "Pa", CHOSEN);
        rows.row(&place, "temperature", sulfur::CONDENSER_K, "K", CHOSEN);
        rows.row(&place, "heat", joule, "J", CLAUS);
        rows.row(&place, "sulfur", kilograms(atoms), "kg", CLAUS);
    }
    // Atoms and halves of molecules are gone behind the boiler.
    let gone = ["SO", "SH", "S", "H", "OH"];
    let tail = GASES_OF_SULFUR.iter().zip(train.tail);
    for (name, amount) in tail.filter(|(name, _)| !gone.contains(name)) {
        let quantity = format!("tail_gas.{name}");
        rows.row("SULFUR", &quantity, amount, "mol", CLAUS);
    }
    tail_gas_unit(rows, plant);
}

/// The bed, the quench and the small circuit that clean the tail gas.
fn tail_gas_unit(rows: &mut Rows<'_>, plant: &Plant) {
    let cleaned = &plant.cleaned;
    let [in_bed, in_quench, in_absorber] = tail_gas::PASCAL;
    for (place, pascal) in [
        ("SULFUR/reactor", in_bed),
        ("SULFUR/quench", in_quench),
        ("SULFUR/absorber", in_absorber),
    ] {
        rows.row(place, "pressure", pascal, "Pa", SIZED);
    }
    let inlet_k = tail_gas::BED_K;
    rows.row("SULFUR/reactor", "inlet_temperature", inlet_k, "K", SIZED);
    let solvent = tail_gas::SOLVENT_KG_S;
    rows.row("SULFUR/absorber", "solvent", solvent, "kg/s", SIZED);
    rows.row(
        "SULFUR/reactor",
        "outlet_temperature",
        cleaned.bed_k,
        "K",
        TAILED,
    );
    let cooled_k = plant.kept[1].kelvin;
    rows.row("SULFUR/quench", "temperature", cooled_k, "K", SIZED);
    rows.row(
        "SULFUR/quench",
        "condensed_water",
        cleaned.water,
        "mol",
        TAILED,
    );
    let (absorbed, regenerated) = (&cleaned.absorbed, &cleaned.regenerated);
    for (quantity, value, unit) in [
        ("treated_gas.H2S", absorbed.h2s, "mol/mol"),
        ("treated_gas.CO2", absorbed.co2, "mol/mol"),
        ("loading.H2S", absorbed.rich.h2s, "mol/mol"),
        ("loading.CO2", absorbed.rich.co2, "mol/mol"),
        ("treated_gas_temperature", absorbed.gas_out_k, "K"),
        ("rich_temperature", absorbed.rich_k, "K"),
    ] {
        rows.row("SULFUR/absorber", quantity, value, unit, TAILED);
    }
    for (quantity, value, unit) in [
        ("loading.H2S", regenerated.lean.h2s, "mol/mol"),
        ("loading.CO2", regenerated.lean.co2, "mol/mol"),
        ("temperature", regenerated.reboiler_k, "K"),
        ("top_temperature", regenerated.top_k, "K"),
        ("heat", cleaned.reboiled_j, "J"),
    ] {
        rows.row("SULFUR/regenerator", quantity, value, unit, TAILED);
    }
    let cooled_j = cleaned.cooled_j;
    rows.row("SULFUR", "heat_into_cooling_water", cooled_j, "J", TAILED);
    let gone = ["SO", "SH", "S", "H", "OH"];
    for (what, gas) in [
        ("reduced_gas", &cleaned.reduced),
        ("clean_gas", &cleaned.clean),
    ] {
        let gas = GASES_OF_SULFUR.iter().zip(gas);
        for (name, amount) in gas.filter(|(name, _)| !gone.contains(name)) {
            rows.row("SULFUR", &format!("{what}.{name}"), *amount, "mol", TAILED);
        }
    }
}

fn steam(rows: &mut Rows<'_>, own: &OwnGas) {
    for (quantity, value, unit, from) in [
        ("pressure", STEAM_PA, "Pa", TRECATE[0]),
        ("temperature", STEAM_K, "K", TRECATE[1]),
        ("feed_water_temperature", FEED_WATER_K, "K", TRECATE[2]),
    ] {
        rows.row("STEAM", quantity, value, unit, from);
    }
    for (name, kilograms) in own.steam.made {
        rows.row(&format!("STEAM/from.{name}"), "steam", kilograms, "kg", OWN);
    }
    let mains = &own.steam.mains;
    let pressure = |main: usize| match main {
        0 => (STEAM_PA, TRECATE[0]),
        _ => (mains.steam[main].pascal, BEHIND[main - 1]),
    };
    for one in &own.steam.fed {
        let place = format!("STEAM/to.{}", one.unit);
        let (pascal, printed) = pressure(one.main);
        rows.row(&place, "steam", one.kilograms, "kg", OWN);
        rows.row(&place, "main_pressure", pascal, "Pa", printed);
        rows.row(&place, "superheat", one.superheat_j, "J", TURNED);
    }
    let taken = own.steam.condensed.iter().zip(&mains.reboilers);
    for ((name, joule, kelvin, kilograms), (main, _)) in taken {
        let to = name.replace('/', "-");
        let place = match TAKERS.contains(name) || to.contains("heater") {
            true => format!("STEAM/to.{to}"),
            false => format!("STEAM/to.{to}-reboiler"),
        };
        rows.row(&place, "steam", kilograms, "kg", OWN);
        rows.row(&place, "heat", joule, "J", OWN);
        rows.row(&place, "reboiler_temperature", kelvin, "K", OWN);
        let (pascal, printed) = pressure(*main);
        rows.row(&place, "main_pressure", pascal, "Pa", printed);
    }
    rows.row("STEAM", "left_over", own.steam.left(), "kg", OWN);
    let high = mains.steam[0].j_kg;
    rows.row("STEAM", "specific_enthalpy", high, "J/kg", OWN);
    let places = ["STEAM/middle", "STEAM/low", "TURBINE/condenser"];
    for ((place, part), printed) in places.into_iter().zip(&mains.parts).zip(BEHIND) {
        let behind = &part.behind;
        rows.row(place, "pressure", behind.pascal, "Pa", printed);
        rows.row(place, "temperature", behind.kelvin, "K", TURNED);
        rows.row(place, "dryness", behind.dry, "kg/kg", TURNED);
        rows.row(place, "specific_enthalpy", behind.j_kg, "J/kg", TURNED);
    }
    turbine(rows, &mains.parts);
    condenser(rows, &own.steam.shell);
}

fn condenser(rows: &mut Rows<'_>, shell: &Condensed) {
    let built = condensing::condenser(condensing::TUBES);
    let condensate = shell.fall.through_kg_s + shell.fall.around_kg_s;
    let (steam, water) = ("TURBINE/condenser", "TURBINE/condenser-water");
    for (place, quantity, value, unit) in [
        (steam, "tubes_a_pass", f64::from(built.tubes_a_pass), "1"),
        (steam, "passes", f64::from(built.passes), "1"),
        (steam, "tube_length", built.length_m, "m"),
        (steam, "tube_outer_diameter", built.tube.outer_m, "m"),
        (steam, "tube_inner_diameter", built.tube.inner_m, "m"),
        (steam, "surface", built.surface_m2(), "m2"),
        (steam, "pressure_at_design", BEHIND_PA[2], "Pa"),
        (steam, "coefficient", shell.leaves.w_m2_k, "W/(m2 K)"),
        (steam, "condensate", condensate, "kg/s"),
        (steam, "heat_into_water", shell.leaves.heat_w, "W"),
        (water, "mass_flow", shell.water_kg_s, "kg/s"),
        (water, "water_speed", shell.water_m_s, "m/s"),
        (water, "temperature_before", shell.cold_k, "K"),
        (water, "temperature_warmed", shell.leaves.warm_k, "K"),
    ] {
        rows.row(place, quantity, value, unit, CONDENSED);
    }
}

fn turbine(rows: &mut Rows<'_>, parts: &[Fall]) {
    let seconds = super::STEP_S as f64;
    for (number, part) in (1..).zip(parts) {
        let place = format!("TURBINE/part.{number}");
        for (quantity, value, unit) in [
            ("steam", part.through_kg_s * seconds, "kg"),
            ("steam_around", part.around_kg_s * seconds, "kg"),
            ("greatest_steam", part.full_kg_s, "kg/s"),
            ("power", part.watt, "W"),
            ("ideal_power", part.ideal_w, "W"),
        ] {
            rows.row(&place, quantity, value, unit, TURNED);
        }
    }
    let power: f64 = parts.iter().map(|part| part.watt).sum();
    rows.row("TURBINE", "power", power, "W", TURNED);
}

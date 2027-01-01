//! The refinery's sulfur plant (`crates/forl-archetype/src/site/sulfur.rs`, RC-60): against a second calculation, beside a refinery that prints its own,
//! and in the refinery's usual hour.
//!
//! `scripts/plant/sulfur_reference.py` is the second calculation. It finds the equilibrium in another way and shares no line with FORL.
//! `scripts/plant/tail_gas_reference.py` does the same for the unit that cleans the tail gas (`site/tail_gas.rs`, RC-68) with the whole plant before it.
//!
//! The figures of the real plant have stood in `tests/fixtures/plant/figures.tsv` since RC-33.5, and its temperatures were known when this was written. So
//! [`beside_a_refinery_in_the_middle_east`] compares. It is no forecast.

use forl_archetype::site::refinery::joints::{COOLED_K, LEAN_K};
use forl_archetype::site::refinery::plant::plant;
use forl_archetype::site::refinery::{Basis, H2S, O2, SO2, WATER, kmol};
use forl_archetype::site::sulfur::{
    BEDS_K, CONDENSER_K, PASCAL, Train, balanced, closed, made_in_the_furnace, run, tonnes, train,
};
use forl_archetype::site::tail_gas::{self, circuit, clean};
use forl_archetype::site::{self, own_gas, sulfur_ix};
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::published::ModelError;
use forl_thermo_bridge::sulfur::{self as gases, GASES, Moles, SULFUR, atoms};
use std::collections::BTreeMap;

const SECOND: &str = include_str!("../../../tests/fixtures/plant/sulfur_reference.tsv");
const SECOND_TAIL: &str = include_str!("../../../tests/fixtures/plant/tail_gas_reference.tsv");
/// How far the two calculations may be apart: of a number, and K.
const CLOSE: f64 = 1e-6;
const CLOSE_K: f64 = 1e-3;
const ZERO: f64 = 273.15;

type Rows = BTreeMap<(&'static str, &'static str), f64>;

fn second(role: &str) -> Rows {
    table(SECOND, role)
}

fn table(whole: &'static str, role: &str) -> Rows {
    let rows = whole.lines().skip(1).map(|line| line.split('\t'));
    let rows = rows.map(|cells| cells.collect::<Vec<_>>());
    rows.filter(|cells| cells[0] == role)
        .map(|cells| ((cells[1], cells[2]), cells[3].parse().unwrap()))
        .collect()
}

/// The real plant's gases, with the beds and pressures that the table names.
fn real() -> (Train, f64) {
    let came = second("came");
    let of = |place, quantity| came[&(place, quantity)];
    let acid: Moles =
        std::array::from_fn(|i| came.get(&("acid", GASES[i])).copied().unwrap_or(0.0));
    let named = came.keys().filter(|key| key.0 == "acid").count();
    assert_eq!(acid.iter().filter(|mol| **mol > 0.0).count() + 1, named);
    let beds_k = ["bed.1", "bed.2"].map(|bed| of(bed, "inlet_temperature"));
    let pascal = ["1", "2", "3", "4", "5", "6"].map(|place| {
        let row = came
            .iter()
            .find(|row| row.0.1.strip_prefix("pressure.") == Some(place));
        *row.unwrap().1
    });
    let condenser_k = of("condenser", "temperature");
    balanced(
        &acid,
        of("acid", "heat"),
        of("air", "heat"),
        beds_k,
        condenser_k,
        pascal,
    )
    .unwrap()
}

#[test]
fn a_second_calculation_finds_the_same_plant() {
    let (train, oxygen) = real();
    let found = second("found");
    let (mut checked, mut farthest) = (0, 0.0_f64);
    let mut near = |place: &'static str, quantity: &'static str, forl: f64, allowed: f64| {
        let there = found[&(place, quantity)];
        farthest = farthest.max((forl - there).abs() / allowed);
        assert!(
            (forl - there).abs() <= allowed,
            "{place} {quantity}: {forl} and {there}"
        );
        checked += 1;
    };
    near("furnace", "temperature", train.furnace_k, CLOSE_K);
    near("furnace", "made", made_in_the_furnace(&train), CLOSE);
    near("train", "recovered", train.recovered(), CLOSE);
    near("train", "oxygen", oxygen, CLOSE * oxygen);
    for (i, place) in ["condenser.1", "condenser.2", "condenser.3"]
        .into_iter()
        .enumerate()
    {
        near(place, "atoms", train.liquid[i], CLOSE * train.liquid[0]);
        near(place, "heat", train.cooled_j[i], CLOSE * train.cooled_j[0]);
    }
    for (i, [heater, bed]) in [["heater.1", "bed.1"], ["heater.2", "bed.2"]]
        .into_iter()
        .enumerate()
    {
        near(heater, "heat", train.warmed_j[i], CLOSE * train.cooled_j[0]);
        near(bed, "outlet_temperature", train.beds_k[i], CLOSE_K);
    }
    let all: f64 = train.tail.iter().sum();
    for (name, mol) in GASES.into_iter().zip(train.tail) {
        if found.contains_key(&("tail", name)) {
            near("tail", name, mol, CLOSE * all);
        } else {
            assert!(mol <= CLOSE * all, "{name}: {mol} is not in the table");
        }
    }
    assert_eq!(checked, found.len());
    println!("verdict second {checked} numbers, at most {farthest:.1e} of what is allowed");
}

/// A plant of the refinery's size, with the unit behind its beds and what that sends back.
#[test]
fn a_second_calculation_finds_the_same_tail_gas_unit() {
    let [came, found] = ["came", "found"].map(|role| table(SECOND_TAIL, role));
    let of = |place, quantity| came[&(place, quantity)];
    // The table is this plant's.
    let ours = [
        ("bed_k", tail_gas::BED_K),
        ("cold_k", COOLED_K),
        ("lean_k", LEAN_K),
        ("bed_pa", tail_gas::PASCAL[0]),
        ("quench_pa", tail_gas::PASCAL[1]),
        ("absorber_pa", tail_gas::PASCAL[2]),
        ("solvent_kg_s", tail_gas::SOLVENT_KG_S),
    ];
    assert!(ours.iter().all(|(name, v)| of("unit", name) == *v));
    assert_eq!(of("condenser", "temperature"), CONDENSER_K);
    assert_eq!(
        ["bed.1", "bed.2"].map(|bed| of(bed, "inlet_temperature")),
        BEDS_K
    );
    for (name, pascal) in [
        "pressure.1",
        "pressure.2",
        "pressure.3",
        "pressure.4",
        "pressure.5",
        "pressure.6",
    ]
    .into_iter()
    .zip(PASCAL)
    {
        assert_eq!(of("train", name), pascal);
    }

    let mut acid: Moles = [0.0; GASES.len()];
    acid[gases::H2S] = of("acid", "H2S");
    acid[gases::CO2] = of("acid", "CO2");
    let heats = [("acid", "heat"), ("air", "heat"), ("water", "heat")];
    let [acid_j, air_j, water_j] = heats.map(|(place, quantity)| of(place, quantity));
    let (train, oxygen, cleaned) = closed(&acid, acid_j, air_j, water_j).unwrap();
    let left = atoms(&cleaned.clean)[SULFUR];
    let recovered = train.liquid.iter().sum::<f64>() / acid[gases::H2S];
    let (absorbed, regenerated) = (&cleaned.absorbed, &cleaned.regenerated);
    let mut mine = BTreeMap::from([
        (("furnace", "temperature"), train.furnace_k),
        (("train", "recovered"), train.recovered()),
        (("train", "oxygen"), oxygen),
        (("reactor", "outlet_temperature"), cleaned.bed_k),
        (("quench", "condensed_water"), cleaned.water),
        (("absorber", "treated_gas.H2S"), absorbed.h2s),
        (("absorber", "treated_gas.CO2"), absorbed.co2),
        (("absorber", "loading.H2S"), absorbed.rich.h2s),
        (("absorber", "loading.CO2"), absorbed.rich.co2),
        (("absorber", "treated_gas_temperature"), absorbed.gas_out_k),
        (("absorber", "rich_temperature"), absorbed.rich_k),
        (("regenerator", "loading.H2S"), regenerated.lean.h2s),
        (("regenerator", "loading.CO2"), regenerated.lean.co2),
        (("regenerator", "temperature"), regenerated.reboiler_k),
        (("regenerator", "top_temperature"), regenerated.top_k),
        (("regenerator", "heat"), cleaned.reboiled_j),
        (("heater.3", "heat"), cleaned.warmed_j),
        (("plant", "heat_into_cooling_water"), cleaned.cooled_j),
        (("plant", "recovered"), recovered),
        (("plant", "sulfur_left"), left),
    ]);
    let whole: f64 = train.tail.iter().sum();
    for (what, gas) in [
        ("reduced_gas.", &cleaned.reduced),
        ("clean_gas.", &cleaned.clean),
    ] {
        let there = found.keys().filter_map(|&(place, quantity)| {
            let name = quantity.strip_prefix(what)?;
            Some(((place, quantity), name))
        });
        for (key, name) in there {
            let i = GASES.iter().position(|gas| *gas == name).unwrap();
            mine.insert(key, gas[i]);
        }
        for (name, mol) in GASES.iter().zip(gas) {
            let named = found
                .keys()
                .any(|key| key.1.strip_prefix(what) == Some(name));
            assert!(named || *mol <= 1e-6 * whole, "{name}: {mol} is not told");
        }
    }
    assert_eq!(mine.len(), found.len());
    let mut farthest = 0.0_f64;
    for (key, value) in &mine {
        let there = found[key];
        let allowed = match key.1 {
            name if name.ends_with("temperature") => CLOSE_K,
            // Next to nothing of it is left, and neither calculation follows that to the last digit.
            "loading.CO2" if key.0 == "regenerator" => 1e-10,
            name if name.contains("_gas.") && !name.starts_with("treated") => CLOSE * whole * 1e-3,
            _ => 10.0 * CLOSE * there.abs(),
        };
        farthest = farthest.max((value - there).abs() / allowed);
        assert!(
            (value - there).abs() <= allowed,
            "{key:?}: {value} and {there}"
        );
    }
    println!(
        "verdict tail gas {} numbers, at most {farthest:.1e} of what is allowed",
        mine.len()
    );
}

/// What the unit does when its gas or its solvent change, and what it refuses.
#[test]
fn the_tail_gas_unit_answers_to_its_gas_and_its_solvent() {
    let mut tail: Moles = [0.0; GASES.len()];
    for (gas, mol) in [
        (gases::H2S, 920.0),
        (gases::SO2, 460.0),
        (gases::H2O, 55_500.0),
        (gases::H2, 7_180.0),
        (gases::CO, 5.0),
        (gases::CO2, 12.0),
        (gases::N2, 106_500.0),
        (gases::S2 + 6, 60.0),
    ] {
        tail[gas] = mol;
    }
    let (usual, heat_j_kg) = circuit();
    let with = |tail: &Moles, circuit, heat| clean(tail, CONDENSER_K, -285_000.0, circuit, heat);
    let cleaned = with(&tail, &usual, heat_j_kg).unwrap();

    // Two hydrogen turn a sulfur dioxide into water, a third makes hydrogen sulfide of it, and so does one with each atom of sulfur. What carbon monoxide
    // makes of steam comes on top.
    let sulfur = 460.0 + 8.0 * 60.0;
    let hydrogen = 7_180.0 - 2.0 * 460.0 - sulfur + 5.0;
    assert!((cleaned.reduced[gases::H2] / hydrogen - 1.0).abs() < 1e-4);
    assert!((cleaned.reduced[gases::H2S] / (920.0 + sulfur) - 1.0).abs() < 1e-5);
    let [before, behind] = [&tail, &cleaned.reduced].map(atoms);
    for (one, other) in before.into_iter().zip(behind) {
        assert!((one - other).abs() <= 1e-9 * one.max(1.0), "{one} {other}");
    }
    assert!(cleaned.bed_k > tail_gas::BED_K + 10.0);

    // More solvent and more steam under the regenerator each leave less.
    let mut larger = usual.clone();
    larger.solvent_kg_s *= 1.4;
    for stage in &mut larger.contactor.stages {
        stage.liquid_m3 *= 1.4;
    }
    let left = cleaned.absorbed.h2s;
    let more = with(&tail, &larger, heat_j_kg).unwrap().absorbed.h2s;
    let less_steam = with(&tail, &usual, 0.8 * heat_j_kg).unwrap().absorbed.h2s;
    println!(
        "told {:.1} ppm of hydrogen sulfide, {:.1} with 4 in 10 more solvent, {:.1} with a fifth less steam",
        1e6 * left,
        1e6 * more,
        1e6 * less_steam
    );
    assert!(more < 0.95 * left && left < 0.95 * less_steam);

    let refused = |tail: &Moles, word: &str| {
        let refused = with(tail, &usual, heat_j_kg).unwrap_err();
        assert!(
            matches!(&refused, ModelError::Gas(GasError::Refused(why)) if why.contains(word)),
            "{word}: {refused:?}"
        );
    };
    let mut poor = tail;
    poor[gases::H2] = 500.0;
    refused(&poor, "too little hydrogen");
    let mut dry = tail;
    dry[gases::H2O] = 0.0;
    refused(&dry, "too dry");
    let mut wet = tail;
    wet[gases::S2 + 6] = 60_000.0;
    refused(&wet, "wet");
}

/// Ibrahim and others, 2023. They call the figures industrial and do not say how each was measured.
#[test]
fn beside_a_refinery_in_the_middle_east() {
    let (train, _) = real();
    let there = |quantity: &str| plant("sulfur-plant/industrial", quantity);
    let [flame, first] = [train.furnace_k, train.beds_k[0]].map(|kelvin| kelvin - ZERO);
    let [cold, off] = [
        there("furnace_outlet") - flame,
        first - there("first_reactor_outlet"),
    ];
    println!(
        "told behind the first bed {first:.1} °C, there {:.0}",
        there("first_reactor_outlet")
    );
    println!(
        "told in the furnace {flame:.1} °C, there {:.0}",
        there("furnace_outlet")
    );
    assert!(off.abs() < 15.0, "{off}");
    // The furnace is too cold, and docs/twin.md says by how much. Whoever mends it has to say so there.
    assert!((cold - 59.0).abs() < 1.0, "{cold}");
}

/// A plant's controller holds two hydrogen sulfide for each sulfur dioxide, because the beds make the most sulfur there.
#[test]
fn neither_more_air_nor_less_makes_more_sulfur() {
    let mut acid: Moles = [0.0; GASES.len()];
    acid[gases::H2S] = 900.0;
    acid[gases::H2O] = 100.0;
    let acid_j = gases::heat(&acid, 330.0).unwrap();
    let with = |share: f64, oxygen: f64| {
        let mut fresh = acid;
        fresh[gases::O2] = share * oxygen;
        fresh[gases::N2] = share * oxygen * 3.77;
        train(&fresh, acid_j, BEDS_K, CONDENSER_K, PASCAL)
            .unwrap()
            .recovered()
    };
    // Air as cold as the records' own zero brings no heat.
    let (usual, oxygen) = balanced(&acid, acid_j, 0.0, BEDS_K, CONDENSER_K, PASCAL).unwrap();
    let share = usual.tail[gases::H2S] / usual.tail[gases::SO2];
    assert!((share - 2.0).abs() < 1e-6, "{share}");
    let [less, near, more] = [0.95, 1.0, 1.05].map(|share| with(share, oxygen));
    println!(
        "told recovered with 5 in 100 less air {less:.4}, as it is {near:.4}, with 5 more {more:.4}"
    );
    assert!((near - usual.recovered()).abs() < 1e-4);
    assert!(less < near - 0.01 && more < near - 0.01);
    assert!(near > 0.94 && near < 0.98, "{near}");
}

struct Hour {
    basis: Basis,
    own: own_gas::OwnGas,
    /// Hydrogen sulfide in both acid gases, mol.
    came: f64,
}

fn usual() -> Hour {
    let basis = site::basis();
    let whole = site::run(&basis).expect("the usual hour settles");
    let own = own_gas::run(&basis, &whole, &site::parted(&basis, &whole)).expect("it burns");
    let acid = [
        whole.rest.outlet("REGENERATOR", 1),
        own.outlet("GASREGENERATOR", 1),
    ];
    let came = 1e3 * acid.iter().map(|gas| kmol(gas, H2S)).sum::<f64>();
    drop(whole);
    Hour { basis, own, came }
}

#[test]
fn the_refinery_makes_sulfur_of_all_that_its_solvent_washes_out() {
    let Hour { basis, own, came } = usual();
    let made = &own.sulfur;
    let train = &made.train;
    let [smoke, melt] = [own.outlet("SULFUR", 0), own.outlet("SULFUR", 1)];

    // Every atom of sulfur is in the liquid or goes up the chimney, there as sulfur dioxide.
    let liquid: f64 = train.liquid.iter().sum();
    let cleaned = &made.cleaned;
    let left = atoms(&cleaned.clean)[SULFUR];
    assert!(((liquid + left) / came - 1.0).abs() < 1e-9);
    assert!((8e3 * kmol(melt, sulfur_ix()) / liquid - 1.0).abs() < 1e-9);
    let fuel = own.fired[own_gas::SULFUR].flue.sulfur_dioxide;
    assert!((1e3 * kmol(smoke, SO2) / (left + fuel) - 1.0).abs() < 1e-6);
    assert!(kmol(smoke, H2S) == 0.0 && kmol(smoke, O2) > 0.0);

    // What the network's books leave for the boilers' water is what the train's own records say.
    let cooled: f64 = train.cooled_j.iter().sum();
    assert!(
        (made.gives_j / cooled - 1.0).abs() < 1e-6,
        "{} {cooled}",
        made.gives_j
    );
    let steam = own
        .steam
        .made
        .iter()
        .find(|one| one.0 == "sulfur-plant")
        .unwrap()
        .1;
    let boilers = own
        .steam
        .made
        .iter()
        .find(|one| one.0 == "boilers")
        .unwrap()
        .1;
    let takes = own.given_j(own_gas::BOILERS) / boilers;
    assert!((steam * takes / made.gives_j - 1.0).abs() < 1e-9);

    // The unit behind the beds: what it washes out goes back, and the water of its quench leaves by itself.
    let sour = own.outlet("SULFUR", 2);
    assert!((1e3 * kmol(sour, WATER) / cleaned.water - 1.0).abs() < 1e-9);
    let before = atoms(&train.tail)[SULFUR];
    let back = atoms(&cleaned.back)[SULFUR];
    assert!((before / (left + back) - 1.0).abs() < 1e-9);
    assert!(left < 0.02 * before && made.recovered() > 0.999);
    assert!((made.recovered() - liquid / came).abs() < 1e-9);
    assert!(CONDENSER_K < tail_gas::BED_K && tail_gas::BED_K < cleaned.bed_k);
    assert!(kmol(smoke, WATER) > 0.0 && cleaned.cooled_j > cleaned.reboiled_j);

    // The gas is cooled below each bed's inlet, and each bed warms it.
    for (inlet, outlet) in BEDS_K.into_iter().zip(train.beds_k) {
        assert!(CONDENSER_K < inlet && inlet < outlet && outlet < train.furnace_k);
    }
    println!(
        "told {:.3} t/h of sulfur, {:.2} in 100 of what came, {:.1} t/h of steam and {:.1} kg/h of sulfur dioxide",
        tonnes(made),
        100.0 * made.recovered(),
        steam / 1e3,
        kmol(smoke, SO2) * 64.058
    );
    println!(
        "told the beds alone recover {:.2} in 100. Behind them {:.0} ppm of hydrogen sulfide become {:.1}, for {:.2} MW of steam, {:.2} MW of cooling and {:.0} kg/h of sour water",
        100.0 * train.recovered(),
        1e6 * cleaned.sour(),
        1e6 * cleaned.absorbed.h2s,
        (cleaned.warmed_j + cleaned.reboiled_j) / 3.6e9,
        cleaned.cooled_j / 3.6e9,
        0.018_015 * cleaned.water
    );

    // A gas that the plant has no molecule for is refused, and so is one without anything to burn.
    let refused = run(&basis, [own.mixed(), own.mixed()]).unwrap_err();
    assert!(
        matches!(refused, ModelError::UncharacterizedComponent(_)),
        "{refused:?}"
    );
    assert!(run(&basis, [smoke, smoke]).is_err());
}

#[test]
fn a_bed_that_would_get_wet_is_refused() {
    let mut fresh: Moles = [0.0; GASES.len()];
    fresh[gases::H2S] = 900.0;
    fresh[gases::O2] = 450.0;
    fresh[gases::N2] = 1_700.0;
    let joule = gases::heat(&fresh, 330.0).unwrap();
    let with = |inlet_k: f64| train(&fresh, joule, [inlet_k, BEDS_K[1]], CONDENSER_K, PASCAL);
    assert!(with(BEDS_K[0]).is_ok());
    let refused = with(CONDENSER_K - 5.0).unwrap_err();
    assert!(
        matches!(&refused, GasError::Refused(why) if why.contains("wet bed 1")),
        "{refused:?}"
    );

    let nothing: Moles = [0.0; GASES.len()];
    let refused = balanced(&nothing, 0.0, 0.0, BEDS_K, CONDENSER_K, PASCAL);
    assert!(matches!(refused, Err(GasError::Refused(_))));
}

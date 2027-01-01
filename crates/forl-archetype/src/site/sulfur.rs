//! The refinery's sulfur plant (RC-60): it makes liquid sulfur of the hydrogen sulfide that both amine circuits wash out.
//!
//! ```text
//! both acid gases ─► furnace ─► boiler and ─► steam ─► bed ─► condenser ─► steam ─► bed ─► condenser ─► tail gas ─► burner ─► chimney
//!             air ──┘  ▲        condenser     heater     │                heater                 │       unit      ▲ ▲
//!                      │           └─────────────────────┴───── liquid sulfur ◄──────────────────┘        │     air own gas
//!                      └───────────────────────── hydrogen sulfide ◄──────────────────────────────────────┘
//! ```
//!
//! - **What the gases become** follows from the free energies of 24 molecules alone (`forl_thermo_bridge::sulfur`). The furnace and both beds have time enough
//!   for that, and none loses heat. No conversion is put in. In the condensers and heaters only sulfur's own molecules turn into each other.
//! - **The air** is what leaves two hydrogen sulfide for each sulfur dioxide behind the last condenser, as a plant's own controller holds it.
//! - **What the two beds leave** goes through a unit that sends nearly all of it back to the furnace: `tail_gas.rs` (RC-68).
//! - **The burner** turns all sulfur that is left into sulfur dioxide. It is a heater like the others and burns the refinery's own gas: what it heats is
//!   the clean gas.
//! - **The heat** of the boiler and of the condensers warms the boilers' water and makes steam of the high main. Steam of that main warms the gas before each bed.
//!
//! With the feeds of one refinery's plant the same train finds what leaves its first bed within 2.0 K, and a furnace that is 59 K too cold (docs/twin.md).
//!
//! Not in here: a degasser, ammonia (the refinery has no sour water stripper), the time that a reaction takes, and sulfur that leaves as a mist.
//!
//! numbers: invented (the pressures, the condensers and the second bed), published (the burner)

use super::own_gas::{joules, smoke, warm};
use super::refinery::joints::COOLED_K;
use super::refinery::{CO, CO2, H2, H2S, N2, O2, SO2, WATER, kmol};
use super::tail_gas::{self, Cleaned};
use super::{Basis, sulfur_ix};
use forl_flowsheet::heaters::Stack;
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::gas::GasError;
use forl_flowsheet::network::moist_air::root;
use forl_flowsheet::network::published::ModelError;
use forl_flowsheet::network::{ComponentIx, ProcessStream};
use forl_flowsheet::own_gas::{Kept, air};
use forl_thermo_bridge::sulfur::{
    self as gases, GASES, Moles, S2, SULFUR, adiabatic, atoms, condensed, free_sulfur, heat,
    liquid_heat,
};
use forl_unitops::heater::flue::AIR_OXYGEN;

/// The unit on the ledger.
pub const UNIT: &str = "SULFUR";
/// The chimney of that plant: 2.0% oxygen in a flue gas with 11.6% water, and 652 °C.
/// numbers: published (`tail-gas-unit/industrial` in tests/fixtures/plant/figures.tsv)
pub const STACK: Stack = Stack {
    oxygen: 0.020 / (1.0 - 0.116),
    kelvin: 925.15,
};
/// How warm the gas comes to each bed, K. The high main's steam condenses at 249.7 °C, 15 K above the first.
/// numbers: invented
pub const BEDS_K: [f64; 2] = [507.15, 483.15];
/// How cold the condensers make the gas, K. The liquid's heat capacity has a peak at 432 K, and the network's record of it ends there.
/// numbers: invented
pub const CONDENSER_K: f64 = 428.15;
/// In the furnace, the first condenser, the first bed and so on, Pa. The regenerators give their gas with 1.27 bar.
/// numbers: invented
pub const PASCAL: [f64; 6] = [1.20e5, 1.17e5, 1.15e5, 1.12e5, 1.10e5, 1.07e5];

/// Between these the furnace's temperature is sought, K, and between these shares of the oxygen that burns a third of the sulfide its air.
/// numbers: solver
const FLAME_K: [f64; 2] = [900.0, 2_600.0];
const AIR: [f64; 2] = [0.6, 1.2];
/// Two turns of the gas that goes back to the furnace may differ by this share of the sulfide that comes, and it may take so many.
/// numbers: solver
const STILL: f64 = 1e-10;
const TURNS: usize = 60;
/// So much warmer than its feed a bed is at most, K.
/// numbers: solver
const BED_K: f64 = 400.0;

/// What a catalyst turns into each other. Hydrogen and carbon monoxide pass.
const BED: [usize; 13] = [
    gases::H2S,
    gases::SO2,
    gases::H2O,
    gases::COS,
    gases::CS2,
    gases::CO2,
    S2,
    S2 + 1,
    S2 + 2,
    S2 + 3,
    S2 + 4,
    S2 + 5,
    S2 + 6,
];

/// What the regenerators give off, here and among the molecules of the furnace.
const KNOWN: [(ComponentIx, usize); 8] = [
    (H2S, gases::H2S),
    (WATER, gases::H2O),
    (CO2, gases::CO2),
    (CO, gases::CO),
    (H2, gases::H2),
    (N2, gases::N2),
    (O2, gases::O2),
    (SO2, gases::SO2),
];

/// What one hour does in the furnace, both beds and three condensers: moles, K and J.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Train {
    pub furnace_k: f64,
    /// Behind the furnace.
    pub flame: Moles,
    /// How warm the gas leaves each bed.
    pub beds_k: [f64; 2],
    /// What the boiler with the first condenser takes, and what the other two.
    pub cooled_j: [f64; 3],
    /// What steam gives before each bed.
    pub warmed_j: [f64; 2],
    /// Atoms of sulfur that turn liquid in each condenser.
    pub liquid: [f64; 3],
    /// Behind the last condenser.
    pub tail: Moles,
}

impl Train {
    /// The share of the sulfur that leaves as a liquid.
    pub fn recovered(&self) -> f64 {
        let liquid: f64 = self.liquid.iter().sum();
        liquid / (liquid + atoms(&self.tail)[SULFUR])
    }
}

/// Atoms and halves of molecules end in the boiler: two SH as H2S and S, two SO as SO2 and S, two OH as water and half an oxygen, which burns sulfur.
fn cooled_down(flame: &Moles) -> Moles {
    let mut gas = *flame;
    let mut take = |name: &str| {
        let place = GASES.iter().position(|gas| *gas == name).unwrap();
        std::mem::take(&mut gas[place])
    };
    let [sh, so, s, h, oh] = ["SH", "SO", "S", "H", "OH"].map(&mut take);
    gas[gases::H2S] += sh / 2.0;
    gas[gases::SO2] += so / 2.0 + oh / 2.0;
    gas[S2] += sh / 4.0 + so / 4.0 + s / 2.0 - oh / 4.0;
    gas[gases::H2] += h / 2.0 + oh / 2.0;
    gas
}

/// The furnace gets `fresh`, its air too, with `joule`.
pub fn train(
    fresh: &Moles,
    joule: f64,
    beds_k: [f64; 2],
    condenser_k: f64,
    pascal: [f64; 6],
) -> Result<Train, GasError> {
    let all: [usize; GASES.len()] = std::array::from_fn(|i| i);
    let (furnace_k, flame) = adiabatic(&all, fresh, joule, pascal[0], FLAME_K)?;
    let mut comes_j = heat(&flame, furnace_k)?;
    let liquid_j = liquid_heat(condenser_k)?;
    let condense = |gas: &Moles, comes_j: f64, pascal: f64| {
        let (left, liquid) = condensed(gas, condenser_k, pascal)?;
        let kept_j = heat(&left, condenser_k)? + liquid * liquid_j;
        Ok::<_, GasError>((left, liquid, comes_j - kept_j))
    };
    let mut cooled_j = [0.0; 3];
    let mut liquid = [0.0; 3];
    let (mut warmed_j, mut left_k) = ([0.0; 2], [0.0; 2]);
    let mut gas = cooled_down(&flame);
    (gas, liquid[0], cooled_j[0]) = condense(&gas, comes_j, pascal[1])?;
    for bed in 0..2 {
        let [before, behind] = [pascal[2 + 2 * bed], pascal[3 + 2 * bed]];
        let (warm, drops) = condensed(&gas, beds_k[bed], before)?;
        if drops > 0.0 {
            return Err(GasError::Refused(format!(
                "sulfur would wet bed {} at {} K",
                bed + 1,
                beds_k[bed]
            )));
        }
        comes_j = heat(&warm, beds_k[bed])?;
        warmed_j[bed] = comes_j - heat(&gas, condenser_k)?;
        let inside = [beds_k[bed], beds_k[bed] + BED_K];
        (left_k[bed], gas) = adiabatic(&BED, &warm, comes_j, before, inside)?;
        (gas, liquid[bed + 1], cooled_j[bed + 1]) = condense(&gas, comes_j, behind)?;
    }
    Ok(Train {
        furnace_k,
        flame,
        beds_k: left_k,
        cooled_j,
        warmed_j,
        liquid,
        tail: gas,
    })
}

/// The train with the air that leaves two hydrogen sulfide for each sulfur dioxide, and that air's oxygen. `air_j`: J that a mole of oxygen brings with its
/// nitrogen.
pub fn balanced(
    acid: &Moles,
    acid_j: f64,
    air_j: f64,
    beds_k: [f64; 2],
    condenser_k: f64,
    pascal: [f64; 6],
) -> Result<(Train, f64), GasError> {
    let sulfide = acid[gases::H2S];
    if sulfide <= 0.0 {
        return Err(GasError::Refused(
            "a sulfur plant without hydrogen sulfide".to_owned(),
        ));
    }
    // numbers: exact
    let needs = sulfide / 2.0 + burns(acid) - 1.5 * sulfide;
    let run = |share: f64| {
        let oxygen = share * needs;
        let mut fresh = *acid;
        fresh[gases::O2] += oxygen;
        fresh[gases::N2] += oxygen * (1.0 - AIR_OXYGEN) / AIR_OXYGEN;
        let joule = acid_j + oxygen * air_j;
        train(&fresh, joule, beds_k, condenser_k, pascal)
    };
    let share = root(AIR, |share| {
        let tail = run(share)?.tail;
        Ok((2.0 * tail[gases::SO2] - tail[gases::H2S]) / sulfide)
    })?;
    Ok((run(share)?, share * needs))
}

/// The oxygen that burns a gas to sulfur dioxide, water and carbon dioxide, beside what it has.
fn burns(gas: &Moles) -> f64 {
    let [h, s, o, c, _] = atoms(gas);
    c + s + h / 4.0 - o / 2.0
}

/// The balanced train with the unit behind it, whose gas goes back to the furnace, and the oxygen of the furnace's air. `water_j` as in [`tail_gas::clean`].
pub fn closed(
    acid: &Moles,
    acid_j: f64,
    air_j: f64,
    water_j: f64,
) -> Result<(Train, f64, Cleaned), ModelError> {
    let (circuit, heat_j_kg) = tail_gas::circuit();
    let (mut back, mut back_j): (Moles, f64) = ([0.0; GASES.len()], 0.0);
    for _ in 0..TURNS {
        let fresh: Moles = std::array::from_fn(|i| acid[i] + back[i]);
        let settled = balanced(&fresh, acid_j + back_j, air_j, BEDS_K, CONDENSER_K, PASCAL);
        let (train, oxygen) = settled?;
        let cleaned = tail_gas::clean(&train.tail, CONDENSER_K, water_j, &circuit, heat_j_kg)?;
        let moved = cleaned.back.iter().zip(back);
        let moved: f64 = moved.map(|(now, before)| (now - before).abs()).sum();
        if moved <= STILL * acid[gases::H2S] {
            return Ok((train, oxygen, cleaned));
        }
        (back, back_j) = (cleaned.back, cleaned.back_j);
    }
    Err(GasError::NoConvergence { iterations: TURNS }.into())
}

/// An hour of the plant with its burner.
#[derive(Clone, Debug)]
pub struct Plant {
    pub train: Train,
    /// The unit behind it.
    pub cleaned: Cleaned,
    /// Moles of dry air for the furnace, and for what is left of the tail gas.
    pub air: [f64; 2],
    /// What the fire under the clean gas has to give, J.
    pub asks_j: f64,
    /// What boiler and condensers give to the boilers' water, J. The network's own records of heat say it, so that its books close. It is the sum
    /// of [`Train::cooled_j`], because both take the same records.
    pub gives_j: f64,
    /// Liquid sulfur, and the water that the quench makes.
    pub kept: [Kept; 2],
}

impl Plant {
    /// The share of the sulfur in both acid gases that leaves as a liquid.
    pub fn recovered(&self) -> f64 {
        let liquid: f64 = self.train.liquid.iter().sum();
        liquid / (liquid + atoms(&self.cleaned.clean)[SULFUR])
    }
}

/// The plant with both acid gases.
pub fn run(basis: &Basis, acid: [&ProcessStream; 2]) -> Result<Plant, ModelError> {
    let mut fresh: Moles = [0.0; GASES.len()];
    for gas in acid {
        for ix in gas.inventory.rows().keys() {
            let place = KNOWN.iter().find(|known| known.0 == *ix);
            let place = place.ok_or(ModelError::UncharacterizedComponent(*ix))?;
            fresh[place.1] += 1e3 * kmol(gas, *ix);
        }
    }
    let blown = |mol: f64| {
        let (layout, weights, caloric) = (&basis.layout, &basis.weights, &basis.caloric);
        Ok::<_, ModelError>(joules(
            basis,
            &air(layout, weights, caloric, &smoke(), mol)?,
        ))
    };
    let air_j = blown(1e6)? / 1e6; // numbers: solver
    let acid_j: f64 = acid.iter().map(|gas| joules(basis, gas)).sum();
    let quenched = |mol: f64| {
        let water = basis.molecules([(WATER, mol / 1e3)]);
        joules(
            basis,
            &basis.stream(water, COOLED_K, PASCAL[5], CaloricPhase::Liquid),
        )
    };
    let water_j = quenched(1e6) / 1e6; // numbers: solver
    let (train, oxygen, cleaned) = closed(&fresh, acid_j, air_j / AIR_OXYGEN, water_j)?;

    // All of the clean gas burnt with no oxygen left, and then the air that leaves the chimney's oxygen in the dry gas.
    let [h, s, _, c, n] = atoms(&cleaned.clean);
    let burnt = burns(&cleaned.clean);
    let nitrogen = n / 2.0 + burnt * (1.0 - AIR_OXYGEN) / AIR_OXYGEN;
    let spare = STACK.oxygen * (c + s + nitrogen) / (1.0 - STACK.oxygen / AIR_OXYGEN);
    let flue = [
        (CO2, c),
        (SO2, s),
        (WATER, h / 2.0),
        (N2, nitrogen + spare * (1.0 - AIR_OXYGEN) / AIR_OXYGEN),
        (O2, spare),
    ];
    let flue = basis.molecules(flue.map(|(ix, mol)| (ix, mol / 1e3)));
    let flue_j = warm(basis, &flue, STACK.kelvin);
    let tail_air = (burnt + spare) / AIR_OXYGEN;
    let brings_j = heat(&cleaned.clean, cleaned.absorbed.gas_out_k)? + tail_air * air_j;
    let asks_j = flue_j - brings_j;

    let liquid: f64 = train.liquid.iter().sum();
    let kept = [
        (sulfur_ix(), liquid / 8.0, CONDENSER_K), // numbers: exact
        (WATER, cleaned.water, COOLED_K),
    ];
    let kept = kept.map(|(ix, mol, kelvin)| Kept {
        ix,
        umol: (mol * 1e6).round_ties_even() as i64, // numbers: exact
        kelvin,
    });
    let sulfur = basis.molecules([(kept[0].ix, kept[0].umol as f64 / 1e9)]);
    let sulfur = basis.stream(sulfur, CONDENSER_K, PASCAL[5], CaloricPhase::Liquid);
    let air = [oxygen / AIR_OXYGEN, tail_air];
    let warmed_j = train.warmed_j.iter().sum::<f64>() + cleaned.warmed_j + cleaned.reboiled_j;
    let gives_j = acid_j + (air[0] + air[1]) * air_j + asks_j + warmed_j
        - flue_j
        - joules(basis, &sulfur)
        - quenched(cleaned.water)
        - cleaned.cooled_j;
    Ok(Plant {
        train,
        cleaned,
        air,
        asks_j,
        gives_j,
        kept,
    })
}

/// Tonnes of liquid sulfur in the hour.
pub fn tonnes(plant: &Plant) -> f64 {
    plant.train.liquid.iter().sum::<f64>() * 32.06 / 1e6 // numbers: exact
}

/// Atoms of sulfur in its own molecules behind the furnace, for each that came.
pub fn made_in_the_furnace(train: &Train) -> f64 {
    let gas = cooled_down(&train.flame);
    free_sulfur(&gas) / atoms(&gas)[SULFUR]
}

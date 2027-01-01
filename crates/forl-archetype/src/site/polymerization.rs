//! Polymerization: phosphoric acid on a solid joins the cracker's propylene and butenes to each other (plan §17.11; BD-119). Level 0, and unverified.
//!
//! The plan has no number for this unit. A patent prints two long pilot runs with propylene, which converted 69 and 89% of it, but to a heavier product than
//! gasoline. Here 89% of every olefin reacts. All polymer of an olefin weighs what the olefin weighed, so how much is made does not depend on how long the chains
//! get. Only the heat does. Two olefins join here: propylene to 1-hexene and butenes to 1-octene, because NASA tabulates those two. Longer and more branched
//! molecules, which a real unit makes too, would give off more heat.
//!
//! The refinery of this crate has no such unit, and nothing of it can be turned.

use super::alkylation;
use super::refinery::plant::plant;
use super::refinery::{Basis, DIESEL, More, cards};
use super::{conversion_card, gases, lump};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::l0::{L0KernelError, L0Operation, L0PhaseAssignment, L0VectorKernel};
use forl_flowsheet::network::{ComponentIx, ProcessStream};
use forl_thermo_bridge::naphtha::Lump;
use forl_thermo_bridge::records::{hexene, octene};
use forl_unitops::l0::{DeltaBaseFraction, L0Mode};
use std::collections::BTreeMap;

pub const CARD: &str = "card:poly:l0:pairs-of-olefins@1.0.0";

/// The patent's runs in `tests/fixtures/plant/figures.tsv`.
const PLANT: &str = "polymerization/manning";
/// Parts in which a conversion is counted. numbers: chosen
const PARTS: u64 = 1 << 40;
/// 390 psi above the air, Pa. numbers: published (the pilot runs)
const PASCAL: f64 = 2.79e6;

/// What the pairs become.
pub const POLYMER: [&str; 2] = ["hexene", "octene"];

/// The refinery's gases and the two polymers.
fn more() -> More {
    let mut gases = gases();
    gases.push((POLYMER[0].into(), vec![(1, 12), (6, 6)], hexene()));
    gases.push((POLYMER[1].into(), vec![(1, 16), (6, 8)], octene()));
    More {
        gases,
        ..More::default()
    }
}

pub fn basis() -> Basis {
    Basis::with_more("polymerization", PLANT.as_bytes(), Vec::new(), more())
}

/// Where a gas stands in [`basis`]. The ones that the alkylation has too stand in the same place there.
pub fn component(name: &str) -> ComponentIx {
    let gases = more().gases;
    let at = gases.iter().position(|gas| gas.0 == name);
    let at = at.unwrap_or_else(|| panic!("no {name} here"));
    ComponentIx(DIESEL.0 + at as u32)
}

/// How warm the pilot's reactors were at their inlets. Both ends of the unit stand there.
pub fn kelvin() -> f64 {
    plant(PLANT, "inlet_temperature") + 273.15
}

/// Everything leaves in one stream. What a plant's columns part behind the reactor is not here.
pub fn kernel(basis: &Basis) -> Result<L0VectorKernel<'_>, L0KernelError> {
    let card = cards().get(CARD).expect("a row of the table");
    let conversions = (0..).zip(&card.row().reactions).map(|(reaction, _)| {
        let base = plant(PLANT, "conversion_with_alcohol") / 100.0;
        let slopes = BTreeMap::new();
        (reaction, DeltaBaseFraction { base, slopes })
    });
    let mode = L0Mode {
        name: "usual".into(),
        conversions: conversions.collect(),
    };
    let card = conversion_card(basis, CARD, component, |_| true, Vec::new(), mode, PARTS);
    let gases = more().gases;
    let mut vapor: Vec<_> = gases.iter().map(|gas| component(&gas.0)).collect();
    vapor.extend([2, 3, 4, 5].map(|carbon| lump(Lump::Paraffin(carbon))));
    L0VectorKernel::new(
        &basis.layout,
        basis.unit(CARD),
        card.map_err(L0KernelError::Conversion)?,
        &basis.weights,
        &basis.caloric,
        1,
        L0PhaseAssignment {
            vapor_components: vapor,
            vapor_traces: Vec::new(),
        },
        L0Operation {
            mode: "usual".into(),
            attributes: BTreeMap::new(),
            temperature_k: kelvin(),
            pressure_pa: PASCAL,
            // It has to be cooled. Nobody printed how much its quench can take.
            heat_duty_j: [i64::MIN, 0],
        },
    )
}

/// The same olefins that the alkylation gets, so that the two can be held against each other.
pub fn feed(basis: &Basis) -> ProcessStream {
    let [olefins, ..] = alkylation::feed(basis, alkylation::RECYCLE_T);
    basis.stream(olefins.inventory, kelvin(), PASCAL, CaloricPhase::Vapor)
}

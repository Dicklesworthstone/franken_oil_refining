//! Alkylation: a strong acid joins isobutane and the cracker's light olefins to branched paraffins (plan §17.10; BD-119). Level 0.
//!
//! Each olefin takes one isobutane. A little propylene takes two and leaves as propane, and how much does is the only number here that comes from a printed
//! balance, Phillips's own. How much isobutane the unit needs and how much alkylate it makes follow from the atoms, so both can be held against that balance.
//!
//! Real alkylate is a mixture of dozens of branched paraffins. Two stand for all of them: 2-methylhexane for what comes of propylene and isooctane for what comes
//! of butenes. They hold as many atoms as the mixture's own molecules with seven and eight carbons. The acid and the oil that it dissolves are left out.
//!
//! A plant circulates far more isobutane than it uses. That loop is a third stream here. Without it the printed feed would fall short: it holds 205.29 parts of
//! isobutane, and one for each olefin makes 205.62.
//!
//! The refinery of this crate has no such unit.

use super::refinery::plant::plant;
use super::refinery::{Basis, DIESEL, More, cards};
use super::{conversion_card, gases, lump};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::l0::{L0KernelError, L0Operation, L0PhaseAssignment, L0VectorKernel};
use forl_flowsheet::network::{ComponentIx, MaterialAmount, ProcessStream, StreamInventory};
use forl_thermo_bridge::naphtha::Lump;
use forl_thermo_bridge::records::{isooctane, methylhexane};
use forl_unitops::l0::{DeltaBaseFraction, L0Mode};
use std::collections::BTreeMap;

pub const CARD: &str = "card:alky:l0:one-isobutane-for-each-olefin@1.0.0";

/// The licensor's balance in `tests/fixtures/plant/figures.tsv`.
const PLANT: &str = "alkylation/phillips";

/// Parts in which a conversion is counted, and the part of the propylene that stays, so that two roundings never ask for a molecule more than there is.
/// numbers: chosen
const PARTS: u64 = 1 << 40;
const STAYS: f64 = 1e-6;

/// All streams, K and Pa. The heat records of gases begin at 300 K, and every stream is priced as a gas. numbers: assumed
const KELVIN: f64 = 310.0;
const PASCAL: f64 = 1e5;

/// Isobutane that goes round, in tons beside the balance's feeds: about ten for each ton of olefins. What goes round comes out again. numbers: chosen
pub const RECYCLE_T: f64 = 2000.0;

/// Alkylate, by what stands for it.
pub const ALKYLATE: [&str; 2] = ["methylhexane", "isooctane"];
/// The balance prints the sum of the butenes. Each of these gets a third, which moves only the heat. numbers: assumed
const BUTENES: [&str; 3] = ["isobutene", "cis-2-butene", "trans-2-butene"];

/// The refinery's gases and the two that stand for alkylate.
fn more() -> More {
    let mut gases = gases();
    let paraffin = |carbon: u16| vec![(1, 2 * carbon + 2), (6, carbon)];
    gases.push((ALKYLATE[0].into(), paraffin(7), methylhexane()));
    gases.push((ALKYLATE[1].into(), paraffin(8), isooctane()));
    More {
        gases,
        ..More::default()
    }
}

pub fn basis() -> Basis {
    Basis::with_more("alkylation", PLANT.as_bytes(), Vec::new(), more())
}

/// Where a substance stands in [`basis`].
pub fn component(name: &str) -> ComponentIx {
    let light = ["methane", "ethane", "propane", "butane", "pentane"];
    if let Some(at) = light.iter().position(|&one| one == name) {
        return lump(Lump::Paraffin(at as u8 + 1));
    }
    let gases = more().gases;
    let at = gases.iter().position(|gas| gas.0 == name);
    let at = at.unwrap_or_else(|| panic!("no {name} here"));
    ComponentIx(DIESEL.0 + at as u32)
}

/// Grams in a mole of a hydrocarbon. numbers: published (IUPAC 2021)
pub fn molar(carbon: f64, hydrogen: f64) -> f64 {
    12.011 * carbon + 1.008 * hydrogen
}

/// The part of the propylene that the balance shows as propane.
pub fn to_propane() -> f64 {
    let of = |quantity: &str| plant(PLANT, quantity);
    let made = of("propane_yield_propane") - of("olefins_propane") - of("butanes_propane");
    made / molar(3.0, 8.0) / (of("olefins_propylene") / molar(3.0, 6.0))
}

/// Everything that comes leaves in one stream. What a plant's columns part behind the acid is not here.
pub fn kernel(basis: &Basis) -> Result<L0VectorKernel<'_>, L0KernelError> {
    let rows = &cards()
        .get(CARD)
        .expect("a row of the table")
        .row()
        .reactions;
    let conversions = (0..).zip(rows).map(|(reaction, row)| {
        let base = match row.name.as_str() {
            "propylene-to-propane" => to_propane(),
            "propylene" => 1.0 - to_propane() - STAYS,
            _ => 1.0,
        };
        let slopes = BTreeMap::new();
        (reaction, DeltaBaseFraction { base, slopes })
    });
    let mode = L0Mode {
        name: "usual".into(),
        conversions: conversions.collect(),
    };
    let layout = &basis.layout;
    // The olefin decides how far a reaction goes. There is always more isobutane than it needs.
    let olefin = |name: &str| name != "isobutane";
    let card = conversion_card(basis, CARD, component, olefin, Vec::new(), mode, PARTS);
    let gases = more().gases;
    let mut vapor: Vec<_> = gases.iter().map(|gas| component(&gas.0)).collect();
    vapor.extend(["ethane", "propane", "butane", "pentane"].map(component));
    L0VectorKernel::new(
        layout,
        basis.unit(CARD),
        card.map_err(L0KernelError::Conversion)?,
        &basis.weights,
        &basis.caloric,
        3,
        L0PhaseAssignment {
            vapor_components: vapor,
            vapor_traces: Vec::new(),
        },
        L0Operation {
            mode: "usual".into(),
            attributes: BTreeMap::new(),
            temperature_k: KELVIN,
            pressure_pa: PASCAL,
            // The acid has to be cooled. Nobody printed how much its cooler can take.
            heat_duty_j: [i64::MIN, 0],
        },
    )
}

/// The balance's two feeds, its numbers taken as tons: the olefins of a cracker, and saturated butanes. Then so many tons of isobutane that go round.
pub fn feed(basis: &Basis, recycle_t: f64) -> [ProcessStream; 3] {
    let of = |stream: &str, substance: &str| plant(PLANT, &format!("{stream}_{substance}"));
    let stream = |rows: Vec<(&str, f64, [f64; 2])>| {
        let rows = rows.into_iter().filter(|row| row.1 > 0.0);
        let rows = rows.map(|(name, tons, [carbon, hydrogen])| {
            let kmol = tons * 1e3 / molar(carbon, hydrogen);
            let amount = MaterialAmount::Species {
                umol: (kmol * 1e9).round_ties_even() as i64,
                carry_nmol: 0,
            };
            (component(name), amount)
        });
        let inventory = StreamInventory::new(&basis.layout, rows, []).expect("gases of the basis");
        basis.stream(inventory, KELVIN, PASCAL, CaloricPhase::Vapor)
    };
    let saturates = |from: &'static str| {
        [
            ("propane", of(from, "propane"), [3.0, 8.0]),
            ("isobutane", of(from, "isobutane"), [4.0, 10.0]),
            ("butane", of(from, "butane"), [4.0, 10.0]),
            ("pentane", of(from, "pentanes"), [5.0, 12.0]),
        ]
    };
    let mut olefins = vec![
        ("ethane", of("olefins", "ethane"), [2.0, 6.0]),
        ("propylene", of("olefins", "propylene"), [3.0, 6.0]),
    ];
    olefins.extend(saturates("olefins"));
    let each = of("olefins", "butenes") / BUTENES.len() as f64;
    olefins.extend(BUTENES.map(|name| (name, each, [4.0, 8.0])));
    let recycle = vec![("isobutane", recycle_t, [4.0, 10.0])];
    [
        stream(olefins),
        stream(saturates("butanes").into()),
        stream(recycle),
    ]
}

//! Isomerization: a platinum catalyst bends normal pentane and hexane into their branched isomers, which burn without knocking (plan §17; BD-119). Level 0.
//!
//! Sisak's refinery moved the outlet temperature of each of its two reactors in turn and printed five points for each: how much of the pentanes is isopentane, and
//! how much of the hexanes is 2,2-dimethylbutane. A line through each five is the vector. The first reactor works near equilibrium, so its lines fall as it gets
//! warmer. The second was too cold for that, and its lines rise.
//!
//! The feed brings normal pentane and hexane only, so that a conversion is the same as a ratio of the product. The paper does not print the methylpentanes. They
//! stay among the normal hexane here, and so do benzene, rings and hydrogen outside.
//!
//! The refinery of this crate has no such unit.

use super::refinery::plant::plant;
use super::refinery::{Basis, DIESEL, More, cards};
use super::{conversion_card, lump};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::l0::{L0KernelError, L0Operation, L0PhaseAssignment, L0VectorKernel};
use forl_flowsheet::network::{ComponentIx, ProcessStream};
use forl_thermo_bridge::hydrocarbons::Hydrocarbons;
use forl_thermo_bridge::naphtha::Lump;
use forl_thermo_bridge::records::{HeatRecord, isopentane};
use forl_unitops::l0::{DeltaBaseFraction, L0Mode, L0Variable};
use std::collections::BTreeMap;

pub const CARD: &str = "card:isom:l0:iso-ratios-of-sisak@1.0.0";

/// Parts in which a conversion is counted. numbers: chosen
const PARTS: u64 = 1 << 40;
/// The pressure of the second reactor is 31.4 bar. A gas that is ideal keeps its heat at every pressure. numbers: assumed
const PASCAL: f64 = 1e5;
/// How many points each table has.
pub const POINTS: usize = 5;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reactor {
    First,
    Second,
}

/// One printed point: the outlet, °C, and then isopentane in the pentanes and 2,2-dimethylbutane in the hexanes, %.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub outlet_c: f64,
    pub ratios: [f64; 2],
}

/// A straight line through points, by least squares: `middle[1] + slope (x - middle[0])`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Line {
    pub middle: [f64; 2],
    pub slope: f64,
}

impl Line {
    pub fn through(points: &[[f64; 2]]) -> Self {
        let many = points.len() as f64;
        let middle = [0, 1].map(|i| points.iter().map(|point| point[i]).sum::<f64>() / many);
        let [mut square, mut product] = [0.0; 2];
        for [x, y] in points {
            square += (x - middle[0]) * (x - middle[0]);
            product += (x - middle[0]) * (y - middle[1]);
        }
        let slope = product / square;
        Self { middle, slope }
    }

    pub fn at(&self, x: f64) -> f64 {
        self.middle[1] + self.slope * (x - self.middle[0])
    }
}

impl Reactor {
    fn case(self) -> &'static str {
        match self {
            Self::First => "isomerization/sisak-first",
            Self::Second => "isomerization/sisak-second",
        }
    }

    /// As the paper's table has them.
    pub fn points(self) -> [Point; POINTS] {
        std::array::from_fn(|at| {
            let of = |quantity: &str| plant(self.case(), &format!("{}_{quantity}", at + 1));
            Point {
                outlet_c: of("outlet"),
                ratios: [of("isopentane"), of("neohexane")],
            }
        })
    }

    /// Isopentane and 2,2-dimethylbutane, % of their paraffins, over the outlet's temperature.
    pub fn lines(self) -> [Line; 2] {
        let points = self.points();
        [0, 1].map(|i| Line::through(&points.map(|point| [point.outlet_c, point.ratios[i]])))
    }

    /// The coldest and the warmest outlet that was tried, °C.
    pub fn range_c(self) -> [f64; 2] {
        let outlets = self.points().map(|point| point.outlet_c);
        [
            outlets.into_iter().fold(f64::INFINITY, f64::min),
            outlets.into_iter().fold(f64::NEG_INFINITY, f64::max),
        ]
    }
}

/// 2,3-dimethylbutane, % of the hexanes at every temperature.
pub fn diisopropyl() -> f64 {
    plant("isomerization/sisak-first", "diisopropyl")
}

/// The gas of an isomer of hexane: ChemSep's heat capacity as a line between 300 and 500 K, and the heat of formation that NIST prints.
fn dimethylbutane(name: &str) -> HeatRecord {
    let gas = Hydrocarbons::new(&[name]).expect("a substance of the table");
    let heat = |kelvin: f64| gas.ideal_j_mol(kelvin, &[1.0]).expect("inside its range");
    let [cold, middle, warm] = [300.0, 400.0, 500.0].map(heat);
    // The line whose heat meets all three.
    let slope = (warm - 2.0 * middle + cold) / 1e4;
    let level = (warm - cold) / 200.0 - 400.0 * slope;
    let gas_constant = 8.314_462_618;
    let record = HeatRecord::line(level / gas_constant, slope / gas_constant, [300.0, 500.0]);
    let formation = plant(
        "isomerization/nist",
        &format!("{}_formation", name.replace(',', ".")),
    );
    record
        .expect("a heat capacity that rises")
        .raised(formation * 1e3)
}

const NAMES: [&str; 3] = ["isopentane", "neohexane", "diisopropyl"];

/// The refinery's molecules and the three isomers, of which two go by their old names: 2,2-dimethylbutane is neohexane and 2,3-dimethylbutane diisopropyl.
pub fn basis() -> Basis {
    let paraffin = |carbon: u16| vec![(1, 2 * carbon + 2), (6, carbon)];
    let records = [
        isopentane(),
        dimethylbutane("2,2-dimethylbutane"),
        dimethylbutane("2,3-dimethylbutane"),
    ];
    let gases = NAMES.into_iter().zip([5, 6, 6]).zip(records);
    let gases = gases.map(|((name, carbon), record)| (name.into(), paraffin(carbon), record));
    let more = More {
        gases: gases.collect(),
        ..More::default()
    };
    Basis::with_more("isomerization", b"sisak-v1", Vec::new(), more)
}

/// Where a substance stands in [`basis`].
pub fn component(name: &str) -> ComponentIx {
    match name {
        "pentane" => lump(Lump::Paraffin(5)),
        "hexane" => lump(Lump::Paraffin(6)),
        _ => {
            let at = NAMES.iter().position(|one| *one == name);
            ComponentIx(DIESEL.0 + at.unwrap_or_else(|| panic!("no {name} here")) as u32)
        }
    }
}

/// One of the two reactors with this outlet temperature, °C. What lies outside of what was tried is refused.
pub fn kernel(
    basis: &Basis,
    reactor: Reactor,
    outlet_c: f64,
) -> Result<L0VectorKernel<'_>, L0KernelError> {
    let lines = reactor.lines();
    let outlet = L0Variable {
        name: "outlet_c".into(),
        reference: lines[0].middle[0],
        bounds: reactor.range_c(),
    };
    let sloped = |line: Line| DeltaBaseFraction {
        base: line.middle[1] / 100.0,
        slopes: BTreeMap::from([(outlet.name.clone(), line.slope / 100.0)]),
    };
    let rows = &cards()
        .get(CARD)
        .expect("a row of the table")
        .row()
        .reactions;
    let conversions = (0..).zip(rows).map(|(reaction, row)| {
        let line = match row.name.as_str() {
            "isopentane" => sloped(lines[0]),
            "neohexane" => sloped(lines[1]),
            _ => DeltaBaseFraction {
                base: diisopropyl() / 100.0,
                slopes: BTreeMap::new(),
            },
        };
        (reaction, line)
    });
    let mode = L0Mode {
        name: "measured".into(),
        conversions: conversions.collect(),
    };
    let normal = |name: &str| ["pentane", "hexane"].contains(&name);
    let card = conversion_card(basis, CARD, component, normal, vec![outlet], mode, PARTS);
    let mut vapor = vec![component("pentane"), component("hexane")];
    vapor.extend(NAMES.map(component));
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
            mode: "measured".into(),
            attributes: BTreeMap::from([("outlet_c".into(), outlet_c)]),
            temperature_k: outlet_c + 273.15,
            pressure_pa: PASCAL,
            heat_duty_j: [i64::MIN, i64::MAX],
        },
    )
}

/// So many kilomoles of normal pentane and of normal hexane at the temperature of the outlet.
pub fn feed(basis: &Basis, kmol: [f64; 2], outlet_c: f64) -> ProcessStream {
    let normal = ["pentane", "hexane"].map(component);
    let inventory = basis.molecules(normal.into_iter().zip(kmol));
    basis.stream(inventory, outlet_c + 273.15, PASCAL, CaloricPhase::Vapor)
}

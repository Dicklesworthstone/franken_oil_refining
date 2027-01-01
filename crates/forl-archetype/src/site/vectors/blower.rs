//! Asphalt blowing: air bubbles through a hot residue and takes hydrogen from it, and what stays is harder (plan §17; BD-119). Level 0.
//!
//! A patent prints five runs in small stills: how much air had gone through, how much oxygen the gas still held and where the asphalt softened. From the first
//! two follows how much oxygen was used. By the air alone, a run at 200 °C and one at 250 °C end ten degrees apart. By the oxygen that they used they end within
//! two. So the unit is told by its oxygen, and the run at 200 °C is its vector.
//!
//! All oxygen leaves as water here. The Bureau of Standards quotes that only a small part stays in the asphalt. Left out are the carbon dioxide that some of it
//! becomes, and the oil that the air carries off: half a kilogram to a kilogram from 100 kg in the Bureau's stirred stills.

use super::super::crudes::heat_record;
use super::super::refinery::plant::plant;
use super::super::refinery::{Basis, DIESEL, More, N2, O2, WATER, grams};
use super::{BOILS_C, CARDS, CLOSES_WITHIN, hydrogen, oil};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::{ComponentIx, ProcessStream};
use forl_flowsheet::yields::{
    Holds, Oxygen, Product, YieldError, YieldKernel, YieldOperation, YieldVector,
};
use forl_unitops::l0::{DeltaBaseFraction, L0Mode, L0Variable};
use std::collections::BTreeMap;

pub const BLOWN: ComponentIx = ComponentIx(DIESEL.0 + 1);

/// Oxygen in dry air, by volume. numbers: published
pub const AIR: f64 = 0.2095;
/// Kilograms of oxygen in 100 kg of asphalt for each liter in a kilogram. The patent does not say how warm its liters are: here 0 °C, at one atmosphere.
/// numbers: assumed
const PER_LITER: f64 = 31.998 / 22.414 / 10.0;
/// The still, K and Pa. numbers: published (the run at 200 °C)
const KELVIN: f64 = 473.15;
const PASCAL: f64 = 101_325.0;

/// A run of the patent, and which of its columns print what the gas held and where the asphalt softened.
#[derive(Clone, Copy, Debug)]
pub struct Run {
    pub case: &'static str,
    gas: &'static [usize],
    asphalt: &'static [usize],
}

/// Stirred, at 200 °C. This one is the vector.
pub const STIRRED_200: Run = Run {
    case: "asphalt/stirred-200",
    gas: &[1, 2, 3, 4, 5, 6],
    asphalt: &[1, 2, 3, 4, 5, 6],
};
/// Stirred, at 250 °C.
pub const STIRRED_250: Run = Run {
    case: "asphalt/stirred-250",
    gas: &[1, 2, 3],
    asphalt: &[1, 2, 3],
};
/// Not stirred, at 250 °C.
pub const STILL_250: Run = Run {
    case: "asphalt/still-250",
    gas: &[1, 2, 3, 4, 5, 6],
    asphalt: &[1, 5, 6],
};
/// A jet of asphalt draws the air in, at 250 °C. Its gas was read at the end only.
pub const JET: Run = Run {
    case: "asphalt/jet",
    gas: &[4, 5],
    asphalt: &[1, 2, 4, 5],
};
/// The same jet without its dip tube, from 189 to 249 °C.
pub const BARE_JET: Run = Run {
    case: "asphalt/bare-jet",
    gas: &[2, 3, 4, 5, 6, 7],
    asphalt: &[1, 3, 4, 5, 7],
};

/// A reading of the asphalt.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reading {
    /// Liters of air for a kilogram of asphalt since the start.
    pub air: f64,
    /// Kilograms of oxygen that 100 kg of asphalt used up since the start.
    pub oxygen: f64,
    pub softens_c: f64,
}

/// A value between the points of a table, and the nearest one outside of them.
fn between(points: &[[f64; 2]], x: f64) -> f64 {
    let after = points.partition_point(|point| point[0] < x);
    match (after.checked_sub(1).map(|at| points[at]), points.get(after)) {
        (Some([x0, y0]), Some([x1, y1])) => y0 + (y1 - y0) * (x - x0) / (x1 - x0),
        (Some(last), None) => last[1],
        (None, first) => first.expect("a point")[1],
    }
}

impl Run {
    fn of(&self, column: usize, quantity: &str) -> f64 {
        plant(self.case, &format!("{column}_{quantity}"))
    }

    /// Nitrogen passes unchanged, so the oxygen that is missing beside it was used. A reading of the gas counts from half way to its neighbors.
    pub fn readings(&self) -> Vec<Reading> {
        let used = self.gas.iter().map(|&column| {
            let held = self.of(column, "oxygen") / 100.0;
            let left = (1.0 - AIR) * held / (1.0 - held);
            [self.of(column, "air"), AIR - left]
        });
        let used: Vec<_> = used.collect();
        let last = self.asphalt.iter().chain(self.gas).max().copied();
        let mut total = 0.0;
        let mut before = [0.0, between(&used, 0.0)];
        let mut readings = Vec::new();
        for column in 1..=last.expect("a column") {
            let air = self.of(column, "air");
            let here = [air, between(&used, air)];
            total += (here[0] - before[0]) * (here[1] + before[1]) / 2.0;
            before = here;
            if self.asphalt.contains(&column) {
                readings.push(Reading {
                    air,
                    oxygen: total * PER_LITER,
                    softens_c: self.of(column, "softens"),
                });
            }
        }
        readings
    }
}

/// Where the asphalt of [`STIRRED_200`] softens, °C, once 100 kg of it have used up so many kilograms of oxygen. `None` beyond what the run used.
pub fn softens_c(oxygen: f64) -> Option<f64> {
    let points: Vec<_> = (STIRRED_200.readings().iter())
        .map(|one| [one.oxygen, one.softens_c])
        .collect();
    let most = points.last().expect("a reading")[0];
    (0.0..=most)
        .contains(&oxygen)
        .then(|| between(&points, oxygen))
}

/// The refinery's molecules, the asphalt that comes and the one that was blown. What the asphalt is made of was not printed. It is that of a flux from
/// Tía Juana in the Bureau's list, which softens at 40 °C like the patent's.
pub fn basis() -> Basis {
    let density = plant("asphalt/tia-juana", "gravity");
    let oils = ["flux", "blown"].map(|name| {
        let record = heat_record(density, BOILS_C[0]);
        (format!("asphalt-{name}"), record)
    });
    let more = More {
        oils: oils.into(),
        ..More::default()
    };
    Basis::with_more("asphalt", b"stirred-200", Vec::new(), more)
}

/// Two molecules of water for each of oxygen, and the asphalt weighs less by their hydrogen.
pub fn yields() -> YieldVector {
    let most = STIRRED_200.readings().last().expect("a reading").oxygen;
    let oxygen = L0Variable {
        name: "oxygen".into(),
        reference: 0.0,
        bounds: [0.0, most],
    };
    let water = 2.0 * grams(&[(1, 2), (8, 1)]) / grams(&[(8, 2)]);
    let line = |base, slope| DeltaBaseFraction {
        base,
        slopes: BTreeMap::from([(oxygen.name.clone(), slope)]),
    };
    let mode = L0Mode {
        name: "measured".into(),
        conversions: BTreeMap::from([(0, line(0.0, water)), (1, line(100.0, 1.0 - water))]),
    };
    let products = vec![
        Product {
            name: "water".into(),
            component: WATER,
            holds: Holds::Molecules,
        },
        Product {
            name: "blown asphalt".into(),
            component: BLOWN,
            holds: Holds::Oil {
                // It gets what the water leaves.
                hydrogen: flux()[0],
                beside: [1.0; 5],
            },
        },
    ];
    YieldVector {
        variables: BTreeMap::from([(oxygen.name.clone(), oxygen)]),
        modes: BTreeMap::from([(mode.name.clone(), mode)]),
        products,
        hydrogen: None,
        oxygen: Some(Oxygen {
            component: O2,
            takes: [0.0, most + 1e-6],
        }),
        closes_within: CLOSES_WITHIN,
    }
}

/// Hydrogen, sulfur and nitrogen in 100 of the asphalt that comes. Its nitrogen was not printed.
fn flux() -> [f64; 3] {
    let of = |quantity: &str| plant("asphalt/tia-juana", quantity);
    let sulfur = of("sulfur");
    [hydrogen(of("gravity"), sulfur), sulfur, 0.0]
}

/// The still in which 100 kg of asphalt use up so many kilograms of oxygen.
pub fn blower(basis: &Basis, oxygen: f64) -> Result<YieldKernel<'_>, YieldError> {
    let operation = YieldOperation {
        mode: "measured".into(),
        inputs: BTreeMap::from([("oxygen".into(), oxygen)]),
        kelvin: KELVIN,
        pascal: PASCAL,
    };
    YieldKernel::new(
        &basis.unit(CARDS[4]),
        &basis.layout,
        yields(),
        operation,
        &basis.weights,
        &basis.caloric,
    )
}

/// A metric ton of asphalt as hot as the still, and so many liters of cold dry air for each kilogram of it.
pub fn feed(basis: &Basis, liters: f64) -> [ProcessStream; 2] {
    let kmol = liters / 22.414;
    let air = basis.molecules([(O2, kmol * AIR), (N2, kmol * (1.0 - AIR))]);
    [
        oil(basis, 1e3, flux(), KELVIN),
        basis.stream(air, 300.0, PASCAL, CaloricPhase::Vapor),
    ]
}

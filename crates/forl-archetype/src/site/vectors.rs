//! Units that FORL has no model of, each as a vector of yields from a plant's own day (plan §17; BD-119). Level 0.
//!
//! The refinery of this crate has none of them. A vector tells what one plant made of one oil. What FORL adds is the last atom: the oil's own elements decide
//! how much of each product there is and how much hydrogen goes in (`forl_flowsheet::yields`), and the day's measured hydrogen says how well.

use super::crudes::{attributed, heat_record};
use super::lump;
use super::refinery::plant::plant;
use super::refinery::{Basis, DIESEL, H2, H2S, More, grams};
use forl_flowsheet::coker;
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::{ComponentIx, ProcessStream, StreamInventory};
use forl_flowsheet::yields::{
    Holds, Hydrogen, Product, YieldError, YieldKernel, YieldOperation, YieldVector,
};
use forl_thermo_bridge::naphtha::Lump;
use forl_thermo_bridge::sulfur;
use forl_unitops::l0::{DeltaBaseFraction, L0Mode, L0Variable};
use std::collections::BTreeMap;

pub mod blower;
pub mod visbreaker;

/// The cards of the units here. None of them is in the refinery.
pub const CARDS: [&str; 5] = [
    "card:hcu:l0:yields-of-a-gas-oil@1.0.0",
    "card:sda:l0:yields-of-a-pilot-plant@1.0.0",
    "card:lube:l0:furfural-raffinates-of-kuwait@1.0.0",
    "card:visb:l0:yields-of-cartagena@1.0.0",
    "card:asphaltblow:l0:oxygen-of-a-stirred-still@1.0.0",
];

/// The plant's case in `tests/fixtures/plant/figures.tsv`.
const PLANT: &str = "hydrocracker/chang";

/// The oil and what the plant makes of it, in the order of their components from [`DIESEL`] on. Ammonia stands behind them.
const OILS: [&str; 5] = ["feed", "light_naphtha", "heavy_naphtha", "diesel", "bottom"];

pub const AMMONIA: ComponentIx = ComponentIx(DIESEL.0 + OILS.len() as u32);

/// A substance of the gases, its atoms, and kilograms in a cubic meter of its liquid at 60 °F where the liquefied gas holds it. Butane is half isobutane, which
/// the plant does not part. numbers: published (NIST Chemistry WebBook, saturated liquids at 288.71 K)
type Light = (&'static str, &'static [(u8, u16)], f64);
const LIGHT: [Light; 8] = [
    ("nitrogen", &[(7, 2)], 0.0),
    ("hydrogen_sulfide", &[(1, 2), (16, 1)], 798.06),
    ("hydrogen", &[(1, 2)], 0.0),
    ("methane", &[(1, 4), (6, 1)], 0.0),
    ("ethane", &[(1, 6), (6, 2)], 355.92),
    ("propane", &[(1, 8), (6, 3)], 506.68),
    ("butane", &[(1, 10), (6, 4)], (583.62 + 562.27) / 2.0),
    ("pentane", &[(1, 12), (6, 5)], 630.51),
];

/// How far the oil's gravity may be from that day's, how far a product from its yield, and how much hydrogen 100 kg of oil may take up, in kilograms.
/// numbers: assumed (no second oil was measured)
const GRAVITY_WITHIN: f64 = 0.01;
const CLOSES_WITHIN: f64 = 0.5;
const TAKES: [f64; 2] = [0.0, 3.5];

fn day(quantity: &str) -> f64 {
    plant(PLANT, quantity)
}

fn of(oil: &str, quantity: &str) -> f64 {
    day(&format!("{oil}_{quantity}"))
}

/// Hydrogen in an oil that was not cracked without hydrogen, wt%: the Bureau of Standards' law for the part that is no sulfur. The Bureau does not say whether
/// it means that part or the whole oil. On the twelve cuts of Leona and Merey from gas oil up, whose hydrogen was measured, it misses by 0.15 this way and by
/// 0.22 the other.
pub fn hydrogen(gravity: f64, sulfur: f64) -> f64 {
    coker::hydrogen(gravity) * (1.0 - sulfur / 100.0)
}

/// The refinery's molecules with ammonia, the hydrocracker's oil and its products.
pub fn hydrocracker_basis() -> Basis {
    let oils = OILS.map(|oil| {
        let record = heat_record(of(oil, "gravity"), of(oil, "boiling_point_50_percent"));
        (format!("hydrocracker-{}", oil.replace('_', "-")), record)
    });
    let ammonia = sulfur::record(sulfur::NH3);
    let more = More {
        oils: oils.into(),
        gases: vec![("NH3".into(), vec![(1, 3), (7, 1)], ammonia)],
        liquids: Vec::new(),
    };
    Basis::with_more("hydrocracker", b"chang-v1", Vec::new(), more)
}

/// Kilograms of each of [`LIGHT`] in an hour of both fuel gases and the liquefied gas.
fn light_ends() -> [f64; LIGHT.len()] {
    let mut made = [0.0; LIGHT.len()];
    for gas in ["fuel_gas_1", "fuel_gas_2", "lpg"] {
        let weights = LIGHT.map(|(name, atoms, density)| {
            let one = if gas == "lpg" { density } else { grams(atoms) };
            of(gas, name) * one
        });
        let all: f64 = weights.iter().sum();
        for (made, weight) in made.iter_mut().zip(weights) {
            *made += day(gas) * weight / all;
        }
    }
    made
}

/// What 100 kg of the day's gas oil became. Hydrogen sulfide is counted from the sulfur that the oils no longer hold: the gases and the amine together show
/// three fifths of it, and the sour water was not analyzed.
pub fn hydrocracker_yields() -> YieldVector {
    let feed = day("feed");
    let made = light_ends();
    let mut products = Vec::new();
    let mut lines = Vec::new();
    let mut add = |name: &str, component, holds, line| {
        let name = name.replace('_', " ");
        products.push(Product {
            name,
            component,
            holds,
        });
        lines.push(line);
    };
    for carbon in 1..=5 {
        let (name, ..) = LIGHT[2 + carbon];
        let component = lump(Lump::Paraffin(carbon as u8));
        add(
            name,
            component,
            Holds::Molecules,
            made[2 + carbon] / feed * 100.0,
        );
    }
    let products_of_oil = &OILS[1..];
    let gone = |quantity: &str, fed: f64| {
        let kept = products_of_oil
            .iter()
            .map(|oil| day(oil) * of(oil, quantity));
        100.0 - 100.0 * kept.sum::<f64>() / (feed * fed)
    };
    let sulfur = gone("sulfur", day("feed_sulfur"));
    let nitrogen = gone("nitrogen", day("feed_nitrogen") / 1e4);
    add("hydrogen_sulfide", H2S, Holds::Takes(2), sulfur);
    add("ammonia", AMMONIA, Holds::Takes(3), nitrogen);
    for (oil, component) in products_of_oil.iter().zip(DIESEL.0 + 1..) {
        let sulfur = of(oil, "sulfur");
        let holds = Holds::Oil {
            hydrogen: hydrogen(of(oil, "gravity"), sulfur),
            // Oxygen was not measured. Metals stay on the catalyst, for which the vector has no product.
            beside: [sulfur, of(oil, "nitrogen"), 1.0, 0.0, 0.0],
        };
        add(oil, ComponentIx(component), holds, day(oil) / feed * 100.0);
    }

    let hydrogen = Hydrogen {
        component: H2,
        takes: TAKES,
    };
    measured(day("feed_gravity"), products, lines, Some(hydrogen))
}

/// A vector of one measured run, for oils of almost the gravity that the run had.
fn measured(
    gravity: f64,
    products: Vec<Product>,
    lines: Vec<f64>,
    hydrogen: Option<Hydrogen>,
) -> YieldVector {
    let gravity = L0Variable {
        name: "specific_gravity".into(),
        reference: gravity,
        bounds: [gravity - GRAVITY_WITHIN, gravity + GRAVITY_WITHIN],
    };
    let flat = |base| DeltaBaseFraction {
        base,
        slopes: BTreeMap::new(),
    };
    let mode = L0Mode {
        name: "measured".into(),
        conversions: (0..).zip(lines.into_iter().map(flat)).collect(),
    };
    YieldVector {
        variables: BTreeMap::from([(gravity.name.clone(), gravity)]),
        modes: BTreeMap::from([(mode.name.clone(), mode)]),
        products,
        hydrogen,
        oxygen: None,
        closes_within: CLOSES_WITHIN,
    }
}

/// The hydrocracker for an oil of this gravity. Its products leave at 320 K and a bar.
pub fn hydrocracker(basis: &Basis, gravity: f64) -> Result<YieldKernel<'_>, YieldError> {
    kernel(basis, CARDS[0], hydrocracker_yields(), gravity, 320.0)
}

fn kernel<'a>(
    basis: &'a Basis,
    card: &str,
    vector: YieldVector,
    gravity: f64,
    kelvin: f64,
) -> Result<YieldKernel<'a>, YieldError> {
    let operation = YieldOperation {
        mode: "measured".into(),
        inputs: BTreeMap::from([("specific_gravity".into(), gravity)]),
        kelvin,
        pascal: 1e5,
    };
    YieldKernel::new(
        &basis.unit(card),
        &basis.layout,
        vector,
        operation,
        &basis.weights,
        &basis.caloric,
    )
}

/// An hour of the day's gas oil, and an hour of its make-up as if it were pure hydrogen.
pub fn hydrocracker_day(basis: &Basis) -> [ProcessStream; 2] {
    let sulfur = day("feed_sulfur");
    let nitrogen = day("feed_nitrogen") / 1e4;
    let hydrogen = hydrogen(day("feed_gravity"), sulfur);
    let gas = basis.molecules([(H2, day("hydrogen_make_up") / CUBIC_METERS)]);
    [
        oil(basis, day("feed"), [hydrogen, sulfur, nitrogen], 320.0),
        basis.stream(gas, 320.0, 1e5, CaloricPhase::Vapor),
    ]
}

/// Kilograms of a vector's feed with these parts of hydrogen, sulfur and nitrogen in 100. All else is carbon.
pub fn oil(basis: &Basis, kilograms: f64, held: [f64; 3], kelvin: f64) -> ProcessStream {
    let [hydrogen, sulfur, nitrogen] = held;
    let carbon = 100.0 - hydrogen - sulfur - nitrogen;
    let held = [carbon, hydrogen, sulfur, nitrogen, 0.0, 0.0, 0.0];
    let oil = [(DIESEL, attributed(kilograms, held))];
    let oil = StreamInventory::new(&basis.layout, oil, []).expect("an oil of this layout");
    basis.stream(oil, kelvin, 1e5, CaloricPhase::Liquid)
}

/// A kilomole of gas at 15 °C and one atmosphere. numbers: exact
pub const CUBIC_METERS: f64 = 8.314_462_618 * 288.15 / 101.325;

/// A unit that parts an oil in two and lets nothing react, on the oil of one printed run.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Parting {
    /// A pilot plant that takes the asphaltenes out of a vacuum residue with butane and pentane: residue `a` or `b`.
    Deasphalter(&'static str),
    /// Furfural takes the aromatic part out of a fraction for lubricating oil: one of [`FRACTIONS`].
    Extraction(&'static str),
}

/// Kuwait's fractions for lubricating oil, each as it was distilled and after hydrogen had taken its sulfur.
pub const FRACTIONS: [&str; 8] = [
    "light-virgin",
    "light-treated",
    "medium-virgin",
    "medium-treated",
    "heavy-virgin",
    "heavy-treated",
    "residuum-virgin",
    "residuum-treated",
];

/// An oil of a run. `part` counts kilograms from 100 kg of the feed.
#[derive(Clone, Copy, Debug)]
pub struct Oil {
    pub part: f64,
    pub gravity: f64,
    pub sulfur: f64,
}

/// Where the middle of a vacuum residue and of an oil for lubrication boils, °C. It only moves the heat that warms them, and nothing here gets warmer.
/// numbers: assumed
const BOILS_C: [f64; 2] = [600.0, 450.0];

impl Parting {
    /// The feed, then the better oil, then the rest. The rest's gravity follows from the other two, because volumes add up.
    pub fn oils(self) -> [Oil; 3] {
        let (feed, [part, gravity, sulfur], last) = match self {
            Self::Deasphalter(run) => {
                let residue = |quantity: &str| plant(&format!("coker/us-6673234-{run}"), quantity);
                let oil = |quantity: &str| plant(&format!("coker/us-6673234-oil-{run}"), quantity);
                let split =
                    |quantity: &str| plant(&format!("deasphalter/us-6673234-{run}"), quantity);
                (
                    [residue("density"), residue("sulfur")],
                    [split("oil"), oil("density"), oil("sulfur")],
                    split("asphalt_sulfur"),
                )
            }
            Self::Extraction(fraction) => {
                let of = |quantity: &str| plant(&format!("lube/us-4085036-{fraction}"), quantity);
                let gravity = |quantity: &str| 141.5 / (131.5 + of(quantity));
                let [feed, raffinate] = [gravity("feed_gravity"), gravity("raffinate_gravity")];
                let part = of("raffinate") * raffinate / feed;
                (
                    [feed, of("feed_sulfur")],
                    [part, raffinate, of("raffinate_sulfur")],
                    of("extract_sulfur"),
                )
            }
        };
        let rest = 100.0 - part;
        let volume = 100.0 / feed[0] - part / gravity;
        let oils = [
            (100.0, feed[0], feed[1]),
            (part, gravity, sulfur),
            (rest, rest / volume, last),
        ];
        oils.map(|(part, gravity, sulfur)| Oil {
            part,
            gravity,
            sulfur,
        })
    }

    fn names(self) -> [&'static str; 3] {
        match self {
            Self::Deasphalter(_) => ["vacuum-residue", "deasphalted-oil", "asphalt"],
            Self::Extraction(_) => ["distillate", "raffinate", "extract"],
        }
    }

    /// The refinery's molecules with the unit's three oils.
    pub fn basis(self) -> Basis {
        let (name, boils_c) = match self {
            Self::Deasphalter(_) => ("deasphalter", BOILS_C[0]),
            Self::Extraction(_) => ("extraction", BOILS_C[1]),
        };
        let oils = self.names().into_iter().zip(self.oils());
        let more = More {
            oils: oils
                .map(|(name, oil)| (name.into(), heat_record(oil.gravity, boils_c)))
                .collect(),
            ..More::default()
        };
        Basis::with_more(name, format!("{self:?}").as_bytes(), Vec::new(), more)
    }

    pub fn yields(self) -> YieldVector {
        let [feed, products @ ..] = self.oils();
        let [_, names @ ..] = self.names();
        let product = |at: usize| {
            let Oil {
                gravity, sulfur, ..
            } = products[at];
            Product {
                name: names[at].into(),
                component: ComponentIx(DIESEL.0 + 1 + at as u32),
                holds: Holds::Oil {
                    hydrogen: hydrogen(gravity, sulfur),
                    beside: [sulfur, sulfur, sulfur, 0.0, 0.0],
                },
            }
        };
        let parts = products.map(|oil| oil.part).into();
        measured(feed.gravity, (0..2).map(product).collect(), parts, None)
    }

    /// The unit for an oil of this gravity. Its products leave at 400 K and a bar.
    pub fn kernel(self, basis: &Basis, gravity: f64) -> Result<YieldKernel<'_>, YieldError> {
        let card = match self {
            Self::Deasphalter(_) => CARDS[1],
            Self::Extraction(_) => CARDS[2],
        };
        kernel(basis, card, self.yields(), gravity, 400.0)
    }

    /// A metric ton of the run's oil.
    pub fn feed(self, basis: &Basis) -> ProcessStream {
        let [
            Oil {
                gravity, sulfur, ..
            },
            ..,
        ] = self.oils();
        let held = [hydrogen(gravity, sulfur), sulfur, 0.0];
        oil(basis, 1e3, held, 400.0)
    }
}

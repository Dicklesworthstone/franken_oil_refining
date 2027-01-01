//! The refinery as a planner sees it: for every unit a vector of yields, and nothing that knows why (plan §13.4, §16.2.8; BD-119). Level 0.
//!
//! Who buys crude for a refinery does not run its towers. They have a table of what each unit made in an earlier hour, and of how that moved when another crude
//! came. `planner.tsv` is that table. It was written down from two hours of [`super::site`], one on Leona and one with a fifth of Merey. Between the two a unit's
//! yields and what its products hold go along a line over the sulfur in its feed. The naphthas hold none, so their units make at any time what they made of Leona's.
//!
//! From the elements of a crude [`plan`] tells every stream behind it, unit by unit, and no unit loses an atom of its feed. What no planner can tell is what a
//! lever does, since no lever stands in the table. The rest of the difference is the bend between the two hours. Both are what a manager can still find out (plan
//! §24.3), so the cards of these vectors name the card by which the refinery itself runs the unit.
//!
//! Masses and elements are meant here, and no heat: each product counts as an oil of the crude's gravity.
//!
//! numbers: fitted (two hours of the refinery)

use super::choice::{self, Refusal};
use super::site::refinery::{Basis, CH4, CO, CO2, DIESEL, H2, H2S, More, N2, O2, WATER};
use super::site::{self, Whole, conversion_card, crudes, own_gas};
use forl_flowsheet::network::caloric::CaloricPhase;
use forl_flowsheet::network::l0::{L0KernelError, L0Operation, L0PhaseAssignment, L0VectorKernel};
use forl_flowsheet::network::{ComponentIx, MaterialAmount, ProcessStream, StreamInventory};
use forl_flowsheet::yields::{
    Holds, Hydrogen, Product, YieldError, YieldKernel, YieldOperation, YieldVector,
};
use forl_thermo_bridge::sulfur::liquid_record;
use forl_unitops::l0::{DeltaBaseFraction, L0Mode, L0Variable};
use std::collections::BTreeMap;
use std::sync::LazyLock;

/// The planner's cards. In the refinery itself every one of these units runs on another.
pub const CARDS: [&str; 11] = [
    "card:cdu:l0:two-hours-of-its-cuts@1.0.0",
    "card:gasplant:l0:one-split-of-the-naphtha@1.0.0",
    "card:reformer:l0:yields-at-one-severity@1.0.0",
    "card:vdu:l0:two-hours-of-its-cuts@1.0.0",
    "card:coker:l0:two-hours-of-its-drums@1.0.0",
    "card:fcc:l0:two-hours-of-its-riser@1.0.0",
    "card:gasplant:l0:two-hours-of-its-recovery@1.0.0",
    "card:ht:l0:two-hours-of-its-diesel@1.0.0",
    "card:amine:l0:two-hours-of-its-wash@1.0.0",
    HYDROGEN_PLANT,
    SULFUR_PLANT,
];
const HYDROGEN_PLANT: &str = "card:smr:l0:one-yield-of-hydrogen@1.0.0";
const SULFUR_PLANT: &str = "card:sru:l0:one-yield-of-sulfur@1.0.0";

/// Carbon, hydrogen, sulfur, nitrogen, oxygen, nickel and vanadium, µmol.
pub type Atoms = [i64; 7];
/// The same in metric tons.
pub type Tonnes = [f64; 7];
const NUMBERS: [usize; 7] = [6, 1, 16, 7, 8, 28, 23];
/// numbers: published (IUPAC 2021)
const GRAMS: Tonnes = [12.011, 1.008, 32.06, 14.007, 15.999, 58.693, 50.942];
const SULFUR: usize = 2;

pub fn tonnes(atoms: &Atoms) -> Tonnes {
    std::array::from_fn(|i| atoms[i] as f64 * GRAMS[i] / 1e12)
}

fn sulfur_percent(held: &Tonnes) -> f64 {
    100.0 * held[SULFUR] / held.iter().sum::<f64>()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Is {
    /// An oil or a gas of which only the weight and the elements are known.
    Lump,
    /// Hydrogen gas.
    Hydrogen,
    /// Hydrogen sulfide.
    Sulfide,
}

/// What a unit makes, and the refinery's outlets where it leaves. Without an outlet it is what the others leave of the feed.
#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub name: &'static str,
    pub is: Is,
    from: &'static [(&'static str, usize)],
}

const fn lump(name: &'static str, from: &'static [(&'static str, usize)]) -> Part {
    let is = Is::Lump;
    Part { name, is, from }
}

/// A unit, or some in a row, as one vector.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub card: &'static str,
    pub feeds: &'static [&'static str],
    /// Does it follow the sulfur of its feed?
    follows: bool,
    /// Does it take up hydrogen?
    treats: bool,
    pub parts: &'static [Part],
}

const PLAIN: Block = Block {
    card: "",
    feeds: &[],
    follows: true,
    treats: false,
    parts: &[],
};

/// From the crude on. The oil that the cracker burns as coke is a product too.
pub const BLOCKS: [Block; 9] = [
    Block {
        card: CARDS[0],
        feeds: &["crude"],
        parts: &[
            lump("raw naphtha", &[("TOWER", 0), ("TOWER", 1)]),
            lump("kerosene", &[("TOWER", 2)]),
            lump("raw diesel", &[("TOWER", 3), ("TOWER", 4), ("TOWER", 5)]),
            lump("residue", &[("TOWER", 6)]),
        ],
        ..PLAIN
    },
    Block {
        card: CARDS[1],
        feeds: &["raw naphtha"],
        follows: false,
        parts: &[
            lump("light naphtha", &[("DEHEXANIZER", 1)]),
            lump("naphtha", &[("DEHEXANIZER", 0)]),
        ],
        ..PLAIN
    },
    Block {
        card: CARDS[2],
        feeds: &["naphtha"],
        follows: false,
        parts: &[
            Part {
                name: "hydrogen",
                is: Is::Hydrogen,
                from: &[("PSA", 0)],
            },
            lump("fuel gas", &[("STABILIZER", 2)]),
            lump("LPG", &[("STABILIZER", 1)]),
            lump("reformate", &[("STABILIZER", 0)]),
            lump("tail gas", &[]),
        ],
        ..PLAIN
    },
    Block {
        card: CARDS[3],
        feeds: &["residue"],
        parts: &[
            lump("gas oils", &[("VACUUM", 2), ("VACUUM", 3)]),
            lump("vacuum residue", &[("VACUUM", 4)]),
        ],
        ..PLAIN
    },
    Block {
        card: CARDS[4],
        feeds: &["vacuum residue"],
        parts: &[
            lump("coke", &[("COKER", 0)]),
            lump("coker gas", &[("COKER", 1)]),
            lump("coker naphtha", &[("COKER", 2)]),
            lump("coker gas oil", &[("COKER", 3)]),
        ],
        ..PLAIN
    },
    Block {
        card: CARDS[5],
        feeds: &["gas oils"],
        parts: &[
            lump("cracker gas", &[("CRACKER", 0)]),
            lump("raw gasoline", &[("CRACKER", 1)]),
            lump("raw cycle oils", &[("CRACKER", 2)]),
            lump("burnt coke", &[]),
        ],
        ..PLAIN
    },
    Block {
        card: CARDS[6],
        feeds: &["coker gas", "cracker gas", "raw gasoline", "raw cycle oils"],
        parts: &[
            lump("dry gas", &[("GASPLANT", 0)]),
            lump("cracked LPG", &[("GASPLANT", 1)]),
            lump("cracked gasoline", &[("GASPLANT", 2)]),
            lump("cycle oils", &[("GASPLANT", 3)]),
        ],
        ..PLAIN
    },
    Block {
        card: CARDS[7],
        feeds: &["raw diesel"],
        treats: true,
        parts: &[
            Part {
                name: "sulfide of the diesel",
                is: Is::Sulfide,
                from: &[("REGENERATOR", 1)],
            },
            lump("diesel", &[("HTSEP", 0)]),
        ],
        ..PLAIN
    },
    Block {
        card: CARDS[8],
        feeds: &["dry gas"],
        parts: &[
            Part {
                name: "sulfide of the gas",
                is: Is::Sulfide,
                from: &[("GASREGENERATOR", 1)],
            },
            lump("sweet gas", &[]),
        ],
        ..PLAIN
    },
];

/// What is no stream of a block: the hydrogen plant's feed and what becomes of 100 of its methane, how much hydrogen leaves its purifier for 100 that the methane
/// made, how much of the sulfide becomes sulfur, and what the refinery burns and uses.
pub const RATES: [(&str, &str); 9] = [
    ("methane", "kmol"),
    ("steam", "kmol"),
    ("methane to monoxide", "%"),
    ("methane to dioxide", "%"),
    ("hydrogen kept", "%"),
    ("sulfide to sulfur", "%"),
    ("fuel gas burnt", "MW"),
    ("power used", "MW"),
    ("heat into the cooling tower", "MW"),
];
/// The ones of [`RATES`] that grow with the crude.
const USES: std::ops::Range<usize> = 6..9;

/// An hour, as a planner writes it down.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub streams: BTreeMap<&'static str, Tonnes>,
    pub rates: BTreeMap<&'static str, f64>,
}

/// So many thousandths of the two crudes were Merey.
pub const MEREY: [u32; 2] = [0, 200];
/// A line for a stream and an hour, with the tons of its elements, and for a rate and an hour.
pub const TABLE: &str = include_str!("planner.tsv");

/// The two hours of the table.
pub static HOURS: LazyLock<[Seen; 2]> = LazyLock::new(|| {
    let mut hours = [Seen::default(), Seen::default()];
    for line in TABLE.lines().filter(|line| !line.starts_with('#')) {
        let mut fields = line.split('\t');
        let name = fields.next().expect("a name");
        let merey = fields.next().and_then(|text| text.parse().ok());
        let hour = MEREY.iter().position(|one| Some(*one) == merey);
        let hour = &mut hours[hour.unwrap_or_else(|| panic!("an hour of the table: {line}"))];
        let numbers: Vec<f64> = fields.map(|text| text.parse().expect("a number")).collect();
        let fresh = if let [rate] = numbers[..] {
            hour.rates.insert(name, rate).is_none()
        } else {
            let held = Tonnes::try_from(numbers).expect("seven elements");
            hour.streams.insert(name, held).is_none()
        };
        assert!(fresh, "twice in the table: {line}");
    }
    hours
});

fn sum<'a>(streams: impl IntoIterator<Item = &'a Tonnes>) -> Tonnes {
    let mut all = [0.0; 7];
    for held in streams {
        for (sum, held) in all.iter_mut().zip(held) {
            *sum += held;
        }
    }
    all
}

/// Kilomoles of a molecule.
fn kmol(stream: &ProcessStream, component: ComponentIx) -> f64 {
    site::refinery::kmol(stream, component)
}

impl Seen {
    /// What the refinery did in an hour that has settled.
    pub fn of(basis: &Basis, whole: &Whole<'_>) -> Result<Self, Refusal> {
        let own = own_gas::run(basis, whole, &site::parted(basis, whole));
        let own = own.map_err(choice::refusal)?;
        let outlet = |unit: &str, index: usize| {
            let id = site::refinery::id(unit);
            let parts = [&whole.first, &own.washed];
            let found = parts.iter().find_map(|part| part.units.get(&id));
            found.map_or_else(
                || whole.rest.outlet(unit, index),
                |unit| &unit.outlets[index],
            )
        };
        let held = |stream: &ProcessStream| -> Tonnes {
            let elements = stream.inventory.elements(&basis.layout);
            let atoms = elements.expect("a stream of this basis").atoms_nmol;
            std::array::from_fn(|i| atoms[NUMBERS[i]] as f64 * GRAMS[i] / 1e15)
        };
        let crude = held(&whole.inlets("TOWER")[0]);
        let mut seen = Self {
            streams: BTreeMap::from([("crude", crude)]),
            ..Self::default()
        };
        for block in &BLOCKS {
            let feed = seen.feed(block);
            let mut left = feed;
            for part in block.parts {
                let found = part.from.iter().map(|&(unit, index)| {
                    let stream = outlet(unit, index);
                    let gas = |component, hydrogen: f64, sulfur: f64| {
                        let kmol = kmol(stream, component);
                        let mut held = [0.0; 7];
                        held[1] = kmol * hydrogen * GRAMS[1] / 1e3;
                        held[SULFUR] = kmol * sulfur * GRAMS[SULFUR] / 1e3;
                        held
                    };
                    match part.is {
                        Is::Lump => held(stream),
                        Is::Hydrogen => gas(H2, 2.0, 0.0),
                        Is::Sulfide => gas(H2S, 2.0, 1.0),
                    }
                });
                let found: Vec<_> = found.collect();
                let found = if found.is_empty() { left } else { sum(&found) };
                for (left, found) in left.iter_mut().zip(found) {
                    *left = (*left - found).max(0.0);
                }
                seen.streams.insert(part.name, found);
            }
        }
        let [gas, shifted] = [
            whole.rest.inlets("SMR").swap_remove(0),
            outlet("SHIFT", 0).clone(),
        ];
        let methane = kmol(&gas, CH4);
        let made =
            |component| 100.0 * (kmol(&shifted, component) - kmol(&gas, component)) / methane;
        let sulfide = ["sulfide of the diesel", "sulfide of the gas"];
        let sulfide = sulfide.map(|name| seen.streams[name][SULFUR]);
        let used = choice::powered(basis, whole, &own)?;
        let used = |names: &[&str]| -> f64 {
            let rows = used.iter().filter(|row| names.contains(&row.0.as_str()));
            rows.map(|row| row.1).sum()
        };
        let rates = [
            methane,
            kmol(&gas, WATER),
            made(CO),
            made(CO2),
            100.0 * kmol(outlet("PURIFIER", 0), H2) / (kmol(&shifted, H2) - kmol(&gas, H2)),
            100.0 * site::sulfur::tonnes(&own.sulfur) / sulfide.iter().sum::<f64>(),
            used(&["fuel_gas_burnt"]),
            used(&["gas_machines", "pumps", "propane_loop", "cooling_fans"]),
            used(&["heat_into_the_tower"]),
        ];
        seen.rates = RATES.iter().map(|row| row.0).zip(rates).collect();
        Ok(seen)
    }

    fn feed(&self, block: &Block) -> Tonnes {
        sum(block.feeds.iter().map(|name| &self.streams[name]))
    }
}

/// The refinery's molecules, then every lump of [`BLOCKS`] and the crude, and liquid sulfur.
pub fn basis() -> Basis {
    let oil = || crudes::heat_record(super::worth::LEONA, BOILS_C);
    let oils = lumps().map(|name| (name.replace(' ', "-"), oil()));
    let more = More {
        oils: oils.collect(),
        liquids: vec![("sulfur".into(), vec![(16, 1)], liquid_record(1.0))],
        ..More::default()
    };
    Basis::with_more("planner", b"two-hours", Vec::new(), more)
}

/// For Watson's factor only. numbers: assumed
const BOILS_C: f64 = 350.0;

fn lumps() -> impl Iterator<Item = &'static str> {
    let parts = BLOCKS.iter().flat_map(|block| block.parts);
    let parts = parts.filter(|part| part.is == Is::Lump);
    std::iter::once("crude").chain(parts.map(|part| part.name))
}

fn component(name: &str) -> ComponentIx {
    let at = lumps().position(|lump| lump == name);
    ComponentIx(DIESEL.0 + at.expect("a lump") as u32)
}

/// How far a product may be from its line, in kilograms from 100 kg of feed: what follows when a feed holds more or less hydrogen than the table's.
/// numbers: chosen
const CLOSES_WITHIN: f64 = 0.5;
/// By this part of the way between the two hours a feed may stand outside of them, for the table's last digit. numbers: chosen
const BESIDE: f64 = 1e-3;

impl Block {
    /// The vector for a feed with so much sulfur.
    fn vector(&self, sulfur: f64) -> YieldVector {
        let feeds = HOURS.each_ref().map(|hour| hour.feed(self));
        let [low, high] = feeds.each_ref().map(sulfur_percent);
        let way = if self.follows {
            (sulfur - low) / (high - low)
        } else {
            0.0
        };
        let hours = [0, 1].map(|hour: usize| (&HOURS[hour], &feeds[hour]));
        let lines = self.parts.iter().map(|part| {
            let [base, other] = hours.map(|(hour, feed)| {
                let held = &hour.streams[part.name];
                100.0
                    * match part.is {
                        Is::Sulfide => held[SULFUR] / feed[SULFUR],
                        _ => held.iter().sum::<f64>() / feed.iter().sum::<f64>(),
                    }
            });
            let slope = (other - base) / (high - low);
            let slopes = self.follows.then(|| ("sulfur".into(), slope));
            DeltaBaseFraction {
                base,
                slopes: slopes.into_iter().collect(),
            }
        });
        let products = self.parts.iter().map(|part| {
            let [base, other] = hours.map(|(hour, _)| {
                let held = &hour.streams[part.name];
                held.map(|one| 100.0 * one / held.iter().sum::<f64>())
            });
            let held: Tonnes =
                std::array::from_fn(|i| (base[i] + way * (other[i] - base[i])).max(0.0));
            let (component, holds) = match part.is {
                Is::Hydrogen => (H2, Holds::Molecules),
                Is::Sulfide => (H2S, Holds::Takes(SULFUR)),
                Is::Lump => {
                    let beside = std::array::from_fn(|i| held[i + 2]);
                    let hydrogen = held[1];
                    (component(part.name), Holds::Oil { hydrogen, beside })
                }
            };
            Product {
                name: part.name.into(),
                component,
                holds,
            }
        });
        // All that came out beyond the feed is hydrogen that was taken up.
        let taken = hours.map(|(hour, feed)| {
            let made = sum(self.parts.iter().map(|part| &hour.streams[part.name]));
            let feed: f64 = feed.iter().sum();
            100.0 * (made.iter().sum::<f64>() / feed - 1.0)
        });
        let hydrogen = self.treats.then(|| Hydrogen {
            component: H2,
            takes: [0.0, 2.0 * taken[0].max(taken[1])],
        });
        let beside = BESIDE * (high - low);
        let variable = self.follows.then(|| L0Variable {
            name: "sulfur".into(),
            reference: low,
            bounds: [low - beside, high + beside],
        });
        let mode = L0Mode {
            name: "usual".into(),
            conversions: (0..).zip(lines).collect(),
        };
        YieldVector {
            variables: variable
                .map(|one| (one.name.clone(), one))
                .into_iter()
                .collect(),
            modes: BTreeMap::from([(mode.name.clone(), mode)]),
            products: products.collect(),
            hydrogen,
            oxygen: None,
            closes_within: CLOSES_WITHIN,
        }
    }

    /// The unit for a feed with so much sulfur, wt%.
    pub fn kernel<'a>(&self, basis: &'a Basis, sulfur: f64) -> Result<YieldKernel<'a>, YieldError> {
        let inputs = self.follows.then(|| ("sulfur".into(), sulfur));
        let operation = YieldOperation {
            mode: "usual".into(),
            inputs: inputs.into_iter().collect(),
            kelvin: KELVIN,
            pascal: 1e5,
        };
        YieldKernel::new(
            &basis.unit(self.card),
            &basis.layout,
            self.vector(sulfur),
            operation,
            &basis.weights,
            &basis.caloric,
        )
    }
}

/// Every lump stands at this temperature. numbers: assumed
const KELVIN: f64 = 320.0;
/// Behind the shift beds, K and Pa, and in a condenser of the sulfur plant. numbers: assumed
const SHIFTED: [f64; 2] = [480.0, 2.5e6];
const CONDENSED: [f64; 2] = [420.0, 1.2e5];
/// Parts in which a conversion is counted. numbers: chosen
const PARTS: u64 = 1 << 40;

/// A unit in which so much of a molecule reacts, by the reactions of its card.
fn converts<'a>(
    basis: &'a Basis,
    card: &str,
    drives: &str,
    percents: &[f64],
    vapor: &[ComponentIx],
    [temperature_k, pressure_pa]: [f64; 2],
) -> Result<L0VectorKernel<'a>, L0KernelError> {
    let conversions = (0..).zip(percents).map(|(reaction, percent)| {
        let base = percent / 100.0;
        let slopes = BTreeMap::new();
        (reaction, DeltaBaseFraction { base, slopes })
    });
    let mode = L0Mode {
        name: "usual".into(),
        conversions: conversions.collect(),
    };
    let species = |name: &str| match name {
        "CH4" => CH4,
        "CO" => CO,
        "CO2" => CO2,
        "H2" => H2,
        "H2O" => WATER,
        "H2S" => H2S,
        "O2" => O2,
        "sulfur" => ComponentIx(DIESEL.0 + lumps().count() as u32),
        other => panic!("no {other} here"),
    };
    let drives = |name: &str| name == drives;
    let reactor = conversion_card(basis, card, species, drives, Vec::new(), mode, PARTS);
    L0VectorKernel::new(
        &basis.layout,
        basis.unit(card),
        reactor.map_err(L0KernelError::Conversion)?,
        &basis.weights,
        &basis.caloric,
        1,
        L0PhaseAssignment {
            vapor_components: vapor.to_vec(),
            vapor_traces: Vec::new(),
        },
        L0Operation {
            mode: "usual".into(),
            attributes: BTreeMap::new(),
            temperature_k,
            pressure_pa,
            // Nobody asks a planner how the heat gets in and out.
            heat_duty_j: [i64::MIN, i64::MAX],
        },
    )
}

/// What a planner expects of a crude.
#[derive(Clone, Debug)]
pub struct Plan {
    /// By the names of [`BLOCKS`].
    pub streams: BTreeMap<&'static str, Atoms>,
    /// What the hydrogen plant adds to the reformer's, and what the diesel takes up, µmol of hydrogen gas.
    pub hydrogen_plant: i64,
    pub taken_up: i64,
    /// Metric tons.
    pub sulfur: f64,
    /// The last three of [`RATES`], MW.
    pub uses: [f64; 3],
}

fn refused(code: Option<u16>, error: impl std::fmt::Debug) -> Refusal {
    (code, format!("{error:?}"))
}

fn of_a_molecule(stream: &ProcessStream, component: ComponentIx) -> i64 {
    match stream.inventory.rows().get(&component) {
        Some(&MaterialAmount::Species { umol, .. }) => umol,
        _ => 0,
    }
}

/// An hour of a crude that holds so many atoms. One that holds less sulfur than Leona, or more than the table's mixture, has no plan (106).
pub fn plan(basis: &Basis, crude: Atoms) -> Result<Plan, Refusal> {
    let yields = |error: YieldError| refused(error.refusal_code(), &error);
    let reacts = |error: L0KernelError| refused(error.refusal_code(), &error);
    let usual = &HOURS[0].rates;
    let gas = |rows: &[(ComponentIx, f64)], kelvin, pascal| {
        let gas = basis.molecules(rows.iter().copied());
        basis.stream(gas, kelvin, pascal, CaloricPhase::Vapor)
    };

    let [kelvin, pascal] = SHIFTED;
    let shares = ["methane to monoxide", "methane to dioxide"].map(|name| usual[name]);
    let vapor = [CH4, CO, CO2, H2, WATER];
    let unit = converts(basis, HYDROGEN_PLANT, "CH4", &shares, &vapor, SHIFTED).map_err(reacts)?;
    let fed = [(CH4, usual["methane"]), (WATER, usual["steam"])];
    let run = unit.evaluate_with_report(&basis.layout, &[gas(&fed, kelvin, pascal)], &[]);
    let made = of_a_molecule(&run.map_err(reacts)?.output.outlets[0], H2);
    let hydrogen_plant = (made as f64 * usual["hydrogen kept"] / 100.0) as i64;

    let mut taken_up = 0;
    let mut streams = BTreeMap::from([("crude", crude)]);
    for block in &BLOCKS {
        let feeds = block.feeds.iter().map(|name| (*name, streams[name]));
        let feeds: Vec<_> = feeds.collect();
        let held = feeds.iter().map(|feed| tonnes(&feed.1));
        let held = sum(&held.collect::<Vec<_>>());
        let rows = feeds.iter().map(|&(name, bulk_umol)| {
            let ash_ug = 0;
            let amount = MaterialAmount::Attributed { bulk_umol, ash_ug };
            (component(name), amount)
        });
        let oil = StreamInventory::new(&basis.layout, rows, []);
        let oil = oil.map_err(|error| yields(error.into()))?;
        let mut inlets = vec![basis.stream(oil, KELVIN, 1e5, CaloricPhase::Liquid)];
        if block.treats {
            let there = streams["hydrogen"][1] / 2 + hydrogen_plant;
            inlets.push(gas(&[(H2, there as f64 / 1e9)], KELVIN, 1e5));
        }
        let unit = block.kernel(basis, sulfur_percent(&held)).map_err(yields)?;
        let run = unit.evaluate_with_report(&basis.layout, &inlets, &[]);
        let outlets = run.map_err(yields)?.output.outlets;
        if let [_, came] = &inlets[..] {
            taken_up = of_a_molecule(came, H2) - of_a_molecule(&outlets[0], H2);
        }
        for part in block.parts {
            let mut atoms = [0; 7];
            match part.is {
                Is::Hydrogen => atoms[1] = 2 * of_a_molecule(&outlets[0], H2),
                Is::Sulfide => {
                    atoms[SULFUR] = of_a_molecule(&outlets[0], H2S);
                    atoms[1] = 2 * atoms[SULFUR];
                }
                Is::Lump => {
                    let ix = component(part.name);
                    let mut rows = outlets[1..].iter().map(|one| one.inventory.rows());
                    let amount = rows.find_map(|rows| rows.get(&ix));
                    let Some(MaterialAmount::Attributed { bulk_umol, .. }) = amount else {
                        unreachable!("an oil of the vector");
                    };
                    atoms = *bulk_umol;
                }
            }
            streams.insert(part.name, atoms);
        }
    }

    let sulfide = ["sulfide of the diesel", "sulfide of the gas"];
    let sulfide = sulfide
        .map(|name| streams[name][SULFUR])
        .iter()
        .sum::<i64>() as f64
        / 1e9;
    let [kelvin, pascal] = CONDENSED;
    let share = [usual["sulfide to sulfur"]];
    let vapor = [H2S, O2, N2, WATER];
    let unit = converts(basis, SULFUR_PLANT, "H2S", &share, &vapor, CONDENSED).map_err(reacts)?;
    // Air with half a molecule of oxygen for each of the sulfide.
    let oxygen = sulfide / 2.0;
    let air = super::site::vectors::blower::AIR;
    let fed = [
        (H2S, sulfide),
        (O2, oxygen),
        (N2, oxygen * (1.0 - air) / air),
    ];
    let run = unit.evaluate_with_report(&basis.layout, &[gas(&fed, kelvin, pascal)], &[]);
    let left = run.map_err(reacts)?.output.outlets;
    let left = of_a_molecule(&left[0], H2S) as f64 / 1e9;
    let sulfur = (sulfide - left) * GRAMS[SULFUR] / 1e3;

    let crude = tonnes(&crude);
    let weight: f64 = crude.iter().sum();
    let ends = HOURS.each_ref().map(|hour| &hour.streams["crude"]);
    let [low, high] = ends.map(sulfur_percent);
    let way = (sulfur_percent(&crude) - low) / (high - low);
    let mut uses = [0.0; 3];
    for (told, row) in uses.iter_mut().zip(&RATES[USES]) {
        let each = [0, 1].map(|hour| HOURS[hour].rates[row.0] / ends[hour].iter().sum::<f64>());
        *told = weight * (each[0] + way * (each[1] - each[0]));
    }
    Ok(Plan {
        streams,
        hydrogen_plant,
        taken_up,
        sulfur,
        uses,
    })
}

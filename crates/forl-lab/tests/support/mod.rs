//! What the laboratory's own tests share with the test of its gate, G-XT-03:M1, in `forl-vv`: the repository's table of methods, a sample, what a
//! refusal says, ORC-09, and two blends. The blends were made by `forl-tankage`'s movement ledger, which `forl-lab` may not know. So they are data here,
//! and the gate's test makes them again and compares.
#![allow(
    dead_code,
    reason = "each program that includes this module uses its own part of it"
)]

use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_claim::{
    Claim, EditionId, EvidenceLane, LabId, LaneSet, MeasurementStatus, MethodObservable,
    MethodObservableKey, MethodResult, MethodStandard, SampleConditioning, SampleId, SubjectWorld,
    TestMethodId,
};
use forl_lab::protocol::{DryVapour, Liquid, Liquids};
use forl_lab::{
    Known, Knowns, LabError, Laboratory, MethodRow, Methods, Part, ProtocolModel, Sample,
};
use forl_registry::schemas::{OracleCase, OracleQuantity, Oracles, TestMethodTable};
use forl_registry::{Milestone, hydrate};
use forl_stream::{AtomicWeights, MaterialAmount, StreamInventory};
use forl_types::{
    AxisStamp, C1Float, DependencyRef, Digest32, QuadTemporalStamp, ReferenceKind, RightsLabel,
    SimTimeNs, SpeciesToken, TimeAxis, WorldId,
};
use std::collections::{BTreeMap, BTreeSet};

pub const TABLE: &str = include_str!("../../../../registries/test_methods.toml");
pub const ORACLES: &str = include_str!("../../../../registries/oracles.toml");
pub const CONTROLS: &str =
    include_str!("../../../../tests/fixtures/bd_360/measured/air_saturated.tsv");
const COMPONENTS: &str = include_str!("../../../../tests/fixtures/bd_360/blends/components.tsv");
pub const BLENDS: &str = include_str!("../../../../tests/fixtures/bd_360/blends/blends.tsv");

pub const KPA_PER_PSI: f64 = 6.894_757;
/// Code, subcase, exit and raiser of a refusal.
pub type Said = (u16, Option<&'static str>, u8, &'static str);
pub const LATE: Said = (510, Some("prediction_receipt_late"), 3, "forl-lab");
pub const MISMATCH: Said = (113, Some("method_observable_mismatch"), 3, "forl-lab");

pub fn method(standard: MethodStandard) -> TestMethodId {
    let edition = format!("{}-fixture", standard.designation());
    TestMethodId::new(standard, EditionId::parse(&edition).unwrap()).unwrap()
}

pub fn key(standard: MethodStandard) -> MethodObservableKey {
    MethodObservableKey::new(method(standard), standard.reports()).unwrap()
}

pub fn lab(models: Vec<Box<dyn ProtocolModel>>) -> Laboratory {
    lab_that(models, true)
}

/// A laboratory with these models that does or does not read in the table for which samples a method is not made.
pub fn lab_that(models: Vec<Box<dyn ProtocolModel>>, reads_exclusions: bool) -> Laboratory {
    let table = hydrate::<TestMethodTable>(Milestone::M1, TABLE.as_bytes()).unwrap();
    let methods = Methods::read(table.methods.iter().map(|row| MethodRow {
        standard: &row.standard,
        edition: &row.edition,
        quantity: &row.quantity,
        needs: &row.needs,
        excludes: if reads_exclusions { &row.excludes } else { &[] },
        limits: &row.limits,
        digest: row.digest,
    }));
    let empty = Laboratory::new(methods.unwrap());
    let all = models.into_iter().try_fold(empty, Laboratory::with);
    all.unwrap()
}

pub fn known<const N: usize>(numbers: [(&'static str, f64); N]) -> Knowns {
    known_from(Digest32::of("test.source", b"one"), numbers)
}

fn known_from<const N: usize>(source: Digest32, numbers: [(&'static str, f64); N]) -> Knowns {
    let with = |(name, value)| (name, Known { value, source });
    numbers.into_iter().map(with).collect()
}

pub fn weights() -> AtomicWeights {
    let weights = [
        (1, 1_008_000),
        (6, 12_011_000),
        (7, 14_007_000),
        (8, 15_999_000),
        (16, 32_060_000),
        (23, 50_941_500),
        (28, 58_693_400),
    ];
    AtomicWeights::new(Digest32::of("test.weights", b"one"), &weights).unwrap()
}

pub fn sample(material: &StreamInventory) -> Sample<'_> {
    let axis = TimeAxis::Sim(WorldId::parse("world-test-1").unwrap());
    let at = SimTimeNs;
    let time = QuadTemporalStamp::new(axis, (at(0), at(1)), None, at(1), at(1), None);
    Sample {
        id: SampleId::parse("TK-104.S1").unwrap(),
        material,
        conditioning: SampleConditioning {
            air_saturated: true,
            holds: BTreeSet::new(),
        },
        known: Knowns::new(),
        parts: Vec::new(),
        subject: "REF-1/TK-104".into(),
        world: SubjectWorld::Archetype("REF-1".into()),
        lanes: LaneSet::singleton(EvidenceLane::ArchetypeSimulated),
        rests_on: Vec::new(),
        rights: RightsLabel::default(),
        time: AxisStamp::Sim(time.unwrap()),
    }
}

/// What a claim says under its own key, or `None` where the method is not for the sample.
pub fn number_of(claim: &Claim<MethodObservable>) -> Option<f64> {
    let observable = &claim.body().value;
    match observable.under(observable.key()).unwrap() {
        MethodResult::InDomain { value, .. } => Some(value.value()),
        MethodResult::OutOfDomain { .. } => None,
    }
}

pub fn value(claim: &Claim<MethodObservable>) -> f64 {
    number_of(claim).expect("the method is for this sample")
}

pub fn refused(error: &LabError) -> Said {
    let refusal = error.refusal().unwrap();
    let (code, exit) = (refusal.code().value(), refusal.exit().value());
    (code, refusal.subcase(), exit, refusal.raised_by())
}

/// The rows of a table: what stands under each name, as text.
pub fn measured(table: &'static str) -> Vec<BTreeMap<&'static str, &'static str>> {
    let mut lines = table.lines().filter(|line| !line.starts_with('#'));
    let names: Vec<_> = lines.next().unwrap().split('\t').collect();
    let row = |line: &'static str| names.iter().copied().zip(line.split('\t')).collect();
    lines.map(row).collect()
}

pub fn number(row: &BTreeMap<&str, &str>, name: &str) -> f64 {
    row[name].parse().unwrap()
}

/// The total pressure that D5191's own equation made this dry equivalent of.
pub fn total(dry: f64) -> f64 {
    (dry + 3.78) / 0.965
}

/// What a laboratory measured.
pub fn result(key: MethodObservableKey, sample: &str, value: f64) -> MethodObservable {
    let lab = LabId::parse("LAB-1").unwrap();
    MethodObservable::new(
        key,
        SampleId::parse(sample).unwrap(),
        MeasurementStatus::Measured { lab },
        SampleConditioning::default(),
        Digest32::of("test.row", b"one"),
        MethodResult::InDomain {
            value: C1Float::new(value),
            repeatability: None,
            reproducibility: None,
            discrepancy: None,
        },
    )
}

/// What ORC-09 gives (kg/m³ and three temperatures), the index that it expects, and how far off that may be.
pub fn registered(at: usize) -> ([f64; 4], f64, f64) {
    let mut rows = hydrate::<Oracles>(Milestone::M0, ORACLES.as_bytes()).unwrap();
    let row = rows.oracles.remove("ORC-09").unwrap();
    let OracleCase::Answers {
        inputs,
        answers,
        within,
        ..
    } = &row.cases[at]
    else {
        panic!("ORC-09 has no answers")
    };
    let one = |of: &BTreeMap<String, OracleQuantity>, name: &str, unit: &str| {
        assert_eq!(of[name].unit, unit, "{name}");
        of[name].numbers[0].value()
    };
    let degrees = ["t10", "t50", "t90"].map(|name| one(inputs, name, "degC"));
    let [ten, fifty, ninety] = degrees;
    let density = 1e3 * one(inputs, "density", "g/mL");
    let width = within.around(answers["cci"].numbers[0]).unwrap();
    let cci = one(answers, "cci", "");
    ([density, ten, fifty, ninety], cci, width)
}

/// These four numbers as a sample says them.
pub fn distilled([density, ten, fifty, ninety]: [f64; 4]) -> Knowns {
    known([
        ("density_15c_kg_m3", density),
        ("recovered_10_c", ten),
        ("recovered_50_c", fifty),
        ("recovered_90_c", ninety),
    ])
}

/// One of the liquids that the blends are made of.
pub struct Component {
    pub name: &'static str,
    /// Atoms of carbon and hydrogen: in a molecule of a substance, and for each atom of carbon in a cut.
    pub atoms: [f64; 2],
    pub liquid: Liquid,
    /// Cetane number and derived cetane number of a cut of diesel.
    pub engine: Option<[f64; 2]>,
}

/// A blend as the ledger's fixture has it.
pub struct Blend {
    pub tank: &'static str,
    pub stream: StreamInventory,
    /// What went into it, and how many litres.
    pub parts: Vec<(&'static str, f64)>,
}

/// The liquids of the blends, and the layout in which they are kept.
pub struct Components {
    pub all: Vec<Component>,
    pub layout: ComponentLayout,
    pub weights: AtomicWeights,
    source: Digest32,
}

impl Components {
    pub fn read() -> Self {
        let source = Digest32::of_content(COMPONENTS.as_bytes());
        let card = DependencyRef {
            kind: ReferenceKind::parse("basis").unwrap(),
            digest: source,
        };
        let (mut all, mut slots) = (Vec::new(), Vec::new());
        for row in measured(COMPONENTS) {
            let of = |name| number(&row, name);
            let atoms = ["carbon", "hydrogen"].map(of);
            let named = |text| ReferenceKind::parse(text).unwrap();
            let cut = row["kind"] == "cut";
            let kind = if cut {
                ComponentKind::Pseudocomponent {
                    cut: named(row["component"]),
                    characterization: card.clone(),
                }
            } else {
                let [carbon, hydrogen] = atoms.map(|count| count as u16);
                ComponentKind::DefinedSpecies {
                    species: SpeciesToken::parse(&format!("C{carbon}H{hydrogen}")).unwrap(),
                    standard_state: named("liquid"),
                    atoms: [(1, hydrogen), (6, carbon)].into(),
                }
            };
            slots.push((ComponentIx(all.len() as u32), kind));
            all.push(Component {
                name: row["component"],
                atoms,
                liquid: Liquid {
                    g_per_mol: of("g_per_mol"),
                    kg_m3: of("kg_m3"),
                    kpa: ["cold_kpa", "warm_kpa"].map(of),
                    boils_c: ["boils_from_c", "boils_to_c"].map(of),
                },
                engine: cut.then(|| ["cetane_number", "derived_cetane_number"].map(of)),
            });
        }
        Self {
            all,
            layout: ComponentLayout::new(card, slots).unwrap(),
            weights: weights(),
            source,
        }
    }

    pub fn of(&self, name: &str) -> (ComponentIx, &Component) {
        let at = self.all.iter().position(|one| one.name == name).unwrap();
        (ComponentIx(at as u32), &self.all[at])
    }

    pub fn liquids(&self) -> Liquids {
        let cards = self.all.iter().enumerate();
        let cards = cards.map(|(at, one)| (ComponentIx(at as u32), one.liquid));
        Liquids::new(self.layout.clone(), weights(), cards.collect()).unwrap()
    }

    /// Kilograms of each component that a tank holds.
    pub fn kilograms<'a>(
        &'a self,
        stream: &StreamInventory,
    ) -> impl Iterator<Item = (&'a Component, f64)> {
        let masses = stream.cut_masses_fg(&self.layout, &self.weights).unwrap();
        let of = move |(ix, fg): (ComponentIx, i128)| (&self.all[ix.0 as usize], fg as f64 * 1e-18);
        masses.into_iter().map(of)
    }

    /// The pressure at 37.8 °C before anything has evaporated, by Raoult's law: each liquid gives its own for its share of the molecules.
    pub fn equilibrium_kpa(&self, stream: &StreamInventory) -> f64 {
        let (mut sum, mut all) = (0.0, 0.0);
        for (one, kg) in self.kilograms(stream) {
            let kmol = kg / one.liquid.g_per_mol;
            sum += kmol * one.liquid.kpa[1];
            all += kmol;
        }
        sum / all
    }

    pub fn kg_m3(&self, stream: &StreamInventory) -> f64 {
        let (mut kilograms, mut volume) = (0.0, 0.0);
        for (one, kg) in self.kilograms(stream) {
            kilograms += kg;
            volume += kg / one.liquid.kg_m3;
        }
        kilograms / volume
    }

    /// A sample of a tank, with what the components' table lets its owner know of it and of its parts. Of light liquids that is the pressure, and of diesel
    /// the density and what the engines said of the cuts.
    pub fn drawn<'a>(
        &self,
        tank: &str,
        stream: &'a StreamInventory,
        parts: &[(&'static str, f64)],
    ) -> Sample<'a> {
        let light = self
            .kilograms(stream)
            .all(|(one, kg)| one.engine.is_none() || kg == 0.0);
        let own = if light {
            (DryVapour::EQUILIBRIUM, self.equilibrium_kpa(stream))
        } else {
            ("density_15c_kg_m3", self.kg_m3(stream))
        };
        let part = |&(name, litres): &(&'static str, f64)| {
            let engine = self.of(name).1.engine;
            let said = engine.map(|[number, derived]| {
                let both = [
                    ("cetane_number", number),
                    ("derived_cetane_number", derived),
                ];
                known_from(self.source, both)
            });
            Part {
                name: name.into(),
                litres,
                ethanol: 0.0,
                known: said.unwrap_or_default(),
            }
        };
        Sample {
            id: SampleId::parse(&format!("{tank}.S1")).unwrap(),
            subject: format!("REF-1/{tank}"),
            known: known_from(self.source, [own]),
            parts: parts.iter().map(part).collect(),
            ..sample(stream)
        }
    }

    /// The blends of the fixture. Each has the digest that its material had in the ledger's farm, or nothing here reads it.
    pub fn blends(&self) -> Vec<Blend> {
        let rows = measured(BLENDS);
        let tanks: BTreeSet<_> = rows.iter().map(|row| row["tank"]).collect();
        let blend = |tank| {
            let of: Vec<_> = rows.iter().filter(|row| row["tank"] == tank).collect();
            let slot = |row: &&BTreeMap<_, &str>| {
                let counts = row["amount"].split(' ').map(|count| count.parse().unwrap());
                let (ix, _) = self.of(row["component"]);
                (ix, amount(&counts.collect::<Vec<i64>>()))
            };
            let stream = StreamInventory::new(&self.layout, of.iter().map(slot), []).unwrap();
            for row in &of {
                let digest = stream.digest().to_string();
                assert_eq!(digest, row["material"], "the blend of {tank}");
            }
            let part = |row: &&BTreeMap<_, _>| (row["component"], number(row, "litres"));
            Blend {
                tank,
                stream,
                parts: of.iter().map(part).collect(),
            }
        };
        tanks.into_iter().map(blend).collect()
    }
}

/// µmol and the nmol beside them of a substance, or µmol of seven elements and µg of ash of a cut.
fn amount(counts: &[i64]) -> MaterialAmount {
    match *counts {
        [umol, carry] => MaterialAmount::Species {
            umol,
            carry_nmol: carry.try_into().unwrap(),
        },
        [ref atoms @ .., ash_ug] => MaterialAmount::Attributed {
            bulk_umol: atoms.try_into().unwrap(),
            ash_ug,
        },
        [] => panic!("a component without an amount"),
    }
}

/// The same as the fixture writes it.
pub fn written(amount: &MaterialAmount) -> String {
    let counts = match amount {
        MaterialAmount::Species { umol, carry_nmol } => vec![*umol, i64::from(*carry_nmol)],
        MaterialAmount::Attributed { bulk_umol, ash_ug } => {
            [bulk_umol.as_slice(), &[*ash_ug]].concat()
        }
    };
    let counts: Vec<_> = counts.iter().map(i64::to_string).collect();
    counts.join(" ")
}

/// What D5191 reports of two pure hydrocarbons together, worked out by hand: what stays liquid solves a quadratic equation.
pub fn two_by_hand(cards: [Liquid; 2], mol: [f64; 2]) -> f64 {
    let litre: f64 = mol
        .iter()
        .zip(cards)
        .map(|(n, l)| n * l.g_per_mol / l.kg_m3)
        .sum();
    let [c, d] = cards.map(|l| l.kpa[1] * 4.0 * litre / (8.314_462_618 * 310.928));
    let [n, m] = mol;
    let (half, rest) = ((c + d - n - m) / 2.0, c * d - n * d - m * c);
    let liquid = -half + (half * half - rest).sqrt();
    let left = cards[0].kpa[1] * n / (liquid + c) + cards[1].kpa[1] * m / (liquid + d);
    let cold = (cards[0].kpa[0] * n + cards[1].kpa[0] * m) / (n + m);
    0.965 * (left + 0.0690 * (101.325 - cold)) - 3.78
}

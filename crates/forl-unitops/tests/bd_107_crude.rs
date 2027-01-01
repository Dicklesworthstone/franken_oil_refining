//! BD-107: a crude with all its contaminants goes from its assay through the desalter and the crude unit. Every salt and trace stays accounted for to the
//! nmol, and every product has its acid number. And a tank that no longer knows all its grades takes a crude if that is safe whatever they are. All
//! numbers are made up.

use forl_assay::compat::{CompatError, Stock, WieheCard, WieheMethod, WieheScreen};
use forl_assay::contaminants::{
    BoundCurve, Contaminant, ContaminantError, ContaminantProfile, Reading,
};
use forl_assay::{
    AsOf, AssayAmounts, AssayCut, AssayEvidence, AssayKnot, AssayRevision, AssayRights,
    DependencyRef, Digest32, EvidenceLane, GradeToken, QuadTemporalStamp, ReferenceKind, SimTimeNs,
    TimeAxis,
};
use forl_balance::{ApportionmentReceipt, IntegerApportioner};
use forl_basis::cut::CutAccount::{self, Acid, BasicNitrogen, RefractorySulfur};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout, TbpBasisPair};
use forl_stream::{AtomicWeights, MaterialAmount, StreamInventory, TraceAccount, acid_umol};
use forl_tankage::{
    CrudeScreenError, GradeMasses, MassEnvelope, OriginId, OriginPolicy, OriginVec, ReceiptInput,
    SegClassId, SegregationRegistry, TankContents, TankFarm, TankId, TankSeed, TankService,
    TankSpec,
};
use forl_types::{SpeciesToken, WorldId};
use forl_unitops::cdu::assay::{AssayChargeError, AssaySlate, AssayedCharge, AtmosphericCutpoints};
use forl_unitops::cdu::{Draw, FeedAccount};
use forl_unitops::desalter::{
    DesalterCard, DesalterComponent, DesalterConditions, DesalterDomain, DesalterTraceRoute,
};
use std::collections::BTreeSet;

const WATER: ComponentIx = ComponentIx(180);
const SEDIMENT: ComponentIx = ComponentIx(181);
const H2S: ComponentIx = ComponentIx(182);

fn name(s: &str) -> ReferenceKind {
    ReferenceKind::parse(s).unwrap()
}
fn digest(s: &str) -> Digest32 {
    Digest32::of("bd-107-crude", s.as_bytes())
}
fn pin(s: &str) -> DependencyRef {
    DependencyRef {
        kind: name(s),
        digest: digest(s),
    }
}
fn at(ns: i64) -> AsOf<SimTimeNs> {
    let axis = TimeAxis::Sim(WorldId::parse("world-a").unwrap());
    AsOf::at(axis, SimTimeNs(ns)).unwrap()
}

fn water_kind() -> ComponentKind {
    ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse("H2O").unwrap(),
        atoms: vec![(1, 2), (8, 1)].into(),
        standard_state: name("liquid"),
    }
}
fn basis() -> TbpBasisPair {
    let solids = ComponentKind::AttributedLump {
        class: name("sediment"),
        card: pin("sediment"),
    };
    let sour = ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse("H2S").unwrap(),
        atoms: vec![(1, 2), (16, 1)].into(),
        standard_state: name("gas"),
    };
    TbpBasisPair::new(&pin("basis"), &[water_kind(), solids, sour]).unwrap()
}

fn weights() -> AtomicWeights {
    let weights = [
        (1, 1_007_940),
        (6, 12_010_700),
        (7, 14_006_700),
        (8, 15_999_400),
        (11, 22_989_770),
        (12, 24_305_000),
        (14, 28_085_500),
        (16, 32_060_000),
        (17, 35_453_000),
        (20, 40_078_000),
        (23, 50_941_500),
        (28, 58_693_400),
        (33, 74_921_600),
        (80, 200_590_000),
    ];
    AtomicWeights::new(digest("weights"), &weights).unwrap()
}

/// Where the laboratory cut, and the acid number of each cut and of the residue in mg KOH/g.
const AT_C: [i16; 5] = [-50, 150, 230, 340, 370];
const TAN: [f64; 5] = [0.05, 0.4, 1.3, 2.0, 3.1];

/// C, H, S, N, O, Ni and V of the four cuts and of the residue, µmol: about a kilogram.
fn elements(sour: i64) -> [[i64; 7]; 5] {
    [
        [14_000_000, 29_000_000, 9_000 * sour, 0, 9_000, 0, 0],
        [9_000_000, 18_000_000, 40_000 * sour, 1_000, 40_000, 0, 0],
        [13_000_000, 24_000_000, 90_000 * sour, 9_000, 90_000, 0, 0],
        [4_000_000, 7_000_000, 40_000 * sour, 6_000, 40_000, 0, 0],
        [
            29_000_000,
            45_000_000,
            400_000 * sour,
            160_000,
            800_000,
            600,
            1_900,
        ],
    ]
}

/// The acid of each cut, from its number and its mass without chlorine, as a laboratory's page gives it.
fn acids(elements: &[[i64; 7]; 5]) -> [i64; 5] {
    let weights = [
        12_010_700, 1_007_940, 32_060_000, 14_006_700, 15_999_400, 58_693_400, 50_941_500,
    ];
    std::array::from_fn(|i| {
        let atoms = elements[i].iter().zip(weights);
        let mass_fg: i128 = atoms.map(|(n, w)| i128::from(*n) * 1_000 * w).sum();
        acid_umol(TAN[i], mass_fg).unwrap()
    })
}

fn readings() -> Vec<(Contaminant, i64)> {
    use Contaminant::*;
    vec![
        (SodiumChloride, 900_001),
        (MagnesiumChloride, 110_003),
        (CalciumChloride, 50_021),
        (Sodium, 20_011),
        (Mercury, 17),
        (Arsenic, 131),
        (Silicon, 2_003),
        (Water, 180_007),
        (Sediment, 90_001),
    ]
}

fn curve(account: CutAccount, cuts: [i64; 5]) -> BoundCurve {
    let mut through = vec![0];
    for amount in &cuts[..4] {
        through.push(through[through.len() - 1] + amount);
    }
    BoundCurve {
        account,
        through,
        residue: cuts[4],
        estimated: false,
    }
}

struct Lab {
    grade: &'static str,
    elements: [[i64; 7]; 5],
    readings: Vec<(Contaminant, i64)>,
    acid: Option<[i64; 5]>,
    basic: Option<[i64; 5]>,
}

impl Lab {
    fn new(grade: &'static str, sour: i64) -> Self {
        let elements = elements(sour);
        Self {
            grade,
            elements,
            readings: readings(),
            acid: Some(acids(&elements)),
            basic: Some([0, 300, 2_900, 2_100, 51_000]),
        }
    }

    fn cut(&self) -> AssayCut<ApportionmentReceipt> {
        let evidence = AssayEvidence {
            grade: GradeToken::parse(self.grade).unwrap(),
            batch: name("batch-a"),
            method: pin("atmospheric-tbp"),
            sampling: digest("sampling"),
            custody: digest("custody"),
            source: digest("source"),
            rights: AssayRights::Synthetic,
            lane: EvidenceLane::SyntheticTruth,
            stamp: QuadTemporalStamp::new(
                TimeAxis::Sim(WorldId::parse("world-a").unwrap()),
                (SimTimeNs(0), SimTimeNs(1000)),
                Some(SimTimeNs(1)),
                SimTimeNs(5),
                SimTimeNs(6),
                None,
            )
            .unwrap(),
        };
        let amounts = |bulk_umol, organic_chlorine_nmol| AssayAmounts {
            bulk_umol,
            ash_ug: 0,
            organic_chlorine_nmol,
        };
        let mut sum = [0; 7];
        let mut knots = vec![AssayKnot {
            temperature_c: AT_C[0],
            cumulative: AssayAmounts::default(),
        }];
        for (i, cut) in self.elements[..4].iter().enumerate() {
            for (sum, n) in sum.iter_mut().zip(cut) {
                *sum += n;
            }
            knots.push(AssayKnot {
                temperature_c: AT_C[i + 1],
                cumulative: amounts(sum, 7_001 * (i as i64 + 1)),
            });
        }
        let residue = amounts(self.elements[4], 11_003);
        let known = self.readings.iter().map(|&(contaminant, amount)| {
            let estimated = false;
            (contaminant, Reading { amount, estimated })
        });
        let acid = self.acid.map(|cuts| curve(Acid, cuts));
        let basic = self.basic.map(|cuts| curve(BasicNitrogen, cuts));
        let known = ContaminantProfile::new(digest("page"), known, acid.into_iter().chain(basic));
        AssayRevision::new(evidence, knots, Some(residue))
            .unwrap()
            .with_contaminants(known.unwrap())
            .unwrap()
            .cut_as_of(&at(7), &basis(), &IntegerApportioner)
            .unwrap()
    }
}

fn empty(layout: &ComponentLayout) -> StreamInventory {
    StreamInventory::new(layout, [], []).unwrap()
}
fn charge(cut: &AssayCut<ApportionmentReceipt>) -> AssayedCharge<'_> {
    let light = empty(cut.layout());
    let made = AssayedCharge::from_crude(cut, &light, &weights(), WATER, SEDIMENT);
    let (charge, short) = made.unwrap();
    assert!(short.is_empty());
    charge
}
fn tan(stream: &StreamInventory, layout: &ComponentLayout) -> Option<f64> {
    let all = ComponentIx(0)..=ComponentIx(u32::MAX);
    let filled: Vec<_> = stream.rows().keys().copied().collect();
    let oil = filled
        .into_iter()
        .filter(|ix| *ix != WATER && *ix != SEDIMENT);
    // The water and the sediment are no oil.
    let oil = stream.part(oil, stream.traces().keys().copied());
    oil.acid_number(layout, &weights(), all).unwrap()
}

/// The acid of the oil in a stream, µmol.
fn acid(stream: &StreamInventory) -> i64 {
    let cuts = stream.rows().keys();
    let cuts = cuts.filter(|ix| **ix != WATER && **ix != SEDIMENT);
    cuts.map(|ix| stream.account(*ix, Acid).unwrap()).sum()
}

const BOUNDS: [f64; 2] = [0.0, 1.0];
fn desalter(layout: &ComponentLayout, efficiency: f64) -> DesalterCard {
    let components = layout.slots().iter().map(|(ix, _)| {
        let route = match *ix {
            WATER => DesalterComponent::Water,
            SEDIMENT => DesalterComponent::Brine,
            _ => DesalterComponent::Oil,
        };
        (*ix, route)
    });
    let free = [
        TraceAccount::Sodium,
        TraceAccount::Mercury,
        TraceAccount::Arsenic,
        TraceAccount::Silicon,
    ];
    let domain = DesalterDomain {
        wash_mass_ratio: [0.0, 10.0],
        temperature_factor: BOUNDS,
        mixing_factor: BOUNDS,
        compatibility_factor: BOUNDS,
        water_carryover: BOUNDS,
        oil_undercarry: BOUNDS,
    };
    // So much wash water that the efficiency is the highest that the card allows.
    DesalterCard::new(
        layout,
        components,
        [],
        free.map(|trace| (trace, DesalterTraceRoute::Oil)),
        efficiency,
        1e18,
        1_000_000,
        domain,
    )
    .unwrap()
}
fn conditions(oil_undercarry: f64) -> DesalterConditions {
    DesalterConditions {
        temperature_factor: 1.0,
        mixing_factor: 1.0,
        compatibility_factor: 1.0,
        water_carryover: 0.0,
        oil_undercarry,
    }
}
fn wash(layout: &ComponentLayout) -> StreamInventory {
    let (umol, carry_nmol) = (3_000_000, 0);
    let water = MaterialAmount::Species { umol, carry_nmol };
    StreamInventory::new(layout, [(WATER, water)], []).unwrap()
}

const SALTS: [TraceAccount; 3] = [
    TraceAccount::SodiumChloride,
    TraceAccount::MagnesiumChloride,
    TraceAccount::CalciumChloride,
];
fn held(stream: &StreamInventory, trace: TraceAccount) -> i64 {
    stream.traces().get(&trace).copied().unwrap_or(0)
}
fn organic(stream: &StreamInventory) -> i64 {
    let bound = |(trace, n): (&TraceAccount, &i64)| {
        matches!(trace, TraceAccount::OrganicChlorine(_)).then_some(*n)
    };
    stream.traces().iter().filter_map(bound).sum()
}

#[test]
fn a_crude_brings_every_contaminant_to_the_crude_unit() {
    let lab = Lab::new("grade:toy", 2);
    let cut = lab.cut();
    let layout = cut.layout();
    let charge = charge(&cut);
    let crude = charge.inventory();
    for (trace, amount) in [
        (TraceAccount::SodiumChloride, 900_001),
        (TraceAccount::MagnesiumChloride, 110_003),
        (TraceAccount::CalciumChloride, 50_021),
        (TraceAccount::Sodium, 20_011),
        (TraceAccount::Mercury, 17),
        (TraceAccount::Arsenic, 131),
        (TraceAccount::Silicon, 2_003),
    ] {
        assert_eq!(held(crude, trace), amount, "{trace:?}");
    }
    let (umol, carry_nmol) = (180_007, 0);
    let water = MaterialAmount::Species { umol, carry_nmol };
    assert_eq!(crude.rows()[&WATER], water);
    let (bulk_umol, ash_ug) = ([0; 7], 90_001);
    let sediment = MaterialAmount::Attributed { bulk_umol, ash_ug };
    assert_eq!(crude.rows()[&SEDIMENT], sediment);

    // The desalter: 95 of 100 parts of each salt go with the brine, and the chlorine of the oil stays in it.
    let washed = desalter(layout, 0.95);
    let washed = washed.run(layout, &weights(), crude, &wash(layout), conditions(0.0));
    let washed = washed.unwrap();
    for salt in SALTS {
        let (oil, brine) = (
            held(&washed.desalted_crude, salt),
            held(&washed.brine, salt),
        );
        assert_eq!(oil + brine, held(crude, salt), "{salt:?}");
        assert!((oil as f64 - 0.05 * held(crude, salt) as f64).abs() <= 1.0);
    }
    assert_eq!(organic(&washed.desalted_crude), organic(crude));
    assert_eq!(
        (organic(crude), organic(&washed.brine)),
        (4 * 7_001 + 11_003, 0)
    );
    let both = [washed.desalted_crude.clone(), washed.brine.clone()];
    let after = StreamInventory::mix(layout, &both).unwrap();
    let before = StreamInventory::mix(layout, &[crude.clone(), wash(layout)]).unwrap();
    assert_eq!(after.elements(layout), before.elements(layout));

    // The crude unit, cut where the laboratory did and in the middle of its cuts. Each product has the acid number of the cut that it comes from, but for whole µmol.
    let card = charge.cut_card(
        AtmosphericCutpoints::new([-50, 150, 230, 280, 340]).unwrap(),
        [
            (FeedAccount::Component(WATER), Draw::SourWater.exclusive()),
            (
                FeedAccount::Component(SEDIMENT),
                Draw::AtmosphericResidue.exclusive(),
            ),
        ]
        .into_iter()
        .chain(washed.desalted_crude.traces().keys().filter_map(|trace| {
            let bound = matches!(trace, TraceAccount::OrganicChlorine(_));
            let to_residue = Draw::AtmosphericResidue.exclusive();
            (!bound).then_some((FeedAccount::FreeTrace(*trace), to_residue))
        })),
    );
    let products = card.unwrap().run(layout, &washed.desalted_crude).unwrap();
    let [light, middle, diesel, gas_oil] = [
        Draw::Naphtha,
        Draw::Kerosene,
        Draw::Diesel,
        Draw::AtmosphericGasOil,
    ]
    .map(|draw| products.stream(draw));
    let both = StreamInventory::mix(layout, &[diesel.clone(), gas_oil.clone()]).unwrap();
    // Within a cut each degree has whole µmol. So half a cut can be off by one for each of its degrees, a whole cut only by its own rounding.
    for (stream, number, off) in [
        (light, TAN[0], 1),
        (middle, TAN[1], 1),
        (&both, TAN[2], 1),
        (diesel, TAN[2], 50),
        (gas_oil, TAN[2], 60),
    ] {
        let mass_fg = weights().mass_fg(&stream.elements(layout).unwrap());
        let expected = acid_umol(number, mass_fg.unwrap()).unwrap();
        let found = acid(stream);
        assert!((found - expected).abs() <= off, "{found} {expected}");
    }
    let residue = tan(products.stream(Draw::AtmosphericResidue), layout).unwrap();
    assert!(residue > TAN[3] && residue < TAN[4], "{residue}");
    let whole: i64 = lab.acid.unwrap().iter().sum();
    assert_eq!(acid(crude), whole);
    assert_eq!(products.streams.iter().map(acid).sum::<i64>(), whole);
    let basic = |ix| crude.account(ix, BasicNitrogen);
    assert_eq!(basic(cut.residue_slot().unwrap()), Some(51_000));
    // Nobody measured its refractory sulfur, and the stream says so.
    assert_eq!(
        crude.account(cut.residue_slot().unwrap(), RefractorySulfur),
        None
    );
}

#[test]
fn what_nobody_measured_makes_no_crude() {
    let light = |cut: &AssayCut<_>| empty(cut.layout());
    let made = |lab: &Lab| {
        let cut = lab.cut();
        let light = light(&cut);
        let made = AssayedCharge::from_crude(&cut, &light, &weights(), WATER, SEDIMENT);
        made.map(|_| ()).unwrap_err()
    };
    for i in 0..9 {
        let mut lab = Lab::new("grade:toy", 2);
        let (missing, _) = lab.readings.remove(i);
        let AssayChargeError::Contaminant(error) = made(&lab) else {
            panic!("{missing:?}");
        };
        assert_eq!(error, ContaminantError::Unknown(missing));
        assert_eq!(error.to_refusal().unwrap().unwrap().code().value(), 203);
    }
    let mut lab = Lab::new("grade:toy", 2);
    lab.acid = None;
    let error = AssayChargeError::Contaminant(ContaminantError::UnknownInCuts(Acid));
    assert_eq!(made(&lab), error);
    // Without its basic nitrogen it is still a crude, which does not know it.
    let mut lab = Lab::new("grade:toy", 2);
    lab.basic = None;
    let cut = lab.cut();
    let charge = charge(&cut);
    let residue = cut.residue_slot().unwrap();
    assert_eq!(charge.inventory().account(residue, BasicNitrogen), None);
    assert!(charge.inventory().account(residue, Acid).is_some());
}

#[test]
fn the_light_ends_say_nothing_about_contaminants() {
    let cut = Lab::new("grade:toy", 2).cut();
    let layout = cut.layout();
    let made = |light: &StreamInventory, water, sediment| {
        let made = AssayedCharge::from_crude(&cut, light, &weights(), water, sediment);
        made.map(|_| ()).unwrap_err()
    };
    let (umol, carry_nmol) = (5, 0);
    let water = [(WATER, MaterialAmount::Species { umol, carry_nmol })];
    let wet = StreamInventory::new(layout, water, []).unwrap();
    let error = AssayChargeError::AssayAccountOverride(WATER);
    assert_eq!(made(&wet, WATER, SEDIMENT), error);
    let (bulk_umol, ash_ug) = ([0; 7], 1);
    let dirt = [(SEDIMENT, MaterialAmount::Attributed { bulk_umol, ash_ug })];
    let dirty = StreamInventory::new(layout, dirt, []).unwrap();
    let error = AssayChargeError::AssayAccountOverride(SEDIMENT);
    assert_eq!(made(&dirty, WATER, SEDIMENT), error);
    let salt = TraceAccount::SodiumChloride;
    let salty = StreamInventory::new(layout, [], [(salt, 1)]).unwrap();
    let error = AssayChargeError::ContaminantOverride(salt);
    assert_eq!(made(&salty, WATER, SEDIMENT), error);
    let none = empty(layout);
    for other in [SEDIMENT, H2S, ComponentIx(9_999)] {
        let error = AssayChargeError::NotWater(other);
        assert_eq!(made(&none, other, SEDIMENT), error);
    }
    // A cut of the oil is no place for the sediment.
    let error = AssayChargeError::AssayAccountOverride(ComponentIx(20));
    assert_eq!(made(&none, WATER, ComponentIx(20)), error);
}

/// Two crudes in one tank, and a lot of a crude, have the acid of what went in.
#[test]
fn a_slate_and_a_cargo_keep_the_acid() {
    let labs = [Lab::new("grade:toy", 2), Lab::new("grade:other", 5)];
    let cuts = labs.each_ref().map(Lab::cut);
    let charges = cuts.each_ref().map(charge);
    let slate = AssaySlate::new(&basis(), &at(7), &[&charges[0], &charges[1]]).unwrap();
    let acids = labs.each_ref().map(|lab| lab.acid.unwrap());
    let residue = cuts[0].residue_slot().unwrap();
    let whole = |i: usize| acids.iter().map(|of| of[i]).sum::<i64>();
    assert_eq!(slate.inventory().account(residue, Acid), Some(whole(4)));
    let number = tan(slate.inventory(), slate.layout()).unwrap();
    let of = |i: usize| tan(charges[i].inventory(), cuts[i].layout()).unwrap();
    assert!(
        number > of(0).min(of(1)) && number < of(0).max(of(1)),
        "{number}"
    );
    for (lot, acids) in slate.lots().iter().map(|lot| &lot.inventory).zip([0, 1]) {
        assert!(lot.account(residue, Acid).is_some(), "{acids}");
    }

    let weights = weights();
    let lot = charges[0].scale_to_cargo(
        digest("lot"),
        &weights,
        7_000_000_000_000_000_000,
        1_000_000_000_000,
    );
    let lot = lot.unwrap_or_else(|error| panic!("{error:?}"));
    let lot = lot.charge().inventory();
    let scaled = tan(lot, cuts[0].layout()).unwrap();
    // Each cut of the lot has whole µmol.
    let grain = lot.rows().len() as f64 / acid(lot) as f64;
    assert!((scaled / of(0) - 1.0).abs() < grain, "{scaled}");
}

/// 100,000 crudes with all kinds of salt loads, fewer grains than outlets and more than a float can count among them.
#[test]
fn desalter_split_salts_close_nmol() {
    let revision = pin("small");
    let oil = ComponentKind::Pseudocomponent {
        cut: name("oil"),
        characterization: revision.clone(),
    };
    const OIL: ComponentIx = ComponentIx(3);
    let slots = vec![(OIL, oil), (WATER, water_kind())];
    let layout = ComponentLayout::new(revision, slots).unwrap();
    let weights = weights();
    let mut dice = 88_172_645_463_325_252_u64;
    let mut roll = |n: u64| {
        dice ^= dice << 13;
        dice ^= dice >> 7;
        dice ^= dice << 17;
        dice % n
    };
    let cards: Vec<_> = (0..100)
        .map(|k| (k, desalter(&layout, f64::from(k) / 100.0)))
        .collect();
    let wash = wash(&layout);
    let bulk_umol = [70_000_000, 130_000_000, 0, 0, 0, 0, 0];
    let ash_ug = 0;
    for _ in 0..100_000 {
        let salts = SALTS.map(|salt| {
            let amount = match roll(4) {
                0 => roll(3),
                1 => roll(2_000_000),
                2 => (1 << 53) - 2 + roll(5),
                _ => (1 << 54) - 2 + roll(5),
            };
            (salt, amount as i64)
        });
        let chlorine = (TraceAccount::OrganicChlorine(OIL), roll(100_000) as i64);
        let rows = [(OIL, MaterialAmount::Attributed { bulk_umol, ash_ug })];
        let traces = salts.into_iter().chain([chlorine]);
        let crude = StreamInventory::new(&layout, rows, traces).unwrap();
        let (hundredths, card) = &cards[roll(100) as usize];
        let split = card.run(&layout, &weights, &crude, &wash, conditions(0.0));
        let split = split.unwrap();
        for (salt, amount) in salts {
            let (oil, brine) = (held(&split.desalted_crude, salt), held(&split.brine, salt));
            assert_eq!(oil + brine, amount, "{salt:?} at {hundredths}");
            let share = i128::from(amount) * i128::from(*hundredths);
            assert!(
                (i128::from(brine) * 100 - share).abs() <= 100,
                "{salt:?}: {brine}"
            );
        }
        assert_eq!(held(&split.desalted_crude, chlorine.0), chlorine.1);
        assert_eq!(held(&split.brine, chlorine.0), 0);
    }
}

fn screened(oil: &GradeMasses) -> Stock<'_> {
    Stock {
        known: &oil.known,
        rest_fg: oil.rest_fg,
        may_be: &oil.may_be,
    }
}

/// 996 parts of one crude and 2 parts each of two others that the tank's ledger no longer tells apart. Of a thin crude the tank takes a little. More
/// would be safe with one of the two and not with the other, and much is never safe.
#[test]
fn a_tank_of_forgotten_grades_takes_what_is_safe_whatever_they_are() {
    let revision = pin("oils");
    let oil = ComponentKind::Pseudocomponent {
        cut: name("oil"),
        characterization: revision.clone(),
    };
    let layout = ComponentLayout::new(revision, vec![(ComponentIx(0), oil)]).unwrap();
    let weights = weights();
    let class = SegClassId::parse("crude").unwrap();
    let tank = TankId::parse("toy/TK-1").unwrap();
    let stock = |grade: &str, parts: i64| {
        let bulk_umol = [50_000 * parts, 100_000 * parts, 0, 0, 0, 0, 0];
        let oil = MaterialAmount::Attributed {
            bulk_umol,
            ash_ug: 0,
        };
        let oil = StreamInventory::new(&layout, [(ComponentIx(0), oil)], []).unwrap();
        let mass_fg = weights.mass_fg(&oil.elements(&layout).unwrap()).unwrap();
        let origin = OriginId {
            source: digest("cargo"),
            card: digest(grade),
        };
        TankContents::tracked(oil, OriginVec::single(origin, mass_fg).unwrap())
    };
    let card = |grade: &str, sbn_milli, in_milli| WieheCard {
        revision: digest(grade),
        evidence: pin(grade).digest,
        method: WieheMethod::SyntheticFixture,
        density_fg_per_ul: 700_000_000_000,
        sbn_milli,
        in_milli,
    };
    let screen = WieheScreen::new(
        [
            card("main", 45_000, 20_000),
            card("mild", 45_000, 10_000),
            card("heavy", 45_000, 25_000),
            card("thin", 20_000, 0),
        ],
        1400,
    )
    .unwrap();
    let registry =
        SegregationRegistry::new(vec![class.clone()], vec![(class.clone(), class.clone())]);
    let policy = OriginPolicy {
        retention_numerator: 1,
        retention_denominator: 100,
        max_entries: 8,
    };
    let spec = TankSpec {
        id: tank.clone(),
        service: TankService::Crude,
        segregation: class.clone(),
        envelope: MassEnvelope {
            heel_fg: 0,
            minimum_stock_fg: 0,
            maximum_fg: u128::MAX,
        },
    };
    let contents = stock("main", 996);
    let seeds = vec![TankSeed { spec, contents }];
    let farm = TankFarm::new(&layout, &weights, registry.unwrap(), policy, seeds);
    let mut farm = farm.unwrap();
    let mut receive = |ns, cargo: &[(&str, i64)]| {
        let inputs = cargo.iter().map(|&(grade, parts)| ReceiptInput {
            id: name(grade),
            segregation: class.clone(),
            contents: stock(grade, parts),
        });
        let mut hidden = BTreeSet::new();
        let filled =
            farm.receive_screened_crude(&tank, SimTimeNs(ns), inputs.collect(), |heel, cargo| {
                hidden.clone_from(&heel.may_be);
                screen.admit_with_rest(screened(heel), screened(cargo))
            });
        let filled = match filled {
            Ok(_) => Ok(()),
            Err(CrudeScreenError::Screen(error)) => Err(error),
            Err(error) => panic!("{error:?}"),
        };
        (filled, hidden.len(), farm.digest())
    };
    let (filled, hidden, opening) = receive(1, &[("mild", 2), ("heavy", 2)]);
    assert_eq!((filled, hidden), (Ok(()), 0));
    // With 1,000 parts of the thin crude the main one is still safe and the heavy one is not. With 3,000 not even the main one is.
    let (open, hidden, after) = receive(2, &[("thin", 1_000)]);
    assert!(matches!(open, Err(CompatError::Unresolved(_))), "{open:?}");
    assert_eq!((hidden, after), (2, opening));
    let (shut, _, after) = receive(2, &[("thin", 3_000)]);
    assert!(matches!(shut, Err(CompatError::PathRefused(_))), "{shut:?}");
    assert_eq!(after, opening);
    let (filled, hidden, after) = receive(2, &[("thin", 500)]);
    assert_eq!((filled, hidden), (Ok(()), 2));
    assert_ne!(after, opening);
}

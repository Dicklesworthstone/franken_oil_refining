//! Two identical lots of one crude per period. Each lot supplies both
//! pools. The plant chooses one treatment and one residue outlet per lot.
//! All operating cards, prices and capacity vectors here are synthetic.
//!
//! numbers: invented
#[path = "crude_slate/assays.rs"]
pub mod assays;
#[path = "crude_slate/relaxation.rs"]
pub mod relaxation;
#[path = "crude_slate/settlement.rs"]
pub mod settlement;
#[allow(dead_code, unused_imports)]
#[path = "hydroprocessing_sulfur.rs"]
pub mod train;

use forl_flowsheet::hydroprocessing::ProductLimits;
use forl_flowsheet::network::{SimDurationNs, UnitId};
use forl_flowsheet::slate::netback::Netbacks;
use forl_flowsheet::slate::relief::{Group, Inputs, ReliefStudy};
use forl_flowsheet::slate::valuation::{PriceDeck, TreatingPoint};
use forl_flowsheet::slate::{Limits, Loads, PlanError, Resource::*, RouteBook};
use forl_unitops::coker::DelayedCokerL1Card;
use forl_unitops::coker::parcel::{CokerOperation, CokerParcelRun};
use forl_unitops::slate::CrudeParcel;

pub const TARGET: ProductLimits = ProductLimits {
    sulfur_ppbw: 12_300_000,
    nitrogen_ppbw: 700_000,
};
// Name, charged hydrogen and fresh active MEA (both in µmol).
const MODES: [(&str, i64, i64); 2] = [("lean", 1_500_000, 50_000), ("deep", 2_500_000, 100_000)];

pub fn prices() -> PriceDeck {
    PriceDeck {
        treated_oil: 800_000,
        downgraded_oil: 400_000,
        hydrogen: 10_000,
        amine: 1_000,
        recovered_sulfur: 80_000,
        untreated_residue: 160_000,
        coke: 100_000,
        gas: 300_000,
        naphtha: 700_000,
        gas_oil: 550_000,
    }
}

pub struct Grade {
    pub parcel: CrudeParcel,
    pub treating: [train::Case; 2],
    pub coker: CokerParcelRun,
    pub book: RouteBook,
    pub prices: PriceDeck,
}

impl Grade {
    pub fn inputs(&self) -> Inputs<'_> {
        (&self.parcel, &self.book)
    }

    pub fn requote(&self) -> Result<RouteBook, PlanError> {
        offers(&self.parcel, &self.treating, &self.coker, self.prices)
    }

    /// Reprice one whole parcel under the applicable forward strip. The
    /// two-lot study repeats this same pair of compulsory routing pools.
    pub fn single_lot(&self, curve: &Netbacks) -> Result<RouteBook, PlanError> {
        let book = offers(&self.parcel, &self.treating, &self.coker, curve.deck())?;
        RouteBook::new(&self.parcel, curve.digest(), book.blocks()[..2].to_vec())
    }
}

fn offers(
    parcel: &CrudeParcel,
    cases: &[train::Case; 2],
    coker: &CokerParcelRun,
    deck: PriceDeck,
) -> Result<RouteBook, PlanError> {
    let mut treating = Vec::new();
    for (case, (name, hydrogen, _)) in cases.iter().zip(MODES) {
        // All active MEA exits in rich solvent. No regeneration credit.
        // One S atom per H2S fed from the stripper to recovery. Only
        // elemental sulfur actually recovered in the condenser earns revenue.
        let point = TreatingPoint {
            name: name.into(),
            parcel: parcel.digest(),
            physical: case.plant.receipt.digest(),
            oil: case
                .parcel_oil(parcel, TARGET)
                .map_err(|_| PlanError::StaleParcel)?,
            limits: TARGET,
            hydrogen_nmol: i128::from(hydrogen) * 1000,
            amine_nmol: case.nmol("AMINE", 1, train::MEA),
            sru_sulfur_nmol: case.nmol("SWS", 1, train::H2S),
            recovered_sulfur_fg: case.nmol("CLAUS", 1, train::SULFUR) * 32_000_000,
        };
        treating.push(deck.treat(parcel, point)?);
    }
    let bottoms = deck.bottoms(parcel, coker)?;
    RouteBook::new(
        parcel,
        deck.digest(),
        vec![treating.clone(), bottoms.clone(), treating, bottoms],
    )
}

pub fn grade(heavy: bool) -> Grade {
    prepare(heavy, 1, prices())
}

pub fn prepare(heavy: bool, revision: u8, prices: PriceDeck) -> Grade {
    let parcel = assays::parcel_at(heavy, revision);
    let treating = MODES.map(|(_, hydrogen_umol, amine)| {
        let s = train::Settings {
            hydrogen_umol,
            ..train::Settings::default()
        };
        train::run_polished(&parcel, s, amine).unwrap()
    });
    let coker = DelayedCokerL1Card::default()
        .process_bottoms(
            &parcel,
            &train::atomic_weights(),
            CokerOperation {
                duration: SimDurationNs(3_600_000_000_000),
                ccr_wt_pct: if heavy { 20.0 } else { 16.0 },
                fot_k: 769.15,
                drum_pressure_barg: 1.5,
                recycle_frac: 0.10,
                drum_pairs: 2,
                fill_hours: 16,
            },
        )
        .unwrap();
    let book = offers(&parcel, &treating, &coker, prices).unwrap();
    Grade {
        parcel,
        treating,
        coker,
        book,
        prices,
    }
}

pub fn study() -> ReliefStudy {
    // Fixed plant limits for two lots. One heavy charge or both light
    // charges fit the coker. The sale outlet can take either full slate.
    let limits = Limits {
        site: UnitId::parse("slate/SITE-1").unwrap(),
        capacity: Loads::from([
            (HydrogenNmol, 3_000_000_000),
            (AmineNmol, 100_000_000),
            (SulfurNmol, 1_000_000_000),
            (CokerFeedFg, 701_100_000_000_000_000),
            (FuelOilFg, 2_000_000_000_000_000_000),
        ]),
    };
    ReliefStudy::new(
        limits,
        Loads::from([
            (HydrogenNmol, 2_000_000_000),
            (AmineNmol, 100_000_000),
            (SulfurNmol, 200_000_000),
        ]),
        Loads::from([(CokerFeedFg, 701_100_000_000_000_000)]),
    )
    .unwrap()
}

fn names<'a>(grade: &'a Grade, choices: &[usize]) -> Vec<&'a str> {
    grade
        .book
        .blocks()
        .iter()
        .zip(choices)
        .map(|(block, &i)| block[i].name.as_str())
        .collect()
}

fn main() {
    let light = grade(false);
    let heavy = grade(true);
    let study = study();
    let mut meter = train::Meter(100_000);
    let result = study
        .compare(light.inputs(), heavy.inputs(), &mut meter)
        .unwrap();
    println!("lane=synthetic gate_eligible=false two_lots=true");
    for (name, grade, sulfur, bottoms) in [
        (
            "light-sweet",
            &light,
            &result.sulfur.light,
            &result.bottoms.light,
        ),
        (
            "heavy-sour",
            &heavy,
            &result.sulfur.heavy,
            &result.bottoms.heavy,
        ),
    ] {
        println!(
            "{name} base={:?} contribution_micro_usd={} used={:?}",
            names(grade, &sulfur.base.choices),
            sulfur.base.value_micro_usd,
            sulfur.base.used
        );
        let base = settlement::settle(grade, study.limits(), &sulfur.base).unwrap();
        let proof = relaxation::certify(
            &grade.parcel,
            &grade.book,
            study.limits(),
            &sulfur.base,
            512,
            &mut meter,
        )
        .unwrap();
        println!(
            "  whole_lot_loss_micro_usd={}/{} proof_nodes={}",
            proof.loss().num(),
            proof.loss().den(),
            proof.nodes()
        );
        println!("  base products {base:?}");
        for (arm, group, pair) in [
            ("sulfur", Group::SulfurChain, sulfur),
            ("bottoms", Group::BottomsOutlet, bottoms),
        ] {
            let limits = study.relieved_limits(group).unwrap();
            let actual = settlement::settle(grade, &limits, &pair.relieved).unwrap();
            relaxation::certify(
                &grade.parcel,
                &grade.book,
                &limits,
                &pair.relieved,
                512,
                &mut meter,
            )
            .unwrap();
            println!(
                "  {arm} on_spec_oil_fg={} saleable_s_nmol={} stack_so2_fg={}",
                actual.on_spec_oil_fg,
                actual.marketable_s_nmol,
                actual.stack_so2_fg()
            );
            println!(
                "  {arm} tight={:?} relieved={:?} gain_micro_usd={}",
                pair.binding,
                names(grade, &pair.relieved.choices),
                pair.gain_micro_usd
            );
        }
    }
    println!(
        "both_gains_increase_with_binding_evidence={}",
        result.supports_swap()
    );
    // Half of each upgrade has a continuous value but cannot complete
    // either physical operation on a whole charge.
    let mut partial = study.limits().clone();
    partial.capacity.insert(HydrogenNmol, 3_500_000_000);
    partial.capacity.insert(AmineNmol, 125_000_000);
    partial
        .capacity
        .insert(CokerFeedFg, heavy.coker.feed_fg() * 3 / 2);
    let whole = heavy.book.solve(&partial, &mut meter).unwrap();
    let proof = relaxation::certify(
        &heavy.parcel,
        &heavy.book,
        &partial,
        &whole,
        512,
        &mut meter,
    )
    .unwrap();
    println!(
        "half_upgrades whole_micro_usd={} unattainable_micro_usd={}/{} proof_nodes={}",
        whole.value_micro_usd,
        proof.loss().num(),
        proof.loss().den(),
        proof.nodes()
    );
}

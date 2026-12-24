//! One physical assay supplies the entire delayed coker charge.
#[allow(dead_code)]
#[path = "../examples/assay_distillation.rs"]
mod assay;

use forl_assay::{AsOf, AssayAmounts, AssayKnot, AssayRevision};
use forl_balance::IntegerApportioner;
use forl_stream::{AtomicWeights, InventoryError};
use forl_types::{Digest32, SimDurationNs, SimTimeNs};
use forl_unitops::coker::parcel::{CokerOperation, CokerParcelError};
use forl_unitops::coker::{CokerElementsUmol, DelayedCokerL1Card};
use forl_unitops::slate::CrudeParcel;

const HEAVY: AssayAmounts = AssayAmounts {
    bulk_umol: [50_000_000, 75_000_000, 750_000, 150_000, 0, 0, 0],
    ash_ug: 0,
    organic_chlorine_nmol: 0,
};

fn parcel(bottoms: AssayAmounts, source: &[u8]) -> CrudeParcel {
    let (book, batch, basis, axis) = assay::fixture();
    let decision = AsOf::at(axis, SimTimeNs(7)).unwrap();
    let prior = book
        .select("grade:synthetic-medium", &batch, SimTimeNs(0), &decision)
        .unwrap();
    let mut evidence = prior.evidence().clone();
    evidence.source = Digest32::of("forl.test.assay", source);
    let light = AssayAmounts {
        bulk_umol: [10_000_000, 20_000_000, 4_000, 100, 0, 0, 0],
        ..AssayAmounts::default()
    };
    let knots = vec![
        AssayKnot {
            temperature_c: 490,
            cumulative: AssayAmounts::default(),
        },
        AssayKnot {
            temperature_c: 500,
            cumulative: light,
        },
    ];
    let revision = AssayRevision::new(evidence, knots, Some(bottoms)).unwrap();
    let cut = revision
        .cut_as_of(&decision, &basis, &IntegerApportioner)
        .unwrap();
    CrudeParcel::from_cut(&cut, 500).unwrap()
}

fn weights(carbon: i64) -> AtomicWeights {
    AtomicWeights::new(
        Digest32::of("forl.test.weights", b"edition"),
        &[
            (1, 1_000_000),
            (6, carbon),
            (7, 14_000_000),
            (16, 32_000_000),
        ],
    )
    .unwrap()
}

fn operation() -> CokerOperation {
    CokerOperation {
        duration: SimDurationNs(1_000_000_000),
        ccr_wt_pct: 20.0,
        fot_k: 769.15,
        drum_pressure_barg: 1.5,
        recycle_frac: 0.10,
        drum_pairs: 2,
        fill_hours: 16,
    }
}

#[test]
fn only_bottoms_supply_the_actual_four_products_and_furnace_duty() {
    let crude = parcel(HEAVY, b"heavy");
    let card = DelayedCokerL1Card::default();
    let w = weights(12_000_000);
    let run = card.process_bottoms(&crude, &w, operation()).unwrap();
    let output = run.output();
    assert_eq!(run.feed_fg(), 701_100_000_000_000_000);
    assert_eq!(
        output.total_elements(),
        CokerElementsUmol {
            c: 50_000_000,
            h: 75_000_000,
            s: 750_000,
            n: 150_000,
        }
    );
    // 0.307 of the sulfur and 0.342 of the nitrogen, as the card has them.
    assert_eq!(output.coke_lump.s, 230_250);
    assert_eq!(output.coke_lump.n, 51_300);
    for (stock, mass) in [
        (output.coke_lump, run.coke_fg()),
        (output.gas, run.gas_fg()),
        (output.naphtha, run.naphtha_fg()),
        (output.gas_oil, run.gas_oil_fg()),
    ] {
        assert!(mass > 0);
        assert_eq!(
            mass,
            (12 * stock.c + stock.h + 32 * stock.s + 14 * stock.n) * 1_000_000_000
        );
    }
    assert_eq!(
        run.feed_fg(),
        run.coke_fg() + run.gas_fg() + run.naphtha_fg() + run.gas_oil_fg()
    );
    assert_eq!(output.coke_kg_s, run.coke_fg() as f64 / 1e18);
    assert!((output.cycle_average.furnace_duty_kw - 0.7011 * 1.10 * 920.0).abs() < 1e-10);
    let slower = card
        .process_bottoms(
            &crude,
            &w,
            CokerOperation {
                duration: SimDurationNs(2_000_000_000),
                ..operation()
            },
        )
        .unwrap();
    assert_eq!(slower.coke_fg(), run.coke_fg());
    assert_eq!(2.0 * slower.output().coke_kg_s, output.coke_kg_s);
    assert_eq!(
        2.0 * slower.output().cycle_average.furnace_duty_kw,
        output.cycle_average.furnace_duty_kw
    );
    assert_ne!(slower.digest(), run.digest());
}

#[test]
fn integrated_handling_capacity_uses_weighed_coke_even_when_yields_predict_slack() {
    let crude = parcel(HEAVY, b"heavy");
    let w = weights(12_000_000);
    let mut card = DelayedCokerL1Card::default();
    // A coke with more hydrogen and sulfur than the average, so that it weighs more than the yields say.
    card.coke_composition.atomic_h_to_c = 0.55;
    card.coke_composition.sulfur_to_coke_frac = 0.45;
    let run = card.process_bottoms(&crude, &w, operation()).unwrap();
    let coke = run.coke_fg();
    assert!(coke as f64 > run.feed_fg() as f64 * run.output().yields_wt_pct.coke / 100.0);
    // A 1 kg/s limit allows exactly 10^9 fg per ns. Integral weights make
    // all of the actual coke representable on this interval grid.
    card.max_coke_handling_kg_s = 1.0;
    let mut op = operation();
    op.duration = SimDurationNs(i64::try_from(coke / 1_000_000_000).unwrap());
    assert_eq!(
        card.process_bottoms(&crude, &w, op).unwrap().coke_fg(),
        coke
    );
    op.duration.0 -= 1;
    let error = card.process_bottoms(&crude, &w, op).unwrap_err();
    assert_eq!(error.refusal_code(), Some(111));
    assert_eq!(
        error,
        CokerParcelError::CokeCapacityExceeded {
            actual_fg: coke,
            maximum_fg: coke - 1_000_000_000,
        }
    );
}

#[test]
fn assay_provenance_card_and_weight_table_each_invalidate_the_run() {
    let crude = parcel(HEAVY, b"source1");
    let other = parcel(HEAVY, b"source2");
    let mut card = DelayedCokerL1Card::default();
    let w = weights(12_000_000);
    let run = card.process_bottoms(&crude, &w, operation()).unwrap();
    assert_eq!(run.parcel_digest(), crude.digest());
    assert_eq!(run.revision_digest(), crude.revision_digest());
    assert_eq!(run.weights_digest(), w.digest());
    assert_eq!(card.process_bottoms(&crude, &w, operation()).unwrap(), run);
    let revised = card.process_bottoms(&other, &w, operation()).unwrap();
    assert_eq!(run.output(), revised.output());
    assert_ne!(run.digest(), revised.digest());
    let changed = card
        .process_bottoms(&crude, &weights(12_000_001), operation())
        .unwrap();
    assert_eq!(changed.feed_fg() - run.feed_fg(), 50_000_000_000);
    assert_ne!(run.weights_digest(), changed.weights_digest());
    assert_ne!(run.digest(), changed.digest());
    card.max_furnace_duty_kw += 1.0;
    let reconfigured = card.process_bottoms(&crude, &w, operation()).unwrap();
    assert_eq!(run.output(), reconfigured.output());
    assert_ne!(run.digest(), reconfigured.digest());
}

#[test]
fn unsupported_accounts_missing_weights_and_invalid_time_cannot_vanish() {
    let card = DelayedCokerL1Card::default();
    let w = weights(12_000_000);
    let crude = parcel(HEAVY, b"heavy");
    for account in 4..9 {
        let mut residue = HEAVY;
        match account {
            7 => residue.ash_ug = 1,
            8 => residue.organic_chlorine_nmol = 1,
            i => residue.bulk_umol[i] = 1,
        }
        assert!(matches!(
            card.process_bottoms(&parcel(residue, b"trace"), &w, operation()),
            Err(CokerParcelError::UnsupportedBottoms { .. })
        ));
    }
    let missing = AtomicWeights::new(w.revision(), &[(1, 1_000_000), (6, 12_000_000)]).unwrap();
    assert!(matches!(
        card.process_bottoms(&crude, &missing, operation()),
        Err(CokerParcelError::Inventory(InventoryError::MissingWeight(
            _
        )))
    ));
    for duration in [SimDurationNs(0), SimDurationNs(-1)] {
        assert_eq!(
            card.process_bottoms(
                &crude,
                &w,
                CokerOperation {
                    duration,
                    ..operation()
                }
            )
            .unwrap_err()
            .refusal_code(),
            Some(109)
        );
    }
    let cold = CokerOperation {
        fot_k: 500.0,
        ..operation()
    };
    assert_eq!(
        card.process_bottoms(&crude, &w, cold)
            .unwrap_err()
            .refusal_code(),
        Some(110)
    );
}

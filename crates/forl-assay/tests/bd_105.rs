//! In-memory exact material and decision-time witnesses for the measured assay path.
use forl_assay::characterize::{
    CRITICAL_PRESSURE, CRITICAL_TEMPERATURE, MOLAR_MASS, PropertyMethodCard,
};
use forl_assay::d86::{D86_VOLUME_PERCENT, D86VolumeTemperaturesF};
use forl_assay::vacuum::{AbsoluteMmHg, ObservedTemp, VacuumObservation, WatsonFactor};
use forl_assay::*;
use forl_balance::{ApportionmentError, ApportionmentReceipt, IntegerApportioner};
use forl_basis::{
    ColumnSplit, ComponentIx, ComponentKind, ExactApportioner, RecipientWeight, TbpBasisPair,
};
use forl_registry::schemas::{OracleCase, OracleQuantity, OracleRow, Oracles};
use forl_registry::{Milestone, hydrate};
use forl_thermo_bridge::petroleum;
use forl_types::{AxisStamp, FixKind, Refusal, WorldId};
use std::collections::BTreeMap;

fn axis(name: &str) -> TimeAxis {
    TimeAxis::Sim(WorldId::parse(name).unwrap())
}
fn cutoff(t: i64) -> AsOf<SimTimeNs> {
    AsOf::at(axis("world-a"), SimTimeNs(t)).unwrap()
}
fn name(s: &str) -> ReferenceKind {
    ReferenceKind::parse(s).unwrap()
}
fn digest(s: &str) -> Digest32 {
    Digest32::of("assay-test", s.as_bytes())
}
fn evidence(available: i64, recorded: i64) -> AssayEvidence {
    AssayEvidence {
        grade: GradeToken::parse("grade:toy").unwrap(),
        batch: name("batch-a"),
        method: DependencyRef {
            kind: name("atmospheric-tbp"),
            digest: digest("method"),
        },
        sampling: digest("sampling"),
        custody: digest("custody"),
        source: digest("source"),
        rights: AssayRights::Synthetic,
        lane: EvidenceLane::SyntheticTruth,
        stamp: QuadTemporalStamp::new(
            axis("world-a"),
            (SimTimeNs(0), SimTimeNs(1000)),
            Some(SimTimeNs(1)),
            SimTimeNs(available),
            SimTimeNs(recorded),
            None,
        )
        .unwrap(),
    }
}
fn amounts(carbon: i64) -> AssayAmounts {
    AssayAmounts {
        bulk_umol: [carbon, 0, 0, 0, 0, 0, 0],
        ..AssayAmounts::default()
    }
}
fn knots(upper: i16, total: AssayAmounts) -> Vec<AssayKnot> {
    vec![
        AssayKnot {
            temperature_c: -50,
            cumulative: AssayAmounts::default(),
        },
        AssayKnot {
            temperature_c: upper,
            cumulative: total,
        },
    ]
}
fn pair() -> TbpBasisPair {
    let pin = DependencyRef {
        kind: name("synthetic-basis"),
        digest: digest("basis"),
    };
    TbpBasisPair::new(
        &pin,
        &[ComponentKind::AttributedLump {
            class: name("held-stock"),
            card: pin.clone(),
        }],
    )
    .unwrap()
}

#[test]
fn selected_revision_obeys_grade_batch_validity_and_both_inclusive_cutoffs() {
    let earlier = AssayRevision::new(evidence(5, 6), knots(20, amounts(8)), None).unwrap();
    let later = AssayRevision::new(evidence(10, 15), knots(20, amounts(9)), None).unwrap();
    let book = AssayBook::new(
        EvidenceLane::SyntheticTruth,
        vec![later.clone(), earlier.clone()],
    )
    .unwrap();
    let select = |grade: &str, batch: &str, valid_at: i64, at: &AsOf<SimTimeNs>| {
        book.select(grade, &name(batch), SimTimeNs(valid_at), at)
            .map(AssayRevision::digest)
    };
    assert_eq!(
        select("grade:toy", "batch-a", 1, &cutoff(5)),
        Err(AssayLookupError::Missing)
    );
    assert_eq!(
        select("grade:toy", "batch-a", 1, &cutoff(6)),
        Ok(earlier.digest())
    );
    let historical = AsOf::new(axis("world-a"), SimTimeNs(9), SimTimeNs(99)).unwrap();
    assert_eq!(
        select("grade:toy", "batch-a", 1, &historical),
        Ok(earlier.digest())
    );
    assert_eq!(
        select("grade:toy", "batch-a", 1, &cutoff(14)),
        Ok(earlier.digest())
    );
    assert_eq!(
        select("grade:toy", "batch-a", 1, &cutoff(15)),
        Ok(later.digest())
    );
    assert_eq!(
        select("grade:toy", "batch-b", 1, &cutoff(15)),
        Err(AssayLookupError::Missing)
    );
    assert_eq!(
        select("grade:toy", "batch-a", 1000, &cutoff(1010)),
        Err(AssayLookupError::Missing)
    );
    assert_eq!(
        select("toy", "batch-a", 1, &cutoff(15))
            .unwrap_err()
            .refusal_code(),
        Some(112)
    );
    assert_eq!(
        AssayLookupError::Missing.missing_fix(),
        Some(FixKind::SupplyInput { field: "assay" })
    );
    assert_eq!(
        QuadTemporalStamp::<SimTimeNs>::decode(&later.evidence().stamp.encode()).unwrap(),
        later.evidence().stamp
    );
    assert!(matches!(
        later.cut_as_of(&cutoff(12), &pair(), &IntegerApportioner),
        Err(AssayCutError::Unavailable)
    ));
    assert!(matches!(
        later.cut_as_of(&cutoff(1000), &pair(), &IntegerApportioner),
        Err(AssayCutError::OutsideValidity {
            valid_at: SimTimeNs(1000)
        })
    ));
    let historical_cut = later
        .cut_at(SimTimeNs(1), &cutoff(1000), &pair(), &IntegerApportioner)
        .unwrap();
    assert_ne!(
        historical_cut.digest(),
        later
            .cut_at(SimTimeNs(2), &cutoff(1000), &pair(), &IntegerApportioner)
            .unwrap()
            .digest()
    );
    let wrong_world = AsOf::at(axis("world-b"), SimTimeNs(80)).unwrap();
    assert!(matches!(
        later.cut_as_of(&wrong_world, &pair(), &IntegerApportioner),
        Err(AssayCutError::Time(_))
    ));
}

#[test]
fn conflicting_visible_revisions_require_disambiguation_and_duplicates_are_idempotent() {
    let one = AssayRevision::new(evidence(5, 6), knots(20, amounts(8)), None).unwrap();
    let two = AssayRevision::new(evidence(5, 6), knots(20, amounts(9)), None).unwrap();
    for rows in [
        vec![one.clone(), two.clone()],
        vec![two.clone(), one.clone()],
    ] {
        let book = AssayBook::new(EvidenceLane::SyntheticTruth, rows).unwrap();
        assert!(matches!(
            book.select("grade:toy", &name("batch-a"), SimTimeNs(1), &cutoff(6)),
            Err(AssayLookupError::Ambiguous { .. })
        ));
    }
    let book =
        AssayBook::new(EvidenceLane::SyntheticTruth, vec![one.clone(), one.clone()]).unwrap();
    assert_eq!(
        book.select("grade:toy", &name("batch-a"), SimTimeNs(1), &cutoff(6))
            .unwrap()
            .digest(),
        one.digest()
    );
}

#[test]
fn measured_interval_closes_every_account_with_known_fine_grains_and_separate_open_tail() {
    // The first two fine children are in different coarse slots. This makes the
    // tie direction visible after restriction even at 2^54 - 1 and i64::MAX.
    let high = AssayAmounts {
        bulk_umol: [(1 << 54) - 1, i64::MAX, 5, 4, 3, 2, 1],
        ash_ug: 7,
        organic_chlorine_nmol: 3,
    };
    let tail = amounts(20);
    let inputs = vec![
        AssayKnot {
            temperature_c: -46,
            cumulative: AssayAmounts::default(),
        },
        AssayKnot {
            temperature_c: -44,
            cumulative: high,
        },
    ];
    let rev = AssayRevision::new(evidence(5, 6), inputs.clone(), Some(tail)).unwrap();
    let basis = pair();
    let cut = rev
        .cut_as_of(&cutoff(6), &basis, &IntegerApportioner)
        .unwrap();
    let left = cut.rows()[&ComponentIx(0)];
    let right = cut.rows()[&ComponentIx(1)];
    assert_eq!(left.bulk_umol, [1 << 53, i64::MAX / 2 + 1, 3, 2, 2, 1, 1]);
    assert_eq!(
        right.bulk_umol,
        [(1 << 53) - 1, i64::MAX / 2, 2, 2, 1, 1, 0]
    );
    assert_eq!(
        (
            left.ash_ug,
            right.ash_ug,
            left.organic_chlorine_nmol,
            right.organic_chlorine_nmol
        ),
        (4, 3, 2, 1)
    );
    assert_eq!(cut.rows()[&cut.residue_slot().unwrap()], tail);
    assert_eq!(
        &cut.layout().slots()[..basis.coarse().slots().len()],
        basis.coarse().slots()
    );
    assert_eq!(cut.residue_slot(), Some(ComponentIx(181)));
    assert_eq!(cut.endpoint_c(), -44);
    assert_eq!(cut.receipts().len(), 9);
    let proof: &ApportionmentReceipt = &cut.receipts()[0].receipt;
    assert_eq!(proof.total, i128::from((1_i64 << 54) - 1));
    let direct = IntegerApportioner
        .apportion(
            proof.column,
            proof.total,
            &[
                RecipientWeight {
                    component: ComponentIx(4),
                    weight: 1,
                },
                RecipientWeight {
                    component: ComponentIx(5),
                    weight: 1,
                },
            ],
        )
        .unwrap();
    assert_eq!(proof.digest(), direct.receipt.digest());
    let reverse = AssayRevision::new(
        evidence(5, 6),
        inputs.into_iter().rev().collect(),
        Some(tail),
    )
    .unwrap();
    assert_eq!(rev.digest(), reverse.digest());
    assert_eq!(
        cut.digest(),
        reverse
            .cut_as_of(&cutoff(6), &basis, &IntegerApportioner)
            .unwrap()
            .digest()
    );
}

#[test]
fn no_residue_or_extrapolation_is_inferred_at_partial_assay_endpoint() {
    let basis = pair();
    let rev = AssayRevision::new(evidence(5, 6), knots(-45, amounts(75)), None).unwrap();
    let result = rev
        .cut_as_of(&cutoff(6), &basis, &IntegerApportioner)
        .unwrap();
    assert_eq!(result.residue_slot(), None);
    assert_eq!(result.rows().len(), 1);
    assert_eq!(result.rows()[&ComponentIx(0)], amounts(75));
    assert_eq!(result.layout(), basis.coarse());
    let rev =
        AssayRevision::new(evidence(5, 6), knots(-45, amounts(75)), Some(amounts(25))).unwrap();
    let result = rev
        .cut_as_of(&cutoff(6), &basis, &IntegerApportioner)
        .unwrap();
    assert_eq!(result.rows().len(), 2);
    assert_eq!(result.rows()[&ComponentIx(0)], amounts(75));
    assert_eq!(result.rows()[&ComponentIx(181)], amounts(25));
    assert_eq!(rev.totals(), amounts(100));
}

#[test]
fn invalid_or_prohibited_assays_cannot_produce_physical_inputs() {
    let mut rows = knots(20, amounts(10));
    rows.push(AssayKnot {
        temperature_c: 30,
        cumulative: amounts(9),
    });
    assert!(matches!(
        AssayRevision::new(evidence(5, 6), rows, None),
        Err(AssayRevisionError::DecreasingAccount {
            at_c: 30,
            column: 0
        })
    ));
    assert!(matches!(
        AssayRevision::new(evidence(5, 6), knots(851, amounts(5)), None),
        Err(AssayRevisionError::TemperatureOutsideBasis(851))
    ));
    assert!(matches!(
        AssayRevision::new(
            evidence(5, 6),
            knots(10, amounts(i64::MAX)),
            Some(amounts(1))
        ),
        Err(AssayRevisionError::AccountOverflow { column: 0 })
    ));
    let mut reference = evidence(5, 6);
    reference.rights = AssayRights::ReferenceOnly;
    let reference = AssayRevision::new(reference, knots(10, amounts(5)), None).unwrap();
    assert!(matches!(
        reference.cut_as_of(&cutoff(6), &pair(), &IntegerApportioner),
        Err(AssayCutError::ReferenceOnly)
    ));
    let mut synthetic = evidence(5, 6);
    synthetic.lane = EvidenceLane::PublicObserved;
    assert_eq!(
        AssayRevision::new(synthetic, knots(10, amounts(5)), None),
        Err(AssayRevisionError::SyntheticLaneRequired)
    );
}

/// A guard outside this crate reads from the stamp when a revision became known, and so can turn it away from an earlier decision.
#[test]
fn a_revision_tells_a_guard_when_it_became_available() {
    let revision = AssayRevision::new(evidence(10, 15), knots(20, amounts(9)), None).unwrap();
    let stamp = &revision.evidence().stamp;
    assert_eq!(stamp.available(), SimTimeNs(10));
    let known_at = |decision| {
        let decision = AxisStamp::Sim(evidence(decision, decision).stamp);
        AxisStamp::Sim(stamp.clone()).available_as_of(&decision)
    };
    assert_eq!([9, 10].map(known_at), [Ok(false), Ok(true)]);
}

/// One nanosecond before the only revision is recorded, the grade has none. The refusal asks for the assay.
#[test]
fn a_grade_without_a_known_revision_asks_for_its_assay() {
    let revision = AssayRevision::new(evidence(10, 15), knots(20, amounts(9)), None).unwrap();
    let book = AssayBook::new(EvidenceLane::SyntheticTruth, vec![revision]).unwrap();
    let select = |at: &AsOf<SimTimeNs>| {
        book.select("grade:toy", &name("batch-a"), SimTimeNs(1), at)
            .map(AssayRevision::digest)
    };
    assert!(select(&cutoff(15)).is_ok());
    let error = select(&cutoff(14)).unwrap_err();
    assert_eq!(error.refusal_code(), Some(212));
    let refusal = Refusal::new(
        212,
        error.subcase(),
        error.raised_by(),
        format!("{error:?}"),
    )
    .unwrap();
    assert_eq!(refusal.subcase(), Some("assay_missing"));
    assert_eq!(refusal.exit().value(), 3);
    assert_eq!(refusal.fix(), &FixKind::SupplyInput { field: "assay" });
    assert_eq!(error.missing_fix().as_ref(), Some(refusal.fix()));
}

/// The register's text, so that a row can be named by the digest of what stands there.
const ORACLES: &str = include_str!("../../../registries/oracles.toml");

/// A row of `registries/oracles.toml`, by its id. The log has its status and its digest.
fn oracle(id: &str) -> OracleRow {
    let mut rows = hydrate::<Oracles>(Milestone::M0, ORACLES.as_bytes()).unwrap();
    let row = rows.oracles.remove(id);
    let row = row.unwrap_or_else(|| panic!("registries/oracles.toml has no row {id}"));
    let line = format!("\nid = \"{id}\"\n");
    let text = ORACLES.split("[[oracle]]").find(|t| t.contains(&line));
    let digest = Digest32::of("forl.test.oracle-row.v1", text.unwrap().as_bytes());
    println!(
        r#"case {{"case": "{id}", "status": "{:?}", "row": "{digest}"}}"#,
        row.status
    );
    row
}

fn numbers(of: &BTreeMap<String, OracleQuantity>, name: &str, unit: &str) -> Vec<f64> {
    assert_eq!(of[name].unit, unit, "{name}");
    of[name].numbers.iter().map(|n| n.value()).collect()
}

/// Each number that came out lies within the row's tolerance of its answer.
fn holds(case: &OracleCase, name: &str, unit: &str, found: &[f64]) {
    let OracleCase::Answers {
        answers, within, ..
    } = case
    else {
        panic!("{case:?} has no answers");
    };
    let expected = numbers(answers, name, unit);
    assert_eq!(expected.len(), found.len());
    for ((&found, expected), printed) in found.iter().zip(expected).zip(&answers[name].numbers) {
        let width = within.around(*printed).unwrap();
        let off = (found - expected).abs();
        assert!(off <= width, "{name}: {found}, not {expected}");
    }
}

fn inputs(case: &OracleCase) -> &BTreeMap<String, OracleQuantity> {
    match case {
        OracleCase::Answers { inputs, .. } => inputs,
        OracleCase::Property(what) => panic!("{what} has no inputs"),
    }
}

#[test]
fn the_registered_known_answers_come_out() {
    let row = oracle("ORC-05");
    for case in &row.cases {
        let given = inputs(case);
        let distilled = numbers(given, "distilled", "vol%");
        assert_eq!(distilled, D86_VOLUME_PERCENT.map(f64::from));
        let d86 = numbers(given, "d86", "degF").try_into().unwrap();
        let tbp = D86VolumeTemperaturesF::new(d86).unwrap().to_tbp().unwrap();
        holds(case, "tbp", "degF", tbp.tbp_fahrenheit());
    }
    let row = oracle("ORC-06");
    for case in &row.cases {
        let one = |name, unit| numbers(inputs(case), name, unit)[0];
        let seen = VacuumObservation {
            temperature: ObservedTemp::from_fahrenheit(one("t", "degF")).unwrap(),
            pressure: AbsoluteMmHg::new(one("p", "mmHg")).unwrap(),
            watson: WatsonFactor::new(one("k_w", "")).unwrap(),
        };
        let boils = seen.atmospheric_tbp().unwrap().kelvin();
        holds(case, "t_b", "degR", &[1.8 * boils]);
    }
    let row = oracle("ORC-11");
    for case in &row.cases {
        let OracleCase::Answers { about, .. } = case else {
            panic!("{case:?} has no answers");
        };
        let one = |name, unit| numbers(inputs(case), name, unit)[0];
        let (boils_k, gravity) = (one("t_b", "K"), one("sg", ""));
        if about.as_deref() == Some("Kesler and Lee") {
            // Those of the refinery's towers.
            let [kelvin, _] = petroleum::critical(boils_k, gravity);
            holds(case, "t_c", "K", &[kelvin]);
            continue;
        }
        assert_eq!(about.as_deref(), Some("Riazi and Daubert"));
        for (name, card) in [
            ("m", MOLAR_MASS),
            ("t_c", CRITICAL_TEMPERATURE),
            ("p_c", CRITICAL_PRESSURE),
        ] {
            assert_eq!(card.oracle, row.id);
            holds(case, name, card.unit, &[card.of(boils_k, gravity).unwrap()]);
        }
    }
    // One case each for the first two, and two substances and a second law for the third.
    let cases = |id| oracle(id).cases.len();
    assert_eq!(["ORC-05", "ORC-06", "ORC-11"].map(cases), [1, 1, 3]);
}

/// The paper's constants are for °R and psi. They come from another reading than the cards', and give the same. A textbook works one cut out with them (Ahmed,
/// Equations of State and PVT Analysis, 2nd edition, example 2.2, as pychemqt cites it): 97 g/mol, 986 °R and 466 psi for 198 °F and 0.7365.
#[test]
fn a_second_print_of_the_laws_gives_the_same() {
    const PSI: f64 = 14.503_773_8;
    let printed = [
        (
            CRITICAL_TEMPERATURE,
            1.8,
            [
                10.6443, -5.1747e-4, -0.544_44, 3.5995e-4, 0.810_67, 0.536_91,
            ],
        ),
        (
            CRITICAL_PRESSURE,
            PSI,
            [6.162e6, -4.725e-3, -4.8014, 3.1939e-3, -0.4844, 4.0846],
        ),
    ];
    let mut cuts = 0;
    for boils_k in (300..=616).step_by(4).map(f64::from) {
        for gravity in (62..=104).step_by(2).map(|g| f64::from(g) / 100.0) {
            for (card, unit, [a, b, c, d, e, f]) in printed {
                let t = 1.8 * boils_k;
                let law =
                    a * (b * t + c * gravity + d * t * gravity).exp() * t.powf(e) * gravity.powf(f);
                let ours = card.of(boils_k, gravity).unwrap();
                assert!((law / unit / ours - 1.0).abs() < 1e-4, "{}", card.id);
            }
            // The towers weigh their cuts by the same law, to the last bit.
            let heavy = petroleum::molar_mass(boils_k, gravity);
            assert_eq!(MOLAR_MASS.of(boils_k, gravity), Ok(heavy));
            cuts += 1;
        }
    }
    assert_eq!(cuts, 80 * 22);
    let of = |card: PropertyMethodCard| card.of((198.0 + 459.67) / 1.8, 0.7365).unwrap();
    let [m, t, p] = [MOLAR_MASS, CRITICAL_TEMPERATURE, CRITICAL_PRESSURE].map(of);
    assert_eq!([m, 1.8 * t, PSI * p].map(f64::round), [97.0, 986.0, 466.0]);
}

/// 51 hydrocarbons with measured critical points, whose choice and sources stand in `forl-thermo-bridge`'s `tests/critical_points.rs`. Each card says by how much
/// its law misses them, rounded to a twentieth of a percent.
#[test]
fn the_cards_say_by_how_much_they_miss_measured_hydrocarbons() {
    let text = include_str!("../../../tests/fixtures/plant/critical_points.tsv");
    let mut lines = text.lines().map(|l| l.split('\t').collect::<Vec<_>>());
    let head = lines.next().unwrap();
    let cold_k = (60.0 + 459.67) / 1.8;
    let mut squares = [0.0; 3];
    let mut substances = 0;
    for cells in lines {
        let of = |name: &str| -> f64 {
            let at = head.iter().position(|h| *h == name).unwrap();
            cells[at].parse().unwrap()
        };
        let left = 1.0 - cold_k / of("density_k");
        let rises = [
            ("density_a", 0.35),
            ("density_b", 2.0 / 3.0),
            ("density_c", 1.0),
            ("density_d", 4.0 / 3.0),
        ];
        let rise: f64 = rises.iter().map(|(n, p)| of(n) * left.powf(*p)).sum();
        let gravity = (of("density_critical") + rise) / petroleum::WATER_KG_M3;
        let weighs = 12.011 * of("carbon") + 1.008 * of("hydrogen");
        let measured = [weighs, of("measured_k"), 1e-5 * of("measured_pa")];
        let cards = [MOLAR_MASS, CRITICAL_TEMPERATURE, CRITICAL_PRESSURE];
        for ((card, measured), squares) in cards.iter().zip(measured).zip(&mut squares) {
            let law = card.of(of("boils_k"), gravity).unwrap();
            *squares += (law / measured - 1.0).powi(2);
        }
        substances += 1;
    }
    assert_eq!(substances, 51);
    let cards = [MOLAR_MASS, CRITICAL_TEMPERATURE, CRITICAL_PRESSURE];
    for (card, squares) in cards.iter().zip(squares) {
        let misses = (squares / f64::from(substances)).sqrt();
        println!("{} misses by {:.3}%", card.id, 100.0 * misses);
        assert!((misses - card.misses).abs() < 5e-4, "{}: {misses}", card.id);
    }
}

/// What lies outside of a method's range is refused with 106, and what a licence keeps from being used with 509. Each names this crate.
#[test]
fn what_a_method_is_not_for_is_refused_with_its_code() {
    let refused = |code: Option<u16>, raiser: &'static str, what: String| {
        let refusal = Refusal::new(code.unwrap(), None, raiser, what).unwrap();
        (refusal.code().value(), refusal.exit().value())
    };
    for (boils_k, gravity) in [
        (299.0, 0.8),
        (617.0, 0.8),
        (500.0, 0.61),
        (500.0, 1.05),
        (f64::NAN, 0.8),
        (500.0, f64::NAN),
    ] {
        let outside = CRITICAL_TEMPERATURE.of(boils_k, gravity).unwrap_err();
        assert_eq!(outside.card, CRITICAL_TEMPERATURE.id);
        let said = format!("{outside:?}");
        let refusal = refused(outside.refusal_code(), outside.raised_by(), said);
        assert_eq!(refusal, (106, 3));
    }
    let d86 = |curve| {
        let error = D86VolumeTemperaturesF::new(curve).and_then(D86VolumeTemperaturesF::to_tbp);
        let error = error.unwrap_err();
        refused(
            error.refusal_code(),
            error.raised_by(),
            format!("{error:?}"),
        )
    };
    // A median that is too hot, a gap that is too wide, a median below 0 °F, and an end behind the grid.
    for curve in [
        [480., 520., 560., 601., 640., 680., 700.],
        [91., 128., 174., 330., 510., 610., 700.],
        [-3., -2., -1., 0., 1., 2., 3.],
        [40., 60., 80., 100., 120., 140., 4000.],
    ] {
        assert_eq!(d86(curve), (106, 3), "{curve:?}");
    }
    let vacuum = [
        AbsoluteMmHg::new(1.9).unwrap_err(),
        WatsonFactor::new(11.0).unwrap_err(),
    ];
    for error in vacuum {
        let said = format!("{error:?}");
        assert_eq!(
            refused(error.refusal_code(), error.raised_by(), said),
            (106, 3)
        );
    }

    let mut reference = evidence(5, 6);
    reference.rights = AssayRights::ReferenceOnly;
    let d86 = D86VolumeTemperaturesF::new([91., 128., 174., 218., 267., 330., 415.]).unwrap();
    let measured = [0, 1, 2, 3, 4, 5, 6].map(amounts);
    let derived = d86.to_tbp().unwrap().derive_revision(
        reference.clone(),
        measured,
        None,
        SimTimeNs(6),
        &cutoff(6),
    );
    let error = derived.unwrap_err();
    assert_eq!(
        refused(
            error.refusal_code(),
            error.raised_by(),
            format!("{error:?}")
        ),
        (509, 7)
    );
    let revision = AssayRevision::new(reference, knots(10, amounts(5)), None).unwrap();
    let error = revision.cut_as_of(&cutoff(6), &pair(), &IntegerApportioner);
    let error = error.unwrap_err();
    assert_eq!(
        refused(
            error.refusal_code(),
            error.raised_by(),
            format!("{error:?}")
        ),
        (509, 7)
    );
}

struct Refusing;

impl ExactApportioner for Refusing {
    type Receipt = ();
    type Error = ApportionmentError;

    fn apportion(
        &self,
        _: Digest32,
        _: i128,
        _: &[RecipientWeight],
    ) -> Result<ColumnSplit<()>, ApportionmentError> {
        Err(ApportionmentError::ProductOutOfRange)
    }
}

/// A split that the injected kernel refuses comes back with the kernel's own error: 102 is `forl-balance`'s to raise.
#[test]
fn the_kernel_keeps_its_own_refusal() {
    let revision = AssayRevision::new(evidence(5, 6), knots(20, amounts(9)), None).unwrap();
    let error = revision.cut_as_of(&cutoff(6), &pair(), &Refusing);
    let error = error.unwrap_err();
    assert_eq!(error.refusal_code(), None);
    let AssayCutError::Apportionment { column, source, .. } = error else {
        panic!("{error:?}");
    };
    assert_eq!((column, source), (0, ApportionmentError::ProductOutOfRange));
    let refusal = Refusal::new(
        ApportionmentError::CODE,
        Some(ApportionmentError::SUBCASE),
        ApportionmentError::RAISED_BY,
        source.to_string(),
    );
    assert_eq!(refusal.unwrap().exit().value(), 3);
}

//! Independent development fixtures for vacuum TBP pressure normalization.
use forl_assay::vacuum::{
    AbsoluteMmHg, ObservedTemp, VacuumError, VacuumObservation, VacuumTbpCurve, WatsonFactor,
};
use forl_assay::*;
use forl_balance::IntegerApportioner;
use forl_basis::TbpBasisPair;
use forl_types::WorldId;

fn observed(millikelvin: i64, mmhg: f64) -> VacuumObservation {
    VacuumObservation {
        temperature: ObservedTemp::from_millikelvin(millikelvin).unwrap(),
        pressure: AbsoluteMmHg::new(mmhg).unwrap(),
        watson: WatsonFactor::new(12.0).unwrap(),
    }
}

fn amounts(n: i64) -> AssayAmounts {
    AssayAmounts {
        bulk_umol: [n, 3 * n, n, 0, n, 0, n],
        ash_ug: 2 * n,
        organic_chlorine_nmol: n,
    }
}

fn input() -> (AssayEvidence, AsOf<SimTimeNs>) {
    let axis = TimeAxis::Sim(WorldId::parse("world-vacuum").unwrap());
    let id = |s: &str| Digest32::of("vacuum-test", s.as_bytes());
    let evidence = AssayEvidence {
        grade: GradeToken::parse("grade:vacuum-synthetic").unwrap(),
        batch: ReferenceKind::parse("batch-a").unwrap(),
        method: DependencyRef {
            kind: ReferenceKind::parse("vacuum-tbp-measurements").unwrap(),
            digest: id("method"),
        },
        sampling: id("sampling"),
        custody: id("custody"),
        source: id("source"),
        rights: AssayRights::Synthetic,
        lane: EvidenceLane::SyntheticTruth,
        stamp: QuadTemporalStamp::new(
            axis.clone(),
            (SimTimeNs(0), SimTimeNs(100)),
            Some(SimTimeNs(2)),
            SimTimeNs(10),
            SimTimeNs(12),
            None,
        )
        .unwrap(),
    };
    (evidence, AsOf::at(axis, SimTimeNs(12)).unwrap())
}

#[test]
fn kelvin_form_reproduces_independent_boiling_points_and_atmospheric_identity() {
    // 64-decimal evaluation of the Kelvin-form equation on two independent
    // inputs. The public ORC-06 row belongs to BD-093's qualifying registry.
    let cases = [
        (384_000, 30.0, 485.338_431_945_905),
        (415_000, 100.0, 485.171_621_588_804),
    ];
    for (millikelvin, mmhg, expected_kelvin) in cases {
        let actual = observed(millikelvin, mmhg)
            .atmospheric_tbp()
            .unwrap()
            .kelvin();
        assert!((actual - expected_kelvin).abs() < 0.00001);
    }
    let atmospheric = observed(415_000, 760.0);
    assert_eq!(atmospheric.atmospheric_tbp().unwrap().kelvin(), 415.0);
    let mut lab_f = observed(498_150, 40.0);
    lab_f.temperature = ObservedTemp::from_fahrenheit(437.0).unwrap();
    assert_eq!(lab_f, observed(498_150, 40.0));
    assert_eq!(
        lab_f.atmospheric_tbp().unwrap(),
        observed(498_150, 40.0).atmospheric_tbp().unwrap()
    );
}

#[test]
fn staged_pressure_curve_preserves_accounts_endpoint_and_original_lab_coordinates() {
    // The temperature at the third point decreases as pressure drops. The
    // atmospheric equivalents increase through all four recovery points.
    let mut measured = [
        (observed(320_000, 760.0), amounts(0)),
        (observed(415_000, 100.0), amounts(11)),
        (observed(340_000, 2.0), amounts(16)),
        (observed(480_000, 25.0), amounts(20)),
    ];
    let curve = VacuumTbpCurve::new(&measured).unwrap();
    assert_eq!(
        curve
            .points()
            .iter()
            .map(|p| p.2.temperature_c)
            .collect::<Vec<_>>(),
        vec![47, 212, 223, 329]
    );
    let (mut evidence, cutoff) = input();
    let valid_at = SimTimeNs(5);
    let basis = TbpBasisPair::new(&evidence.method, &[]).unwrap();
    let derive = |curve: &VacuumTbpCurve, e| {
        curve
            .derive_revision(e, Some(amounts(5)), valid_at, &cutoff)
            .unwrap()
    };
    let revision = derive(&curve, evidence.clone());
    assert_eq!(revision.totals(), amounts(25));
    assert_eq!(revision.endpoint_c(), 329);
    assert_eq!(revision.evidence().custody, evidence.custody);
    assert_eq!(revision.evidence().source, evidence.source);
    assert_ne!(revision.evidence().method, evidence.method);
    let cut = revision
        .cut_at(valid_at, &cutoff, &basis, &IntegerApportioner)
        .unwrap();
    assert_eq!(cut.rows()[&cut.residue_slot().unwrap()], amounts(5));
    let mut totals = AssayAmounts::default();
    for row in cut.rows().values() {
        for (sum, value) in totals.bulk_umol.iter_mut().zip(row.bulk_umol) {
            *sum += value;
        }
        totals.ash_ug += row.ash_ug;
        totals.organic_chlorine_nmol += row.organic_chlorine_nmol;
    }
    assert_eq!(totals, amounts(25));
    measured[2].0 = observed(340_001, 2.0);
    let nearby = VacuumTbpCurve::new(&measured).unwrap();
    assert_eq!(nearby.points()[2].2, curve.points()[2].2);
    assert_ne!(nearby.digest(), curve.digest());
    assert_ne!(
        derive(&nearby, evidence.clone()).digest(),
        revision.digest()
    );
    let early = AsOf::at(evidence.stamp.axis().clone(), SimTimeNs(11)).unwrap();
    assert_eq!(
        curve.derive_revision(evidence.clone(), None, valid_at, &early),
        Err(VacuumError::Unavailable)
    );
    assert!(matches!(
        curve.derive_revision(evidence.clone(), None, SimTimeNs(100), &cutoff),
        Err(VacuumError::OutsideValidity { .. })
    ));
    evidence.rights = AssayRights::ReferenceOnly;
    let taken = curve.derive_revision(evidence, None, valid_at, &cutoff);
    let error = taken.unwrap_err();
    assert_eq!(error, VacuumError::ReferenceOnly);
    assert_eq!(error.refusal_code(), Some(509));
}

#[test]
fn refuses_unsupported_pressure_watson_and_invalid_normalized_curves() {
    for bad in [1.99, 760.01, f64::NAN] {
        assert_eq!(
            AbsoluteMmHg::new(bad),
            Err(VacuumError::PressureOutsideDomain)
        );
    }
    assert_eq!(
        WatsonFactor::new(11.0),
        Err(VacuumError::UnsupportedWatsonFactor)
    );
    assert_eq!(
        WatsonFactor::new(f64::INFINITY),
        Err(VacuumError::InvalidWatsonFactor)
    );
    let curve = |a, b| VacuumTbpCurve::new(&[(a, amounts(0)), (b, amounts(1))]);
    // Increasing raw temperatures can imply decreasing atmospheric temperatures
    // even at the same rounded 1 °C coordinate. Check the unrounded curve first.
    let reversed = curve(observed(384_000, 30.0), observed(415_000, 100.0)).unwrap_err();
    assert_eq!(reversed, VacuumError::UnorderedTbp { point: 1 });
    assert_eq!(reversed.refusal_code(), Some(105));
    assert_eq!(
        curve(observed(384_000, 30.0), observed(384_001, 30.0)),
        Err(VacuumError::CoincidentGridKnots { point: 1 })
    );
    let far = curve(observed(300_000, 760.0), observed(2_000_000, 760.0)).unwrap_err();
    assert_eq!(far, VacuumError::OutsideTbpGrid { point: 1 });
    assert_eq!(far.refusal_code(), Some(106));
}

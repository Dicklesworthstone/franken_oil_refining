//! Synthetic D2887 temperature, evidence admission and exact account regressions.
use forl_assay::simdist::{
    D2887_WEIGHT_PERCENT, D2887WeightTemperaturesF, SimDistError, SimDistToTbp,
};
use forl_assay::*;
use forl_balance::IntegerApportioner;
use forl_basis::TbpBasisPair;
use forl_types::WorldId;

fn source() -> D2887WeightTemperaturesF {
    D2887WeightTemperaturesF::new([300., 320., 370., 430., 485., 540., 570., 590.]).unwrap()
}

#[test]
fn fahrenheit_gap_conversion_starts_at_five_and_returns_the_same_median_temperature() {
    // Decimal-65 evaluation on an independently constructed nonuniform synthetic sequence.
    let predicted = [
        329.6861187425,
        341.1157431192,
        373.9691478094,
        430.,
        483.7227171477,
        540.0111285802,
        558.9515906486,
        566.9717373326,
    ];
    let result = source().to_tbp().unwrap();
    assert_eq!(D2887_WEIGHT_PERCENT, [5, 10, 30, 50, 70, 90, 95, 100]);
    for (&actual, expected) in result.tbp_fahrenheit().iter().zip(predicted) {
        assert!((actual - expected).abs() < 0.0001);
    }
    assert_eq!(
        result.grid_celsius(),
        &[165, 172, 190, 221, 251, 282, 293, 297]
    );
    assert_eq!(result.tbp_fahrenheit()[3], result.source().fahrenheit()[3]);
}

fn evidence() -> (AssayEvidence, AsOf<SimTimeNs>) {
    let axis = TimeAxis::Sim(WorldId::parse("simdist-test").unwrap());
    let digest = |label: &str| Digest32::of("test-simdist", label.as_bytes());
    let evidence = AssayEvidence {
        grade: GradeToken::parse("grade:synthetic").unwrap(),
        batch: ReferenceKind::parse("lot-1").unwrap(),
        method: DependencyRef {
            kind: ReferenceKind::parse("simdist-lab").unwrap(),
            digest: digest("method"),
        },
        sampling: digest("sampling"),
        custody: digest("custody"),
        source: digest("source"),
        rights: AssayRights::Synthetic,
        lane: EvidenceLane::SyntheticTruth,
        stamp: QuadTemporalStamp::new(
            axis.clone(),
            (SimTimeNs(0), SimTimeNs(100)),
            Some(SimTimeNs(1)),
            SimTimeNs(8),
            SimTimeNs(10),
            None,
        )
        .unwrap(),
    };
    (evidence, AsOf::at(axis, SimTimeNs(10)).unwrap())
}

fn amount(n: i64) -> AssayAmounts {
    AssayAmounts {
        bulk_umol: [n, n * 2, 0, 0, 0, 0, 0],
        ash_ug: n,
        organic_chlorine_nmol: n * 3,
    }
}

fn measured(curve: &SimDistToTbp) -> [AssayKnot; 8] {
    let recovered = [2, 6, 11, 20, 31, 38, 41, 45];
    std::array::from_fn(|i| AssayKnot {
        temperature_c: curve.grid_celsius()[i],
        cumulative: amount(recovered[i]),
    })
}

#[test]
fn measured_ibp_and_separate_distillate_accounts_preserve_light_ends_and_residue() {
    let curve = source().to_tbp().unwrap();
    let (evidence, cutoff) = evidence();
    let basis = TbpBasisPair::new(&evidence.method, &[]).unwrap();
    let measurements = measured(&curve);
    let derive = |curve: &SimDistToTbp| {
        curve
            .derive_revision(
                evidence.clone(),
                150,
                measurements,
                Some(amount(5)),
                SimTimeNs(2),
                &cutoff,
            )
            .unwrap()
    };
    let revision = derive(&curve);
    assert_eq!(revision.evidence().source, evidence.source);
    assert_eq!(revision.evidence().custody, evidence.custody);
    assert_ne!(revision.evidence().method, evidence.method);
    assert_eq!(revision.knots()[0].temperature_c, 150);
    assert_eq!(revision.knots()[1], measurements[0]);
    let cut = revision
        .cut_at(SimTimeNs(2), &cutoff, &basis, &IntegerApportioner)
        .unwrap();
    assert_eq!(cut.rows()[&cut.residue_slot().unwrap()], amount(5));
    let mut total = AssayAmounts::default();
    let mut light_c = 0;
    for (ix, row) in cut.rows() {
        if let Some((low, _)) = forl_basis::TbpGrid::FiveDegrees.bounds_c(*ix)
            && low < curve.grid_celsius()[0]
        {
            light_c += row.bulk_umol[0];
        }
        for (sum, value) in total.bulk_umol.iter_mut().zip(row.bulk_umol) {
            *sum += value;
        }
        total.ash_ug += row.ash_ug;
        total.organic_chlorine_nmol += row.organic_chlorine_nmol;
    }
    assert_eq!(total, amount(50));
    assert_eq!(light_c, 2);
    let mut small_change = *source().fahrenheit();
    small_change[7] += 0.001;
    let altered = D2887WeightTemperaturesF::new(small_change)
        .unwrap()
        .to_tbp()
        .unwrap();
    assert_eq!(curve.grid_celsius(), altered.grid_celsius());
    assert_ne!(revision.digest(), derive(&altered).digest());
}

#[test]
fn refuses_outside_supported_ranges_bad_measurement_coordinates_and_inadmissible_evidence() {
    let mut data = *source().fahrenheit();
    data[1] = data[0];
    assert_eq!(
        D2887WeightTemperaturesF::new(data)
            .unwrap_err()
            .refusal_code(),
        Some(105)
    );
    data = *source().fahrenheit();
    data[7] = data[6] + 30.1;
    let wide = D2887WeightTemperaturesF::new(data).unwrap_err();
    assert_eq!(wide, SimDistError::GapOutsideCalibration { lower_point: 6 });
    assert_eq!(wide.refusal_code(), Some(106));
    data = source().fahrenheit().map(|t| t + 300.);
    let hot = D2887WeightTemperaturesF::new(data).unwrap_err();
    assert_eq!(hot, SimDistError::MedianOutsideCalibration);
    assert_eq!(hot.refusal_code(), Some(106));
    let curve = source().to_tbp().unwrap();
    let (mut evidence, cutoff) = evidence();
    let mut rows = measured(&curve);
    let run = |e: AssayEvidence, ibp, rows, at, query: &AsOf<SimTimeNs>| {
        curve.derive_revision(e, ibp, rows, None, SimTimeNs(at), query)
    };
    assert_eq!(
        run(evidence.clone(), 165, rows, 2, &cutoff),
        Err(SimDistError::InitialBoilingPointOutsideSupport)
    );
    rows[0].temperature_c = 166;
    assert_eq!(
        run(evidence.clone(), 150, rows, 2, &cutoff),
        Err(SimDistError::MeasurementCoordinateMismatch {
            point: 0,
            expected_c: 165,
            actual_c: 166
        })
    );
    let early = AsOf::at(cutoff.axis().clone(), SimTimeNs(9)).unwrap();
    assert_eq!(
        run(evidence.clone(), 150, rows, 2, &early),
        Err(SimDistError::Evidence(DerivedEvidenceError::Unavailable))
    );
    assert!(matches!(
        run(evidence.clone(), 150, rows, 100, &cutoff),
        Err(SimDistError::Evidence(
            DerivedEvidenceError::OutsideValidity { .. }
        ))
    ));
    evidence.rights = AssayRights::ReferenceOnly;
    let error = run(evidence, 150, rows, 2, &cutoff).unwrap_err();
    assert_eq!(
        error,
        SimDistError::Evidence(DerivedEvidenceError::ReferenceOnly)
    );
    assert_eq!(error.refusal_code(), Some(509));
}

#[test]
fn missing_final_boiling_point_stops_at_95_and_retains_the_measured_tail() {
    let truncated =
        D2887WeightTemperaturesF::through_95([300., 320., 370., 430., 485., 540., 570.])
            .unwrap()
            .to_tbp()
            .unwrap();
    let full = source().to_tbp().unwrap();
    assert_eq!(
        truncated.source().weight_percent(),
        &[5, 10, 30, 50, 70, 90, 95]
    );
    assert_eq!(truncated.volume_percent(), &[5, 10, 30, 50, 70, 90, 95]);
    assert_eq!(&truncated.tbp_fahrenheit()[..], &full.tbp_fahrenheit()[..7]);
    assert_eq!(&truncated.grid_celsius()[..], &full.grid_celsius()[..7]);
    assert_ne!(truncated.digest(), full.digest());

    let (evidence, cutoff) = evidence();
    let basis = TbpBasisPair::new(&evidence.method, &[]).unwrap();
    let measurements = measured(&full);
    let observed = std::array::from_fn(|i| measurements[i]);
    let revision = truncated
        .derive_revision(
            evidence.clone(),
            150,
            observed,
            Some(amount(9)),
            SimTimeNs(2),
            &cutoff,
        )
        .unwrap();
    assert_eq!(revision.endpoint_c(), 293);
    assert_eq!(revision.knots().len(), 8); // Observed IBP plus seven supported points.
    assert_eq!(revision.totals(), amount(50));
    let projected = revision
        .cut_at(SimTimeNs(2), &cutoff, &basis, &IntegerApportioner)
        .unwrap();
    assert_eq!(
        projected.rows()[&projected.residue_slot().unwrap()],
        amount(9)
    );
    // Unknown tail quantities cannot be manufactured from the 95% label.
    let known = truncated
        .derive_revision(evidence, 150, observed, None, SimTimeNs(2), &cutoff)
        .unwrap();
    assert_eq!(known.totals(), amount(41));
    assert_eq!(known.residue(), None);
}

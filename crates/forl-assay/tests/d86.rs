//! Development arithmetic and source-to-cut regressions for §15.4.
use forl_assay::d86::{D86Error, D86ToTbp, D86VolumeTemperaturesF};
use forl_assay::*;
use forl_balance::IntegerApportioner;
use forl_basis::TbpBasisPair;
use forl_types::{ComputationDeterminism, DeterminismClass, WorldId};

fn synthetic() -> (AssayEvidence, AsOf<SimTimeNs>) {
    let axis = TimeAxis::Sim(WorldId::parse("D86-test").unwrap());
    let data = |s: &str| Digest32::of("d86-test", s.as_bytes());
    let evidence = AssayEvidence {
        grade: GradeToken::parse("grade:synthetic-d86").unwrap(),
        batch: ReferenceKind::parse("batch-1").unwrap(),
        method: DependencyRef {
            kind: ReferenceKind::parse("d86-volume-recovery").unwrap(),
            digest: data("method"),
        },
        sampling: data("sampling"),
        custody: data("custody"),
        source: data("source"),
        rights: AssayRights::Synthetic,
        lane: EvidenceLane::SyntheticTruth,
        stamp: QuadTemporalStamp::new(
            axis.clone(),
            (SimTimeNs(0), SimTimeNs(50)),
            Some(SimTimeNs(2)),
            SimTimeNs(10),
            SimTimeNs(12),
            None,
        )
        .unwrap(),
    };
    (evidence, AsOf::at(axis, SimTimeNs(12)).unwrap())
}
fn amount(units: i64) -> AssayAmounts {
    AssayAmounts {
        bulk_umol: [units * 5, units * 12, units, 0, 0, 0, 0],
        ash_ug: units,
        organic_chlorine_nmol: 2 * units,
    }
}
fn source() -> D86VolumeTemperaturesF {
    D86VolumeTemperaturesF::new([40., 60., 80., 100., 120., 140., 160.]).unwrap()
}

#[test]
fn six_distinct_interval_exponents_give_distinct_tbp_gaps_for_uniform_source_gaps() {
    // Independently evaluated at 60 decimal digits on a synthetic equal-gap
    // curve. This is a method regression independent of BD-093's oracle rows.
    let expected = [
        -22.089240341,
        22.898548781,
        64.810845620,
        98.178606735,
        127.669100497,
        156.869147377,
        173.941713468,
    ];
    let conversion = source().to_tbp().unwrap();
    for (&point, target) in conversion.tbp_fahrenheit().iter().zip(expected) {
        assert!((point - target).abs() < 0.001);
    }
    assert_eq!(conversion.grid_celsius(), &[-30, -5, 18, 37, 53, 69, 79]);
    assert_eq!(
        D86ToTbp::determinism(),
        ComputationDeterminism::Float(DeterminismClass::C1SameIsaWorkerInv)
    );
}

#[test]
fn conversion_binds_unrounded_lab_observations_and_reuses_exact_residue_preserving_cut() {
    let conversion = source().to_tbp().unwrap();
    let (evidence, cutoff) = synthetic();
    let basis = TbpBasisPair::new(&evidence.method, &[]).unwrap();
    let measured = [0, 2, 7, 11, 16, 19, 20].map(amount);
    let create = |model: &D86ToTbp| {
        model
            .derive_revision(
                evidence.clone(),
                measured,
                Some(amount(5)),
                SimTimeNs(5),
                &cutoff,
            )
            .unwrap()
    };
    let revision = create(&conversion);
    assert_eq!(revision.evidence().stamp, evidence.stamp);
    assert_eq!(revision.evidence().source, evidence.source);
    assert_ne!(revision.evidence().method, evidence.method);
    assert_eq!(revision.totals(), amount(25));
    let cut = revision
        .cut_at(SimTimeNs(5), &cutoff, &basis, &IntegerApportioner)
        .unwrap();
    assert_eq!(cut.rows()[&cut.residue_slot().unwrap()], amount(5));
    let mut sums = [0_i64; 7];
    let (mut ash, mut chlorine) = (0, 0);
    for value in cut.rows().values() {
        for (sum, element) in sums.iter_mut().zip(value.bulk_umol) {
            *sum += element;
        }
        ash += value.ash_ug;
        chlorine += value.organic_chlorine_nmol;
    }
    assert_eq!(sums, [125, 300, 25, 0, 0, 0, 0]);
    assert_eq!((ash, chlorine), (25, 50));
    let mut perturbed = *source().fahrenheit();
    perturbed[6] += 0.001;
    let alternate = D86VolumeTemperaturesF::new(perturbed)
        .unwrap()
        .to_tbp()
        .unwrap();
    assert_eq!(alternate.grid_celsius(), conversion.grid_celsius());
    assert_ne!(alternate.digest(), conversion.digest());
    assert_ne!(create(&alternate).digest(), revision.digest());
}

#[test]
fn rejects_invalid_curves_grid_collisions_and_inadmissible_source_evidence() {
    assert!(matches!(
        D86VolumeTemperaturesF::new([0., 1., 2., 3., 4., f64::NAN, 7.]),
        Err(D86Error::NonfiniteTemperature { point: 5 })
    ));
    let unordered = D86VolumeTemperaturesF::new([0., 2., 2., 3., 4., 5., 7.]).unwrap_err();
    assert_eq!(unordered, D86Error::UnorderedTemperature { point: 2 });
    assert_eq!(unordered.refusal_code(), Some(105));
    assert!(matches!(
        D86VolumeTemperaturesF::new([-3., -2., -1., 0., 1., 2., 3.]),
        Err(D86Error::NonpositiveMedian)
    ));
    assert!(matches!(
        D86VolumeTemperaturesF::new([100., 100.01, 100.02, 100.03, 100.04, 100.05, 100.06])
            .unwrap()
            .to_tbp(),
        Err(D86Error::CoincidentGridKnots { .. })
    ));
    assert!(matches!(
        D86VolumeTemperaturesF::new([40., 60., 80., 100., 120., 140., 4000.])
            .unwrap()
            .to_tbp(),
        Err(D86Error::OutsideTbpGrid { point: 6 })
    ));
    let (mut evidence, allowed) = synthetic();
    let early = AsOf::at(evidence.stamp.axis().clone(), SimTimeNs(11)).unwrap();
    let conversion = source().to_tbp().unwrap();
    let measured = [0, 1, 2, 3, 4, 5, 6].map(amount);
    assert_eq!(
        conversion.derive_revision(evidence.clone(), measured, None, SimTimeNs(5), &early),
        Err(D86Error::Unavailable)
    );
    assert!(matches!(
        conversion.derive_revision(evidence.clone(), measured, None, SimTimeNs(50), &allowed),
        Err(D86Error::OutsideValidity { .. })
    ));
    evidence.rights = AssayRights::ReferenceOnly;
    assert_eq!(
        conversion.derive_revision(evidence, measured, None, SimTimeNs(5), &allowed),
        Err(D86Error::ReferenceOnly)
    );
}

//! Synthetic TBP samples. Each parcel supplies one fixed carbon charge to
//! treating plus its own measured 565 °C+ residue. Parcel masses differ.

use forl_assay::{
    AsOf, AssayAmounts, AssayEvidence, AssayKnot, AssayRevision, AssayRights, DependencyRef,
    Digest32, EvidenceLane, GradeToken, QuadTemporalStamp, ReferenceKind, SimTimeNs, TimeAxis,
};
use forl_balance::IntegerApportioner;
use forl_basis::TbpBasisPair;
use forl_types::WorldId;
use forl_unitops::slate::CrudeParcel;

pub fn parcel(heavy: bool) -> CrudeParcel {
    parcel_at(heavy, 1)
}

/// Reissuing an assay with identical material must still invalidate cached
/// flowsheet and planning results tied to the superseded source.
pub fn parcel_at(heavy: bool, revision: u8) -> CrudeParcel {
    let axis = TimeAxis::Sim(WorldId::parse("slate-demo").unwrap());
    let name = |value: &str| ReferenceKind::parse(value).unwrap();
    let digest = |tag: &[u8]| Digest32::of("forl.crude-slate.example", tag);
    let method = DependencyRef {
        kind: name("synthetic-tbp"),
        digest: digest(b"tbp-v1"),
    };
    let grade = if heavy {
        "grade:heavy-sour"
    } else {
        "grade:light-sweet"
    };
    let evidence = AssayEvidence {
        grade: GradeToken::parse(grade).unwrap(),
        batch: name("parcel"),
        method: method.clone(),
        sampling: digest(grade.as_bytes()),
        custody: digest(b"synthetic"),
        source: digest(&[u8::from(heavy), revision]),
        rights: AssayRights::Synthetic,
        lane: EvidenceLane::SyntheticTruth,
        stamp: QuadTemporalStamp::new(
            axis.clone(),
            (SimTimeNs(0), SimTimeNs(1000)),
            Some(SimTimeNs(1)),
            SimTimeNs(2),
            SimTimeNs(3),
            None,
        )
        .unwrap(),
    };
    let amounts = |c, h, s, n| AssayAmounts {
        bulk_umol: [c, h, s, n, 0, 0, 0],
        ..AssayAmounts::default()
    };
    let sulfur = if heavy { 1_000_000 } else { 250_000 };
    let residue = if heavy {
        amounts(50_000_000, 75_000_000, 750_000, 150_000)
    } else {
        amounts(20_000_000, 30_000_000, 100_000, 60_000)
    };
    let knots = vec![
        AssayKnot {
            temperature_c: 150,
            cumulative: AssayAmounts::default(),
        },
        AssayKnot {
            temperature_c: 350,
            cumulative: amounts(70_000_000, 145_000_000, sulfur / 2, 100_000),
        },
        AssayKnot {
            temperature_c: 565,
            cumulative: amounts(100_000_000, 200_000_000, sulfur, 250_000),
        },
    ];
    let assay = AssayRevision::new(evidence, knots, Some(residue)).unwrap();
    let cutoff = AsOf::at(axis, SimTimeNs(4)).unwrap();
    let basis = TbpBasisPair::new(&method, &[]).unwrap();
    let cut = assay
        .cut_as_of(&cutoff, &basis, &IntegerApportioner)
        .unwrap();
    CrudeParcel::from_cut(&cut, 565).unwrap()
}

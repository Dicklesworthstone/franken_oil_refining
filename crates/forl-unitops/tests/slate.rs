//! Physical crude-slate inputs using the actual assay and atmospheric routes.
#[allow(dead_code)]
#[path = "../examples/assay_distillation.rs"]
mod assay;

use forl_assay::{
    AsOf, AssayAmounts, AssayKnot, AssayRevision, Digest32, EvidenceLane, ReferenceKind, SimTimeNs,
};
use forl_balance::IntegerApportioner;
use forl_basis::{ComponentKind, TbpBasisPair};
use forl_unitops::cdu::assay::AssayChargeError;
use forl_unitops::slate::{CrudeParcel, ParcelError};

fn sample() -> (AssayRevision, TbpBasisPair, AsOf<SimTimeNs>) {
    let (book, batch, basis, axis) = assay::fixture();
    let decision = AsOf::at(axis, SimTimeNs(7)).unwrap();
    let revision = book
        .select("grade:synthetic-medium", &batch, SimTimeNs(0), &decision)
        .unwrap();
    (revision.clone(), basis, decision)
}

#[test]
fn moving_the_boundary_moves_only_measured_bins_and_preserves_endpoint_residue() {
    let (revision, basis, decision) = sample();
    let cut = revision
        .cut_as_of(&decision, &basis, &IntegerApportioner)
        .unwrap();
    let amount = |units| AssayAmounts {
        bulk_umol: [units, 2 * units, 0, 0, 0, 0, 0],
        ..AssayAmounts::default()
    };
    for (boundary, light, heavy) in [(-50, 0, 100), (150, 20, 80), (200, 45, 55), (250, 75, 25)] {
        let parcel = CrudeParcel::from_cut(&cut, boundary).unwrap();
        assert_eq!(parcel.overhead(), amount(light));
        assert_eq!(parcel.bottoms(), amount(heavy));
        assert_eq!(parcel.whole(), revision.totals());
        assert_eq!(parcel.lane(), EvidenceLane::SyntheticTruth);
        assert_eq!(parcel.cutoff_c(), boundary);
        assert_eq!(parcel.revision_digest(), revision.digest());
        assert_eq!(parcel.cut_digest(), cut.digest());
    }
    for invalid in [-55, 199, 851] {
        assert_eq!(
            CrudeParcel::from_cut(&cut, invalid),
            Err(ParcelError::Assay(AssayChargeError::InvalidCutpoints))
        );
    }
    let error = CrudeParcel::from_cut(&cut, 255).unwrap_err();
    assert_eq!(error.refusal_code(), Some(106));
    assert_eq!(
        error,
        ParcelError::Assay(AssayChargeError::BeyondMeasuredEndpoint {
            requested_c: 255,
            endpoint_c: 250,
        })
    );
}

#[test]
fn all_nine_accounts_close_at_native_grains_even_with_named_slots_and_sparse_chlorine() {
    let (revision, _, decision) = sample();
    let method = revision.evidence().method.clone();
    let basis = TbpBasisPair::new(
        &method,
        &[ComponentKind::AttributedLump {
            class: ReferenceKind::parse("companion").unwrap(),
            card: method.clone(),
        }],
    )
    .unwrap();
    let light = AssayAmounts {
        bulk_umol: [(1_i64 << 54) - 1, 65, 3, 11, 8, 1, 6],
        ash_ug: 2,
        organic_chlorine_nmol: 9,
    };
    let residue = AssayAmounts {
        bulk_umol: [103, 150, 9, 7, 6, 4, 5],
        ash_ug: 4,
        organic_chlorine_nmol: 1,
    };
    // [195, 200) has only bound Cl. [200, 205) is the first bottoms bin.
    let knots = [
        (190, AssayAmounts::default()),
        (
            195,
            AssayAmounts {
                organic_chlorine_nmol: 0,
                ..light
            },
        ),
        (200, light),
        (
            205,
            AssayAmounts {
                bulk_umol: [(1_i64 << 54) + 9, 85, 4, 11, 8, 1, 6],
                ash_ug: 3,
                organic_chlorine_nmol: 12,
            },
        ),
    ]
    .map(|(temperature_c, cumulative)| AssayKnot {
        temperature_c,
        cumulative,
    });
    let revision =
        AssayRevision::new(revision.evidence().clone(), knots.to_vec(), Some(residue)).unwrap();
    let cut = revision
        .cut_as_of(&decision, &basis, &IntegerApportioner)
        .unwrap();
    let parcel = CrudeParcel::from_cut(&cut, 200).unwrap();
    assert_eq!(parcel.whole(), revision.totals());
    assert_eq!(parcel.overhead(), light);
    assert_eq!(
        parcel.bottoms(),
        AssayAmounts {
            bulk_umol: [113, 170, 10, 7, 6, 4, 5],
            ash_ug: 5,
            organic_chlorine_nmol: 4,
        }
    );
    assert_eq!(CrudeParcel::from_cut(&cut, 205).unwrap().bottoms(), residue);
}

#[test]
fn equal_yields_still_invalidate_the_parcel_on_revision_cutoff_or_projection_change() {
    let (revision, basis, decision) = sample();
    let parcel = |sample: &AssayRevision, valid_at, boundary| {
        let cut = sample
            .cut_at(SimTimeNs(valid_at), &decision, &basis, &IntegerApportioner)
            .unwrap();
        CrudeParcel::from_cut(&cut, boundary).unwrap()
    };
    let original = parcel(&revision, 0, 100);
    assert_eq!(original, parcel(&revision, 0, 100));
    let mut evidence = revision.evidence().clone();
    evidence.custody = Digest32::of("forl.slate.test", b"reissued");
    let reissued =
        AssayRevision::new(evidence, revision.knots().to_vec(), revision.residue()).unwrap();
    for candidate in [
        parcel(&reissued, 0, 100),
        parcel(&revision, 1, 100),
        parcel(&revision, 0, 95),
    ] {
        assert_eq!(candidate.overhead(), original.overhead());
        assert_eq!(candidate.bottoms(), original.bottoms());
        assert_ne!(candidate.digest(), original.digest());
    }
}

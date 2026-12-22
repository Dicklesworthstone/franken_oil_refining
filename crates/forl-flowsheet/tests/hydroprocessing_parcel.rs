//! Assay → TBP → hydroprocessing → wet gas → sulfur and air accounting.
#[path = "../examples/crude_slate/assays.rs"]
mod assays;
#[allow(dead_code)]
#[path = "../examples/hydroprocessing_sulfur.rs"]
mod train;

use assays::{parcel, parcel_at};
use forl_emissions::{EmissionError, InventoryError};
use forl_flowsheet::RunError;
use forl_flowsheet::network::{ComponentKind, MaterialAmount, UnitKernel};
use forl_unitops::slate::CrudeParcel;
use train::{
    Case, CaseError, H2, H2S, NH3, OIL, SO2, SULFUR, Settings, atomic_weights, id,
    parcel_emissions, port, run_parcel, species_nmol, with_charge,
};

fn closed(parcel: &CrudeParcel, settings: Settings) -> Case {
    let case = run_parcel(parcel, settings).unwrap();
    let feed = parcel.overhead().bulk_umol;
    let oil = case.oil_atoms();
    assert_eq!(case.plant.receipt.units.len(), 11);
    assert_eq!(case.plant.receipt.energy.residual_j, 0);
    assert_eq!(oil[0], feed[0]);
    let removed_s = feed[2] - oil[2];
    let removed_n = feed[3] - oil[3];
    assert_eq!(oil[1], feed[1] + 2 * removed_s + 5 * removed_n);
    let sum = |ix| {
        case.plant
            .products
            .values()
            .map(|p| species_nmol(p, ix))
            .sum::<i128>()
    };
    assert_eq!(
        sum(H2),
        i128::from(settings.hydrogen_umol - 2 * removed_s - 4 * removed_n) * 1000
    );
    assert_eq!(case.nmol("HDN", 0, NH3), i128::from(removed_n) * 1000);
    // Every sulfur atom in the entire crude is in the untreated bottoms,
    // treated oil, recovery gases, stripped water, elemental sulfur or stack.
    let retained = i128::from(parcel.bottoms().bulk_umol[2]) + i128::from(oil[2]);
    assert_eq!(
        1000 * i128::from(parcel.whole().bulk_umol[2]),
        1000 * retained + sum(H2S) + sum(SO2) + sum(SULFUR)
    );
    assert_eq!(
        case.nmol("SWS", 1, H2S),
        case.nmol("CLAUS", 1, SULFUR) + case.emissions.total().elements().atoms_nmol[16]
    );
    assert_eq!(case.emissions.weights_digest(), atomic_weights().digest());
    case
}

#[test]
fn a_grade_swap_changes_hydrogen_competition_and_the_actual_sru_load() {
    let s = Settings {
        hydrogen_umol: 1_500_000,
        ..Settings::default()
    };
    let sweet = closed(&parcel(false), s);
    let sour = closed(&parcel(true), s);
    assert_eq!(sweet.oil_atoms()[2], 125_000);
    assert_eq!(sour.oil_atoms()[2..4], [500_000, 125_000]);
    assert!(sweet.oil_atoms()[3] < 50_000);
    assert!(sweet.nmol("HDN", 0, H2) > 0);
    assert_eq!(sour.nmol("HDN", 0, H2), 0);
    assert!(sweet.nmol("SWS", 1, H2S) < sour.nmol("SWS", 1, H2S));
    assert!(sweet.nmol("CLAUS", 1, SULFUR) < sour.nmol("CLAUS", 1, SULFUR));
    // A physical sulfur ceiling that passes the light grade blocks the heavy one.
    let restricted = Settings {
        capacity_nmol: sweet.nmol("SWS", 1, H2S),
        ..s
    };
    closed(&parcel(false), restricted);
    let CaseError::Plant(error) = run_parcel(&parcel(true), restricted).unwrap_err() else {
        panic!("expected Claus capacity refusal");
    };
    assert_eq!(
        error.refusal_code_with(train::ExampleError::refusal_code),
        Some(111)
    );
    assert!(matches!(error, RunError::Kernel { unit, .. } if unit == id("CLAUS")));
}

#[test]
fn identical_assay_amounts_on_a_new_revision_invalidate_even_the_stack_projection() {
    let original = parcel_at(true, 1);
    let revised = parcel_at(true, 2);
    assert_ne!(original.revision_digest(), revised.revision_digest());
    let a = closed(&original, Settings::default());
    let b = closed(&revised, Settings::default());
    assert_eq!(a.oil_atoms(), b.oil_atoms());
    assert_eq!(a.emissions.total(), b.emissions.total());
    assert_ne!(a.emissions.layout_digest(), b.emissions.layout_digest());
    assert_ne!(a.plant.receipt.graph, b.plant.receipt.graph);
    assert_ne!(a.plant.receipt.kernels, b.plant.receipt.kernels);
    assert_ne!(a.plant.receipt.digest(), b.plant.receipt.digest());
    assert_ne!(a.emissions.digest(), b.emissions.digest());
    assert!(matches!(
        parcel_emissions(&original, &b.plant),
        Err(EmissionError::Inventory {
            source: InventoryError::LayoutMismatch,
            ..
        })
    ));
    let replay = closed(&revised, Settings::default());
    assert_eq!(b.plant.receipt.digest(), replay.plant.receipt.digest());
    assert_eq!(b.emissions.digest(), replay.emissions.digest());
}

#[test]
fn the_activity_template_and_all_material_pins_follow_the_cut() {
    let parcel = parcel(false);
    with_charge(
        Some(&parcel),
        Settings::default(),
        |graph, layout, weights, feeds, _, template| {
            let oil = &feeds[&port("HDS", 0)].inventory;
            assert_eq!(
                oil.rows()[&OIL],
                MaterialAmount::Attributed {
                    bulk_umol: parcel.overhead().bulk_umol,
                    ash_ug: 0,
                }
            );
            let ComponentKind::Pseudocomponent {
                characterization, ..
            } = &layout.slots()[0].1
            else {
                panic!("expected an attributed assay overhead");
            };
            assert_eq!(characterization.digest, parcel.digest());
            assert_eq!(template.spec(), &graph.units()[&id("HDS")].spec);
            assert_eq!(template.weights_digest(), weights.digest());
            for stream in feeds.values() {
                assert_eq!(stream.inventory.layout_digest(), layout.digest());
            }
        },
    )
    .unwrap();
}

#[test]
fn reject_even_one_unmodelled_grain_in_the_overhead() {
    use forl_assay::{
        AsOf, AssayAmounts, AssayEvidence, AssayKnot, AssayRevision, AssayRights, DependencyRef,
        Digest32, EvidenceLane, GradeToken, QuadTemporalStamp, ReferenceKind, SimTimeNs, TimeAxis,
    };
    use forl_balance::IntegerApportioner;
    use forl_basis::TbpBasisPair;
    use forl_types::WorldId;

    let axis = TimeAxis::Sim(WorldId::parse("parcel-test").unwrap());
    let digest = Digest32::of("forl.parcel.test", b"synthetic");
    let method = DependencyRef {
        kind: ReferenceKind::parse("assay").unwrap(),
        digest,
    };
    let evidence = AssayEvidence {
        grade: GradeToken::parse("grade:toy").unwrap(),
        batch: ReferenceKind::parse("parcel").unwrap(),
        method: method.clone(),
        sampling: digest,
        custody: digest,
        source: digest,
        rights: AssayRights::Synthetic,
        lane: EvidenceLane::SyntheticTruth,
        stamp: QuadTemporalStamp::new(
            axis.clone(),
            (SimTimeNs(0), SimTimeNs(10)),
            Some(SimTimeNs(1)),
            SimTimeNs(2),
            SimTimeNs(3),
            None,
        )
        .unwrap(),
    };
    let basis = TbpBasisPair::new(&method, &[]).unwrap();
    let cutoff = AsOf::at(axis, SimTimeNs(4)).unwrap();
    for i in 4..9 {
        let mut sample = AssayAmounts {
            bulk_umol: train::CHARGE_UMOL,
            ..AssayAmounts::default()
        };
        match i {
            7 => sample.ash_ug = 1,
            8 => sample.organic_chlorine_nmol = 1,
            _ => sample.bulk_umol[i] = 1,
        }
        let revision = AssayRevision::new(
            evidence.clone(),
            vec![
                AssayKnot {
                    temperature_c: 350,
                    cumulative: AssayAmounts::default(),
                },
                AssayKnot {
                    temperature_c: 355,
                    cumulative: sample,
                },
            ],
            None,
        )
        .unwrap();
        let cut = revision
            .cut_as_of(&cutoff, &basis, &IntegerApportioner)
            .unwrap();
        let parcel = CrudeParcel::from_cut(&cut, 355).unwrap();
        assert!(matches!(
            run_parcel(&parcel, Settings::default()),
            Err(CaseError::UnsupportedOverhead)
        ));
    }
}

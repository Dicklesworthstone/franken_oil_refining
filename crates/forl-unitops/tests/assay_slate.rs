//! Two measured lots pass through one receiving tank and native column.
#[allow(dead_code)]
#[path = "../examples/assay_distillation.rs"]
mod example;

use forl_assay::{
    AsOf, AssayAmounts, AssayEvidence, AssayKnot, AssayRevision, AssayRights, Digest32,
    EvidenceLane, QuadTemporalStamp, ReferenceKind, SimTimeNs, TimeAxis,
};
use forl_balance::IntegerApportioner;
use forl_basis::TbpBasisPair;
use forl_stream::{AtomicWeights, StreamInventory, TraceAccount};
use forl_tankage::{
    DrawFraction, MassEnvelope, OriginId, OriginPolicy, OriginVec, ReceiptInput, SegClassId,
    SegregationRegistry, TankContents, TankFarm, TankId, TankSeed, TankService, TankSpec,
};
use forl_types::WorldId;
use forl_unitops::cdu::{
    Draw,
    assay::{AssayChargeError, AssaySlate, AssayedCharge, AtmosphericCutpoints, SlateError},
};

fn key(label: &str) -> Digest32 {
    Digest32::of("assay-slate-test", label.as_bytes())
}

fn deeper(evidence: &AssayEvidence) -> AssayRevision {
    let mut evidence = evidence.clone();
    evidence.batch = ReferenceKind::parse("deep-lot").unwrap();
    evidence.source = key("second-cargo");
    let account = |c| AssayAmounts {
        bulk_umol: [c, 2 * c, 0, 0, 0, 0, 0],
        ..Default::default()
    };
    AssayRevision::new(
        evidence,
        vec![
            AssayKnot {
                temperature_c: 250,
                cumulative: account(0),
            },
            AssayKnot {
                temperature_c: 300,
                cumulative: account(60),
            },
        ],
        Some(AssayAmounts {
            organic_chlorine_nmol: 17,
            ash_ug: 4,
            ..account(40)
        }),
    )
    .unwrap()
}

#[test]
fn native_tank_charge_keeps_two_distinct_residues_and_the_actual_deeper_measured_oil() {
    let (book, batch, basis, axis) = example::fixture();
    let cutoff = AsOf::at(axis, SimTimeNs(7)).unwrap();
    let first = book
        .select("grade:synthetic-medium", &batch, SimTimeNs(0), &cutoff)
        .unwrap();
    let a = first
        .cut_as_of(&cutoff, &basis, &IntegerApportioner)
        .unwrap();
    let b = deeper(first.evidence())
        .cut_as_of(&cutoff, &basis, &IntegerApportioner)
        .unwrap();
    let first =
        AssayedCharge::from_cut(&a, &StreamInventory::new(a.layout(), [], []).unwrap()).unwrap();
    let second =
        AssayedCharge::from_cut(&b, &StreamInventory::new(b.layout(), [], []).unwrap()).unwrap();
    let alone = AssaySlate::new(&basis, &cutoff, &[&first]).unwrap();
    assert_eq!(alone.layout().digest(), first.layout().digest());
    assert_eq!(alone.inventory(), first.inventory());
    let slate = AssaySlate::new(&basis, &cutoff, &[&first, &second]).unwrap();
    let reverse = AssaySlate::new(&basis, &cutoff, &[&second, &first]).unwrap();
    assert_eq!(slate.digest(), reverse.digest());
    assert_eq!(slate.inventory(), reverse.inventory());
    let retained_250 = slate.residue_slots()[&250];
    let retained_300 = slate.residue_slots()[&300];
    assert_ne!(retained_250, retained_300);
    for (slot, original, charge) in [(retained_250, &a, &first), (retained_300, &b, &second)] {
        assert_eq!(
            slate.inventory().rows()[&slot],
            charge.inventory().rows()[&original.residue_slot().unwrap()]
        );
    }
    assert_eq!(
        slate.inventory().traces()[&TraceAccount::OrganicChlorine(retained_300)],
        17
    );
    let bounds = |end| AtmosphericCutpoints::new([-50, 150, 150, 200, end]).unwrap();
    assert_eq!(
        slate.cut_card(bounds(255), []).unwrap_err(),
        AssayChargeError::BeyondMeasuredEndpoint {
            requested_c: 255,
            endpoint_c: 250
        }
    );
    let card = slate.cut_card(bounds(250), []).unwrap();

    let layout = slate.layout();
    let weights = AtomicWeights::new(
        key("weights"),
        &[(1, 1_000_000), (6, 12_000_000), (17, 35_000_000)],
    )
    .unwrap();
    let class = SegClassId::parse("synthetic-crude").unwrap();
    let tank = TankId::parse("assay-slate/TK-1").unwrap();
    let spec = TankSpec {
        id: tank.clone(),
        service: TankService::Crude,
        segregation: class.clone(),
        envelope: MassEnvelope {
            minimum_stock_fg: 0,
            heel_fg: 0,
            maximum_fg: u128::MAX,
        },
    };
    let mut farm = TankFarm::new(
        layout,
        &weights,
        SegregationRegistry::new(vec![class.clone()], vec![(class.clone(), class.clone())])
            .unwrap(),
        OriginPolicy {
            retention_numerator: 1,
            retention_denominator: 100,
            max_entries: 8,
        },
        vec![TankSeed {
            spec,
            contents: TankContents::tracked(
                StreamInventory::new(layout, [], []).unwrap(),
                OriginVec::default(),
            ),
        }],
    )
    .unwrap();
    let inputs = slate
        .lots()
        .iter()
        .enumerate()
        .map(|(i, lot)| {
            let mass = weights
                .mass_fg(&lot.inventory.elements(layout).unwrap())
                .unwrap();
            let origin = OriginId {
                source: lot.projection,
                card: lot.revision,
            };
            ReceiptInput {
                id: ReferenceKind::parse(&format!("receipt-{i}")).unwrap(),
                segregation: class.clone(),
                contents: TankContents::tracked(
                    lot.inventory.clone(),
                    OriginVec::single(origin, mass).unwrap(),
                ),
            }
        })
        .collect();
    farm.receive(&tank, SimTimeNs(7), inputs).unwrap();
    assert_eq!(farm.tank(&tank).unwrap().inventory(), slate.inventory());
    let withdrawal = farm
        .withdraw(
            &tank,
            SimTimeNs(8),
            DrawFraction::new(1, 0).unwrap(),
            &IntegerApportioner,
        )
        .unwrap();
    let products = card.run(layout, withdrawal.contents.inventory()).unwrap();
    let bottoms = products.stream(Draw::AtmosphericResidue);
    let elements = bottoms.elements(layout).unwrap();
    assert_eq!(elements.atoms_nmol[6], (25 + 60 + 40) * 1000);
    assert_eq!(elements.ash_ug, 4);
    assert_eq!(
        bottoms.traces()[&TraceAccount::OrganicChlorine(retained_300)],
        17
    );
    assert_eq!(
        StreamInventory::mix(layout, &products.streams).unwrap(),
        *slate.inventory()
    );
}

#[test]
fn slates_reject_incompatible_basis_lane_and_world_at_admission() {
    let (book, batch, basis, axis) = example::fixture();
    let cutoff = AsOf::at(axis, SimTimeNs(7)).unwrap();
    let revision = book
        .select("grade:synthetic-medium", &batch, SimTimeNs(0), &cutoff)
        .unwrap();
    let a = revision
        .cut_as_of(&cutoff, &basis, &IntegerApportioner)
        .unwrap();
    let own =
        AssayedCharge::from_cut(&a, &StreamInventory::new(a.layout(), [], []).unwrap()).unwrap();
    for (available, recorded) in [(6, 7), (7, 6)] {
        let earlier = AsOf::new(
            cutoff.axis().clone(),
            SimTimeNs(available),
            SimTimeNs(recorded),
        )
        .unwrap();
        assert_eq!(
            AssaySlate::new(&basis, &earlier, &[&own]).unwrap_err(),
            SlateError::ProjectionAfterDecision(own.projection_digest())
        );
    }
    let mut method = revision.evidence().method.clone();
    method.digest = key("different-characterization");
    let other_basis = TbpBasisPair::new(&method, &[]).unwrap();
    assert_eq!(
        AssaySlate::new(&other_basis, &cutoff, &[&own]).unwrap_err(),
        SlateError::DifferentBasis
    );

    let mut evidence = revision.evidence().clone();
    evidence.lane = EvidenceLane::PublicObserved;
    evidence.rights = AssayRights::AdmittedForCutting {
        grant: key("permitted"),
    };
    let other = deeper(&evidence)
        .cut_as_of(&cutoff, &basis, &IntegerApportioner)
        .unwrap();
    let other = AssayedCharge::from_cut(
        &other,
        &StreamInventory::new(other.layout(), [], []).unwrap(),
    )
    .unwrap();
    assert_eq!(
        AssaySlate::new(&basis, &cutoff, &[&own, &other]).unwrap_err(),
        SlateError::DifferentEvidenceLane
    );
    let axis = TimeAxis::Sim(WorldId::parse("different-world").unwrap());
    let mut evidence = revision.evidence().clone();
    evidence.stamp = QuadTemporalStamp::new(
        axis.clone(),
        (SimTimeNs(0), SimTimeNs(100)),
        Some(SimTimeNs(0)),
        SimTimeNs(5),
        SimTimeNs(7),
        None,
    )
    .unwrap();
    let remote = deeper(&evidence)
        .cut_as_of(
            &AsOf::at(axis, SimTimeNs(7)).unwrap(),
            &basis,
            &IntegerApportioner,
        )
        .unwrap();
    let remote = AssayedCharge::from_cut(
        &remote,
        &StreamInventory::new(remote.layout(), [], []).unwrap(),
    )
    .unwrap();
    assert_eq!(
        AssaySlate::new(&basis, &cutoff, &[&own, &remote]).unwrap_err(),
        SlateError::DifferentTimeAxis
    );
}

//! Replay all scheduled closes and compare the end of the run with a retained witness.
use forl_balance::{
    closure::StepMaterials,
    energy::{EnergyCard, EnergyStep},
    guard::{ClosureRun, RunEnd, RunFault, ScheduledStep, verify_closure_run},
    molecular_balance::MolecularModel,
    unit_step::{PortRole, UnitStep, UnitStepError, UnitStepReceipt, audit_unit_step},
};
use forl_basis::{ComponentIx, ComponentKind, ComponentLayout};
use forl_stream::{AtomicWeights, MaterialAmount, StreamInventory, energy::EnthalpyReferenceId};
use forl_types::{
    DependencyRef, Digest32, ReferenceKind, Rung, SimTimeNs, SpeciesToken, UnitCardId, UnitCardRef,
    UnitId,
};

struct Boundary {
    layout: ComponentLayout,
    weights: AtomicWeights,
    card: EnergyCard,
}

impl Boundary {
    fn new() -> Self {
        let kind = |s| ReferenceKind::parse(s).unwrap();
        let basis = DependencyRef {
            kind: kind("basis"),
            digest: Digest32::of("test", b"water-basis"),
        };
        let species = ComponentKind::DefinedSpecies {
            species: SpeciesToken::parse("H2O").unwrap(),
            standard_state: kind("liquid"),
            atoms: vec![(1, 2), (8, 1)].into(),
        };
        let layout = ComponentLayout::new(basis, vec![(ComponentIx(1), species)]).unwrap();
        let weights =
            AtomicWeights::new(layout.digest(), &[(1, 1_007_940), (8, 15_999_000)]).unwrap();
        let card_ref = UnitCardRef {
            id: UnitCardId::parse("card:test:l1:shaft@0.1.0").unwrap(),
            digest: Digest32::of("test.card", b"shaft"),
        };
        let reference = EnthalpyReferenceId(Digest32::of("test.ref", b"formation"));
        Self {
            layout,
            weights,
            card: EnergyCard::new(card_ref, reference, 0).unwrap(),
        }
    }

    fn audit(
        &self,
        key: &ScheduledStep,
        material: StepMaterials<'_>,
        heat: i64,
        work: i64,
    ) -> Result<UnitStepReceipt, UnitStepError> {
        self.audit_on(Rung::L1, key, material, heat, work)
    }

    fn audit_on(
        &self,
        rung: Rung,
        key: &ScheduledStep,
        material: StepMaterials<'_>,
        heat: i64,
        work: i64,
    ) -> Result<UnitStepReceipt, UnitStepError> {
        audit_unit_step(UnitStep {
            key,
            rung,
            card: &self.card,
            layout: &self.layout,
            weights: &self.weights,
            materials: material,
            model: MolecularModel::Transfer,
            energy: EnergyStep {
                inlets: &[],
                outlets: &[],
                opening_holdup: &[],
                closing_holdup: &[],
                sinks: &[],
                heat_into_unit_j: heat,
                shaft_work_by_unit_j: work,
            },
        })
    }
}

fn schedule(n: i64) -> Vec<ScheduledStep> {
    (1..=n)
        .map(|i| ScheduledStep {
            unit: UnitId::parse("test/SH-1").unwrap(),
            step: SimTimeNs(i),
        })
        .collect()
}

/// A receipt says at which level the unit was computed.
#[test]
fn the_same_step_on_another_rung_has_another_receipt() {
    let b = Boundary::new();
    let key = schedule(1).remove(0);
    let receipts = [Rung::L0, Rung::L1, Rung::L2, Rung::L3].map(|rung| {
        b.audit_on(rung, &key, StepMaterials::default(), 18, 18)
            .unwrap()
    });
    for (i, receipt) in receipts.iter().enumerate() {
        assert!(!receipts[..i].contains(receipt), "{i}");
    }
}

#[test]
fn complete_short_run_and_missing_final_close_are_distinct() {
    let b = Boundary::new();
    let keys = schedule(3);
    let audit = |k: &ScheduledStep| b.audit(k, StepMaterials::default(), 18, 18);
    let mut generation = ClosureRun::start(&keys).unwrap();
    for key in &keys {
        generation = generation.record(&audit(key).unwrap()).unwrap();
    }
    let end = generation.close().unwrap();
    assert_eq!(end.sequence, 3);
    verify_closure_run(&keys, end, keys.iter().map(audit)).unwrap();
    assert_eq!(
        verify_closure_run(&keys, end, keys[..2].iter().map(audit)),
        Err(RunFault::Missing(keys[2].clone()))
    );
    let wrong_end = RunEnd {
        digest: Digest32::of("test", b"other-run"),
        ..end
    };
    assert_eq!(
        verify_closure_run(&keys, wrong_end, keys.iter().map(audit)),
        Err(RunFault::EndMismatch {
            expected: wrong_end,
            actual: end
        })
    );
    let duplicate = [&keys[0], &keys[0], &keys[2]];
    assert_eq!(
        verify_closure_run(&keys, end, duplicate.into_iter().map(audit)),
        Err(RunFault::Unexpected {
            expected: Some(keys[1].clone()),
            actual: keys[0].clone(),
        })
    );
    assert!(matches!(
        ClosureRun::start(&[keys[0].clone(), keys[0].clone()]),
        Err(RunFault::DuplicateInSchedule(_))
    ));
    // All steps close physically. A different boundary duty still changes the end witness.
    assert!(matches!(
        verify_closure_run(
            &keys,
            end,
            keys.iter()
                .map(|k| b.audit(k, StepMaterials::default(), 19, 19))
        ),
        Err(RunFault::EndMismatch { .. })
    ));
}

#[test]
fn first_bad_unit_stops_replay_and_an_unpaired_material_sink_is_refused() {
    let b = Boundary::new();
    let keys = schedule(2);
    let end = RunEnd {
        sequence: 2,
        digest: Digest32::of("test", b"never reached"),
    };
    assert_eq!(
        b.audit(&keys[0], StepMaterials::default(), 1, 0)
            .unwrap_err()
            .refusal_code(),
        Some(103)
    );
    let audits = keys.iter().enumerate().map(|(index, key)| {
        assert_eq!(index, 0, "a failed step must stop evaluation immediately");
        b.audit(key, StepMaterials::default(), 1, 0)
    });
    assert!(matches!(verify_closure_run(&keys, end, audits),
        Err(RunFault::FailedAudit { expected: Some(key), error: UnitStepError::Energy(_) }) if key == keys[0]));
    let sink = [StreamInventory::new(
        &b.layout,
        [(
            ComponentIx(1),
            MaterialAmount::Species {
                umol: 1,
                carry_nmol: 0,
            },
        )],
        [],
    )
    .unwrap()];
    let materials = StepMaterials {
        inflows: &[],
        sinks: &sink,
        ..Default::default()
    };
    assert_eq!(
        b.audit(&keys[0], materials, 0, 0),
        Err(UnitStepError::PortCount {
            role: PortRole::Sink,
            materials: 1,
            energy: 0
        })
    );
}

#[test]
fn a_material_split_binds_each_legs_recorded_energy_even_when_both_totals_close() {
    use forl_stream::energy::{EnergyReferenceMismatch, FlowEnthalpyPort};
    struct Reading(EnthalpyReferenceId, i64);
    impl FlowEnthalpyPort for Reading {
        fn flow_enthalpy_on(
            &self,
            expected: EnthalpyReferenceId,
        ) -> Result<i64, EnergyReferenceMismatch> {
            if expected != self.0 {
                return Err(EnergyReferenceMismatch {
                    expected,
                    actual: self.0,
                });
            }
            Ok(self.1)
        }
    }
    let b = Boundary::new();
    let key = schedule(1).remove(0);
    let water = |umol| {
        StreamInventory::new(
            &b.layout,
            [(
                ComponentIx(1),
                MaterialAmount::Species {
                    umol,
                    carry_nmol: 0,
                },
            )],
            [],
        )
        .unwrap()
    };
    let inlet = [water(3)];
    let outlets = [water(1), water(2)];
    let reference = EnthalpyReferenceId(Digest32::of("test.ref", b"formation"));
    let incoming = Reading(reference, 30);
    let cool = Reading(reference, 10);
    let warm = Reading(reference, 20);
    let run = |readings: &[&dyn FlowEnthalpyPort]| {
        audit_unit_step(UnitStep {
            key: &key,
            rung: Rung::L0,
            card: &b.card,
            layout: &b.layout,
            weights: &b.weights,
            model: MolecularModel::Transfer,
            materials: StepMaterials {
                inflows: &inlet,
                outflows: &outlets,
                ..Default::default()
            },
            energy: EnergyStep {
                inlets: &[&incoming],
                outlets: readings,
                ..Default::default()
            },
        })
    };
    let first = run(&[&cool, &warm]).unwrap();
    let swapped = run(&[&warm, &cool]).unwrap();
    assert_eq!(first.energy().residual_j, 0);
    assert_eq!(first.molecular().digest, swapped.molecular().digest);
    assert_ne!(first.digest(), swapped.digest());
    let foreign = Reading(EnthalpyReferenceId(Digest32::of("test.ref", b"steam")), 20);
    assert_eq!(
        run(&[&cool, &foreign]).unwrap_err().refusal_code(),
        Some(924)
    );
}

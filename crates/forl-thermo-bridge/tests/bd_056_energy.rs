//! Synthetic extensive amounts in joules. No property table or fitted card.
use forl_balance::energy::{EnergyCard, EnergyError, EnergyRole, EnergyStep, audit_energy};
use forl_stream::energy::{
    EnergyReferenceMismatch, EnthalpyReferenceId, FlowEnthalpyPort, StoredEnergyPort,
};
use forl_thermo_bridge::water::steam_j_kg;
use forl_thermo_bridge::{
    EnthalpyError, FormationEnthalpy, ResidualEnthalpy, SensibleEnthalpy, StoredInternalEnergy,
    TotalEnthalpy,
};
use forl_types::{Digest32, FixKind, Refusal, UnitCardId, UnitCardRef};

fn reference(label: &[u8]) -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("fixture.reference", label))
}

fn card(reference: EnthalpyReferenceId, band: i64) -> Result<EnergyCard, EnergyError> {
    let unit_card = UnitCardRef {
        id: UnitCardId::parse("card:test:l1:energy@0.1.0").unwrap(),
        digest: Digest32::of("fixture.energy-card", &band.to_le_bytes()),
    };
    EnergyCard::new(unit_card, reference, band)
}

fn compose(r: EnthalpyReferenceId, f: i64, s: i64, d: i64) -> Result<TotalEnthalpy, EnthalpyError> {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(r, f),
        SensibleEnthalpy::on_reference(r, s),
        ResidualEnthalpy::on_reference(r, d),
        r,
    )
}

#[test]
fn furnace_duty_uses_total_enthalpy_difference_and_latent_heat_once() {
    // §16.4 toy duty over one second. The common formation term cancels.
    let r = reference(b"formation-v1");
    let c = card(r, 10).unwrap();
    let feed = compose(r, -800_000, 0, 0).unwrap();
    let product = compose(r, -800_000, 250_000, 120_000).unwrap();
    let base = EnergyStep {
        inlets: &[&feed],
        outlets: &[&product],
        heat_into_unit_j: 370_000,
        ..EnergyStep::default()
    };
    assert_eq!(audit_energy(&c, &base).unwrap().residual_j, 0);
    let doubled = EnergyStep {
        heat_into_unit_j: 490_000,
        ..base
    };
    let error = audit_energy(&c, &doubled).unwrap_err();
    assert_eq!(error.refusal_code(), Some(103));
    assert!(matches!(
        error,
        EnergyError::OutsideBand {
            residual_j: 120_000,
            max_abs_residual_j: 10,
            ..
        }
    ));
}

#[test]
fn unsteady_balance_accounts_for_flow_work_sinks_work_and_holdup() {
    let r = reference(b"plant");
    let c = card(r, 0).unwrap();
    let inlet = compose(r, 100, 0, 0).unwrap();
    let outlet = compose(r, 70, 0, 0).unwrap();
    let sink = compose(r, 10, 0, 0).unwrap();
    let old =
        StoredInternalEnergy::from_total_enthalpy(compose(r, 110, 0, 0).unwrap(), 12).unwrap();
    let new =
        StoredInternalEnergy::from_total_enthalpy(compose(r, 135, 0, 0).unwrap(), 23).unwrap();
    let step = EnergyStep {
        inlets: &[&inlet],
        outlets: &[&outlet],
        sinks: &[&sink],
        opening_holdup: &[&old],
        closing_holdup: &[&new],
        heat_into_unit_j: -1,
        shaft_work_by_unit_j: 5,
    };
    let receipt = audit_energy(&c, &step).unwrap();
    assert_eq!(
        (
            receipt.inlets.count,
            receipt.sinks.joules,
            receipt.opening_holdup.joules,
            receipt.closing_holdup.joules,
            receipt.residual_j
        ),
        (1, 10, 98, 112, 0)
    );
    // Compressor work enters the control volume.
    let compression = EnergyStep {
        closing_holdup: &[&old],
        opening_holdup: &[&old],
        shaft_work_by_unit_j: -7,
        heat_into_unit_j: -7,
        ..EnergyStep::default()
    };
    assert_eq!(audit_energy(&c, &compression).unwrap().residual_j, 0);
}

#[test]
fn band_is_inclusive_signed_and_checked_before_narrowing() {
    let r = reference(b"plant");
    assert_eq!(card(r, -1), Err(EnergyError::NegativeTolerance));
    let c = card(r, 7).unwrap();
    for q in [-7, 7] {
        let step = EnergyStep {
            heat_into_unit_j: q,
            ..EnergyStep::default()
        };
        assert_eq!(audit_energy(&c, &step).unwrap().residual_j, q);
    }
    let step = EnergyStep {
        heat_into_unit_j: i64::MIN,
        shaft_work_by_unit_j: 1,
        ..EnergyStep::default()
    };
    assert!(
        matches!(audit_energy(&c, &step), Err(EnergyError::OutsideBand { residual_j, .. })
        if residual_j == i128::from(i64::MIN)-1)
    );
    let max = compose(r, i64::MAX, i64::MAX, -i64::MAX).unwrap();
    let both: &[&dyn FlowEnthalpyPort] = &[&max, &max];
    let equal = EnergyStep {
        inlets: both,
        outlets: both,
        ..EnergyStep::default()
    };
    assert_eq!(
        audit_energy(&c, &equal).unwrap().inlets.joules,
        2 * i128::from(i64::MAX)
    );
    assert_eq!(compose(r, i64::MAX, 1, 0), Err(EnthalpyError::Overflow));
    assert_eq!(
        StoredInternalEnergy::from_total_enthalpy(compose(r, i64::MIN, 0, 0).unwrap(), 1),
        Err(EnthalpyError::Overflow)
    );
}

#[test]
fn foreign_references_refuse_before_summing_at_both_composition_and_audit() {
    let r = reference(b"network");
    let other = reference(b"foreign");
    let bad = EnergyReferenceMismatch {
        expected: r,
        actual: other,
    };
    let input = TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(r, 1),
        SensibleEnthalpy::on_reference(other, 2),
        ResidualEnthalpy::on_reference(r, 3),
        r,
    );
    assert_eq!(input, Err(EnthalpyError::Reference(bad)));
    let foreign = compose(other, 0, 0, 0).unwrap();
    let local = compose(r, 0, 0, 0).unwrap();
    let c = card(r, 0).unwrap();
    let step = EnergyStep {
        sinks: &[&local, &foreign],
        heat_into_unit_j: 1,
        ..EnergyStep::default()
    };
    let failure = audit_energy(&c, &step).unwrap_err();
    assert_eq!(failure.refusal_code(), Some(924));
    assert_eq!(
        failure,
        EnergyError::Reference {
            role: EnergyRole::Sink,
            index: 1,
            mismatch: bad
        }
    );
    let stock = StoredInternalEnergy::from_total_enthalpy(foreign, 0).unwrap();
    assert_eq!(stock.stored_energy_on(r), Err(bad));
}

#[test]
fn receipt_binds_leg_order_roles_reference_and_card_band() {
    let r = reference(b"network");
    let a = compose(r, -17, 0, 0).unwrap();
    let b = compose(r, 22, 0, 0).unwrap();
    let c = card(r, 5).unwrap();
    let step = EnergyStep {
        outlets: &[&a, &b],
        ..EnergyStep::default()
    };
    let first = audit_energy(&c, &step).unwrap();
    let swapped = EnergyStep {
        outlets: &[&b, &a],
        ..EnergyStep::default()
    };
    let diverted = EnergyStep {
        outlets: &[&a],
        sinks: &[&b],
        ..EnergyStep::default()
    };
    let mut digests = vec![
        first.digest,
        audit_energy(&c, &swapped).unwrap().digest,
        audit_energy(&c, &diverted).unwrap().digest,
        audit_energy(&card(r, 6).unwrap(), &step).unwrap().digest,
    ];
    assert_eq!(audit_energy(&c, &step).unwrap(), first);
    digests.sort();
    digests.dedup();
    assert_eq!(digests.len(), 4);
    // Even an empty step binds its reference.
    let empty = EnergyStep::default();
    assert_ne!(
        audit_energy(&c, &empty).unwrap().digest,
        audit_energy(&card(reference(b"revised"), 5).unwrap(), &empty)
            .unwrap()
            .digest
    );
}

#[test]
fn combined_total_enthalpy_preserves_references_and_cancellation_before_narrowing() {
    let r = reference(b"network");
    let max = compose(r, i64::MAX, 0, 0).unwrap();
    let minus = compose(r, -i64::MAX, 0, 0).unwrap();
    assert_eq!(TotalEnthalpy::sum(r, &[max, max, minus]).unwrap(), max);
    assert_eq!(
        TotalEnthalpy::sum(r, &[max, max]),
        Err(EnthalpyError::Overflow)
    );
    let foreign = compose(reference(b"foreign"), 0, 0, 0).unwrap();
    assert!(matches!(
        TotalEnthalpy::sum(r, &[max, foreign]),
        Err(EnthalpyError::Reference(_))
    ));
    assert_eq!(
        TotalEnthalpy::sum(r, &[])
            .unwrap()
            .flow_enthalpy_on(r)
            .unwrap(),
        0
    );
}

/// One kilogram of steam as a steam table prices it, from liquid water at its triple point.
struct TableSteam {
    zero: EnthalpyReferenceId,
    joules: i64,
}

impl FlowEnthalpyPort for TableSteam {
    fn flow_enthalpy_on(
        &self,
        reference: EnthalpyReferenceId,
    ) -> Result<i64, EnergyReferenceMismatch> {
        if reference == self.zero {
            Ok(self.joules)
        } else {
            Err(EnergyReferenceMismatch {
                expected: reference,
                actual: self.zero,
            })
        }
    }
}

/// The same steam in and out closes on any numbers, so only the port can notice that a table does not count from the elements.
#[test]
fn a_bare_steam_table_enthalpy_is_refused_at_a_formation_port() {
    let formation = reference(b"formation-v1");
    let zero = reference(b"liquid water at its triple point");
    // IAPWS R7-97(2012), Table 15: 3,335,683.75 J/kg.
    let joules = steam_j_kg(700.0, 3_500.0).unwrap().round() as i64;
    assert_eq!(joules, 3_335_684);
    let steam = TableSteam { zero, joules };
    let step = EnergyStep {
        inlets: &[&steam],
        outlets: &[&steam],
        ..EnergyStep::default()
    };
    assert!(audit_energy(&card(zero, 0).unwrap(), &step).is_ok());
    let error = audit_energy(&card(formation, 0).unwrap(), &step).unwrap_err();
    assert_eq!(
        error,
        EnergyError::Reference {
            role: EnergyRole::Inlet,
            index: 0,
            mismatch: EnergyReferenceMismatch {
                expected: formation,
                actual: zero
            }
        }
    );
    assert_eq!(error.refusal_code(), Some(924));
    let refusal = Refusal::new(
        924,
        Some(EnergyReferenceMismatch::SUBCASE),
        "forl-thermo-bridge",
        format!("{error:?}"),
    )
    .unwrap();
    assert_eq!(refusal.subcase(), Some("energy_reference_mismatch"));
    assert_eq!(refusal.exit().value(), 5);
    assert_eq!(refusal.fix(), &FixKind::SupplyInput { field: "transform" });
}

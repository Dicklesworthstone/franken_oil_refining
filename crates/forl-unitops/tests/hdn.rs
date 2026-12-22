//! Synthetic first-order HDN known answers and independent reaction replay.
use forl_balance::ReactionExtent;
use forl_balance::closure::StepMaterials;
use forl_balance::molecular_balance::{MolecularModel, audit_molecular_step};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_types::{
    DependencyRef, Digest32, ReferenceKind, SimTimeNs, SpeciesToken, UnitCardId, UnitCardRef,
    UnitId,
};
use forl_unitops::hydrodenitrogenation::{HdnCard, HdnError, HdnKinetics, HdnStoichiometry};
use forl_unitops::hydrotreater::{
    HydrogenSupplyStatus, HydrotreaterComponent, HydrotreaterConditions,
};

const H2: ComponentIx = ComponentIx(0);
const NH3: ComponentIx = ComponentIx(1);
const H2S: ComponentIx = ComponentIx(2);
const LIGHT: ComponentIx = ComponentIx(3);
const HEAVY: ComponentIx = ComponentIx(4);

fn context() -> (ComponentLayout, AtomicWeights) {
    let reference = DependencyRef {
        kind: ReferenceKind::parse("synthetic").unwrap(),
        digest: Digest32::of("hdn.fixture", b"material"),
    };
    let species = |name: &str, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("gas").unwrap(),
    };
    let oil = |cut| ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse(cut).unwrap(),
        characterization: reference.clone(),
    };
    let layout = ComponentLayout::new(
        reference.clone(),
        vec![
            (H2, species("H2", &[(1, 2)])),
            (NH3, species("NH3", &[(1, 3), (7, 1)])),
            (H2S, species("H2S", &[(1, 2), (16, 1)])),
            (LIGHT, oil("light")),
            (HEAVY, oil("heavy")),
        ],
    )
    .unwrap();
    let weights = AtomicWeights::new(
        reference.digest,
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (16, 32_000_000),
            (17, 35_000_000),
        ],
    )
    .unwrap();
    (layout, weights)
}

fn conditions() -> HydrotreaterConditions {
    HydrotreaterConditions {
        temperature_k: 600.0,
        hydrogen_partial_pressure_pa: 5_000_000.0,
        lhsv_per_hour: 1.0,
        activity: 1.0,
    }
}

fn kinetics() -> HdnKinetics {
    HdnKinetics {
        rate_at_reference: std::f64::consts::LN_2,
        activation_temperature_k: 12_000.0,
        reference_temperature_k: 600.0,
        reference_hydrogen_pressure_pa: 5_000_000.0,
        hydrogen_pressure_order: 1.0,
        lhsv_exponent: 1.0,
        temperature_k: [550.0, 700.0],
        hydrogen_partial_pressure_pa: [1.0, 10_000_000.0],
        lhsv_per_hour: [0.1, 10.0],
        inlet_nitrogen_ppmw: [0.0, 1_000_000.0],
    }
}

fn card(
    layout: &ComponentLayout,
    ammonia: ComponentIx,
    law: HdnKinetics,
    max_hc: f64,
) -> Result<HdnCard, HdnError> {
    HdnCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:test:l1:hdn@0.1.0").unwrap(),
            digest: Digest32::of("hdn.fixture", b"reactor"),
        },
        layout,
        [
            (HEAVY, HydrotreaterComponent::Oil),
            (H2S, HydrotreaterComponent::Unreacted),
            (LIGHT, HydrotreaterComponent::Oil),
        ],
        HdnStoichiometry {
            hydrogen: H2,
            ammonia,
            hydrogen_per_nitrogen: 4,
        },
        law,
        [1.0, max_hc],
        1_000_000_000,
    )
}

fn gas(umol: i64, carry_nmol: i16) -> MaterialAmount {
    MaterialAmount::Species { umol, carry_nmol }
}

fn feed(layout: &ComponentLayout, hydrogen: MaterialAmount, n: [i64; 2]) -> StreamInventory {
    let oil = |amount| MaterialAmount::Attributed {
        bulk_umol: [10_000, 16_000, 11, amount, 0, 0, 0],
        ash_ug: 1,
    };
    StreamInventory::new(
        layout,
        [
            (H2, hydrogen),
            (NH3, gas(2, -7)),
            (H2S, gas(12, 317)),
            (LIGHT, oil(n[0])),
            (HEAVY, oil(n[1])),
        ],
        [
            (TraceAccount::OrganicChlorine(LIGHT), 37),
            (TraceAccount::AmmoniumChloride, 31),
        ],
    )
    .unwrap()
}

#[test]
fn nitrogen_removed_is_ammonia_made_with_the_same_extents_driving_hydrogen() {
    let (layout, weights) = context();
    let reactor = card(&layout, NH3, kinetics(), 3.0).unwrap();
    let inlet = feed(&layout, gas(900, -1), [100, 300]);
    let out = reactor
        .run(&layout, &inlet, &weights, conditions())
        .unwrap();
    assert_eq!(out.hydrogen_status, HydrogenSupplyStatus::Sufficient);
    assert_eq!(out.requested_nitrogen_removal_umol, Some(200));
    assert_eq!(out.ammonia_produced_umol, 200);
    assert_eq!(out.hydrogen_consumed_umol, 800);
    assert_eq!(
        out.oil_mass_in_fg - out.oil_mass_out_fg,
        200 * (14 - 5) * 1_000_000_000i128
    );
    assert!(out.product_nitrogen_ppmw > out.inlet_nitrogen_ppmw / 2.0);
    assert_eq!(out.effluent.rows()[&H2], gas(100, -1));
    assert_eq!(out.effluent.rows()[&NH3], gas(202, -7));
    assert_eq!(out.effluent.rows()[&H2S], inlet.rows()[&H2S]);
    assert_eq!(out.effluent.traces(), inlet.traces());
    for (ix, removed) in [(LIGHT, 50), (HEAVY, 150)] {
        assert_eq!(
            out.effluent.rows()[&ix],
            MaterialAmount::Attributed {
                bulk_umol: [10_000, 16_000 + 5 * removed, 11, removed, 0, 0, 0],
                ash_ug: 1,
            }
        );
    }
    assert_eq!(
        inlet.elements(&layout).unwrap(),
        out.effluent.elements(&layout).unwrap()
    );
    let audit = |extents: &[(u32, ReactionExtent)]| {
        audit_molecular_step(
            &UnitId::parse("hdn-test/HT-1").unwrap(),
            SimTimeNs(1),
            reactor.reactions().card(),
            &layout,
            &weights,
            &StepMaterials {
                inflows: std::slice::from_ref(&inlet),
                outflows: std::slice::from_ref(&out.effluent),
                ..StepMaterials::default()
            },
            MolecularModel::AttributedReactions {
                card: reactor.reactions(),
                extents,
            },
        )
    };
    audit(&out.reaction_extents).unwrap();
    let mut forged = out.reaction_extents.clone();
    forged[0].1.0 += 1;
    assert!(audit(&forged).is_err());
}

#[test]
fn negative_carry_and_one_grain_cut_tie_cannot_overdraw_hydrogen() {
    let (layout, weights) = context();
    let reactor = card(&layout, NH3, kinetics(), 3.0).unwrap();
    for (supply, executed) in [(gas(4, -1), 0), (gas(8, -1), 1), (gas(8, 0), 2)] {
        let inlet = feed(&layout, supply, [10, 10]);
        let out = reactor
            .run(&layout, &inlet, &weights, conditions())
            .unwrap();
        assert_eq!(out.hydrogen_status, HydrogenSupplyStatus::Limited);
        assert_eq!(out.requested_nitrogen_removal_umol, Some(10));
        assert_eq!(out.ammonia_produced_umol, executed);
        assert_eq!(out.hydrogen_consumed_umol, 4 * executed);
        assert_eq!(
            inlet.elements(&layout).unwrap(),
            out.effluent.elements(&layout).unwrap()
        );
        if executed == 1 {
            assert_eq!(out.effluent.rows()[&H2], gas(4, -1));
            assert_eq!(
                out.reaction_extents,
                [(LIGHT.0, ReactionExtent(1)), (HEAVY.0, ReactionExtent(0))]
            );
        }
    }
    // Two sub-grain cuts still give one reaction extent when settled together.
    let inlet = feed(&layout, gas(4, 0), [1, 1]);
    let out = reactor
        .run(&layout, &inlet, &weights, conditions())
        .unwrap();
    assert_eq!(out.ammonia_produced_umol, 1);
    assert!(!out.effluent.rows().contains_key(&H2));
}

#[test]
fn zero_hydrogen_skips_only_the_pressure_law_and_zero_nitrogen_spends_nothing() {
    let (layout, weights) = context();
    let reactor = card(&layout, NH3, kinetics(), 3.0).unwrap();
    let inlet = feed(&layout, gas(0, 0), [50, 50]);
    let mut op = conditions();
    assert_eq!(
        reactor.run(&layout, &inlet, &weights, op).unwrap_err(),
        HdnError::OutsideDomain
    );
    op.hydrogen_partial_pressure_pa = 0.0;
    let out = reactor.run(&layout, &inlet, &weights, op).unwrap();
    assert_eq!(out.hydrogen_status, HydrogenSupplyStatus::NoHydrogen);
    assert_eq!(out.requested_nitrogen_removal_umol, None);
    assert_eq!(out.effluent, inlet);
    op.temperature_k = 701.0;
    assert_eq!(
        reactor
            .run(&layout, &inlet, &weights, op)
            .unwrap_err()
            .refusal_code(),
        Some(106)
    );

    let clean = feed(&layout, gas(400, -53), [0, 0]);
    let out = reactor
        .run(&layout, &clean, &weights, conditions())
        .unwrap();
    assert_eq!(out.requested_nitrogen_removal_umol, Some(0));
    assert_eq!(out.product_nitrogen_ppmw, 0.0);
    assert_eq!(out.effluent, clean);
}

#[test]
fn actual_severity_changes_conversion_and_card_domain_and_hc_are_enforced() {
    let (layout, weights) = context();
    let reactor = card(&layout, NH3, kinetics(), 3.0).unwrap();
    let inlet = feed(&layout, gas(1_000, 0), [100, 100]);
    let production = |op| {
        reactor
            .run(&layout, &inlet, &weights, op)
            .unwrap()
            .ammonia_produced_umol
    };
    let base = production(conditions());
    assert!(
        production(HydrotreaterConditions {
            temperature_k: 630.0,
            ..conditions()
        }) > base
    );
    assert!(
        production(HydrotreaterConditions {
            lhsv_per_hour: 2.0,
            ..conditions()
        }) < base
    );
    assert!(
        production(HydrotreaterConditions {
            hydrogen_partial_pressure_pa: 2_500_000.0,
            ..conditions()
        }) < base
    );
    assert_eq!(
        production(HydrotreaterConditions {
            activity: 0.0,
            ..conditions()
        }),
        0
    );

    let invalid = HdnKinetics {
        rate_at_reference: f64::NAN,
        ..kinetics()
    };
    assert_eq!(
        card(&layout, NH3, invalid, 3.0).unwrap_err(),
        HdnError::InvalidCard
    );
    assert_eq!(
        card(&layout, H2S, kinetics(), 3.0).unwrap_err(),
        HdnError::WrongGasSpecies(H2S)
    );
    let narrow = card(&layout, NH3, kinetics(), 1.61).unwrap();
    assert_ne!(
        narrow.configuration_digest(),
        reactor.configuration_digest()
    );
    let err = narrow
        .run(&layout, &inlet, &weights, conditions())
        .unwrap_err();
    assert_eq!(err, HdnError::ProductHydrogenCarbon(LIGHT));
    assert_eq!(err.refusal_code(), Some(105));
}

//! Synthetic HDS fixtures. Coefficients are algebraic test data, not qualified
//! refinery performance or evidence for a service's full BD-114 admission.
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
use forl_unitops::hydrotreater::{
    HdsCoefficients, HdsDomain, HdsKineticError, HdsKinetics, HdsStoichiometry, HydrogenPolicy,
    HydrogenSupplyStatus, HydrotreaterCard, HydrotreaterComponent, HydrotreaterConditions,
    HydrotreaterError, RefractorySulfur,
};

const H2: ComponentIx = ComponentIx(0);
const H2S: ComponentIx = ComponentIx(1);
const WATER: ComponentIx = ComponentIx(2);
const OIL_A: ComponentIx = ComponentIx(3);
const OIL_B: ComponentIx = ComponentIx(4);
const METHANE: ComponentIx = ComponentIx(5);

fn reference() -> DependencyRef {
    DependencyRef {
        kind: ReferenceKind::parse("synthetic-hds").unwrap(),
        digest: Digest32::of("fixture", b"hydrotreater-attributed-material"),
    }
}

fn card_ref() -> UnitCardRef {
    UnitCardRef {
        id: UnitCardId::parse("card:test:l1:hds@0.1.0").unwrap(),
        digest: Digest32::of("test.card", b"synthetic-hds-explicit-coefficients"),
    }
}

fn context() -> (ComponentLayout, AtomicWeights) {
    let molecule = |token: &str, atoms: &[(u8, u16)]| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(token).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("fixture").unwrap(),
    };
    let oil = |name: &str| ComponentKind::Pseudocomponent {
        cut: ReferenceKind::parse(name).unwrap(),
        characterization: reference(),
    };
    let layout = ComponentLayout::new(
        reference(),
        vec![
            (H2, molecule("H2", &[(1, 2)])),
            (H2S, molecule("H2S", &[(1, 2), (16, 1)])),
            (WATER, molecule("H2O", &[(1, 2), (8, 1)])),
            (OIL_A, oil("middle-distillate")),
            (OIL_B, oil("heavy-distillate")),
            (METHANE, molecule("CH4", &[(1, 4), (6, 1)])),
        ],
    )
    .unwrap();
    // Integer atomic masses are fixture data, not a claim about an edition.
    let weights = AtomicWeights::new(
        reference().digest,
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (11, 23_000_000),
            (14, 28_000_000),
            (16, 32_000_000),
            (17, 35_000_000),
            (23, 51_000_000),
            (26, 56_000_000),
            (28, 59_000_000),
            (33, 75_000_000),
            (80, 200_000_000),
        ],
    )
    .unwrap();
    (layout, weights)
}

fn coefficients() -> HdsCoefficients {
    HdsCoefficients {
        order: 1.0,
        rate_at_reference: std::f64::consts::LN_2,
        activation_temperature_k: 12_027.0,
        reference_temperature_k: 623.15,
        reference_hydrogen_pressure_pa: 5_000_000.0,
        hydrogen_pressure_order: 1.0,
        lhsv_exponent: 1.0,
        refractory_inhibition: 0.0,
    }
}

fn domain() -> HdsDomain {
    HdsDomain {
        temperature_k: [550.0, 700.0],
        hydrogen_partial_pressure_pa: [1_000_000.0, 15_000_000.0],
        lhsv_per_hour: [0.1, 10.0],
        inlet_sulfur_ppmw: [0.0, 1_000_000.0],
    }
}

fn conditions() -> HydrotreaterConditions {
    HydrotreaterConditions {
        temperature_k: 623.15,
        hydrogen_partial_pressure_pa: 5_000_000.0,
        lhsv_per_hour: 1.0,
        activity: 1.0,
    }
}

fn roles() -> [(ComponentIx, HydrotreaterComponent); 4] {
    [
        (WATER, HydrotreaterComponent::Unreacted),
        (OIL_A, HydrotreaterComponent::Oil),
        (OIL_B, HydrotreaterComponent::Oil),
        (METHANE, HydrotreaterComponent::Unreacted),
    ]
}

fn card(layout: &ComponentLayout, c: HdsCoefficients, denominator: u64) -> HydrotreaterCard {
    HydrotreaterCard::new(
        card_ref(),
        layout,
        roles(),
        HdsStoichiometry {
            hydrogen: H2,
            hydrogen_sulfide: H2S,
            hydrogen_per_sulfur: 2,
        },
        HdsKinetics::new(c, domain()).unwrap(),
        [0.2, 4.0],
        denominator,
    )
    .unwrap()
}

fn species(umol: i64, carry_nmol: i16) -> MaterialAmount {
    MaterialAmount::Species { umol, carry_nmol }
}

fn oil(carbon: i64, hydrogen: i64, sulfur: i64) -> MaterialAmount {
    MaterialAmount::Attributed {
        bulk_umol: [carbon, hydrogen, sulfur, 0, 0, 0, 0],
        ash_ug: 0,
    }
}

fn feed(layout: &ComponentLayout) -> StreamInventory {
    StreamInventory::new(
        layout,
        [
            (H2, species(2_000_000, -399)),
            (H2S, species(47, -217)),
            (WATER, species(3_001, 837)),
            (
                OIL_A,
                MaterialAmount::Attributed {
                    bulk_umol: [10_000_000, 20_000_000, 100_000, 700, 800, 11, 13],
                    ash_ug: 17,
                },
            ),
            (
                OIL_B,
                MaterialAmount::Attributed {
                    bulk_umol: [20_000_000, 30_000_000, 300_000, 900, 300, 7, 19],
                    ash_ug: 29,
                },
            ),
            (METHANE, species(11, 623)),
        ],
        [
            (TraceAccount::OrganicChlorine(OIL_A), 101),
            (TraceAccount::OrganicChlorine(OIL_B), 37),
            (TraceAccount::HydrogenChloride, 17),
            (TraceAccount::SodiumChloride, 23),
            (TraceAccount::Arsenic, 31),
            (TraceAccount::Silicon, 41),
            (TraceAccount::Mercury, 53),
            (TraceAccount::Iron, 67),
        ],
    )
    .unwrap()
}

fn sulfur_state(layout: &ComponentLayout, feed: &StreamInventory) -> RefractorySulfur {
    RefractorySulfur::new(layout, feed, [(OIL_A, 60_000), (OIL_B, 250_000)]).unwrap()
}

fn molecule_nmol(feed: &StreamInventory, ix: ComponentIx) -> i128 {
    match feed.rows().get(&ix) {
        Some(MaterialAmount::Species { umol, carry_nmol }) => {
            i128::from(*umol) * 1000 + i128::from(*carry_nmol)
        }
        None => 0,
        _ => panic!("expected molecular component"),
    }
}

fn bulk(feed: &StreamInventory, ix: ComponentIx) -> [i64; 7] {
    match feed.rows().get(&ix) {
        Some(MaterialAmount::Attributed { bulk_umol, .. }) => *bulk_umol,
        None => [0; 7],
        _ => panic!("expected attributed component"),
    }
}

fn near(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual:.17e} vs {expected:.17e}"
    );
}

#[path = "bd_114/kinetics.rs"]
mod kinetics;

#[path = "bd_114/material.rs"]
mod material;

#[path = "bd_114/admission.rs"]
mod admission;

#[path = "bd_114/hydrogen.rs"]
mod hydrogen;

#[path = "bd_114/catalyst.rs"]
mod catalyst;

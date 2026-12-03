//! Declared synthetic feed and characterization data for the water train.

use super::{Controls, TrainError};
use forl_stream::{
    AtomicWeights, ComponentIx, ComponentKind, ComponentLayout, MaterialAmount, StreamInventory,
    TraceAccount,
};
use forl_types::{DependencyRef, Digest32, Encoder, ReferenceKind, SpeciesToken};
use forl_unitops::desalter::{DesalterCard, DesalterComponent, DesalterConditions, DesalterDomain};
use forl_unitops::sws::{SwsCard, SwsRecoveryPoint, SwsSpecies, SwsSpecification};
use forl_unitops::wastewater::{WastewaterAccount, WastewaterCard, WastewaterSpecification};
use std::collections::{BTreeMap, BTreeSet};

pub const WATER: ComponentIx = ComponentIx(0);
pub const OIL: ComponentIx = ComponentIx(1);
pub const NH3: ComponentIx = ComponentIx(2);
pub const BENZENE: ComponentIx = ComponentIx(3);
pub const H2S: ComponentIx = ComponentIx(4);
const RECOVERY_DENOMINATOR: u64 = 1_000_000;

pub fn context() -> (ComponentLayout, AtomicWeights) {
    let revision = DependencyRef {
        kind: ReferenceKind::parse("synthetic-water-train").unwrap(),
        digest: Digest32::of("water-train", b"material-v1"),
    };
    let species = |name: &str, atoms: Vec<(u8, u16)>| ComponentKind::DefinedSpecies {
        species: SpeciesToken::parse(name).unwrap(),
        atoms: atoms.into(),
        standard_state: ReferenceKind::parse("synthetic").unwrap(),
    };
    let layout = ComponentLayout::new(
        revision.clone(),
        vec![
            (WATER, species("H2O", vec![(1, 2), (8, 1)])),
            (
                OIL,
                ComponentKind::Pseudocomponent {
                    cut: ReferenceKind::parse("oil-cut").unwrap(),
                    characterization: revision,
                },
            ),
            (NH3, species("NH3", vec![(1, 3), (7, 1)])),
            (BENZENE, species("C6H6", vec![(1, 6), (6, 6)])),
            (H2S, species("H2S", vec![(1, 2), (16, 1)])),
        ],
    )
    .unwrap();
    let weights = AtomicWeights::new(
        Digest32::of("water-train", b"synthetic-integer-weights"),
        &[
            (1, 1_000_000),
            (6, 12_000_000),
            (7, 14_000_000),
            (8, 16_000_000),
            (11, 23_000_000),
            (16, 32_000_000),
            (17, 35_000_000),
        ],
    )
    .unwrap();
    (layout, weights)
}

fn species(umol: i64) -> MaterialAmount {
    MaterialAmount::Species {
        umol,
        carry_nmol: 0,
    }
}

/// External feeds in order: crude, actual wash water, sour water, actual steam.
pub fn feeds(
    layout: &ComponentLayout,
    steam_umol: i64,
) -> Result<[StreamInventory; 4], TrainError> {
    let crude = StreamInventory::new(
        layout,
        [
            (WATER, species(100_000)),
            (
                OIL,
                MaterialAmount::Attributed {
                    bulk_umol: [9_000_000, 18_000_000, 0, 0, 0, 0, 0],
                    ash_ug: 0,
                },
            ),
            (BENZENE, species(90_000)),
        ],
        [
            (TraceAccount::OrganicChlorine(OIL), 18_000),
            (TraceAccount::SodiumChloride, 9000),
        ],
    )
    .map_err(TrainError::Inventory)?;
    // Both crude and wash weigh exactly 134.821152 g on this invented weight
    // edition. The 1:1 mass ratio and ln(2) wash coefficient give half the
    // declared maximum salt removal, with no fitted plant-data claim.
    let wash = StreamInventory::new(layout, [(WATER, species(7_490_064))], [])
        .map_err(TrainError::Inventory)?;
    let sour = StreamInventory::new(
        layout,
        [
            (WATER, species(10_000_000)),
            (H2S, species(100_000)),
            (NH3, species(100_000)),
        ],
        [],
    )
    .map_err(TrainError::Inventory)?;
    let steam = StreamInventory::new(layout, [(WATER, species(steam_umol))], [])
        .map_err(TrainError::Inventory)?;
    Ok([crude, wash, sour, steam])
}

pub fn desalter_point() -> DesalterConditions {
    DesalterConditions {
        temperature_factor: 1.0,
        mixing_factor: 1.0,
        compatibility_factor: 1.0,
        water_carryover: 0.0,
        oil_undercarry: 0.1,
    }
}

pub fn desalter(
    layout: &ComponentLayout,
    control: Controls,
) -> Result<(DesalterCard, Digest32), TrainError> {
    let max_efficiency = f64::from(control.desalter_salt_limit_percent) / 100.0;
    let coefficient = std::f64::consts::LN_2;
    let domain = DesalterDomain {
        wash_mass_ratio: [0.0, 2.0],
        temperature_factor: [1.0, 1.0],
        mixing_factor: [1.0, 1.0],
        compatibility_factor: [1.0, 1.0],
        water_carryover: [0.0, 0.0],
        oil_undercarry: [0.1, 0.1],
    };
    let card = DesalterCard::new(
        layout,
        [
            (WATER, DesalterComponent::Water),
            (OIL, DesalterComponent::Oil),
            (BENZENE, DesalterComponent::Oil),
        ],
        [],
        [],
        max_efficiency,
        coefficient,
        RECOVERY_DENOMINATOR,
        domain,
    )
    .map_err(TrainError::Desalter)?;
    let mut bytes = Encoder::new();
    bytes.field(layout.digest().as_bytes());
    bytes.field(b"water:0;oil:1,3;default-chloride-salts;no-additional-salts-or-free-traces");
    bytes.field(&max_efficiency.to_bits().to_le_bytes());
    bytes.field(&coefficient.to_bits().to_le_bytes());
    bytes.field(&RECOVERY_DENOMINATOR.to_le_bytes());
    for range in [
        domain.wash_mass_ratio,
        domain.temperature_factor,
        domain.mixing_factor,
        domain.compatibility_factor,
        domain.water_carryover,
        domain.oil_undercarry,
    ] {
        for value in range {
            bytes.field(&value.to_bits().to_le_bytes());
        }
    }
    let point = desalter_point();
    for value in [
        point.temperature_factor,
        point.mixing_factor,
        point.compatibility_factor,
        point.water_carryover,
        point.oil_undercarry,
    ] {
        bytes.field(&value.to_bits().to_le_bytes());
    }
    Ok((
        card,
        Digest32::of(
            "forl.water-train.desalter-characterization.v1",
            &bytes.into_bytes(),
        ),
    ))
}

pub fn stripper(layout: &ComponentLayout) -> Result<SwsCard, TrainError> {
    SwsCard::new(
        layout,
        SwsSpecification {
            species: SwsSpecies {
                water: WATER,
                hydrogen_sulfide: H2S,
                ammonia: NH3,
            },
            liquid_inerts: BTreeSet::new(),
            temperature_k: 300.0,
            pressure_pa: 100_000.0,
            recovery_points: vec![
                SwsRecoveryPoint {
                    steam_to_water_molar_ratio: 0.0,
                    hydrogen_sulfide_recovery: 0.0,
                    ammonia_recovery: 0.0,
                },
                SwsRecoveryPoint {
                    steam_to_water_molar_ratio: 0.5,
                    hydrogen_sulfide_recovery: 0.9,
                    ammonia_recovery: 0.8,
                },
                SwsRecoveryPoint {
                    steam_to_water_molar_ratio: 1.0,
                    hydrogen_sulfide_recovery: 0.99,
                    ammonia_recovery: 0.95,
                },
            ],
            recovery_denominator: RECOVERY_DENOMINATOR,
            maximum_sour_feed_nmol: Some(20_000_000_000),
            maximum_steam_nmol: Some(20_000_000_000),
        },
    )
    .map_err(TrainError::Sws)
}

pub fn wastewater(
    layout: &ComponentLayout,
    weights: &AtomicWeights,
    control: Controls,
) -> Result<WastewaterCard, TrainError> {
    use WastewaterAccount::{Component, FreeTrace};
    WastewaterCard::new(
        layout,
        weights,
        WastewaterSpecification {
            characterization: Some(Digest32::of(
                "water-train",
                b"synthetic-physical-recoveries-v1",
            )),
            water: WATER,
            recoveries: BTreeMap::from([
                (Component(WATER), [1, 0, 0]),
                (Component(OIL), [1, 9, 0]),
                (Component(BENZENE), [1, 0, 4]),
                (Component(H2S), [1, 0, 4]),
                (Component(NH3), [1, 0, 9]),
                (FreeTrace(TraceAccount::SodiumChloride), [1, 0, 0]),
            ]),
            temperature_k: 300.0,
            pressure_pa: 100_000.0,
            maximum_feed_mass_fg: u128::from(control.wastewater_capacity_mg) * 1_000_000_000_000,
            maximum_removed_mass_fg: None,
        },
    )
    .map_err(TrainError::Wastewater)
}

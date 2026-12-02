//! Independently specified synthetic witnesses for steam-limited regeneration.
#[path = "bd_117_amine/fixture.rs"]
mod fixture;

use fixture::*;
use forl_stream::{StreamInventory, TraceAccount};
use forl_types::HostScope;
use forl_unitops::amine::{AmineCard, LoadingLimit};
use forl_unitops::amine_regenerator::{
    AmineRegeneratorCard, AmineRegeneratorError, AmineRegeneratorSpecification, SteamRequirement,
};
use std::collections::{BTreeMap, BTreeSet};

fn card_spec() -> AmineRegeneratorSpecification {
    AmineRegeneratorSpecification {
        amine: MEA,
        water: WATER,
        acid_targets: BTreeMap::from([
            (
                H2S,
                LoadingLimit {
                    acid_parts: 1,
                    amine_parts: 100,
                },
            ),
            (
                CO2,
                LoadingLimit {
                    acid_parts: 2,
                    amine_parts: 100,
                },
            ),
        ]),
        liquid_carriers: BTreeSet::new(),
        steam_requirement: SteamRequirement {
            steam_parts: 2,
            amine_parts: 1,
        },
        temperature_k: 390.0,
        pressure_pa: 200_000.0,
        maximum_amine_nmol: 2_000_000_000_000,
        maximum_steam_nmol: 5_000_000_000_000,
    }
}

#[test]
fn adequate_steam_delivers_each_target_and_all_acid_to_the_wet_overhead() {
    let layout = layout();
    let rich = inventory(
        &layout,
        [
            (MEA, mol(1000)),
            (WATER, mol(3000)),
            (H2S, mol(100)),
            (CO2, mol(200)),
        ],
    );
    let steam = inventory(&layout, [(WATER, mol(2000))]);
    let run = AmineRegeneratorCard::new(&layout, card_spec())
        .unwrap()
        .run(&layout, &rich, &steam)
        .unwrap();
    assert_eq!(nmol(&run.lean_solvent, H2S), 10_000_000_000);
    assert_eq!(nmol(&run.lean_solvent, CO2), 20_000_000_000);
    assert_eq!(nmol(&run.acid_gas, H2S), 90_000_000_000);
    assert_eq!(nmol(&run.acid_gas, CO2), 180_000_000_000);
    assert_eq!(nmol(&run.lean_solvent, WATER), 3_000_000_000_000);
    assert_eq!(nmol(&run.acid_gas, WATER), 2_000_000_000_000);
    assert_eq!(nmol(&run.acid_gas, MEA), 0);
    assert_eq!(run.report.steam_required_nmol, 2_000_000_000_000);
    assert_eq!(run.report.total_acid_removed_nmol, 270_000_000_000);
    assert_eq!(run.report.steam_fraction, 1.0);
    assert!(!run.report.steam_limited);
    assert_eq!(run.report.scope, HostScope::OneHost);
    assert!(run.acids.iter().all(|acid| acid.target_met));
    assert_closed(&layout, &rich, &steam, &run.lean_solvent, &run.acid_gas);
}

#[test]
fn steam_shortage_exposes_achieved_loading_instead_of_claiming_the_target() {
    let layout = layout();
    let rich = inventory(
        &layout,
        [(MEA, mol(1000)), (H2S, mol(100)), (CO2, mol(200))],
    );
    let steam = inventory(&layout, [(WATER, mol(500))]);
    let run = AmineRegeneratorCard::new(&layout, card_spec())
        .unwrap()
        .run(&layout, &rich, &steam)
        .unwrap();
    // 500/2000 of the 90 mol H2S and 180 mol CO2 removable above target.
    assert_eq!(nmol(&run.acid_gas, H2S), 22_500_000_000);
    assert_eq!(nmol(&run.acid_gas, CO2), 45_000_000_000);
    assert_eq!(nmol(&run.lean_solvent, H2S), 77_500_000_000);
    assert_eq!(nmol(&run.lean_solvent, CO2), 155_000_000_000);
    assert_eq!(run.acids[0].achieved_loading, 0.0775);
    assert_eq!(run.acids[1].achieved_loading, 0.155);
    assert_eq!(run.report.steam_fraction, 0.25);
    assert!(run.report.steam_limited);
    assert!(run.acids.iter().all(|acid| !acid.target_met));
    assert_closed(&layout, &rich, &steam, &run.lean_solvent, &run.acid_gas);
}

#[test]
fn absent_steam_never_regenerates_and_excess_steam_never_overstrips() {
    let layout = layout();
    let rich = inventory(
        &layout,
        [(MEA, mol(1000)), (WATER, mol(3000)), (H2S, mol(100))],
    );
    let card = AmineRegeneratorCard::new(&layout, card_spec()).unwrap();
    let empty = inventory(&layout, []);
    let stopped = card.run(&layout, &rich, &empty).unwrap();
    assert_eq!(stopped.lean_solvent, rich);
    assert!(stopped.acid_gas.rows().is_empty());
    assert_eq!(stopped.report.steam_fraction, 0.0);
    assert!(stopped.report.steam_limited);
    let abundant = inventory(&layout, [(WATER, mol(4000))]);
    let run = card.run(&layout, &rich, &abundant).unwrap();
    assert_eq!(nmol(&run.lean_solvent, H2S), 10_000_000_000);
    assert_eq!(nmol(&run.acid_gas, WATER), 4_000_000_000_000);
    assert_closed(&layout, &rich, &abundant, &run.lean_solvent, &run.acid_gas);
}

#[test]
fn below_target_acid_is_not_manufactured_and_empty_circulation_stays_finite() {
    let layout = layout();
    let card = AmineRegeneratorCard::new(&layout, card_spec()).unwrap();
    let steam = inventory(&layout, [(WATER, mol(2000))]);
    let rich = inventory(&layout, [(MEA, mol(1000)), (H2S, mol(5))]);
    let run = card.run(&layout, &rich, &steam).unwrap();
    assert_eq!(run.lean_solvent, rich);
    assert_eq!(run.acid_gas, steam);
    assert!(run.acids.iter().all(|acid| acid.target_met));
    let empty = inventory(&layout, []);
    let empty_run = card.run(&layout, &empty, &steam).unwrap();
    assert!(empty_run.lean_solvent.rows().is_empty());
    assert_eq!(empty_run.acid_gas, steam);
    assert_eq!(empty_run.report.steam_required_nmol, 0);
    assert_eq!(empty_run.report.steam_fraction, 0.0);
    assert!(
        empty_run
            .acids
            .iter()
            .all(|acid| acid.achieved_loading == 0.0)
    );
    assert_closed(
        &layout,
        &empty,
        &steam,
        &empty_run.lean_solvent,
        &empty_run.acid_gas,
    );
}

#[test]
fn signed_carries_and_traces_are_preserved_at_the_actual_transfer_grain() {
    let layout = layout();
    let rich = StreamInventory::new(
        &layout,
        [
            (MEA, species(1000, -1)),
            (H2S, species(100, -111)),
            (CO2, species(200, 777)),
            (WATER, species(2000, -333)),
        ],
        [(TraceAccount::SodiumChloride, 91)],
    )
    .unwrap();
    let steam = inventory(&layout, [(WATER, species(2000, 79))]);
    let run = AmineRegeneratorCard::new(&layout, card_spec())
        .unwrap()
        .run(&layout, &rich, &steam)
        .unwrap();
    // 999,999 nmol amine => target ceilings 10,000 and 20,000 nmol.
    // Whole-umol transfer leaves every original signed carry in the liquid.
    assert_eq!(run.acids[0].target_lean_nmol, 10_000);
    assert_eq!(run.acids[1].target_lean_nmol, 20_000);
    assert_eq!(nmol(&run.acid_gas, H2S), 89_000);
    assert_eq!(nmol(&run.acid_gas, CO2), 180_000);
    assert_eq!(nmol(&run.lean_solvent, H2S), 10_889);
    assert_eq!(nmol(&run.lean_solvent, CO2), 20_777);
    assert_eq!(run.acids[0].grain_residual_nmol, 889);
    assert_eq!(run.acids[1].grain_residual_nmol, 777);
    assert_eq!(run.lean_solvent.traces(), rich.traces());
    assert!(run.acid_gas.traces().is_empty());
    assert!(run.acids.iter().all(|acid| !acid.target_met));
    assert_closed(&layout, &rich, &steam, &run.lean_solvent, &run.acid_gas);
}

#[test]
fn fractional_target_does_not_round_into_excess_stripping() {
    let layout = layout();
    let mut spec = card_spec();
    spec.acid_targets.insert(
        H2S,
        LoadingLimit {
            acid_parts: 1,
            amine_parts: 3,
        },
    );
    let rich = inventory(&layout, [(MEA, species(3, 1)), (H2S, species(2, 1))]);
    let steam = inventory(&layout, [(WATER, species(7, 0))]);
    let run = AmineRegeneratorCard::new(&layout, spec)
        .unwrap()
        .run(&layout, &rich, &steam)
        .unwrap();
    // Exact target = 1000 1/3 nmol. Removing 1000 nmol leaves
    // 1001 nmol and is allowed; the ceiling is explicitly reported.
    assert_eq!(run.acids[0].target_lean_nmol, 1001);
    assert_eq!(nmol(&run.acid_gas, H2S), 1000);
    assert_eq!(nmol(&run.lean_solvent, H2S), 1001);
    assert!(!run.acids[0].target_met);
    assert_closed(&layout, &rich, &steam, &run.lean_solvent, &run.acid_gas);
}

#[test]
fn capacity_limits_use_physical_nanomoles_including_carries() {
    let layout = layout();
    let mut spec = card_spec();
    spec.maximum_amine_nmol = 1000;
    spec.maximum_steam_nmol = 2000;
    let card = AmineRegeneratorCard::new(&layout, spec).unwrap();
    let rich = inventory(&layout, [(MEA, species(1, 1))]);
    let steam = inventory(&layout, [(WATER, species(2, 0))]);
    let error = card.run(&layout, &rich, &steam).unwrap_err();
    assert_eq!(
        error,
        AmineRegeneratorError::CapacityExceeded {
            component: MEA,
            actual_nmol: 1001,
            maximum_nmol: 1000,
        }
    );
    assert_eq!(error.refusal_code(), Some(111));
    let rich = inventory(&layout, [(MEA, species(1, 0))]);
    let steam = inventory(&layout, [(WATER, species(2, 1))]);
    assert!(matches!(
        card.run(&layout, &rich, &steam),
        Err(AmineRegeneratorError::CapacityExceeded {
            component: WATER,
            ..
        })
    ));
}

#[test]
fn steam_and_solvent_roles_are_explicit_and_acid_requires_active_amine() {
    let layout = layout();
    let card = AmineRegeneratorCard::new(&layout, card_spec()).unwrap();
    let empty = inventory(&layout, []);
    let acid = inventory(&layout, [(H2S, mol(1))]);
    assert_eq!(
        card.run(&layout, &acid, &empty).unwrap_err(),
        AmineRegeneratorError::AcidWithoutAmine
    );
    let unknown_liquid = inventory(&layout, [(MEA, mol(1)), (N2, mol(1))]);
    assert_eq!(
        card.run(&layout, &unknown_liquid, &empty).unwrap_err(),
        AmineRegeneratorError::UnexpectedLiquidComponent(N2)
    );
    assert_eq!(
        card.run(&layout, &empty, &acid).unwrap_err(),
        AmineRegeneratorError::UnexpectedSteamComponent(H2S)
    );
    let dirty_steam = StreamInventory::new(
        &layout,
        [(WATER, mol(1))],
        [(TraceAccount::SodiumChloride, 1)],
    )
    .unwrap();
    assert_eq!(
        card.run(&layout, &empty, &dirty_steam).unwrap_err(),
        AmineRegeneratorError::SteamTraceInventory
    );
}

#[test]
fn malformed_cards_refuse_and_equivalent_ratios_share_an_identity() {
    let layout = layout();
    let canonical = AmineRegeneratorCard::new(&layout, card_spec()).unwrap();
    let mut equivalent = card_spec();
    equivalent.steam_requirement = SteamRequirement {
        steam_parts: 200,
        amine_parts: 100,
    };
    equivalent.acid_targets.insert(
        H2S,
        LoadingLimit {
            acid_parts: 10,
            amine_parts: 1000,
        },
    );
    assert_eq!(
        canonical.configuration_digest(),
        AmineRegeneratorCard::new(&layout, equivalent)
            .unwrap()
            .configuration_digest()
    );
    assert_eq!(canonical.layout_digest(), layout.digest());
    assert_eq!(canonical.operating_point(), (390.0, 200_000.0));
    for invalid in 0..7 {
        let mut spec = card_spec();
        match invalid {
            0 => spec.steam_requirement.steam_parts = 0,
            1 => spec.steam_requirement.amine_parts = 0,
            2 => spec.acid_targets.get_mut(&H2S).unwrap().amine_parts = 0,
            3 => spec.temperature_k = f64::NAN,
            4 => spec.pressure_pa = 0.0,
            5 => spec.water = H2,
            6 => {
                spec.liquid_carriers.insert(MEA);
            }
            _ => unreachable!(),
        }
        assert_eq!(
            AmineRegeneratorCard::new(&layout, spec)
                .unwrap_err()
                .refusal_code(),
            Some(902)
        );
    }
    let mut changed = card_spec();
    changed.maximum_amine_nmol -= 1;
    assert_ne!(
        canonical.configuration_digest(),
        AmineRegeneratorCard::new(&layout, changed)
            .unwrap()
            .configuration_digest()
    );
}

#[test]
fn regenerated_loading_changes_the_next_real_absorber_contact() {
    let layout = layout();
    let mut absorber_spec = specification(LoadingLimit {
        acid_parts: 3,
        amine_parts: 10,
    });
    absorber_spec.acid_equilibria.insert(H2S, 0.0);
    let absorber = AmineCard::new(&layout, absorber_spec).unwrap();
    let rich = inventory(
        &layout,
        [(MEA, mol(1000)), (WATER, mol(3000)), (H2S, mol(300))],
    );
    let regenerator = AmineRegeneratorCard::new(&layout, card_spec()).unwrap();
    let empty = inventory(&layout, []);
    let steam = inventory(&layout, [(WATER, mol(2000))]);
    let without = regenerator.run(&layout, &rich, &empty).unwrap();
    let with = regenerator.run(&layout, &rich, &steam).unwrap();
    let gas = inventory(&layout, [(H2, mol(1000)), (H2S, mol(200))]);
    let saturated = absorber.run(&layout, &gas, &without.lean_solvent).unwrap();
    let refreshed = absorber.run(&layout, &gas, &with.lean_solvent).unwrap();
    assert_eq!(nmol(&saturated.sweet_gas, H2S), 200_000_000_000);
    assert_eq!(nmol(&refreshed.sweet_gas, H2S), 0);
    assert_eq!(nmol(&refreshed.rich_solvent, H2S), 210_000_000_000);
    assert_closed(
        &layout,
        &gas,
        &with.lean_solvent,
        &refreshed.sweet_gas,
        &refreshed.rich_solvent,
    );
}

#[test]
fn repeated_runs_preserve_receipts_and_steam_monotonically_reduces_residual_acid() {
    let layout = layout();
    let rich = inventory(
        &layout,
        [
            (MEA, species(1000, 333)),
            (H2S, species(325, -777)),
            (CO2, species(200, 71)),
        ],
    );
    let card = AmineRegeneratorCard::new(&layout, card_spec()).unwrap();
    let mut previous = [i128::MAX; 2];
    for steam_umol in (0..=2500).step_by(25) {
        let steam = inventory(&layout, [(WATER, species(steam_umol, 0))]);
        let run = card.run(&layout, &rich, &steam).unwrap();
        let again = card.run(&layout, &rich, &steam).unwrap();
        assert_eq!(run.lean_solvent.digest(), again.lean_solvent.digest());
        assert_eq!(run.acid_gas.digest(), again.acid_gas.digest());
        assert_eq!(run.receipts, again.receipts);
        for (i, component) in [H2S, CO2].into_iter().enumerate() {
            let amount = nmol(&run.lean_solvent, component);
            assert!(amount <= previous[i]);
            previous[i] = amount;
        }
        assert_closed(&layout, &rich, &steam, &run.lean_solvent, &run.acid_gas);
    }
}

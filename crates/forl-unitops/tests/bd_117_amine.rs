//! Synthetic witnesses for the explicit linear-equilibrium amine model.
//! Expected balances are independently specified, not calibrated process data.
#[path = "bd_117_amine/fixture.rs"]
mod fixture;
use fixture::*;
use forl_stream::{StreamInventory, TraceAccount};
use forl_unitops::amine::{AmineCard, AmineError, AmineLimit, LoadingLimit};

#[test]
fn plan_loading_witness_uses_one_uptake_for_slip_and_rich_inventory() {
    let layout = layout();
    let mut spec = specification(LoadingLimit {
        acid_parts: 45,
        amine_parts: 100,
    });
    spec.acid_equilibria.insert(H2S, 0.0001);
    spec.theoretical_stages = 4;
    let card = AmineCard::new(&layout, spec).unwrap();
    // Plan §18.5: 1000 kmol gas, 20 kmol H2S, 40 kmol amine,
    // 0.4 kmol inlet lean acid, max loading 0.45 mol/mol.
    let gas = inventory(
        &layout,
        [
            (H2, species(980_000_000_000, 0)),
            (H2S, species(20_000_000_000, 0)),
        ],
    );
    let lean = inventory(
        &layout,
        [
            (MEA, species(40_000_000_000, 0)),
            (H2S, species(400_000_000, 0)),
        ],
    );
    let run = card.run(&layout, &gas, &lean).unwrap();
    assert!(run.capacity_limited);
    assert_eq!(run.transfers[0].transferred_nmol, 17_600_000_000_000);
    assert_eq!(nmol(&run.sweet_gas, H2S), 2_400_000_000_000);
    assert_eq!(nmol(&run.rich_solvent, H2S), 18_000_000_000_000);
    assert_eq!(run.rich_loading, 0.45);
    assert!((run.transfers[0].outlet_mole_fraction - 2.4 / 982.4).abs() < 1e-15);
    assert_eq!(run.transfers[0].limit, AmineLimit::SharedLoadingCapacity);
    assert_closed(&layout, &gas, &lean, &run.sweet_gas, &run.rich_solvent);
    // The historical 99%-slip plus independently capped pickup would lose
    // 2.2 kmol of H2S. The actual residue is explicitly not that claimed slip.
    assert_ne!(nmol(&run.sweet_gas, H2S), 200_000_000_000);
}

#[test]
fn finite_single_stage_selects_the_interior_instead_of_zero_or_full_pickup() {
    let layout = layout();
    let spec = specification(LoadingLimit {
        acid_parts: 1,
        amine_parts: 1,
    });
    let card = AmineCard::new(&layout, spec).unwrap();
    let gas = inventory(&layout, [(H2, mol(800)), (N2, mol(200)), (H2S, mol(100))]);
    let lean = inventory(&layout, [(MEA, mol(1000)), (WATER, mol(2000))]);
    let run = card.run(&layout, &gas, &lean).unwrap();
    // One ideal contact at m=1 and equal carrier/amine molar flow:
    // final gas ratio = rich loading => (100-q)/1000 = q/1000.
    assert_eq!(run.transfers[0].transferred_nmol, 50_000_000_000);
    assert_eq!(nmol(&run.sweet_gas, H2S), 50_000_000_000);
    assert_eq!(nmol(&run.rich_solvent, H2S), 50_000_000_000);
    assert_eq!(run.transfers[0].outlet_mole_fraction, 50.0 / 1050.0);
    assert_eq!(run.rich_loading, 0.05);
    assert!(!run.capacity_limited);
    assert_closed(&layout, &gas, &lean, &run.sweet_gas, &run.rich_solvent);
}

#[test]
fn shared_capacity_competes_across_h2s_and_co2_with_canonical_allocation() {
    let layout = layout();
    let gas = inventory(&layout, [(H2, mol(1000)), (H2S, mol(100)), (CO2, mol(100))]);
    let lean = inventory(&layout, [(MEA, mol(1000))]);
    let card = AmineCard::new(
        &layout,
        specification(LoadingLimit {
            acid_parts: 1,
            amine_parts: 20,
        }),
    )
    .unwrap();
    let run = card.run(&layout, &gas, &lean).unwrap();
    for component in [H2S, CO2] {
        assert_eq!(nmol(&run.rich_solvent, component), 25_000_000_000);
        assert_eq!(nmol(&run.sweet_gas, component), 75_000_000_000);
    }
    assert_eq!(run.rich_loading, 0.05);
    assert!(run.capacity_limited);
    assert_closed(&layout, &gas, &lean, &run.sweet_gas, &run.rich_solvent);
    let relieved = AmineCard::new(
        &layout,
        specification(LoadingLimit {
            acid_parts: 1,
            amine_parts: 10,
        }),
    )
    .unwrap()
    .run(&layout, &gas, &lean)
    .unwrap();
    assert_eq!(nmol(&relieved.rich_solvent, H2S), 50_000_000_000);
    assert_eq!(nmol(&relieved.rich_solvent, CO2), 50_000_000_000);
    assert!(!relieved.capacity_limited);
}

#[test]
fn loaded_solvent_desorbs_with_zero_acid_in_the_gas_using_the_same_stage_law() {
    let layout = layout();
    let card = AmineCard::new(
        &layout,
        specification(LoadingLimit {
            acid_parts: 1,
            amine_parts: 1,
        }),
    )
    .unwrap();
    let gas = inventory(&layout, [(H2, mol(1000))]);
    let lean = inventory(&layout, [(MEA, mol(1000)), (H2S, mol(100))]);
    let run = card.run(&layout, &gas, &lean).unwrap();
    // (0+q)/1000 = (100-q)/1000 => 50 mol leaves the real lean inlet.
    assert_eq!(run.transfers[0].transferred_nmol, -50_000_000_000);
    assert_eq!(nmol(&run.sweet_gas, H2S), 50_000_000_000);
    assert_eq!(nmol(&run.rich_solvent, H2S), 50_000_000_000);
    assert_eq!(run.transfers[0].outlet_mole_fraction, 50.0 / 1050.0);
    assert_closed(&layout, &gas, &lean, &run.sweet_gas, &run.rich_solvent);
}

#[test]
fn actual_desorption_releases_shared_capacity_for_a_different_acid() {
    let layout = layout();
    let card = AmineCard::new(
        &layout,
        specification(LoadingLimit {
            acid_parts: 1,
            amine_parts: 10,
        }),
    )
    .unwrap();
    let gas = inventory(&layout, [(H2, mol(1000)), (H2S, mol(200))]);
    let lean = inventory(&layout, [(MEA, mol(1000)), (CO2, mol(100))]);
    let run = card.run(&layout, &gas, &lean).unwrap();
    assert_eq!(run.transfers[0].transferred_nmol, 50_000_000_000);
    assert_eq!(run.transfers[1].transferred_nmol, -50_000_000_000);
    assert_eq!(run.rich_loading, 0.1);
    assert_eq!(nmol(&run.rich_solvent, H2S), 50_000_000_000);
    assert_eq!(nmol(&run.rich_solvent, CO2), 50_000_000_000);
    assert_closed(&layout, &gas, &lean, &run.sweet_gas, &run.rich_solvent);
}

#[test]
fn saturated_solvent_cannot_hide_pickup_and_hot_card_increases_slip() {
    let layout = layout();
    let gas = inventory(&layout, [(H2, mol(1000)), (H2S, mol(100))]);
    let lean = inventory(&layout, [(MEA, mol(1000)), (H2S, mol(20))]);
    let run = AmineCard::new(
        &layout,
        specification(LoadingLimit {
            acid_parts: 1,
            amine_parts: 50,
        }),
    )
    .unwrap()
    .run(&layout, &gas, &lean)
    .unwrap();
    assert!(run.capacity_limited);
    assert_eq!(run.sweet_gas, gas);
    assert_eq!(run.rich_solvent, lean);
    let mut cool = specification(LoadingLimit {
        acid_parts: 1,
        amine_parts: 10,
    });
    cool.acid_equilibria.insert(H2S, 0.25);
    let mut hot = specification(LoadingLimit {
        acid_parts: 3,
        amine_parts: 100,
    });
    hot.temperature_k = 350.0;
    hot.acid_equilibria.insert(H2S, 2.0);
    let cool = AmineCard::new(&layout, cool)
        .unwrap()
        .run(&layout, &gas, &lean)
        .unwrap();
    let hot = AmineCard::new(&layout, hot)
        .unwrap()
        .run(&layout, &gas, &lean)
        .unwrap();
    assert!(nmol(&hot.sweet_gas, H2S) > nmol(&cool.sweet_gas, H2S));
    assert!(hot.rich_loading <= 0.03);
    assert_closed(&layout, &gas, &lean, &hot.sweet_gas, &hot.rich_solvent);
}

#[test]
fn signed_carries_and_submicromole_capacity_are_never_rounded_into_free_capacity() {
    let layout = layout();
    let gas = StreamInventory::new(
        &layout,
        [(H2, species(1000, 0)), (H2S, species(100, -1))],
        [(TraceAccount::HydrogenChloride, 11)],
    )
    .unwrap();
    let lean = StreamInventory::new(
        &layout,
        [(MEA, species(1000, 0)), (H2S, species(10, 333))],
        [(TraceAccount::SodiumChloride, 23)],
    )
    .unwrap();
    let run = AmineCard::new(
        &layout,
        specification(LoadingLimit {
            acid_parts: 1,
            amine_parts: 50,
        }),
    )
    .unwrap()
    .run(&layout, &gas, &lean)
    .unwrap();
    assert_eq!(run.capacity_nmol, 20_000);
    assert_eq!(run.transfers[0].transferred_nmol, 9_000);
    assert_eq!(nmol(&run.rich_solvent, H2S), 19_333);
    assert_eq!(nmol(&run.sweet_gas, H2S), 90_999);
    assert_eq!(run.sweet_gas.traces(), gas.traces());
    assert_eq!(run.rich_solvent.traces(), lean.traces());
    assert_closed(&layout, &gas, &lean, &run.sweet_gas, &run.rich_solvent);
}

#[test]
fn no_contact_branches_preserve_both_inlets_and_remain_finite() {
    let layout = layout();
    let gas = inventory(&layout, [(H2, mol(1000)), (H2S, mol(100))]);
    let lean = inventory(&layout, [(MEA, mol(1000)), (H2S, mol(50))]);
    let empty = inventory(&layout, []);
    for (input_gas, input_lean, stages) in [(&gas, &lean, 0), (&gas, &empty, 1), (&empty, &lean, 1)]
    {
        let mut spec = specification(LoadingLimit {
            acid_parts: 1,
            amine_parts: 1,
        });
        spec.theoretical_stages = stages;
        let run = AmineCard::new(&layout, spec)
            .unwrap()
            .run(&layout, input_gas, input_lean)
            .unwrap();
        assert!(!run.contact_active);
        assert_eq!(&run.sweet_gas, input_gas);
        assert_eq!(&run.rich_solvent, input_lean);
        assert!(
            run.transfers
                .iter()
                .all(|t| t.outlet_mole_fraction.is_finite())
        );
    }
}

#[test]
fn card_identity_and_domain_guards_bind_real_inputs() {
    let layout = layout();
    let spec = specification(LoadingLimit {
        acid_parts: 1,
        amine_parts: 10,
    });
    let card = AmineCard::new(&layout, spec.clone()).unwrap();
    let mut same = spec.clone();
    same.maximum_loading = LoadingLimit {
        acid_parts: 10,
        amine_parts: 100,
    };
    assert_eq!(
        AmineCard::new(&layout, same)
            .unwrap()
            .configuration_digest(),
        card.configuration_digest()
    );
    let mut changed = spec.clone();
    changed.acid_equilibria.insert(H2S, 1.01);
    assert_ne!(
        AmineCard::new(&layout, changed)
            .unwrap()
            .configuration_digest(),
        card.configuration_digest()
    );
    let gas = inventory(&layout, [(H2, mol(1000)), (H2S, mol(100))]);
    let too_loaded = inventory(&layout, [(MEA, mol(1000)), (H2S, mol(101))]);
    assert!(matches!(
        card.run(&layout, &gas, &too_loaded),
        Err(AmineError::LeanLoadingExceeded { .. })
    ));
    let lean = inventory(&layout, [(MEA, mol(1000))]);
    assert_eq!(
        card.run(&layout, &inventory(&layout, [(H2S, mol(1))]), &lean)
            .unwrap_err(),
        AmineError::MissingGasCarrier
    );
    assert_eq!(
        card.run(&layout, &inventory(&layout, [(MEA, mol(1))]), &lean)
            .unwrap_err(),
        AmineError::UnexpectedGasComponent(MEA)
    );
    let mut invalid = spec;
    invalid.acid_equilibria.insert(H2, 1.0);
    assert_eq!(
        AmineCard::new(&layout, invalid).unwrap_err(),
        AmineError::InvalidAcidSpecies(H2)
    );
}

#[test]
fn finite_stage_card_preserves_both_pinch_inequalities_in_both_directions() {
    let layout = layout();
    for stages in [1, 2, 8, 100] {
        for m in [0.01, 0.5, 1.0, 2.0, 100.0] {
            for lean_acid in [0, 5, 100, 400] {
                let gas = inventory(&layout, [(H2, mol(1000)), (H2S, mol(100))]);
                let lean = inventory(&layout, [(MEA, mol(1000)), (H2S, mol(lean_acid))]);
                let mut spec = specification(LoadingLimit {
                    acid_parts: 1,
                    amine_parts: 1,
                });
                spec.theoretical_stages = stages;
                spec.acid_equilibria.insert(H2S, m);
                let run = AmineCard::new(&layout, spec)
                    .unwrap()
                    .run(&layout, &gas, &lean)
                    .unwrap();
                let t = &run.transfers[0];
                let y_in = 0.1; // Acid-free carrier mole ratio, not mole fraction.
                let y_out = t.outlet_gas_nmol as f64 / 1_000_000_000_000.0;
                let lean_equilibrium = m * t.lean_loading;
                let rich_equilibrium = m * t.rich_loading;
                if t.transferred_nmol >= 0 {
                    assert!(y_out + 1e-12 >= lean_equilibrium);
                    assert!(y_in + 1e-12 >= rich_equilibrium);
                } else {
                    assert!(y_out <= lean_equilibrium + 1e-12);
                    assert!(y_in <= rich_equilibrium + 1e-12);
                }
                assert_closed(&layout, &gas, &lean, &run.sweet_gas, &run.rich_solvent);
            }
        }
    }
}

#[allow(dead_code)]
#[path = "../examples/hydrogen_product_campaign.rs"]
mod fixture;

use fixture::{
    Case, H2, H2S, HOUR_NS, N2, OIL, id, outage_schedule, port, run_campaign, species_nmol, tank,
};
use forl_flowsheet::network::{MaterialAmount, SimTimeNs};

const FG_PER_GRAM: u128 = 1_000_000_000_000_000;

#[test]
fn hydrogen_outages_change_actual_treatment_and_blend_acceptance_over_time() {
    let result = run_campaign(&outage_schedule(), 15_000).unwrap();
    assert_eq!(result.steps.len(), 4);
    assert_eq!(
        result
            .steps
            .iter()
            .map(|s| s.blend.passed())
            .collect::<Vec<_>>(),
        [true, true, false, true]
    );
    let removal: Vec<i64> = result
        .steps
        .iter()
        .map(|step| {
            ["HTA", "HTB"]
                .iter()
                .map(|name| {
                    step.physical.result.units[&id(name)].reaction_extents[0]
                        .1
                        .0
                })
                .sum()
        })
        .collect();
    assert_eq!(removal, [1_000_000, 500_000, 0, 1_000_000]);
    // Independent masses from the attributed oil C/H/S ledger. The rejected
    // third recipe is prospective: its 8,547 g never enters the product tank.
    let expected = [
        (32, 2834, 2834, 0),
        (80, 5683, 5683, 0),
        (144, 8547, 5683, 2864),
        (176, 12781, 12781, 0),
    ];
    for (step, (sulfur_g, proposed_g, product_g, held_g)) in result.steps.iter().zip(expected) {
        let quality = &step.blend.quality().checks()[0];
        assert_eq!(quality.element_mass_fg, sulfur_g * FG_PER_GRAM);
        assert_eq!(quality.total_mass_fg, proposed_g * FG_PER_GRAM);
        assert_eq!(step.tanks[&tank(4)].mass_fg(), product_g * FG_PER_GRAM);
        assert_eq!(
            step.tanks[&tank(1)].mass_fg() + step.tanks[&tank(2)].mass_fg(),
            held_g * FG_PER_GRAM
        );
        assert_eq!(step.physical.result.receipt.units.len(), 5);
        assert_eq!(step.physical.result.receipt.energy.residual_j, 0);
    }
}

#[test]
fn refused_blend_keeps_actual_off_spec_production_in_intermediate_tanks() {
    let result = run_campaign(&outage_schedule(), 15_000).unwrap();
    let accepted = &result.steps[1];
    let refused = &result.steps[2];
    assert!(!refused.blend.passed());
    assert_eq!(refused.before_blend, refused.after_blend);
    assert_eq!(refused.tanks[&tank(4)], accepted.tanks[&tank(4)]);
    assert_eq!(refused.tanks[&tank(4)].generation(), 2);
    assert_eq!(refused.physical.end, SimTimeNs(4 * HOUR_NS));
    assert!(refused.tanks[&tank(1)].mass_fg() > 0);
    assert!(refused.tanks[&tank(2)].mass_fg() > 0);
    // The already settled physical interval is retained even though blending
    // refuses. No product certificate or release coverage is manufactured.
    for stock in refused.tanks.values() {
        assert!(stock.coverage().is_none());
    }
    assert_eq!(result.final_tanks[&tank(4)].generation(), 3);
}

#[test]
fn corrective_quality_requires_a_real_draw_from_existing_clean_stock() {
    let mut no_draw = outage_schedule();
    no_draw[3].draw_clean_stock = false;
    let blocked = run_campaign(&no_draw, 15_000).unwrap();
    let corrected = run_campaign(&outage_schedule(), 15_000).unwrap();
    assert!(!blocked.steps[3].blend.passed());
    assert!(corrected.steps[3].blend.passed());
    assert_eq!(blocked.final_tanks[&tank(3)].mass_fg(), 1400 * FG_PER_GRAM);
    assert_eq!(corrected.final_tanks[&tank(3)].mass_fg(), 0);
    assert_eq!(blocked.final_tanks[&tank(4)].mass_fg(), 5683 * FG_PER_GRAM);
    assert_eq!(
        corrected.final_tanks[&tank(4)].mass_fg(),
        12781 * FG_PER_GRAM
    );
    let total = |campaign: &fixture::Campaign| {
        campaign
            .final_tanks
            .values()
            .map(|t| t.mass_fg())
            .sum::<u128>()
    };
    assert_eq!(total(&blocked), total(&corrected));
    assert_ne!(blocked.digest, corrected.digest);
}

#[test]
fn complete_campaign_closes_external_atoms_including_all_stocks_and_gas() {
    let result = run_campaign(&outage_schedule(), 15_000).unwrap();
    let mut oil = [0i128; 3];
    for stock in result.final_tanks.values() {
        if let Some(MaterialAmount::Attributed { bulk_umol, ash_ug }) =
            stock.inventory().rows().get(&OIL)
        {
            for (total, amount) in oil.iter_mut().zip(&bulk_umol[..3]) {
                *total += 1000 * i128::from(*amount);
            }
            assert_eq!(*ash_ug, 0);
        }
    }
    let gas = |component| {
        result
            .steps
            .iter()
            .map(|step| {
                step.physical
                    .result
                    .products
                    .iter()
                    .filter(|(p, _)| **p != port("SEPA", 0) && **p != port("SEPB", 0))
                    .map(|(_, stream)| species_nmol(stream, component))
                    .sum::<i128>()
            })
            .sum::<i128>()
    };
    // Eight oil charges plus one existing clean charge: 900 mol C. Hydrogen
    // adds five actual mol H2 across the four physical intervals; sulfur starts
    // as eight mol in oil and ends in stocks plus separated H2S.
    assert_eq!(oil[0], 900_000_000_000);
    assert_eq!(oil[1] + 2 * gas(H2) + 2 * gas(H2S), 1_810_000_000_000);
    assert_eq!(oil[2] + gas(H2S), 8_000_000_000);
    assert_eq!(2 * gas(N2), 800_000_000);
    assert_eq!(oil[2], 5_500_000_000);
    assert_eq!(gas(H2S), 2_500_000_000);
    assert_eq!(
        result
            .final_tanks
            .values()
            .map(|t| t.mass_fg())
            .sum::<u128>(),
        12781 * FG_PER_GRAM
    );
}

#[test]
fn nonuniform_intervals_accumulate_integrated_physics_once_with_exact_energy() {
    let result = run_campaign(&outage_schedule(), 15_000).unwrap();
    assert_eq!(
        result.steps[2].physical.end.0 - result.steps[2].physical.start.0,
        2 * HOUR_NS
    );
    assert_eq!(result.steps[3].physical.end, SimTimeNs(5 * HOUR_NS));
    // Four pairs of supplied oil charges, not five rate-scaled pairs.
    assert_eq!(
        result.totals.material.inflows.atoms_nmol[6],
        800_000_000_000
    );
    assert_eq!(
        result.totals.material.inflows,
        result.totals.material.outflows
    );
    assert_eq!(result.totals.energy.boundary_inlet_j, 7560);
    assert_eq!(result.totals.energy.boundary_outlet_j, -84_860);
    assert_eq!(result.totals.energy.heat_into_plant_j, -92_420);
    assert_eq!(result.totals.energy.shaft_work_by_plant_j, 0);
    assert_eq!(result.totals.energy.residual_j, 0);
    assert_eq!(result.totals.energy.cumulative_abs_residual_j, 0);
    assert_eq!(
        result
            .steps
            .iter()
            .map(|s| s.physical.result.receipt.utilities[0].used_j)
            .sum::<i128>(),
        6_769_300
    );
}

#[test]
fn receipts_repeat_and_limits_change_blending_without_changing_production() {
    let schedule = outage_schedule();
    let a = run_campaign(&schedule, 15_000).unwrap();
    let b = run_campaign(&schedule, 15_000).unwrap();
    assert_eq!(a.digest, b.digest);
    assert_eq!(a.sequence_digest, b.sequence_digest);
    assert_eq!(a.final_tanks, b.final_tanks);
    let strict = run_campaign(&schedule[..1], 10_000).unwrap();
    assert!(!strict.steps[0].blend.passed());
    assert_eq!(strict.final_tanks[&tank(4)].mass_fg(), 0);
    assert_eq!(
        strict.final_tanks[&tank(1)].mass_fg() + strict.final_tanks[&tank(2)].mass_fg(),
        2834 * FG_PER_GRAM
    );
    assert_eq!(
        strict.steps[0].physical.result.receipt.digest(),
        a.steps[0].physical.result.receipt.digest()
    );
    assert_ne!(strict.steps[0].digest, a.steps[0].digest);
}

#[test]
fn invalid_time_or_changed_pinned_operating_context_cannot_form_a_campaign() {
    assert!(run_campaign(&[], 15_000).is_err());
    assert!(run_campaign(&outage_schedule(), 1_000_001).is_err());
    let mut schedule = outage_schedule();
    schedule[1].end = schedule[0].end;
    assert!(
        run_campaign(&schedule, 15_000)
            .unwrap_err()
            .contains("InvalidInterval")
    );
    let mut schedule = outage_schedule();
    schedule[1].hydrogen = Case {
        a_first: false,
        ..schedule[1].hydrogen
    };
    assert!(
        run_campaign(&schedule, 15_000)
            .unwrap_err()
            .contains("ContextMismatch")
    );
}

#[allow(dead_code)]
#[path = "../examples/hydroprocessing_campaign.rs"]
mod fixture;

use fixture::{
    FULL_BUDGET, HOUR_NS, LIMITS, Meter, Supplies, WABTS_K, advance, advance_with_policy, id,
    oil_atoms, start,
};
use forl_flowsheet::hydroprocessing::{
    CampaignError, HydroprocessingCampaign, ProductLimits, TrialOutcome,
};
use forl_flowsheet::network::{SimDurationNs, SimTimeNs, Stop};
use forl_flowsheet::{AdvanceError, RunError};
use forl_unitops::hydrotreater::catalyst::CatalystError;

fn assert_checkpoint(a: &HydroprocessingCampaign, b: &HydroprocessingCampaign) {
    assert_eq!(a.sequence(), b.sequence());
    assert_eq!(a.catalyst(), b.catalyst());
}

#[test]
fn only_the_first_jointly_feasible_candidate_ages_the_lot_and_consumes_oil() {
    let mut c = start();
    let schedule = [600.0, 605.0, 605.0, 610.0, 610.0, 615.0, 615.0];
    for (index, expected) in schedule.into_iter().enumerate() {
        let mut meter = Meter(FULL_BUDGET);
        let opening = c.catalyst();
        let previous = c.sequence().digest();
        let step = advance(&mut c, Supplies::default(), &mut meter).unwrap();
        assert_eq!(step.wabt_k, expected);
        assert_eq!(step.opening, opening);
        assert_eq!(
            step.closing,
            opening.project(SimDurationNs(HOUR_NS), expected).unwrap()
        );
        assert_eq!(c.catalyst(), step.closing);
        assert!(step.closing.activity() < opening.activity());
        let transition = step.transition.as_ref().unwrap();
        assert_eq!(transition.previous(), previous);
        assert_eq!(transition.changes().len(), 1);
        assert_eq!(transition.changes()[0].unit, id("HDS"));
        assert_eq!(transition.after_kernels(), c.sequence().kernel_digest());
        assert_eq!(step.accepted.history_digest, c.sequence().digest());
        assert_eq!(meter.0, FULL_BUDGET - 6 * step.trials.len() as u64);
        let (winner, skipped) = step.trials.split_last().unwrap();
        assert_eq!(winner.wabt_k, expected);
        for (trial, &k) in skipped.iter().zip(&WABTS_K) {
            assert_eq!(trial.wabt_k, k);
            assert!(matches!(
                &trial.outcome,
                TrialOutcome::Quality {
                    sulfur_ok: false,
                    ..
                }
            ));
        }
        let TrialOutcome::Quality {
            sample,
            sulfur_ok: true,
            nitrogen_ok: true,
        } = &winner.outcome
        else {
            panic!("accepted trial must meet both oil limits")
        };
        // Independent mass reconstruction on the actual post-HDN composition.
        let [carbon, hydrogen, sulfur, nitrogen, ..] = oil_atoms(&step.accepted.result);
        let mass = i128::from(12 * carbon + hydrogen + 32 * sulfur + 14 * nitrogen);
        assert_eq!(sample.oil_fg, mass * 1_000_000_000);
        assert!(i128::from(32 * sulfur) * 1_000_000_000 <= i128::from(LIMITS.sulfur_ppbw) * mass);
        assert!(
            i128::from(14 * nitrogen) * 1_000_000_000 <= i128::from(LIMITS.nitrogen_ppbw) * mass
        );
        let hours = index as i64 + 1;
        assert_eq!(c.catalyst().on_stream(), SimDurationNs(hours * HOUR_NS));
        assert_eq!(c.sequence().end(), SimTimeNs(hours * HOUR_NS));
        assert_eq!(c.sequence().steps(), hours as u64);
        let totals = c.sequence().totals();
        assert_eq!(
            totals.material.inflows.atoms_nmol[6],
            i128::from(hours) * 100_000_000_000
        );
        assert_eq!(totals.material.inflows, totals.material.outflows);
        assert_eq!(totals.energy.cumulative_abs_residual_j, 0);
    }
    // Even the coolest candidate would cross the activity floor next hour.
    let prior = c.clone();
    let mut meter = Meter(FULL_BUDGET);
    let err = advance(&mut c, Supplies::default(), &mut meter).unwrap_err();
    let CampaignError::NoFeasible(trials) = err else {
        panic!("expected end of run")
    };
    assert_eq!(trials.len(), WABTS_K.len());
    assert!(
        trials
            .iter()
            .all(|t| t.outcome == TrialOutcome::Catalyst(CatalystError::ActivityLimit))
    );
    assert_eq!(meter.0, FULL_BUDGET);
    assert_checkpoint(&c, &prior);
}

#[test]
fn limited_hydrogen_gives_opposing_quality_failures_and_retry_matches_clean_replay() {
    let mut c = start();
    advance(&mut c, Supplies::default(), &mut Meter(FULL_BUDGET)).unwrap();
    let mut clean = c.clone();
    let scarce = Supplies {
        hydrogen_umol: 1_600_000,
        ..Supplies::default()
    };
    let mut meter = Meter(FULL_BUDGET);
    let error = advance(&mut c, scarce, &mut meter).unwrap_err();
    let CampaignError::NoFeasible(trials) = error else {
        panic!("expected conflicting limits")
    };
    assert_eq!(trials.len(), WABTS_K.len());
    assert!(trials.iter().any(|t| matches!(
        &t.outcome,
        TrialOutcome::Quality {
            sulfur_ok: false,
            nitrogen_ok: true,
            ..
        }
    )));
    assert!(trials.iter().any(|t| matches!(
        &t.outcome,
        TrialOutcome::Quality {
            sulfur_ok: true,
            nitrogen_ok: false,
            ..
        }
    )));
    assert_eq!(meter.0, 0);
    assert_checkpoint(&c, &clean);

    let retry = advance(&mut c, Supplies::default(), &mut Meter(FULL_BUDGET)).unwrap();
    let expected = advance(&mut clean, Supplies::default(), &mut Meter(FULL_BUDGET)).unwrap();
    assert_eq!(retry.trials, expected.trials);
    assert_eq!(
        retry.accepted.result.products,
        expected.accepted.result.products
    );
    assert_checkpoint(&c, &clean);
}

#[test]
fn downstream_stripper_capacity_and_mid_trial_budget_exhaustion_are_atomic() {
    let mut c = start();
    advance(&mut c, Supplies::default(), &mut Meter(FULL_BUDGET)).unwrap();
    let prior = c.clone();
    let wet = Supplies {
        wash_umol: 31_000_000,
        ..Supplies::default()
    };
    let error = advance(&mut c, wet, &mut Meter(FULL_BUDGET)).unwrap_err();
    let CampaignError::NoFeasible(trials) = error else {
        panic!("expected SWS overload")
    };
    assert_eq!(trials.len(), WABTS_K.len());
    for trial in trials {
        assert_eq!(
            trial.outcome,
            TrialOutcome::Capacity {
                unit: Some(id("SWS"))
            }
        );
    }
    assert_checkpoint(&c, &prior);
    // Enough for two rejected runs, then five of the six units of the winner.
    let mut meter = Meter(17);
    let error = advance(&mut c, Supplies::default(), &mut meter).unwrap_err();
    assert!(matches!(
        error,
        CampaignError::Advance(AdvanceError::Run(RunError::Stopped(Stop::Budget)))
    ));
    assert_eq!(meter.0, 0);
    assert_checkpoint(&c, &prior);
    let mut exact = Meter(18);
    let step = advance(&mut c, Supplies::default(), &mut exact).unwrap();
    assert_eq!(exact.0, 0);
    assert_eq!(step.accepted.start, SimTimeNs(HOUR_NS));
    assert_eq!(step.accepted.end, SimTimeNs(2 * HOUR_NS));
}

#[test]
fn a_single_part_per_billion_changes_acceptance_on_the_actual_product_mass() {
    let mut reference = start();
    let result = advance(&mut reference, Supplies::default(), &mut Meter(FULL_BUDGET)).unwrap();
    let [c, h, s, n, ..] = oil_atoms(&result.accepted.result);
    let mass = 12 * c + h + 32 * s + 14 * n;
    let ceiling = |atoms: i64| ((atoms * 1_000_000_000 + mass - 1) / mass) as u32;
    let exact = ProductLimits {
        sulfur_ppbw: ceiling(32 * s),
        nitrogen_ppbw: ceiling(14 * n),
    };
    let mut campaign = start();
    let before = campaign.clone();
    for tighter in [
        ProductLimits {
            sulfur_ppbw: exact.sulfur_ppbw - 1,
            ..exact
        },
        ProductLimits {
            nitrogen_ppbw: exact.nitrogen_ppbw - 1,
            ..exact
        },
    ] {
        let error = advance_with_policy(
            &mut campaign,
            Supplies::default(),
            &mut Meter(6),
            &[600.0],
            tighter,
        )
        .unwrap_err();
        assert!(matches!(error, CampaignError::NoFeasible(_)));
        assert_checkpoint(&campaign, &before);
    }
    let accepted = advance_with_policy(
        &mut campaign,
        Supplies::default(),
        &mut Meter(6),
        &[600.0],
        exact,
    )
    .unwrap();
    assert_eq!(
        accepted.accepted.result.products,
        result.accepted.result.products
    );
    assert_eq!(campaign.catalyst(), reference.catalyst());
}

#[test]
fn a_fixed_charge_cannot_shrink_to_a_nanosecond_or_change_its_mass_basis() {
    use fixture::train::{ExampleError, Settings, with_prepared};
    use forl_balance::plant_energy::PlantEnergyBudget;
    use forl_flowsheet::StepContext;
    use forl_flowsheet::network::AtomicWeights;

    let mut campaign = start();
    let before = campaign.clone();
    let mut meter = Meter(FULL_BUDGET);
    with_prepared(
        Settings::default(),
        |_, layout, weights, feeds, kernels, template| {
            let other = AtomicWeights::new(
                weights.revision(),
                &[
                    (1, 1_000_000),
                    (6, 12_000_000),
                    (7, 14_000_000),
                    (8, 16_000_000),
                    (16, 33_000_000),
                ],
            )
            .unwrap();
            let mut trial = |end, weights: &AtomicWeights| {
                campaign.advance(
                    SimTimeNs(end),
                    StepContext {
                        step: SimTimeNs(0),
                        layout,
                        weights,
                        feeds,
                        max_passes: 1,
                        meter: &mut meter,
                        energy_budget: PlantEnergyBudget {
                            max_abs_residual_j: 0,
                            max_cumulative_abs_residual_j: 0,
                        },
                    },
                    kernels,
                    template,
                    ExampleError::Hds,
                    ExampleError::refusal_code,
                    &WABTS_K,
                    LIMITS,
                )
            };
            assert!(matches!(
                trial(1, weights),
                Err(CampaignError::ChargePeriod {
                    expected: SimDurationNs(HOUR_NS),
                    actual: SimDurationNs(1)
                })
            ));
            assert!(matches!(
                trial(HOUR_NS, &other),
                Err(CampaignError::TemplateMismatch)
            ));
        },
    )
    .unwrap();
    assert_eq!(meter.0, FULL_BUDGET);
    assert_checkpoint(&campaign, &before);
}

#[test]
fn critical_wash_limits_reject_on_spec_product_and_do_not_age_the_lot() {
    let dry = Supplies {
        wash_umol: 15_000_000,
        ..Supplies::default()
    };
    let mut observed = fixture::start_with_wash(false);
    let soft = advance(&mut observed, dry, &mut Meter(FULL_BUDGET)).unwrap();
    let report = soft.wash.unwrap();
    assert!(report.after.exceeded && report.liquid_exceeded);
    assert_eq!(report.injected_water_nmol, 15_000_000_000);
    let mut controlled = fixture::start_with_wash(true);
    let mut pristine = controlled.clone();
    let error = advance_with_policy(&mut controlled, dry, &mut Meter(6), &[soft.wabt_k], LIMITS)
        .unwrap_err();
    let CampaignError::NoFeasible(trials) = error else {
        panic!("expected critical wash limit")
    };
    let TrialOutcome::CriticalWash(measured) = &trials[0].outcome else {
        panic!("the oil itself is on spec");
    };
    assert_eq!(measured.after, report.after);
    assert_eq!(measured.paired_nmol, report.paired_nmol);
    assert_checkpoint(&controlled, &pristine);
    let restored = advance(
        &mut controlled,
        Supplies::default(),
        &mut Meter(FULL_BUDGET),
    )
    .unwrap();
    let clean = advance(&mut pristine, Supplies::default(), &mut Meter(FULL_BUDGET)).unwrap();
    assert_eq!(restored.wash, clean.wash);
    assert_checkpoint(&controlled, &pristine);
    let wet = restored.wash.unwrap();
    assert!(wet.before.exceeded && !wet.after.exceeded && !wet.liquid_exceeded);
    assert_eq!(wet.water_nmol, 30_000_000_000);
    assert!(wet.captured_ammonia_nmol > report.captured_ammonia_nmol);
    assert!(wet.captured_hydrogen_sulfide_nmol > report.captured_hydrogen_sulfide_nmol);
    assert_eq!(
        oil_atoms(&restored.accepted.result),
        oil_atoms(&soft.accepted.result)
    );
}

#[test]
fn a_supply_retry_cannot_replace_a_critical_wash_window() {
    use fixture::train::{H2, H2S, NH3, Settings, WATER, with_prepared};
    use forl_flowsheet::hydroprocessing::CampaignSetupError;
    use forl_unitops::hydrotreater::effluent::{EffluentWindow, WindowLimit};
    use forl_unitops::sws::SwsSpecies;

    let diagnostic = with_prepared(Settings::default(), |_, layout, _, _, _, _| {
        EffluentWindow::new(
            layout,
            SwsSpecies {
                water: WATER,
                ammonia: NH3,
                hydrogen_sulfide: H2S,
            },
            [H2, H2S, NH3],
            WindowLimit {
                numerator: 2500,
                denominator: 1,
                critical: false,
            },
            None,
        )
        .unwrap()
    })
    .unwrap();
    let mut running = start();
    advance(&mut running, Supplies::default(), &mut Meter(FULL_BUDGET)).unwrap();
    for campaign in [fixture::start_with_wash(true), running] {
        assert!(matches!(
            campaign.with_effluent_window(id("WASH"), diagnostic.clone()),
            Err(CampaignSetupError::WashWindowAlreadyPinned)
        ));
    }
    assert!(matches!(
        start().with_effluent_window(id("HDN"), diagnostic),
        Err(CampaignSetupError::InvalidWashConnection)
    ));
}

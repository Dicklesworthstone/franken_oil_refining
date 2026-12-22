#[allow(dead_code)]
#[path = "../examples/hydroprocessing_supplies.rs"]
mod fixture;

use fixture::campaign::train::{H2, WATER, port, species_nmol};
use fixture::campaign::{HOUR_NS, Meter, Supplies, WABTS_K, advance, start_with_wash};
use fixture::{dispatch, menu, opening, valves};
use forl_flowsheet::hydroprocessing::supplies::SupplyError;
use forl_flowsheet::hydroprocessing::{CampaignError, HydroprocessingCampaign, TrialOutcome};
use forl_flowsheet::network::{FlowEnthalpyPort, SimDurationNs, SimTimeNs, Stop};
use forl_flowsheet::{AdvanceError, RunError};

// Three external splitters per draw, then six process units per temperature.
const REJECT_ONE: u64 = 3 + 6 * WABTS_K.len() as u64;
const WINNER: u64 = 3 + 6 * 2;
const SEARCH: u64 = 2 * REJECT_ONE + WINNER;

fn same_plant(a: &HydroprocessingCampaign, b: &HydroprocessingCampaign) {
    assert_eq!(a.sequence(), b.sequence());
    assert_eq!(a.catalyst(), b.catalyst());
}

#[test]
fn dry_bypass_cannot_supply_a_water_sample_or_block_the_next_real_draw() {
    use fixture::campaign::train::{Settings, with_prepared};
    use forl_flowsheet::hydroprocessing::StrippedWaterLimits;
    let limits = StrippedWaterLimits {
        ammonia_ppbw: 50_000,
        hydrogen_sulfide_ppbw: 25_000,
    };
    let mut plant = with_prepared(Settings::default(), |_, layout, _, _, _, _| {
        start_with_wash(false)
            .with_stripped_water_limits(port("SWS", 0), layout, limits)
            .unwrap()
    })
    .unwrap();
    let winner = menu()[2].clone();
    let mut dry = winner.clone();
    dry.shares[1] = [0, 1];
    dry.shares[2] = [0, 1];
    let mut meter = Meter(REJECT_ONE + WINNER);
    let result = dispatch(&mut plant, &opening(), &[dry, winner], &mut meter).unwrap();
    assert_eq!(meter.0, 0);
    assert_eq!(result.selected, 1);
    assert!(
        result.rejected[0]
            .iter()
            .all(|t| t.outcome == TrialOutcome::NoStrippedWater)
    );
    assert!(limits.accepts(&result.step.water.unwrap()));
    assert_eq!(plant.sequence().steps(), 1);
}

#[test]
fn only_the_jointly_feasible_draw_enters_the_hour_and_every_reserve_closes() {
    let mut plant = start_with_wash(true);
    let stock = opening();
    let mut meter = Meter(SEARCH);
    let result = dispatch(&mut plant, &stock, &menu(), &mut meter).unwrap();
    assert_eq!(meter.0, 0);
    assert_eq!(result.selected, 2);
    assert_eq!(result.rejected.len(), 2);
    assert!(result.rejected.iter().all(|row| row.len() == WABTS_K.len()));
    assert!(matches!(
        &result.rejected[0][0].outcome,
        TrialOutcome::Quality {
            sulfur_ok: false,
            ..
        }
    ));
    let TrialOutcome::CriticalWash(dry) = &result.rejected[1][1].outcome else {
        panic!("15 mol wash at 600 K must fail the critical window");
    };
    assert_eq!(dry.injected_water_nmol, 15_000_000_000);
    assert!(dry.after.exceeded && dry.liquid_exceeded);
    assert_eq!(result.step.wabt_k, 600.0);
    assert_eq!(result.step.trials.len(), 2);
    let report = result.step.wash.unwrap();
    assert_eq!(report.injected_water_nmol, 27_000_000_000);
    assert!(!report.after.exceeded && !report.liquid_exceeded);

    let reference = plant.sequence().reference();
    assert_eq!(result.deliveries.len(), 3);
    let expected = [
        (H2, 2_400_000_000_i128, 100_000_000_i128, 0, 0),
        (WATER, 27_000_000_000, 3_000_000_000, 0, 0),
        (WATER, 4_050_000_000, 450_000_000, 182_250, 20_250),
    ];
    for ((leg, valve), (species, sent, reserve, sent_j, reserve_j)) in result
        .deliveries
        .iter()
        .zip(valves(reference))
        .zip(expected)
    {
        assert_eq!(leg.inlet, valve.inlet);
        let source = &stock[&leg.inlet];
        assert_eq!(species_nmol(source, species), sent + reserve);
        assert_eq!(species_nmol(&leg.sent, species), sent);
        assert_eq!(species_nmol(&leg.reserve, species), reserve);
        assert_eq!(leg.sent.flow_enthalpy_on(reference).unwrap(), sent_j);
        assert_eq!(leg.reserve.flow_enthalpy_on(reference).unwrap(), reserve_j);
        assert_eq!(
            source.flow_enthalpy_on(reference).unwrap(),
            sent_j + reserve_j
        );
        assert_eq!(leg.audit.key().unit, valve.unit);
        assert_eq!(leg.audit.key().step, SimTimeNs(0));
        let mass_per_nmol = if species == H2 { 2_000_000 } else { 18_000_000 };
        assert_eq!(
            leg.audit.molecular().material.feed_mass_fg,
            (sent + reserve) * mass_per_nmol
        );
        let energy = leg.audit.energy();
        assert_eq!(energy.inlets.count, 1);
        assert_eq!(energy.outlets.count, 2);
        assert_eq!(energy.inlets.joules, i128::from(sent_j + reserve_j));
        assert_eq!(energy.inlets.joules, energy.outlets.joules);
        assert_eq!(energy.residual_j, 0);
        assert_eq!(leg.apportionment.len(), 2);
        assert_eq!(leg.apportionment[0].total, (sent + reserve) / 1000);
        assert_eq!(leg.apportionment[1].total, energy.inlets.joules);
    }
    assert_eq!(plant.sequence().steps(), 1);
    assert_eq!(plant.catalyst().on_stream(), SimDurationNs(HOUR_NS));
    let totals = plant.sequence().totals();
    assert_eq!(totals.material.inflows, totals.material.outflows);
    let atoms = &totals.material.inflows.atoms_nmol;
    assert_eq!(atoms[6], 100_000_000_000);
    assert_eq!(atoms[8], 31_050_000_000);
    assert_eq!(atoms[1], 200_000_000_000 + 2 * (atoms[8] + 2_400_000_000));
    assert_eq!(totals.energy.boundary_inlet_j, 182_250);
    assert_eq!(totals.energy.cumulative_abs_residual_j, 0);

    // Compare against a single fresh charge of exactly the admitted quantities.
    let mut direct = start_with_wash(true);
    let step = advance(
        &mut direct,
        Supplies {
            hydrogen_umol: 2_400_000,
            wash_umol: 27_000_000,
            steam_umol: 4_050_000,
        },
        &mut Meter(12),
    )
    .unwrap();
    assert_eq!(
        step.accepted.result.products,
        result.step.accepted.result.products
    );
    same_plant(&plant, &direct);
}

#[test]
fn scarce_hydrogen_alone_precludes_joint_oil_quality_even_with_diagnostic_wash() {
    let mut plant = start_with_wash(false);
    let prior = plant.clone();
    let mut meter = Meter(REJECT_ONE);
    let error = dispatch(&mut plant, &opening(), &menu()[..1], &mut meter).unwrap_err();
    let SupplyError::NoFeasible(rows) = error else {
        panic!("expected conflicting oil limits")
    };
    assert_eq!(rows.len(), 1);
    assert!(rows[0].iter().any(|trial| matches!(
        &trial.outcome,
        TrialOutcome::Quality {
            sulfur_ok: false,
            nitrogen_ok: true,
            ..
        }
    )));
    assert!(rows[0].iter().any(|trial| matches!(
        &trial.outcome,
        TrialOutcome::Quality {
            sulfur_ok: true,
            nitrogen_ok: false,
            ..
        }
    )));
    assert_eq!(meter.0, 0);
    same_plant(&plant, &prior);
}

#[test]
fn refusals_and_stops_leave_the_charge_replayable_without_refunding_work() {
    let mut plant = start_with_wash(true);
    let mut clean = plant.clone();
    let stock = opening();
    let choices = menu();
    let mut meter = Meter(2 * REJECT_ONE);
    let error = dispatch(&mut plant, &stock, &choices[..2], &mut meter).unwrap_err();
    let SupplyError::NoFeasible(rejected) = error else {
        panic!("expected exhausted draws")
    };
    assert_eq!(meter.0, 0);
    same_plant(&plant, &clean);

    let mut meter = Meter(2);
    let error = dispatch(&mut plant, &stock, &choices, &mut meter).unwrap_err();
    assert!(matches!(error, SupplyError::Stopped(Stop::Budget)));
    assert_eq!(meter.0, 0);
    same_plant(&plant, &clean);

    let mut meter = Meter(SEARCH - 1);
    let error = dispatch(&mut plant, &stock, &choices, &mut meter).unwrap_err();
    assert!(matches!(
        error,
        SupplyError::Campaign(CampaignError::Advance(AdvanceError::Run(
            RunError::Stopped(Stop::Budget)
        )))
    ));
    assert_eq!(meter.0, 0);
    same_plant(&plant, &clean);

    let retry = dispatch(&mut plant, &stock, &choices, &mut Meter(SEARCH)).unwrap();
    let replay = dispatch(&mut clean, &stock, &choices, &mut Meter(SEARCH)).unwrap();
    assert_eq!(retry.rejected, rejected);
    assert_eq!(retry.rejected, replay.rejected);
    assert_eq!(retry.step.trials, replay.step.trials);
    assert_eq!(
        retry.step.accepted.result.products,
        replay.step.accepted.result.products
    );
    for (a, b) in retry.deliveries.iter().zip(&replay.deliveries) {
        assert_eq!(a.sent, b.sent);
        assert_eq!(a.reserve, b.reserve);
        assert_eq!(a.audit.digest(), b.audit.digest());
        assert_eq!(a.apportionment, b.apportionment);
    }
    same_plant(&plant, &clean);
}

#[test]
fn a_negative_wash_enthalpy_remainder_follows_the_weighted_split() {
    let mut stock = opening();
    let water = stock.get_mut(&port("WASH", 1)).unwrap();
    water.enthalpy = water.enthalpy.add_heat(-101).unwrap();
    let mut plant = start_with_wash(true);
    let reference = plant.sequence().reference();
    let result = dispatch(&mut plant, &stock, &menu()[2..], &mut Meter(WINNER)).unwrap();
    let water = &result.deliveries[1];
    assert_eq!(water.sent.flow_enthalpy_on(reference).unwrap(), -91);
    assert_eq!(water.reserve.flow_enthalpy_on(reference).unwrap(), -10);
    assert_eq!(water.audit.energy().inlets.joules, -101);
    assert_eq!(water.audit.energy().residual_j, 0);
    assert_eq!(water.apportionment[1].remainder_units, 1);
    assert_eq!(
        plant.sequence().totals().energy.boundary_inlet_j,
        182_250 - 91
    );
}

#[test]
fn an_invalid_later_choice_cannot_partially_dispatch_an_earlier_winner() {
    let mut plant = start_with_wash(true);
    let prior = plant.clone();
    let mut choices = menu();
    choices.swap(0, 2);
    choices[2].shares[0] = [0, 0];
    let mut meter = Meter(SEARCH);
    let error = dispatch(&mut plant, &opening(), &choices, &mut meter).unwrap_err();
    assert!(matches!(error, SupplyError::InvalidMenu));
    assert_eq!(meter.0, SEARCH);
    same_plant(&plant, &prior);
}

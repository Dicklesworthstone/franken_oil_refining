#[allow(dead_code)]
#[path = "../examples/hydroprocessing_schedule.rs"]
mod fixture;

use fixture::supplies::campaign::train::{H2, WATER, port, species_nmol};
use fixture::supplies::campaign::{
    HOUR_NS, LIMITS, Meter, Supplies, advance_with_policy, start_with_wash,
};
use fixture::{dispatch, menus, opening, supplies};
use forl_flowsheet::hydroprocessing::schedule::ScheduleError;
use forl_flowsheet::hydroprocessing::supplies::SupplyError;
use forl_flowsheet::hydroprocessing::{CampaignError, HydroprocessingCampaign, TrialOutcome};
use forl_flowsheet::network::{FlowEnthalpyPort, SimDurationNs, SimTimeNs, Stop};
use forl_flowsheet::{AdvanceError, RunError};

// One option uses three audited supply splitters and six process evaluations.
const ATTEMPT: u64 = 3 + 6;

fn same_checkpoint(a: &HydroprocessingCampaign, b: &HydroprocessingCampaign) {
    assert_eq!(a.sequence(), b.sequence());
    assert_eq!(a.catalyst(), b.catalyst());
}

#[test]
fn a_feasible_first_hour_can_strand_the_second_and_backtracking_recovers_both() {
    let stock = opening();
    let mut plant = start_with_wash(false);
    let mut direct = plant.clone();
    let mut greedy = menus();
    greedy[0].truncate(1);
    let mut meter = Meter(2 * ATTEMPT);
    let failed = dispatch(&mut plant, &stock, &greedy, &mut meter).unwrap_err();
    // The 3.4 mol first draw leaves 1.6 mol H2. Hour two can still meet
    // sulfur but has insufficient hydrogen for the HDN bed.
    let ScheduleError::NoFeasible {
        attempts,
        longest_prefix,
        last_failure,
    } = failed
    else {
        panic!("expected a stranded second hour");
    };
    assert_eq!((attempts, longest_prefix, meter.0), (2, 1, 0));
    assert_eq!(last_failure.len(), 1);
    assert_eq!(last_failure[0].wabt_k, 605.0);
    assert!(matches!(
        &last_failure[0].outcome,
        TrialOutcome::Quality {
            sulfur_ok: true,
            nitrogen_ok: false,
            ..
        }
    ));
    same_checkpoint(&plant, &direct);

    let mut meter = Meter(4 * ATTEMPT);
    let plan = dispatch(&mut plant, &stock, &menus(), &mut meter).unwrap();
    assert_eq!((plan.attempts, plan.shifts.len(), meter.0), (4, 2, 0));
    assert_eq!(plan.shifts[0].selected, 1);
    assert_eq!(plan.shifts[1].selected, 0);
    for (shift, wabt_k) in plan.shifts.iter().zip([600.0, 605.0]) {
        let step = advance_with_policy(
            &mut direct,
            Supplies::default(),
            &mut Meter(6),
            &[wabt_k],
            LIMITS,
        )
        .unwrap();
        assert_eq!(shift.step.wabt_k, wabt_k);
        assert_eq!(shift.step.opening, step.opening);
        assert_eq!(shift.step.closing, step.closing);
        assert_eq!(
            shift.step.accepted.result.products,
            step.accepted.result.products
        );
        assert_eq!(
            shift.step.accepted.history_digest,
            step.accepted.history_digest
        );
    }
    same_checkpoint(&plant, &direct);
    assert_eq!(plant.sequence().steps(), 2);
    assert_eq!(plant.sequence().end(), SimTimeNs(2 * HOUR_NS));
    assert_eq!(plant.catalyst().on_stream(), SimDurationNs(2 * HOUR_NS));
}

#[test]
fn actual_reserves_carry_signed_joules_and_only_oil_is_recharged() {
    let mut stock = opening();
    let wash = stock.get_mut(&port("WASH", 1)).unwrap();
    wash.enthalpy = wash.enthalpy.add_heat(-101).unwrap();
    let mut plant = start_with_wash(false);
    let reference = plant.sequence().reference();
    let mut choices = menus();
    choices[0].remove(0);
    let plan = dispatch(&mut plant, &stock, &choices, &mut Meter(2 * ATTEMPT)).unwrap();
    let first = &plan.shifts[0].deliveries;
    let second = &plan.shifts[1].deliveries;
    assert_eq!((first.len(), second.len()), (3, 3));
    let expected = [
        (H2, 5_000_000_000_i128, 0, 0),
        (WATER, 60_000_000_000, -51, -50),
        (WATER, 9_000_000_000, 202_500, 202_500),
    ];
    for (((a, b), valve), (ix, nmol, first_j, second_j)) in first
        .iter()
        .zip(second)
        .zip(supplies::valves(reference))
        .zip(expected)
    {
        assert_eq!(a.inlet, valve.inlet);
        assert_eq!(b.inlet, valve.inlet);
        assert_eq!(a.audit.key().step, SimTimeNs(0));
        assert_eq!(b.audit.key().step, SimTimeNs(HOUR_NS));
        assert_eq!(species_nmol(&stock[&a.inlet], ix), nmol);
        assert_eq!(species_nmol(&a.sent, ix), nmol / 2);
        assert_eq!(species_nmol(&a.reserve, ix), nmol / 2);
        assert_eq!(a.reserve, b.sent);
        assert!(b.reserve.inventory.rows().is_empty());
        assert_eq!(a.sent.flow_enthalpy_on(reference).unwrap(), first_j);
        assert_eq!(b.sent.flow_enthalpy_on(reference).unwrap(), second_j);
        assert_eq!(b.reserve.flow_enthalpy_on(reference).unwrap(), 0);
        assert_eq!(
            a.audit.energy().inlets.joules,
            i128::from(first_j + second_j)
        );
        assert_eq!(b.audit.energy().inlets.joules, i128::from(second_j));
        assert_eq!(a.audit.energy().residual_j, 0);
        assert_eq!(b.audit.energy().residual_j, 0);
    }
    let totals = plant.sequence().totals();
    assert_eq!(totals.material.inflows, totals.material.outflows);
    let atoms = &totals.material.inflows.atoms_nmol;
    assert_eq!(atoms[6], 200_000_000_000);
    assert_eq!(atoms[16], 2_000_000_000);
    assert_eq!(atoms[7], 500_000_000);
    assert_eq!(atoms[8], 69_000_000_000);
    assert_eq!(
        atoms[1],
        400_000_000_000 + 2 * (69_000_000_000 + 5_000_000_000_i128)
    );
    assert_eq!(totals.energy.boundary_inlet_j, 405_000 - 101);
    assert_eq!(totals.energy.cumulative_abs_residual_j, 0);
}

#[test]
fn retrying_a_hotter_second_hour_uses_the_same_reserves_and_opening_activity() {
    let mut plant = start_with_wash(false);
    let mut choices = menus();
    choices[0].remove(0);
    let mut cooler = choices[1][0].clone();
    cooler.wabt_k = 600.0;
    choices[1].insert(0, cooler);
    let mut meter = Meter(3 * ATTEMPT);
    let plan = dispatch(&mut plant, &opening(), &choices, &mut meter).unwrap();
    assert_eq!((plan.attempts, plan.shifts[1].selected, meter.0), (3, 1, 0));
    let first = &plan.shifts[0];
    let second = &plan.shifts[1];
    assert_eq!(first.step.closing, second.step.opening);
    assert_eq!(second.step.wabt_k, 605.0);
    assert_eq!(
        plant.catalyst(),
        first
            .step
            .closing
            .project(SimDurationNs(HOUR_NS), 605.0)
            .unwrap()
    );
    for (a, b) in first.deliveries.iter().zip(&second.deliveries) {
        assert_eq!(a.reserve, b.sent);
    }
}

#[test]
fn exhaustion_in_a_later_split_or_the_last_unit_publishes_no_prefix() {
    let stock = opening();
    let mut plant = start_with_wash(false);
    let mut clean = plant.clone();
    let mut meter = Meter(ATTEMPT + 1);
    let error = dispatch(&mut plant, &stock, &menus(), &mut meter).unwrap_err();
    assert!(matches!(
        error,
        ScheduleError::Dispatch(SupplyError::Stopped(Stop::Budget))
    ));
    assert_eq!(meter.0, 0);
    same_checkpoint(&plant, &clean);

    let mut meter = Meter(4 * ATTEMPT - 1);
    let error = dispatch(&mut plant, &stock, &menus(), &mut meter).unwrap_err();
    assert!(matches!(
        error,
        ScheduleError::Dispatch(SupplyError::Campaign(CampaignError::Advance(
            AdvanceError::Run(RunError::Stopped(Stop::Budget))
        )))
    ));
    assert_eq!(meter.0, 0);
    same_checkpoint(&plant, &clean);
    let retry = dispatch(&mut plant, &stock, &menus(), &mut Meter(4 * ATTEMPT)).unwrap();
    let replay = dispatch(&mut clean, &stock, &menus(), &mut Meter(4 * ATTEMPT)).unwrap();
    assert_eq!(retry.attempts, replay.attempts);
    for (a, b) in retry.shifts.iter().zip(&replay.shifts) {
        assert_eq!(a.selected, b.selected);
        for (left, right) in a.deliveries.iter().zip(&b.deliveries) {
            assert_eq!(left.audit.digest(), right.audit.digest());
        }
    }
    same_checkpoint(&plant, &clean);
}

#[test]
fn invalid_later_menus_are_rejected_before_spending_the_first_hour() {
    let mut plant = start_with_wash(false);
    let opening_plant = plant.clone();
    let mut meter = Meter(4 * ATTEMPT);
    let mut choices = menus();
    choices[1][0].draw.shares[1] = [0, 0];
    let error = dispatch(&mut plant, &opening(), &choices, &mut meter).unwrap_err();
    assert!(matches!(error, ScheduleError::InvalidMenu));
    assert_eq!(meter.0, 4 * ATTEMPT);
    same_checkpoint(&plant, &opening_plant);
}

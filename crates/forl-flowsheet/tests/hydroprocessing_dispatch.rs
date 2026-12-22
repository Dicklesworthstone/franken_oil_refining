#[allow(dead_code)]
#[path = "../examples/hydroprocessing_dispatch.rs"]
mod fixture;

use fixture::train::{
    H2S, Meter, N2, NH3, O2, SO2, SULFUR, WATER, emissions, id, port, species_nmol,
};
use fixture::{HOUR_NS, STACK_LIMITS, WABTS_K, WATER_LIMITS, dispatch, menu, start};
use forl_emissions::{EmissionWindow, Pollutant, SourceClass};
use forl_flowsheet::hydroprocessing::supplies::SupplyError;
use forl_flowsheet::hydroprocessing::{StackLimits, StrippedWaterLimits, TrialOutcome};
use forl_flowsheet::network::{SimDurationNs, SimTimeNs};

const FULL_DRAW: u64 = 2 + 11 * WABTS_K.len() as u64;

#[test]
fn no_steam_and_no_air_refuse_the_hour_without_consuming_the_catalyst_or_charge() {
    let mut plant = start(WATER_LIMITS, STACK_LIMITS);
    let mut clean = plant.clone();
    let mut meter = Meter(2 * FULL_DRAW);
    let error = dispatch(&mut plant, &menu()[..2], &WABTS_K, &mut meter).unwrap_err();
    let SupplyError::NoFeasible(rows) = error else {
        panic!("expected outlet refusals")
    };
    assert_eq!(rows.len(), 2);
    assert_eq!(meter.0, 0);
    assert_eq!(plant.catalyst(), clean.catalyst());
    assert_eq!(plant.sequence(), clean.sequence());
    assert_eq!(rows[0].len(), WABTS_K.len());
    assert_eq!(rows[1].len(), WABTS_K.len());
    for (cold, starved) in rows[0].iter().zip(&rows[1]) {
        let TrialOutcome::StrippedWater(water) = &cold.outcome else {
            panic!("without steam the wash contaminants stay in stripped water");
        };
        assert!(!WATER_LIMITS.accepts(water));
        assert!(water.ammonia_fg * 1_000_000_000 > water.solution_fg * 50_000);
        assert!(water.hydrogen_sulfide_fg * 1_000_000_000 > water.solution_fg * 25_000);
        let TrialOutcome::Stack(stack) = &starved.outcome else {
            panic!("without oxygen the overhead reaches the stack unoxidized");
        };
        assert!(!STACK_LIMITS.accepts(stack));
        assert!(stack.ammonia_fg > STACK_LIMITS.ammonia_fg);
        assert!(stack.hydrogen_sulfide_fg > STACK_LIMITS.hydrogen_sulfide_fg);
        assert_eq!(stack.sulfur_dioxide_fg, 0);
    }
    let mut meter = Meter(2 * FULL_DRAW + 2 + 2 * 11);
    let retry = dispatch(&mut plant, &menu(), &WABTS_K, &mut meter).unwrap();
    assert_eq!(retry.selected, 2);
    assert_eq!(retry.rejected, rows);
    assert_eq!(meter.0, 0);
    let direct = dispatch(&mut clean, &menu()[2..], &WABTS_K, &mut Meter(FULL_DRAW)).unwrap();
    assert_eq!(plant.sequence(), clean.sequence());
    assert_eq!(plant.catalyst(), clean.catalyst());
    assert_eq!(
        retry.step.accepted.result.products,
        direct.step.accepted.result.products
    );
    assert_eq!(retry.step.stack, direct.step.stack);
    assert_eq!(retry.step.water, direct.step.water);
}

#[test]
fn only_accepted_exhaust_accumulates_across_two_distinct_catalyst_states() {
    let mut plant = start(WATER_LIMITS, STACK_LIMITS);
    let mut observations = Vec::new();
    let (mut so2, mut h2s) = (0, 0);
    for expected in [600.0, 605.0] {
        let run = dispatch(&mut plant, &menu(), &WABTS_K, &mut Meter(3 * FULL_DRAW)).unwrap();
        assert_eq!(run.selected, 2);
        assert_eq!(run.step.wabt_k, expected);
        let accepted = &run.step.accepted;
        let r = &accepted.result;
        assert_eq!(r.receipt.units.len(), 11);
        assert_eq!(r.receipt.energy.residual_j, 0);
        assert!(run.step.wash.unwrap().before.exceeded);
        let steam = &run.deliveries[0];
        assert_eq!(species_nmol(&steam.sent, WATER), 4_500_000_000);
        let air = &run.deliveries[1];
        assert_eq!(air.inlet, port("AIR", 1));
        assert_eq!(species_nmol(&air.sent, O2), 750_000_000);
        assert_eq!(species_nmol(&air.reserve, O2), 750_000_000);
        // Odd whole-µmol nitrogen charge. The first outlet wins the tie.
        assert_eq!(species_nmol(&air.sent, N2), 2_821_429_000);
        assert_eq!(species_nmol(&air.reserve, N2), 2_821_428_000);
        let water = run.step.water.unwrap();
        let liquid = &r.products[&port("SWS", 0)];
        assert_eq!(water.ammonia_fg, species_nmol(liquid, NH3) * 17_000_000);
        assert_eq!(
            water.hydrogen_sulfide_fg,
            species_nmol(liquid, H2S) * 34_000_000
        );
        assert_eq!(
            water.solution_fg,
            species_nmol(liquid, WATER) * 18_000_000 + water.ammonia_fg + water.hydrogen_sulfide_fg
        );
        assert!(WATER_LIMITS.accepts(&water));
        let stack = run.step.stack.unwrap();
        assert!(STACK_LIMITS.accepts(&stack));
        let gas = &r.products[&port("INCINERATOR", 0)];
        assert_eq!(stack.ammonia_fg, species_nmol(gas, NH3) * 17_000_000);
        assert_eq!(
            stack.hydrogen_sulfide_fg,
            species_nmol(gas, H2S) * 34_000_000
        );
        assert_eq!(stack.sulfur_dioxide_fg, species_nmol(gas, SO2) * 64_000_000);
        let exhaust = emissions(r).unwrap();
        assert_eq!(exhaust.at(), accepted.start);
        assert_eq!(exhaust.sources().len(), 1);
        let source = exhaust.sources().keys().next().unwrap();
        assert_eq!(source.unit, id("INCINERATOR"));
        assert_eq!(source.class, SourceClass::SruTailGas);
        let recovered = species_nmol(&r.products[&port("CLAUS", 1)], SULFUR);
        assert!(recovered > 0);
        assert_eq!(
            species_nmol(&r.units[&id("SWS")].outlets[1], H2S),
            recovered + exhaust.total().elements().atoms_nmol[16]
        );
        observations.push(exhaust);
        so2 += stack.sulfur_dioxide_fg;
        h2s += stack.hydrogen_sulfide_fg;
    }
    let sequence = plant.sequence();
    assert_eq!(sequence.steps(), 2);
    assert_eq!(plant.catalyst().on_stream(), SimDurationNs(2 * HOUR_NS));
    assert_eq!(
        sequence.totals().material.inflows,
        sequence.totals().material.outflows
    );
    assert_eq!(sequence.totals().energy.cumulative_abs_residual_j, 0);
    let window = EmissionWindow::integrate(SimTimeNs(0), sequence.end(), &observations).unwrap();
    assert_eq!(window.steps(), 2);
    assert_eq!(
        window.total().pollutant(Pollutant::So2).unwrap().mass_fg(),
        so2
    );
    assert_eq!(
        window.total().pollutant(Pollutant::H2s).unwrap().mass_fg(),
        h2s
    );
}

#[test]
fn nominal_service_cannot_hide_a_single_femtogram_or_ppbw_overrun() {
    let mut reference = start(WATER_LIMITS, STACK_LIMITS);
    let selected = |plant: &mut _| dispatch(plant, &menu()[2..], &[600.0], &mut Meter(13));
    let step = selected(&mut reference).unwrap().step;
    let stack = step.stack.unwrap();
    let water = step.water.unwrap();
    let exact_air = StackLimits {
        sulfur_dioxide_fg: stack.sulfur_dioxide_fg,
        ..STACK_LIMITS
    };
    let ammonia_ppbw = u32::try_from(
        (water.ammonia_fg * 1_000_000_000 + water.solution_fg - 1) / water.solution_fg,
    )
    .unwrap();
    let exact_water = StrippedWaterLimits {
        ammonia_ppbw,
        ..WATER_LIMITS
    };
    let mut exact = start(exact_water, exact_air);
    let at_limit = selected(&mut exact).unwrap();
    assert_eq!(
        at_limit.step.accepted.result.products,
        step.accepted.result.products
    );
    assert_ne!(exact.sequence().digest(), reference.sequence().digest());
    for (water_limit, air_limit, expected) in [
        (
            StrippedWaterLimits {
                ammonia_ppbw: ammonia_ppbw - 1,
                ..exact_water
            },
            exact_air,
            TrialOutcome::StrippedWater(water),
        ),
        (
            exact_water,
            StackLimits {
                sulfur_dioxide_fg: stack.sulfur_dioxide_fg - 1,
                ..exact_air
            },
            TrialOutcome::Stack(stack),
        ),
    ] {
        let mut plant = start(water_limit, air_limit);
        let before = plant.clone();
        let SupplyError::NoFeasible(rows) = selected(&mut plant).unwrap_err() else {
            panic!("expected one rejected draw");
        };
        assert_eq!(rows[0][0].outcome, expected);
        assert_eq!(plant.sequence(), before.sequence());
        assert_eq!(plant.catalyst(), before.catalyst());
    }
}

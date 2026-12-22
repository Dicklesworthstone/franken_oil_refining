#[allow(dead_code)]
#[path = "../examples/hydroprocessing_campaign.rs"]
mod fixture;

use fixture::train::{H2S, NH3, OIL, Settings, WATER, port, species_nmol, with_prepared};
use fixture::{
    FULL_BUDGET, HOUR_NS, LIMITS, Meter, Supplies, WABTS_K, advance, advance_with_policy,
    start_with_wash,
};
use forl_flowsheet::hydroprocessing::{
    CampaignError, CampaignSetupError, CampaignStep, HydroprocessingCampaign, OutletError,
    StrippedWaterLimits, TrialOutcome,
};
use forl_flowsheet::network::{MaterialAmount, SimDurationNs, SimTimeNs, StreamInventory};

const WATER_LIMITS: StrippedWaterLimits = StrippedWaterLimits {
    ammonia_ppbw: 50_000,
    hydrogen_sulfide_ppbw: 25_000,
};

fn controlled(limits: StrippedWaterLimits) -> HydroprocessingCampaign {
    with_prepared(Settings::default(), |_, layout, _, _, _, _| {
        start_with_wash(true)
            .with_stripped_water_limits(port("SWS", 0), layout, limits)
            .unwrap()
    })
    .unwrap()
}

// Use independent molecular masses on the fixture's integral atomic weights.
// The denominator is all liquid solution, including both contaminants. Steam
// leaves with the overhead and must never dilute this measurement.
fn masses(step: &CampaignStep) -> (i128, i128, i128) {
    let liquid = &step.accepted.result.products[&port("SWS", 0)];
    let ammonia = species_nmol(liquid, NH3) * 17_000_000;
    let sulfide = species_nmol(liquid, H2S) * 34_000_000;
    let water = species_nmol(liquid, WATER) * 18_000_000;
    assert_eq!(water, 30_000_000_000_i128 * 18_000_000);
    (ammonia, sulfide, water + ammonia + sulfide)
}

fn ppbw(mass_fg: i128, solution_fg: i128) -> u32 {
    u32::try_from((mass_fg * 1_000_000_000 + solution_fg - 1) / solution_fg).unwrap()
}

fn reference(wabt_k: f64, steam_umol: i64) -> CampaignStep {
    let mut plant = start_with_wash(true);
    let supplies = Supplies {
        steam_umol,
        ..Supplies::default()
    };
    advance_with_policy(&mut plant, supplies, &mut Meter(6), &[wabt_k], LIMITS).unwrap()
}

#[test]
fn inadequate_steam_rejects_on_spec_oil_then_a_full_steam_retry_replays_cleanly() {
    let mut plant = controlled(WATER_LIMITS);
    let mut clean = plant.clone();
    for steam_umol in [0, 2_250_000] {
        let baseline = reference(600.0, steam_umol);
        assert!(baseline.water.is_none());
        let wash = baseline.wash.unwrap();
        assert!(!wash.after.exceeded && !wash.liquid_exceeded);
        let mut meter = Meter(FULL_BUDGET);
        let supplies = Supplies {
            steam_umol,
            ..Supplies::default()
        };
        let error = advance(&mut plant, supplies, &mut meter).unwrap_err();
        let CampaignError::NoFeasible(trials) = error else {
            panic!("expected water rejection")
        };
        assert_eq!(trials.len(), WABTS_K.len());
        let trial = trials.iter().find(|t| t.wabt_k == 600.0).unwrap();
        let TrialOutcome::StrippedWater(sample) = &trial.outcome else {
            panic!("oil and wash both passed at 600 K");
        };
        assert_eq!(
            (
                sample.ammonia_fg,
                sample.hydrogen_sulfide_fg,
                sample.solution_fg
            ),
            masses(&baseline)
        );
        assert!(ppbw(sample.ammonia_fg, sample.solution_fg) > WATER_LIMITS.ammonia_ppbw);
        assert!(
            ppbw(sample.hydrogen_sulfide_fg, sample.solution_fg)
                > WATER_LIMITS.hydrogen_sulfide_ppbw
        );
        assert!(!WATER_LIMITS.accepts(sample));
        assert_eq!(meter.0, 0);
        assert_eq!(plant.sequence(), clean.sequence());
        assert_eq!(plant.catalyst(), clean.catalyst());
    }
    let mut meter = Meter(12);
    let retry = advance(&mut plant, Supplies::default(), &mut meter).unwrap();
    let fresh = advance(&mut clean, Supplies::default(), &mut Meter(12)).unwrap();
    assert_eq!(retry.wabt_k, 600.0);
    assert_eq!(meter.0, 0);
    let sample = retry.water.unwrap();
    assert_eq!(
        (
            sample.ammonia_fg,
            sample.hydrogen_sulfide_fg,
            sample.solution_fg
        ),
        masses(&retry)
    );
    assert!(WATER_LIMITS.accepts(&sample));
    assert_eq!(
        retry.accepted.result.products,
        fresh.accepted.result.products
    );
    assert_eq!(plant.sequence(), clean.sequence());
    assert_eq!(plant.catalyst(), clean.catalyst());
    assert_eq!(plant.sequence().steps(), 1);
    assert_eq!(plant.sequence().end(), SimTimeNs(HOUR_NS));
    assert_eq!(plant.catalyst().on_stream(), SimDurationNs(HOUR_NS));
}

#[test]
fn each_contaminant_is_decisive_at_a_single_ppbw_of_actual_solution_mass() {
    let supplies = Supplies::default();
    let baseline = reference(600.0, supplies.steam_umol);
    let (ammonia, sulfide, solution) = masses(&baseline);
    let exact = StrippedWaterLimits {
        ammonia_ppbw: ppbw(ammonia, solution),
        hydrogen_sulfide_ppbw: ppbw(sulfide, solution),
    };
    assert!(exact.ammonia_ppbw > 0 && exact.hydrogen_sulfide_ppbw > 0);
    for tighter in [
        StrippedWaterLimits {
            ammonia_ppbw: exact.ammonia_ppbw - 1,
            ..exact
        },
        StrippedWaterLimits {
            hydrogen_sulfide_ppbw: exact.hydrogen_sulfide_ppbw - 1,
            ..exact
        },
    ] {
        let mut plant = controlled(tighter);
        let error =
            advance_with_policy(&mut plant, supplies, &mut Meter(6), &[600.0], LIMITS).unwrap_err();
        let CampaignError::NoFeasible(trials) = error else {
            panic!("expected tighter limit")
        };
        let TrialOutcome::StrippedWater(sample) = &trials[0].outcome else {
            panic!("expected measured stripped water");
        };
        assert!(exact.accepts(sample));
        assert!(!tighter.accepts(sample));
        assert_eq!(plant.sequence().steps(), 0);
    }
    let accepted = advance_with_policy(
        &mut controlled(exact),
        supplies,
        &mut Meter(6),
        &[600.0],
        LIMITS,
    )
    .unwrap();
    assert!(exact.accepts(&accepted.water.unwrap()));
    assert_eq!(
        accepted.accepted.result.products,
        baseline.accepted.result.products
    );
}

#[test]
fn a_higher_hds_severity_can_reduce_ammonia_load_and_rescue_the_same_hour() {
    // Spending more H2 on sulfur leaves less partial pressure for HDN. Here
    // the next WABT still meets both oil limits and sends less NH3 to SWS.
    let supplies = Supplies::default();
    let (ammonia, _, solution) = masses(&reference(605.0, supplies.steam_umol));
    let limits = StrippedWaterLimits {
        ammonia_ppbw: ppbw(ammonia, solution),
        ..WATER_LIMITS
    };
    let mut plant = controlled(limits);
    let mut meter = Meter(12);
    let step =
        advance_with_policy(&mut plant, supplies, &mut meter, &[600.0, 605.0], LIMITS).unwrap();
    assert_eq!(step.wabt_k, 605.0);
    let TrialOutcome::StrippedWater(rejected) = &step.trials[0].outcome else {
        panic!("expected ammonia to constrain the first candidate");
    };
    assert!(ppbw(rejected.ammonia_fg, rejected.solution_fg) > limits.ammonia_ppbw);
    assert!(limits.accepts(&step.water.unwrap()));
    assert_eq!(meter.0, 0);
    assert_eq!(plant.sequence().steps(), 1);
    assert_eq!(plant.catalyst().on_stream(), SimDurationNs(HOUR_NS));
}

#[test]
fn signed_grains_contribute_their_actual_mass_and_oil_cannot_dilute_the_sample() {
    with_prepared(Settings::default(), |_, layout, weights, feeds, _, _| {
        let species = |umol, carry_nmol| MaterialAmount::Species { umol, carry_nmol };
        let liquid = StreamInventory::new(
            layout,
            [
                (WATER, species(1_000_000, 0)),
                (NH3, species(1, -1)),
                (H2S, species(0, 501)),
            ],
            [],
        )
        .unwrap();
        let sample = WATER_LIMITS.measure(layout, weights, &liquid).unwrap();
        assert_eq!(sample.ammonia_fg, 999 * 17_000_000);
        assert_eq!(sample.hydrogen_sulfide_fg, 501 * 34_000_000);
        assert_eq!(
            sample.solution_fg,
            1_000_000_000_i128 * 18_000_000 + sample.ammonia_fg + sample.hydrogen_sulfide_fg
        );
        let oil = feeds[&port("HDS", 0)].inventory.clone();
        let mixed = StreamInventory::mix(layout, &[liquid, oil]).unwrap();
        assert_eq!(
            WATER_LIMITS.measure(layout, weights, &mixed),
            Err(OutletError::UnsupportedComponent(OIL))
        );
        let dry = StreamInventory::new(layout, [(NH3, species(1, 0))], []).unwrap();
        assert_eq!(
            WATER_LIMITS.measure(layout, weights, &dry),
            Err(OutletError::MissingWater)
        );
    })
    .unwrap();
}

#[test]
fn invalid_limits_internal_ports_and_policy_replacement_are_refused() {
    with_prepared(Settings::default(), |_, layout, _, _, _, _| {
        let pin = |plant: HydroprocessingCampaign, outlet, limits| {
            plant.with_stripped_water_limits(outlet, layout, limits)
        };
        let invalid = StrippedWaterLimits {
            ammonia_ppbw: 1_000_000_001,
            ..WATER_LIMITS
        };
        assert!(matches!(
            pin(start_with_wash(true), port("SWS", 0), invalid),
            Err(CampaignSetupError::Outlet(OutletError::InvalidLimit))
        ));
        for outlet in [port("FLASH", 0), port("SEP", 0), port("SWS", 1)] {
            assert!(matches!(
                pin(start_with_wash(true), outlet, WATER_LIMITS),
                Err(CampaignSetupError::InvalidOutlet)
            ));
        }
        let loose = StrippedWaterLimits {
            ammonia_ppbw: 1_000_000,
            hydrogen_sulfide_ppbw: 1_000_000,
        };
        assert!(matches!(
            pin(controlled(WATER_LIMITS), port("SWS", 0), loose),
            Err(CampaignSetupError::InvalidOutlet)
        ));
        let mut running = start_with_wash(true);
        advance(&mut running, Supplies::default(), &mut Meter(12)).unwrap();
        assert!(matches!(
            pin(running, port("SWS", 0), WATER_LIMITS),
            Err(CampaignSetupError::InvalidOutlet)
        ));
    })
    .unwrap();
}

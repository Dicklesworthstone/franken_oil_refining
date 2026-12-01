use forl_balance::energy::EnergyCard;
use forl_stream::energy::{EnthalpyReferenceId, FlowEnthalpyPort};
use forl_thermo_bridge::{FormationEnthalpy, ResidualEnthalpy, SensibleEnthalpy, TotalEnthalpy};
use forl_types::{Digest32, UnitCardId, UnitCardRef};
use forl_unitops::heater::{
    Efficiency, ExchangerCard, FurnaceCard, HeaterError, PreheatStage, SensibleFlow, run_preheat,
};

fn reference(tag: &[u8]) -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("preheat-fixture", tag))
}

fn energy(r: EnthalpyReferenceId) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:preheat:l1:test@0.1.0").unwrap(),
            digest: Digest32::of("preheat-fixture", b"card"),
        },
        r,
        0,
    )
    .unwrap()
}

fn h(r: EnthalpyReferenceId, value: i64) -> TotalEnthalpy {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(r, 0),
        SensibleEnthalpy::on_reference(r, value),
        ResidualEnthalpy::on_reference(r, 0),
        r,
    )
    .unwrap()
}

fn flow(r: EnthalpyReferenceId, t: f64) -> SensibleFlow {
    SensibleFlow::new(r, t, 1000.0, h(r, ((t - 300.0) * 1000.0) as i64)).unwrap()
}

fn exchanger() -> ExchangerCard {
    ExchangerCard::new(10.0, 100.0, 200.0, 650.0).unwrap()
}

#[test]
fn equal_capacities_have_exact_ntu_limit_and_fouling_increases_fuel() {
    let r = reference(b"one");
    let cold = flow(r, 300.0);
    let hot = flow(r, 500.0);
    let clean = exchanger().run(&energy(r), cold, hot, 0.0, 1).unwrap();
    assert_eq!(clean.effectiveness, 0.5);
    assert_eq!(clean.heat_to_cold_j, 100_000);
    assert_eq!(clean.cold_outlet.temperature_k(), 400.0);
    assert_eq!(clean.hot_outlet.temperature_k(), 400.0);
    assert_eq!(clean.energy.residual_j, 0);
    let dirty = exchanger().run(&energy(r), cold, hot, 0.01, 1).unwrap();
    assert_eq!(dirty.ua_w_per_k, 500.0);
    assert_eq!(dirty.heat_to_cold_j, 66_666);
    assert_eq!(dirty.energy.residual_j, 0);
    let furnace = FurnaceCard::new(Efficiency::new(4, 5).unwrap(), 300_000, 650.0).unwrap();
    let target = h(r, 300_000);
    let before = furnace
        .run(&energy(r), clean.cold_outlet, target, 600.0, 1)
        .unwrap();
    let after = furnace
        .run(&energy(r), dirty.cold_outlet, target, 600.0, 1)
        .unwrap();
    assert_eq!(after.absorbed_heat_j - before.absorbed_heat_j, 33_334);
    assert!(after.fuel_heat_j > before.fuel_heat_j);
}

#[test]
fn network_order_updates_cit_and_conserves_the_returning_hot_streams() {
    let r = reference(b"one");
    let stages = [
        PreheatStage {
            card: exchanger(),
            hot_inlet: flow(r, 500.0),
            fouling_resistance_m2_k_per_w: 0.0,
        },
        PreheatStage {
            card: exchanger(),
            hot_inlet: flow(r, 600.0),
            fouling_resistance_m2_k_per_w: 0.0,
        },
    ];
    let train = run_preheat(&energy(r), flow(r, 300.0), &stages, 1).unwrap();
    assert_eq!(train.crude_outlet.temperature_k(), 500.0);
    assert_eq!(train.stages[0].hot_outlet.temperature_k(), 400.0);
    assert_eq!(train.stages[1].hot_outlet.temperature_k(), 500.0);
    assert_eq!(train.recovered_heat_j, 200_000);
    assert_eq!(train.energy.residual_j, 0);
    assert_eq!(train.energy.inlets.count, 3);
    assert_eq!(train.energy.outlets.count, 3);
    let reverse = run_preheat(&energy(r), flow(r, 300.0), &[stages[1], stages[0]], 1).unwrap();
    assert_eq!(reverse.crude_outlet.temperature_k(), 475.0);
}

#[test]
fn unequal_capacities_match_countercurrent_ntu_and_keep_fractional_joules_outside_ledger() {
    let r = reference(b"one");
    let cold = SensibleFlow::new(r, 300.0, 1000.0, h(r, 0)).unwrap();
    let hot = SensibleFlow::new(r, 500.0, 2000.0, h(r, 400_000)).unwrap();
    let run = exchanger().run(&energy(r), cold, hot, 0.0, 1).unwrap();
    // NTU=1, Cr=.5. Independent exp(-.5) known to 16 significant figures.
    let attenuation = 0.6065306597126334;
    let expected = (1.0 - attenuation) / (1.0 - 0.5 * attenuation);
    assert!((run.effectiveness - expected).abs() < 1e-14);
    assert!((run.predicted_heat_to_cold_j - expected * 200_000.0).abs() < 1e-8);
    assert_eq!(run.heat_to_cold_j, 112_946);
    assert_eq!(
        run.cold_outlet.flow_enthalpy_on(r).unwrap(),
        run.heat_to_cold_j
    );
    assert_eq!(
        run.hot_outlet.flow_enthalpy_on(r).unwrap(),
        400_000 - run.heat_to_cold_j
    );
    assert_eq!(run.energy.residual_j, 0);
}

#[test]
fn empty_channels_reverse_heat_and_invalid_resistance_are_explicit() {
    let r = reference(b"one");
    let empty = SensibleFlow::new(r, 300.0, 0.0, h(r, 0)).unwrap();
    let hot = flow(r, 500.0);
    let idle = exchanger().run(&energy(r), empty, hot, 0.0, 1).unwrap();
    assert!(idle.no_flow);
    assert_eq!(idle.heat_to_cold_j, 0);
    assert_eq!(idle.cold_outlet.temperature_k(), 300.0);
    assert_eq!(idle.hot_outlet.temperature_k(), 500.0);
    let reversed = exchanger()
        .run(&energy(r), hot, flow(r, 300.0), 0.0, 1)
        .unwrap();
    assert_eq!(reversed.heat_to_cold_j, -100_000);
    assert_eq!(reversed.energy.residual_j, 0);
    for resistance in [-0.01, f64::NAN, f64::INFINITY] {
        assert_eq!(
            exchanger()
                .run(&energy(r), empty, hot, resistance, 1)
                .unwrap_err(),
            HeaterError::InvalidFoulingResistance
        );
    }
    assert_eq!(
        exchanger()
            .run(&energy(r), empty, flow(reference(b"other"), 500.0), 0.0, 1)
            .unwrap_err()
            .refusal_code(),
        Some(924)
    );
}

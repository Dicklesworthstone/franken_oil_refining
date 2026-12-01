use forl_balance::energy::EnergyCard;
use forl_stream::energy::{EnthalpyReferenceId, FlowEnthalpyPort};
use forl_thermo_bridge::{FormationEnthalpy, ResidualEnthalpy, SensibleEnthalpy, TotalEnthalpy};
use forl_types::{Digest32, UnitCardId, UnitCardRef};
use forl_unitops::heater::{Efficiency, FurnaceCard, HeaterError, RecoveryCard, SensibleFlow};

fn reference(tag: &[u8]) -> EnthalpyReferenceId {
    EnthalpyReferenceId(Digest32::of("heater-fixture", tag))
}

fn energy(r: EnthalpyReferenceId) -> EnergyCard {
    EnergyCard::new(
        UnitCardRef {
            id: UnitCardId::parse("card:heater:l1:test@0.1.0").unwrap(),
            digest: Digest32::of("heater-fixture", b"card"),
        },
        r,
        0,
    )
    .unwrap()
}

fn h(r: EnthalpyReferenceId, formation: i64, sensible: i64, latent: i64) -> TotalEnthalpy {
    TotalEnthalpy::compose(
        FormationEnthalpy::on_reference(r, formation),
        SensibleEnthalpy::on_reference(r, sensible),
        ResidualEnthalpy::on_reference(r, latent),
        r,
    )
    .unwrap()
}

#[test]
fn recovered_duty_raises_cit_and_reduces_fuel_with_latent_heat_counted_once() {
    let r = reference(b"one");
    let audit = energy(r);
    // 1 kg over one second, cp=2.5 kJ/kg/K, ΔT=100 K, vaporization 0.4×300 kJ/kg.
    let cold = SensibleFlow::new(r, 500.0, 2500.0, h(r, -800_000, 0, 0)).unwrap();
    let target = h(r, -800_000, 250_000, 120_000);
    let furnace = FurnaceCard::new(Efficiency::new(4, 5).unwrap(), 400_000, 650.0).unwrap();
    let original = furnace.run(&audit, cold, target, 600.0, 1).unwrap();
    assert_eq!(original.absorbed_heat_j, 370_000);
    assert_eq!(original.fuel_heat_j, 462_500);
    assert_eq!(original.rejected_heat_j, 92_500);
    assert_eq!(original.energy.residual_j, 0);

    let recovered = RecoveryCard::new(Efficiency::new(1, 2).unwrap(), 600.0)
        .unwrap()
        .run(&audit, cold, 100_000)
        .unwrap();
    assert_eq!(recovered.outlet.temperature_k(), 520.0);
    assert_eq!(recovered.recovered_heat_j, 50_000);
    assert_eq!(
        recovered.source_heat_j,
        recovered.recovered_heat_j + recovered.rejected_heat_j
    );
    assert_eq!(recovered.energy.residual_j, 0);
    let heated = furnace
        .run(&audit, recovered.outlet, target, 600.0, 1)
        .unwrap();
    assert_eq!(heated.absorbed_heat_j, 320_000);
    assert_eq!(heated.fuel_heat_j, 400_000);
    assert_eq!(
        heated.fuel_heat_j,
        heated.absorbed_heat_j + heated.rejected_heat_j
    );
    assert_eq!(heated.energy.residual_j, 0);
}

#[test]
fn heat_quantization_uses_the_original_integer_energy_above_two_to_the_53() {
    let r = reference(b"one");
    let inlet = SensibleFlow::new(r, 350.0, 1e20, h(r, 0, 0, 0)).unwrap();
    let source = (1_u64 << 53) + 1;
    let recovery = RecoveryCard::new(Efficiency::new(1, 3).unwrap(), 400.0)
        .unwrap()
        .run(&energy(r), inlet, source)
        .unwrap();
    assert_eq!(recovery.recovered_heat_j, 3_002_399_751_580_331);
    assert_eq!(
        recovery.outlet.flow_enthalpy_on(r).unwrap(),
        recovery.recovered_heat_j
    );
    let furnace = FurnaceCard::new(Efficiency::new(2, 3).unwrap(), 2, 400.0).unwrap();
    let heat = furnace
        .run(&energy(r), inlet, h(r, 0, 1, 0), 350.0, 1)
        .unwrap();
    assert_eq!(
        (heat.absorbed_heat_j, heat.fuel_heat_j, heat.rejected_heat_j),
        (1, 2, 1)
    );
}

#[test]
fn zero_flow_keeps_temperature_and_rejects_nonzero_duty() {
    let r = reference(b"one");
    let empty = SensibleFlow::new(r, 350.0, 0.0, h(r, 0, 0, 0)).unwrap();
    let recovery = RecoveryCard::new(Efficiency::new(1, 1).unwrap(), 600.0).unwrap();
    let idle = recovery.run(&energy(r), empty, 0).unwrap();
    assert!(idle.no_flow);
    assert_eq!(idle.outlet.temperature_k(), 350.0);
    assert_eq!(
        recovery.run(&energy(r), empty, 1).unwrap_err(),
        HeaterError::NoFlowDuty
    );
    let furnace = FurnaceCard::new(Efficiency::new(1, 1).unwrap(), 1, 650.0).unwrap();
    let idle = furnace
        .run(&energy(r), empty, h(r, 0, 0, 0), 600.0, 1)
        .unwrap();
    assert!(idle.no_flow);
    assert_eq!(idle.outlet_temperature_k, 350.0);
    assert_eq!(
        furnace
            .run(&energy(r), empty, h(r, 0, 1, 0), 600.0, 1)
            .unwrap_err(),
        HeaterError::NoFlowDuty
    );
}

#[test]
fn duty_temperature_reference_and_wide_arithmetic_limits_are_checked() {
    let r = reference(b"one");
    let cold = SensibleFlow::new(r, 350.0, 1.0, h(r, 0, 0, 0)).unwrap();
    let furnace = FurnaceCard::new(Efficiency::new(1, 1).unwrap(), 10, 400.0).unwrap();
    assert_eq!(
        furnace
            .run(&energy(r), cold, h(r, 0, 21, 0), 370.0, 2)
            .unwrap_err(),
        HeaterError::DutyLimit
    );
    assert_eq!(
        furnace
            .run(&energy(r), cold, h(r, 0, 1, 0), 401.0, 1)
            .unwrap_err(),
        HeaterError::TemperatureLimit
    );
    assert_eq!(
        furnace
            .run(&energy(r), cold, h(r, 0, -1, 0), 349.0, 1)
            .unwrap_err(),
        HeaterError::CoolingRequested
    );
    let foreign = reference(b"other");
    assert_eq!(
        furnace
            .run(&energy(r), cold, h(foreign, 0, 1, 0), 351.0, 1)
            .unwrap_err()
            .refusal_code(),
        Some(924)
    );
    let hot = SensibleFlow::new(r, 350.0, 1.0, h(r, i64::MAX - 1, 0, 0)).unwrap();
    let recovery = RecoveryCard::new(Efficiency::new(1, 1).unwrap(), 600.0).unwrap();
    assert_eq!(
        recovery.run(&energy(r), hot, 2).unwrap_err(),
        HeaterError::ArithmeticOverflow
    );
    assert_eq!(
        recovery.run(&energy(r), cold, 251).unwrap_err(),
        HeaterError::TemperatureLimit
    );
}

#[test]
fn thermal_state_admission_preserves_fractional_capacity_and_refuses_invalid_state() {
    let r = reference(b"one");
    for capacity in [-1.0, f64::INFINITY, f64::NAN] {
        assert_eq!(
            SensibleFlow::new(r, 300.0, capacity, h(r, 0, 0, 0)).unwrap_err(),
            HeaterError::InvalidHeatCapacity
        );
    }
    assert_eq!(
        SensibleFlow::new(r, 300.0, 0.0, h(r, 0, 1, 0)).unwrap_err(),
        HeaterError::EmptyFlowEnthalpy
    );
    assert_eq!(
        SensibleFlow::new(r, f64::NAN, 1.0, h(r, 0, 0, 0)).unwrap_err(),
        HeaterError::InvalidTemperature
    );
    let small = SensibleFlow::new(r, 300.0, 0.5, h(r, 0, 0, 0)).unwrap();
    let recovery = RecoveryCard::new(Efficiency::new(1, 1).unwrap(), 400.0)
        .unwrap()
        .run(&energy(r), small, 1)
        .unwrap();
    assert_eq!(recovery.outlet.temperature_k(), 302.0);
}

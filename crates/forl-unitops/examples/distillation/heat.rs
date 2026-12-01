//! Synthetic caloric, recovery and furnace closure for the operating example.
use super::checked;
use forl_balance::energy::{EnergyCard, EnergyReceipt, EnergyStep, audit_energy};
use forl_stream::energy::{EnthalpyReferenceId, FlowEnthalpyPort};
use forl_stream::{AtomicWeights, ComponentIx, ComponentLayout, StreamInventory};
use forl_thermo_bridge::caloric::{
    CaloricCard, CaloricCoefficients, CaloricDomain, CaloricPackage, CaloricPhase,
};
use forl_types::{Digest32, SimDurationNs, UnitCardId, UnitCardRef};
use forl_unitops::cdu::Draw;
use forl_unitops::column::ColumnRun;
use forl_unitops::fouling::{FoulingCard, FoulingConditions, FoulingForm};
use forl_unitops::heater::{Efficiency, ExchangerCard, FurnaceCard, RecoveryCard, SensibleFlow};
use forl_unitops::separation::{FlashBinding, FlashConditions};
use forl_unitops::thermal_flash::flash_inventory_with_energy;
use forl_unitops::vacuum::{VacuumProducts, wash_flash_products};
use forl_unitops::wash::WashZoneLaw;
use std::collections::BTreeMap;

pub struct Controls {
    pub first_draw_k: f64,
    pub duty_j_per_hour: u64,
    pub vacuum_pa: f64,
    pub wash_kg_per_hour: f64,
    pub fouling_days: f64,
}

const ATM_PA: f64 = 101_325.0;
const INLET_K: f64 = 300.0;
const FLASH_ZONE_K: f64 = 470.0;
const RESIDUE_K: f64 = 420.0;
const VACUUM_K: f64 = 390.0;
const INTERVAL_SECONDS: u64 = 3600;

fn model(layout: &ComponentLayout) -> Result<CaloricPackage, String> {
    let reference = EnthalpyReferenceId(Digest32::of("example", b"synthetic-caloric-reference-v1"));
    let card = checked(CaloricCard::new(
        reference,
        CaloricCoefficients {
            reference_temperature_k: INLET_K,
            liquid_reference_j_per_kg: -2_000_000.0,
            vaporization_at_reference_j_per_kg: 300_000.0,
            liquid_cp_j_per_kg_k: 2500.0,
            vapor_cp_j_per_kg_k: 2000.0,
        },
        CaloricDomain {
            minimum_temperature_k: 300.0,
            maximum_temperature_k: 495.0,
            minimum_pressure_pa: 1.0,
            maximum_pressure_pa: 10_000_000.0,
        },
    ))?;
    checked(CaloricPackage::new(
        layout,
        reference,
        layout.slots().iter().map(|(ix, _)| (*ix, card)).collect(),
        BTreeMap::new(),
    ))
}

fn energy_card(reference: EnthalpyReferenceId) -> Result<EnergyCard, String> {
    checked(EnergyCard::new(
        UnitCardRef {
            id: checked(UnitCardId::parse(
                "card:example:l1:distillation-energy@0.1.0",
            ))?,
            digest: Digest32::of("example", b"synthetic-distillation-energy-v1"),
        },
        reference,
        0,
    ))
}

fn aged_resistance(days: f64) -> Result<f64, String> {
    let nanoseconds = days * 86_400_000_000_000.0;
    if !days.is_finite() || days < 0.0 || nanoseconds >= 9_223_372_036_854_775_808.0 {
        return Err("fouling-days must fit a finite nonnegative simulation duration".into());
    }
    let card = checked(FoulingCard::new(
        FoulingForm::Panchal1999 {
            re_exp: -0.66,
            pr_exp: -0.33,
        },
        2e-7,
        10_000.0,
        1e-15,
        0.0,
        1e-6,
    ))?;
    let mut state = checked(card.state(0.0))?;
    checked(card.advance(
        &mut state,
        &FoulingConditions {
            reynolds: 4000.0,
            prandtl: 4.0,
            bulk_temperature_k: 350.0,
            wall_temperature_k: 400.0,
            wall_shear_pa: 3.2,
            compatibility_multiplier: 1.25,
        },
        SimDurationNs(nanoseconds.round_ties_even() as i64),
    ))?;
    Ok(state.resistance_m2_k_per_w())
}

fn conditions(temperature_k: f64, pressure_pa: f64) -> FlashConditions {
    FlashConditions {
        temperature_k,
        pressure_pa,
        beta_tolerance: 1e-12,
        iterations: 48,
        recovery_denominator: 1_000_000,
    }
}

fn column_heat_budget(
    card: &EnergyCard,
    flash_zone: &dyn FlowEnthalpyPort,
    products: &[&dyn FlowEnthalpyPort],
    requested_source_j: u64,
) -> Result<(i64, EnergyReceipt), String> {
    let reference = card.reference();
    let mut heat = i128::from(checked(flash_zone.flow_enthalpy_on(reference))?);
    for product in products {
        heat = checked(
            heat.checked_sub(i128::from(checked(product.flow_enthalpy_on(reference))?))
                .ok_or("column heat overflow"),
        )?;
    }
    let removed = checked(i64::try_from(heat))?;
    let source = checked(i64::try_from(requested_source_j))?;
    if removed < source {
        return Err(format!(
            "pumparound requests {source} J from {removed} J of available column heat"
        ));
    }
    let cooling = checked(removed.checked_neg().ok_or("column duty overflow"))?;
    let receipt = checked(audit_energy(
        card,
        &EnergyStep {
            inlets: &[flash_zone],
            outlets: products,
            heat_into_unit_j: cooling,
            ..EnergyStep::default()
        },
    ))?;
    Ok((removed, receipt))
}

/// All amounts cover the same one-hour interval as the material runner.
pub fn run(
    layout: &ComponentLayout,
    feed: &StreamInventory,
    weights: &AtomicWeights,
    column: &ColumnRun,
    bindings: &BTreeMap<ComponentIx, FlashBinding>,
    controls: Controls,
) -> Result<VacuumProducts, String> {
    let caloric = model(layout)?;
    let reference = caloric.reference();
    let energy = energy_card(reference)?;
    let empty_routes = BTreeMap::new();
    let liquid = |material: &StreamInventory, temperature| {
        checked(caloric.evaluate(
            layout,
            material,
            weights,
            temperature,
            ATM_PA,
            CaloricPhase::Liquid,
        ))
    };
    let initial = liquid(feed, INLET_K)?;
    let raw_feed = checked(SensibleFlow::new(
        reference,
        INLET_K,
        initial.heat_capacity_j_per_k,
        initial.enthalpy,
    ))?;

    // The furnace target is an actual material flash with both phase enthalpies.
    let flash_zone = checked(flash_inventory_with_energy(
        layout,
        feed,
        weights,
        bindings,
        &empty_routes,
        &caloric,
        conditions(FLASH_ZONE_K, ATM_PA),
    ))?;
    let naphtha = liquid(column.products.stream(Draw::Naphtha), controls.first_draw_k)?;
    let diesel = liquid(column.products.stream(Draw::Diesel), RESIDUE_K)?;
    let residue = liquid(column.products.stream(Draw::AtmosphericResidue), RESIDUE_K)?;
    let (column_removed_j, column_audit) = column_heat_budget(
        &energy,
        &flash_zone.total_enthalpy,
        &[&naphtha.enthalpy, &diesel.enthalpy, &residue.enthalpy],
        controls.duty_j_per_hour,
    )?;
    // One hour makes the input J/h duty numerically equal to interval joules.
    let source_j = checked(i64::try_from(controls.duty_j_per_hour))?;

    let resistance = aged_resistance(controls.fouling_days)?;
    let hot_diesel = checked(SensibleFlow::new(
        reference,
        RESIDUE_K,
        diesel.heat_capacity_j_per_k,
        diesel.enthalpy,
    ))?;
    let exchanger = checked(ExchangerCard::new(0.02, 2000.0, 300.0, 495.0))?;
    let preheat =
        checked(exchanger.run(&energy, raw_feed, hot_diesel, resistance, INTERVAL_SECONDS))?;
    let recovery = checked(RecoveryCard::new(
        checked(Efficiency::new(4, 5))?,
        FLASH_ZONE_K,
    ))?;
    let recovered = checked(recovery.run(&energy, preheat.cold_outlet, controls.duty_j_per_hour))?;
    let furnace = checked(FurnaceCard::new(
        checked(Efficiency::new(17, 20))?,
        1_000_000,
        495.0,
    ))?;
    let fired = checked(furnace.run(
        &energy,
        recovered.outlet,
        flash_zone.total_enthalpy,
        FLASH_ZONE_K,
        INTERVAL_SECONDS,
    ))?;

    let thermal_vacuum = checked(flash_inventory_with_energy(
        layout,
        column.products.stream(Draw::AtmosphericResidue),
        weights,
        bindings,
        &empty_routes,
        &caloric,
        conditions(VACUUM_K, controls.vacuum_pa),
    ))?;
    let vacuum_heat_j = checked(thermal_vacuum.required_heat_from(&residue.enthalpy))?;
    let vacuum_audit =
        checked(thermal_vacuum.audit_heat(&energy, &residue.enthalpy, vacuum_heat_j))?;
    let vacuum_group_h = thermal_vacuum.total_enthalpy;
    let law = checked(WashZoneLaw::new(5.0, 0.02, 0.10, 1_000_000))?;
    let vacuum = checked(wash_flash_products(
        layout,
        thermal_vacuum.material,
        &law,
        controls.wash_kg_per_hour,
    ))?;

    // Liquid droplets remain liquid at 390 K. The two-phase product group's
    // pre-wash enthalpy is conserved by its mechanical carryover.
    let column_rejected_j = column_removed_j - source_j;
    let external_heat_j = checked(i64::try_from(
        i128::from(fired.fuel_heat_j)
            - i128::from(fired.rejected_heat_j)
            - i128::from(recovered.rejected_heat_j)
            - i128::from(column_rejected_j)
            + i128::from(vacuum_heat_j),
    ))?;
    let aggregate = checked(audit_energy(
        &energy,
        &EnergyStep {
            inlets: &[&initial.enthalpy],
            outlets: &[&naphtha.enthalpy, &preheat.hot_outlet, &vacuum_group_h],
            heat_into_unit_j: external_heat_j,
            ..EnergyStep::default()
        },
    ))?;
    eprintln!(
        "thermal interval_s={} fouling_days={} Rf_m2K_per_W={:.9} UA_W_per_K={:.6} CIT_K={:.6} diesel_return_K={:.6}",
        INTERVAL_SECONDS,
        controls.fouling_days,
        resistance,
        preheat.ua_w_per_k,
        recovered.outlet.temperature_k(),
        preheat.hot_outlet.temperature_k(),
    );
    eprintln!(
        "heat_J column_removed={} pumparound_source={} pumparound_recovered={} pumparound_rejected={} diesel_recovered={} column_rejected={}",
        column_removed_j,
        source_j,
        recovered.recovered_heat_j,
        recovered.rejected_heat_j,
        preheat.heat_to_cold_j,
        column_rejected_j,
    );
    eprintln!(
        "heat_J furnace_absorbed={} fuel={} furnace_rejected={} vacuum_signed={} external_net={} cooled_diesel_H={}",
        fired.absorbed_heat_j,
        fired.fuel_heat_j,
        fired.rejected_heat_j,
        vacuum_heat_j,
        external_heat_j,
        checked(preheat.hot_outlet.flow_enthalpy_on(reference))?,
    );
    eprintln!(
        "energy_residual_J exchanger={} recovery={} furnace={} column={} vacuum={} aggregate={}",
        preheat.energy.residual_j,
        recovered.energy.residual_j,
        fired.energy.residual_j,
        column_audit.residual_j,
        vacuum_audit.residual_j,
        aggregate.residual_j,
    );
    Ok(vacuum)
}

#[cfg(test)]
mod tests {
    use super::*;
    use forl_thermo_bridge::{
        FormationEnthalpy, ResidualEnthalpy, SensibleEnthalpy, TotalEnthalpy,
    };

    #[test]
    fn pumparound_source_is_limited_by_the_column_enthalpy_drop() {
        let reference = EnthalpyReferenceId(Digest32::of("example-test", b"source-limited"));
        let h = |formation, sensible, latent| {
            TotalEnthalpy::compose(
                FormationEnthalpy::on_reference(reference, formation),
                SensibleEnthalpy::on_reference(reference, sensible),
                ResidualEnthalpy::on_reference(reference, latent),
                reference,
            )
            .unwrap()
        };
        let hot_feed = h(-800_000, 250_000, 120_000);
        let product = h(-400_000, 180_000, 0);
        let card = energy_card(reference).unwrap();
        let products: &[&dyn FlowEnthalpyPort] = &[&product, &product];
        let error = column_heat_budget(&card, &hot_feed, products, 20_000).unwrap_err();
        assert!(error.contains("20000 J from 10000 J"));
        let (source, receipt) = column_heat_budget(&card, &hot_feed, products, 10_000).unwrap();
        assert_eq!(source, 10_000);
        assert_eq!(receipt.residual_j, 0);
    }
}
